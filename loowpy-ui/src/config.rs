use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Preferences owned by the Rust launcher shell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub setup_complete: bool,
    pub data_directory: String,
    pub auto_update: bool,
    pub discord_presence: bool,
    pub activity_tracking: bool,
    pub use_fast_flag_manager: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            setup_complete: false,
            data_directory: default_data_directory(),
            auto_update: true,
            discord_presence: true,
            activity_tracking: true,
            use_fast_flag_manager: true,
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        match fs::read_to_string(config_file()) {
            Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_file();
        let parent = path
            .parent()
            .ok_or_else(|| "Could not resolve the Loowpy configuration directory.".to_owned())?;

        fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create the configuration directory: {error}"))?;

        let contents = serde_json::to_vec_pretty(self)
            .map_err(|error| format!("Could not serialize launcher preferences: {error}"))?;

        fs::write(&path, contents)
            .map_err(|error| format!("Could not save launcher preferences: {error}"))
    }

    pub fn prepare_data_directory(&self) -> Result<(), String> {
        let value = self.data_directory.trim();
        if value.is_empty() {
            return Err("Choose a data directory before continuing.".to_owned());
        }

        let path = Path::new(value);
        if !path.is_absolute() {
            return Err("The data directory must be an absolute path.".to_owned());
        }

        fs::create_dir_all(path)
            .map_err(|error| format!("Could not create the selected data directory: {error}"))?;

        if !path.is_dir() {
            return Err("The selected data path is not a directory.".to_owned());
        }

        Ok(())
    }
}

fn config_file() -> PathBuf {
    config_directory().join("launcher-ui.json")
}

fn config_directory() -> PathBuf {
    let base = env::var_os("APPDATA")
        .or_else(|| env::var_os("LOCALAPPDATA"))
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    base.join("Loowpy")
}

fn default_data_directory() -> String {
    let base = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    base.join("Loowpy").to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::AppConfig;

    #[test]
    fn a_fresh_profile_requires_setup() {
        assert!(!AppConfig::default().setup_complete);
    }

    #[test]
    fn configuration_round_trips() {
        let mut config = AppConfig::default();
        config.setup_complete = true;
        config.data_directory = "C:\\Users\\Player\\AppData\\Local\\Loowpy".to_owned();
        config.discord_presence = false;

        let encoded = serde_json::to_string(&config).expect("serialize config");
        let decoded: AppConfig = serde_json::from_str(&encoded).expect("deserialize config");

        assert_eq!(decoded, config);
    }

    #[test]
    fn missing_fields_keep_safe_defaults() {
        let config: AppConfig = serde_json::from_str(r#"{"setup_complete":true}"#)
            .expect("deserialize partial config");

        assert!(config.setup_complete);
        assert!(config.auto_update);
        assert!(config.discord_presence);
        assert!(!config.data_directory.is_empty());
    }
}
