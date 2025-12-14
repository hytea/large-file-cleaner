use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub min_size_bytes: u64,
    pub scan_paths: Vec<PathBuf>,
    pub exclude_patterns: Vec<String>,
    pub skip_hidden: bool,
    pub skip_system_dirs: bool,
    pub max_depth: Option<usize>,
    pub use_trash: bool,
}

impl Default for Config {
    fn default() -> Self {
        let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));

        Self {
            min_size_bytes: 100 * 1024 * 1024, // 100 MB
            scan_paths: vec![home_dir],
            exclude_patterns: vec![
                "**/node_modules/**".into(),
                "**/.git/**".into(),
                "**/target/**".into(),
                "**/.cargo/**".into(),
            ],
            skip_hidden: true,
            skip_system_dirs: true,
            max_depth: None,
            use_trash: true,
        }
    }
}

impl Config {
    pub fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Could not determine config directory")?
            .join("large-file-cleaner");

        fs::create_dir_all(&config_dir)
            .context("Could not create config directory")?;

        Ok(config_dir.join("config.toml"))
    }

    pub fn load_from_file(path: &PathBuf) -> Result<Self> {
        let contents = fs::read_to_string(path)
            .context(format!("Could not read config file: {:?}", path))?;

        let config: Config = toml::from_str(&contents)
            .context("Could not parse config file")?;

        Ok(config)
    }

    pub fn load_or_default() -> Self {
        match Self::config_path() {
            Ok(path) => {
                if path.exists() {
                    Self::load_from_file(&path).unwrap_or_default()
                } else {
                    Default::default()
                }
            }
            Err(_) => Default::default(),
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        let contents = toml::to_string_pretty(self)
            .context("Could not serialize config")?;

        fs::write(&path, contents)
            .context(format!("Could not write config file: {:?}", path))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();

        assert_eq!(config.min_size_bytes, 100 * 1024 * 1024);
        assert!(config.skip_hidden);
        assert!(config.use_trash);
        assert!(!config.scan_paths.is_empty());
    }

    #[test]
    fn test_config_serialization() {
        let config = Config::default();
        let serialized = toml::to_string(&config).unwrap();

        assert!(serialized.contains("min_size_bytes"));
        assert!(serialized.contains("skip_hidden"));
    }
}
