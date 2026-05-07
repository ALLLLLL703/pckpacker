use std::{
    error::Error,
    fs::{self, File},
    io,
    path::Path,
};

use log::{error, info};
use serde::{Deserialize, Deserializer, Serialize};
use toml::from_str;

use crate::util::path_util;

#[derive(Debug, Serialize, Deserialize)]
pub struct PckPackerConfig {
    pub default_output_dir: String,
    pub verbose: bool,
    pub version: u32,
    pub config_file_path: String,
    pub debug: bool,
}

impl Default for PckPackerConfig {
    fn default() -> Self {
        Self {
            default_output_dir: "./out.pck".to_string(),
            verbose: false,
            version: 3,
            config_file_path: "~/.config/pckPacker/config.toml".to_string(),
            debug: false,
        }
    }
}

impl PckPackerConfig {
    pub fn save(&self) -> Result<(), Box<dyn Error>> {
        let path_str = match shellexpand::full(&self.config_file_path) {
            Ok(ok) => ok,
            Err(e) => {
                error!("error on resolve path{}", self.config_file_path);
                return Err(Box::new(e));
            }
        };
        let content = toml::to_string(self)?;
        let config_path = Path::new(path_str.as_ref());
        if let Err(e) = path_util::create_parent_dir_recursively(config_path) {
            error!("Error on create dir : {}", e);
            return Err(Box::new(e));
        }

        fs::write(path_str.as_ref(), content)?;
        if self.debug {
            info!("Save config file to path: {}", path_str);
        }

        Ok(())
    }

    pub fn load(self) -> Result<Self, Box<dyn Error>> {
        let path_str = match shellexpand::full(&self.config_file_path) {
            Ok(ok) => ok,
            Err(e) => {
                error!("error on resolve path{}", self.config_file_path);
                return Err(Box::new(e));
            }
        };

        let config_path = Path::new(path_str.as_ref());
        if !config_path.exists() || !config_path.is_file() {
            let default_config = PckPackerConfig::default();
            default_config.save()?;
            return Ok(default_config);
        }

        let content = fs::read_to_string(path_str.to_string())?;
        match toml::from_str(&content) {
            Ok(ok) => Ok(ok),
            Err(e) => {
                error!(
                    "Error on Deserialize string from file: {}",
                    self.config_file_path
                );
                Err(Box::new(e))
            }
        }
    }
}
