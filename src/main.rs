use std::{env, sync::OnceLock};

use log::{error, info};

use crate::{
    config::PckPackerConfig,
    ui::{action_handle::handle_args, help::print_help},
    util::args_util::{Opts, parse_args},
};

pub(crate) mod config;
pub mod pck;
#[cfg(test)]
pub mod test;
pub mod ui;
pub(crate) mod util;

pub static CONFIG: OnceLock<PckPackerConfig> = OnceLock::new();
pub static OPTS: OnceLock<Opts> = OnceLock::new();
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args_raw: Vec<String> = env::args().skip(1).collect();
    let opts = parse_args(&args_raw);
    OPTS.set(opts).expect("Error on parsing argument");
    let mut config = match PckPackerConfig::default().load() {
        Ok(ok) => ok,

        Err(e) => {
            error!("Error on init config! using default: {}", e);
            PckPackerConfig::default()
        }
    };
    if config.debug {
        info!("Load Config from {}", config.config_file_path);
    }
    if let Some(opts) = OPTS.get() {
        handle_args(opts);
    }
}
