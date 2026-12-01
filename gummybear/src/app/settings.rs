use clap::ArgMatches;
use log::{error, warn};
use serde::{Deserialize, Serialize};
use std::{
    fs::{read_to_string, write},
    path::PathBuf,
};
use toml::{from_str, to_string_pretty};

use crate::{
    app::{
        constants::{DEFAULT_MUTED, DEFAULT_PALETTE, DEFAULT_SCALE, DEFAULT_VOLUME},
        platform::Keybinds,
    },
    args::{Args, PaletteType},
    file::executable_directory,
};

const CONFIG_FILE: &str = "config.toml";

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub bios_path: Option<PathBuf>,
    pub scale: u32,
    pub palette: PaletteType,
    pub muted: bool,
    pub volume: f32,
    pub keybinds: Keybinds,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            bios_path: None,
            scale: DEFAULT_SCALE,
            palette: DEFAULT_PALETTE,
            muted: DEFAULT_MUTED,
            volume: DEFAULT_VOLUME,
            keybinds: Keybinds::default(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = Self::config_path();

        if !path.exists() {
            return Self::default();
        }

        let content = match read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                warn!("Failed to read config {}: {}", path.display(), e);
                return Self::default();
            }
        };

        let parsed_settings = match from_str::<Settings>(&content) {
            Ok(s) => s,
            Err(e) => {
                warn!("Failed to parse config {}: {}", path.display(), e);
                return Self::default();
            }
        };

        parsed_settings
    }

    pub fn save(&self) {
        let path = Self::config_path();

        let content = match to_string_pretty(self) {
            Ok(c) => c,
            Err(e) => {
                error!("Failed to serialize settings: {}", e);
                return;
            }
        };

        if let Err(e) = write(&path, content) {
            error!("Failed to write config {}: {}", path.display(), e);
        }
    }

    pub fn merge_with_args(mut self, args: &Args, matches: &ArgMatches) -> Self {
        use clap::parser::ValueSource;

        if matches.value_source("scale") == Some(ValueSource::CommandLine) {
            self.scale = args.display.scale;
        }

        if matches.value_source("palette") == Some(ValueSource::CommandLine) {
            self.palette = args.display.palette;
        }

        if args.bios.is_some() {
            self.bios_path = args.bios.clone();
        }

        if args.audio.mute {
            self.muted = args.audio.mute;
        }

        self
    }

    fn config_path() -> PathBuf {
        executable_directory().join(CONFIG_FILE)
    }
}
