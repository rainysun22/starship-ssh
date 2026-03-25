use std::sync::Arc;

use anyhow::Result;
use log::{error, info};
use russh::client;
use russh::keys::key::PrivateKeyWithHashAlg;
use russh::keys::ssh_key;
use tokio::sync::mpsc;

use super::config::{AuthMethod, ConnectionProfile};

/// Events emitted by an SSH session
#[derive(Debug, Clone)]
pub enum SshEvent {
    Connected,
    Disconnected,
    Data(Vec<u8>),
    Error(String),
    ChannelEof,
    AuthFailed(String),
    HostKeyReceived(String),
    BannerReceived(String),
}

/// SSH client handler implementing the russh client::Handler trait
pub struct SshClientHandler {
    event_tx: mpsc::UnboundedSender<SshEvent>,
    accept_host_keys: bool,
}

impl SshClientHandler {
    pub fn new(event_tx: mpsc::UnboundedSender<SshEvent>, accept_host_keys: bool) -> Self {
        Self {
            event_tx,
            accept_host_keys,
        }
    }
}

impl client::Handler for SshClientHandler {
    type Error = anyhow::Error;

    fn check_server_key(
        &mut self,
        server_public_key: &ssh_key::PublicKey,
    ) -> impl std::future::Future<Output = Result<bool, Self::Error>> + Send {
        let fingerprint = format!(
            "{:?}",
            server_public_key.fingerprint(ssh_key::HashAlg::Sha256)
        );
        info!("Server host key fingerprint: {}", fingerprint);
        let _ = self.event_tx.send(SshEvent::HostKeyReceived(fingerprint));
        let accept = self.accept_host_keys;
        async move { Ok(accept) }
    }
}

/// Connection state for a single SSH session
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Authenticating,
    Connected,
    Error(String),
}

/// Manages a single SSH connection
pub struct SshConnection {
    profile: ConnectionProfile,
    state: ConnectionState,
    handle: Option<client::Handle<SshClientHandler>>,
    event_tx: mpsc::UnboundedSender<SshEvent>,
    event_rx: Option<mpsc::UnboundedReceiver<SshEvent>>,
    channel_id: Option<russh::ChannelId>,
}

impl SshConnection {
    /// Create a new SSH connection from a profile
    pub fn new(profile: ConnectionProfile) -> Self {
        let (event_tx, event_rx) = mpsc::unbounded_channel();
        Self {
            profile,
            state: ConnectionState::Disconnected,
            handle: None,
            event_tx,
            event_rx: Some(event_rx),
            channel_id: None,
        }
    }

    /// Take the event receiver (can only be called once)
    pub fn take_event_rx(&mut self) -> Option<mpsc::UnboundedReceiver<SshEvent>> {
        self.event_rx.take()
    }

    /// Get current connection state
    pub fn state(&self) -> &ConnectionState {
        &self.state
    }

    /// Get the connection profile
    pub fn profile(&self) -> &ConnectionProfile {
        &self.profile
    }

    /// Connect to the SSH server
    pub async fn connect(&mut self) -> Result<()> {
        self.state = ConnectionState::Connecting;

        let config = Arc::new(client::Config {
            inactivity_timeout: self
                .profile
                .keep_alive_interval
                .map(std::time::Duration::from_secs),
            ..Default::default()
        });

        let handler = SshClientHandler::new(self.event_tx.clone(), true);
        let addr = format!("{}:{}", self.profile.host, self.profile.port);

        info!("Connecting to {}", addr);

        let mut handle = client::connect(config, &addr, handler).await?;

        self.state = ConnectionState::Authenticating;

        // Authenticate
        let auth_result = match &self.profile.auth {
            AuthMethod::Password { password } => {
                handle
                    .authenticate_password(&self.profile.username, password)
                    .await?
            }
            AuthMethod::PublicKey {
                key_path,
                passphrase,
            } => {
                let key_data = std::fs::read_to_string(key_path)?;
                let key_pair = if let Some(passphrase) = passphrase {
                    russh::keys::decode_secret_key(&key_data, Some(passphrase))?
                } else {
                    russh::keys::decode_secret_key(&key_data, None)?
                };
                let key_with_hash = PrivateKeyWithHashAlg::new(Arc::new(key_pair), None);
                handle
                    .authenticate_publickey(&self.profile.username, key_with_hash)
                    .await?
            }
            AuthMethod::Agent => {
                // Try SSH agent authentication
                let mut agent = russh::keys::agent::client::AgentClient::connect_env().await?;
                let identities = agent.request_identities().await?;

                let mut result = client::AuthResult::Failure {
                    remaining_methods: russh::MethodSet::empty(),
                    partial_success: false,
                };
                for identity in identities {
                    match handle
                        .authenticate_publickey_with(
                            &self.profile.username,
                            identity,
                            None,
                            &mut agent,
                        )
                        .await
                    {
                        Ok(r @ client::AuthResult::Success) => {
                            result = r;
                            break;
                        }
                        Ok(_) => continue,
                        Err(e) => {
                            error!("Agent auth attempt failed: {}", e);
                            continue;
                        }
                    }
                }
                result
            }
        };

        if !matches!(auth_result, client::AuthResult::Success) {
            self.state = ConnectionState::Error("Authentication failed".to_string());
            let _ = self
                .event_tx
                .send(SshEvent::AuthFailed("Authentication failed".to_string()));
            return Err(anyhow::anyhow!("Authentication failed"));
        }

        info!("Authenticated successfully");
        self.state = ConnectionState::Connected;
        self.handle = Some(handle);
        let _ = self.event_tx.send(SshEvent::Connected);

        Ok(())
    }

    /// Open a PTY channel and request a shell
    pub async fn open_shell(
        &mut self,
        cols: u32,
        rows: u32,
    ) -> Result<russh::Channel<client::Msg>> {
        let handle = self
            .handle
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Not connected"))?;

        let channel = handle.channel_open_session().await?;
        self.channel_id = Some(channel.id());

        // Request a PTY
        channel
            .request_pty(false, "xterm-256color", cols, rows, 0, 0, &[])
            .await?;

        // Start a shell
        channel.request_shell(false).await?;

        // Execute startup command if configured
        if let Some(ref cmd) = self.profile.startup_command {
            let cmd_bytes = format!("{}\n", cmd);
            channel.data(cmd_bytes.as_bytes()).await?;
        }

        Ok(channel)
    }

    /// Execute a command on the remote server
    pub async fn exec(&mut self, command: &str) -> Result<russh::Channel<client::Msg>> {
        let handle = self
            .handle
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Not connected"))?;

        let channel = handle.channel_open_session().await?;
        channel.exec(true, command).await?;

        Ok(channel)
    }

    /// Resize the terminal
    pub async fn resize_pty(
        &self,
        channel: &russh::Channel<client::Msg>,
        cols: u32,
        rows: u32,
    ) -> Result<()> {
        channel.window_change(cols, rows, 0, 0).await?;
        Ok(())
    }

    /// Disconnect from the server
    pub async fn disconnect(&mut self) -> Result<()> {
        if let Some(handle) = self.handle.take() {
            handle
                .disconnect(russh::Disconnect::ByApplication, "", "en")
                .await?;
        }
        self.state = ConnectionState::Disconnected;
        let _ = self.event_tx.send(SshEvent::Disconnected);
        info!("Disconnected");
        Ok(())
    }

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        self.state == ConnectionState::Connected
    }

    /// Get the SSH handle for SFTP
    pub fn handle(&self) -> Option<&client::Handle<SshClientHandler>> {
        self.handle.as_ref()
    }
}
