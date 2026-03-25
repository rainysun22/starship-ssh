use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

/// Authentication method for SSH connections
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuthMethod {
    Password {
        password: String,
    },
    PublicKey {
        key_path: PathBuf,
        passphrase: Option<String>,
    },
    Agent,
}

/// Port forwarding rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortForward {
    pub local_host: String,
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
    pub enabled: bool,
}

/// SSH connection profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionProfile {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: AuthMethod,
    pub group: Option<String>,
    pub tags: Vec<String>,
    pub color: Option<String>,
    pub startup_command: Option<String>,
    pub keep_alive_interval: Option<u64>,
    pub port_forwards: Vec<PortForward>,
    pub created_at: DateTime<Utc>,
    pub last_connected: Option<DateTime<Utc>>,
}

impl Default for ConnectionProfile {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: String::new(),
            host: String::new(),
            port: 22,
            username: String::from("root"),
            auth: AuthMethod::Password {
                password: String::new(),
            },
            group: None,
            tags: Vec::new(),
            color: None,
            startup_command: None,
            keep_alive_interval: Some(30),
            port_forwards: Vec::new(),
            created_at: Utc::now(),
            last_connected: None,
        }
    }
}

/// Manages saved connection profiles
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileStore {
    pub profiles: Vec<ConnectionProfile>,
    pub groups: Vec<String>,
}

impl Default for ProfileStore {
    fn default() -> Self {
        Self {
            profiles: Vec::new(),
            groups: vec!["Default".to_string()],
        }
    }
}

impl ProfileStore {
    /// Load profiles from the config directory
    pub fn load() -> anyhow::Result<Self> {
        let config_path = Self::config_path()?;
        if config_path.exists() {
            let data = std::fs::read_to_string(&config_path)?;
            let store: ProfileStore = serde_json::from_str(&data)?;
            Ok(store)
        } else {
            Ok(Self::default())
        }
    }

    /// Save profiles to the config directory
    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = Self::config_path()?;
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(&config_path, data)?;
        Ok(())
    }

    /// Add a new connection profile
    pub fn add_profile(&mut self, profile: ConnectionProfile) {
        self.profiles.push(profile);
    }

    /// Remove a profile by ID
    pub fn remove_profile(&mut self, id: &str) -> Option<ConnectionProfile> {
        if let Some(pos) = self.profiles.iter().position(|p| p.id == id) {
            Some(self.profiles.remove(pos))
        } else {
            None
        }
    }

    /// Find a profile by ID
    pub fn find_profile(&self, id: &str) -> Option<&ConnectionProfile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    /// Find a mutable profile by ID
    pub fn find_profile_mut(&mut self, id: &str) -> Option<&mut ConnectionProfile> {
        self.profiles.iter_mut().find(|p| p.id == id)
    }

    /// Get profiles grouped by their group name
    pub fn profiles_by_group(&self) -> Vec<(&str, Vec<&ConnectionProfile>)> {
        let mut groups: std::collections::HashMap<&str, Vec<&ConnectionProfile>> =
            std::collections::HashMap::new();

        for profile in &self.profiles {
            let group = profile.group.as_deref().unwrap_or("Default");
            groups.entry(group).or_default().push(profile);
        }

        let mut result: Vec<(&str, Vec<&ConnectionProfile>)> = groups.into_iter().collect();
        result.sort_by_key(|(name, _)| *name);
        result
    }

    /// Get the config file path
    fn config_path() -> anyhow::Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;
        Ok(config_dir.join("starship-ssh").join("profiles.json"))
    }
}
