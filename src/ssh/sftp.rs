use std::path::{Path, PathBuf};

use anyhow::Result;
use log::info;
use russh::client;
use russh_sftp::client::SftpSession;

use super::connection::SshClientHandler;

/// Represents a remote file entry
#[derive(Debug, Clone)]
pub struct RemoteFileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<u64>,
    pub permissions: Option<u32>,
}

/// SFTP file browser and transfer manager
pub struct SftpManager {
    session: Option<SftpSession>,
    current_path: PathBuf,
}

impl SftpManager {
    pub fn new() -> Self {
        Self {
            session: None,
            current_path: PathBuf::from("/"),
        }
    }

    /// Initialize SFTP session from an existing SSH connection
    pub async fn connect(&mut self, handle: &client::Handle<SshClientHandler>) -> Result<()> {
        let channel = handle.channel_open_session().await?;
        channel.request_subsystem(true, "sftp").await?;

        let sftp = SftpSession::new(channel.into_stream()).await?;
        self.session = Some(sftp);

        info!("SFTP session established");
        Ok(())
    }

    /// List files in the current directory
    pub async fn list_dir(&self, path: &Path) -> Result<Vec<RemoteFileEntry>> {
        let sftp = self
            .session
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("SFTP not connected"))?;

        let entries = sftp.read_dir(path.to_string_lossy().as_ref()).await?;
        let mut files = Vec::new();

        for entry in entries {
            let is_dir = entry.file_type().is_dir();
            let size = entry.metadata().size.unwrap_or(0);
            let modified = entry.metadata().mtime.map(|v| v as u64);
            let permissions = entry.metadata().permissions;

            files.push(RemoteFileEntry {
                name: entry.file_name(),
                path: PathBuf::from(entry.file_name()),
                is_dir,
                size,
                modified,
                permissions,
            });
        }

        // Sort: directories first, then alphabetically
        files.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        Ok(files)
    }

    /// Navigate to a directory
    pub fn navigate(&mut self, path: PathBuf) {
        self.current_path = path;
    }

    /// Navigate up one directory level
    pub fn navigate_up(&mut self) {
        if let Some(parent) = self.current_path.parent() {
            self.current_path = parent.to_path_buf();
        }
    }

    /// Get current path
    pub fn current_path(&self) -> &Path {
        &self.current_path
    }

    /// Download a file from remote to local
    pub async fn download(&self, remote_path: &Path, local_path: &Path) -> Result<u64> {
        let sftp = self
            .session
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("SFTP not connected"))?;

        let data = sftp.read(remote_path.to_string_lossy().as_ref()).await?;

        let bytes_written = data.len() as u64;
        std::fs::write(local_path, &data)?;

        info!(
            "Downloaded {} bytes: {} -> {}",
            bytes_written,
            remote_path.display(),
            local_path.display()
        );

        Ok(bytes_written)
    }

    /// Upload a file from local to remote
    pub async fn upload(&self, local_path: &Path, remote_path: &Path) -> Result<u64> {
        let sftp = self
            .session
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("SFTP not connected"))?;

        let data = std::fs::read(local_path)?;
        let bytes_written = data.len() as u64;

        sftp.write(remote_path.to_string_lossy().as_ref(), &data)
            .await?;

        info!(
            "Uploaded {} bytes: {} -> {}",
            bytes_written,
            local_path.display(),
            remote_path.display()
        );

        Ok(bytes_written)
    }

    /// Create a directory on the remote server
    pub async fn mkdir(&self, path: &Path) -> Result<()> {
        let sftp = self
            .session
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("SFTP not connected"))?;

        sftp.create_dir(path.to_string_lossy().as_ref()).await?;
        Ok(())
    }

    /// Remove a file on the remote server
    pub async fn remove_file(&self, path: &Path) -> Result<()> {
        let sftp = self
            .session
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("SFTP not connected"))?;

        sftp.remove_file(path.to_string_lossy().as_ref()).await?;
        Ok(())
    }

    /// Remove a directory on the remote server
    pub async fn remove_dir(&self, path: &Path) -> Result<()> {
        let sftp = self
            .session
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("SFTP not connected"))?;

        sftp.remove_dir(path.to_string_lossy().as_ref()).await?;
        Ok(())
    }

    /// Rename/move a file or directory
    pub async fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        let sftp = self
            .session
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("SFTP not connected"))?;

        sftp.rename(
            from.to_string_lossy().as_ref(),
            to.to_string_lossy().as_ref(),
        )
        .await?;
        Ok(())
    }

    /// Check if SFTP session is active
    pub fn is_connected(&self) -> bool {
        self.session.is_some()
    }
}
