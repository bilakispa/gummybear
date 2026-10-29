use std::path::PathBuf;

use crate::{
    app::constants::{MAX_SCALE, MIN_SCALE},
    args::Args,
};

#[derive(Clone)]
pub struct Settings {
    pub bios_path: Option<PathBuf>,
    pub scale: u32,
}

impl Settings {
    pub fn new(args: &Args) -> Self {
        Self {
            bios_path: args.bios.clone(),
            scale: args.display.scale.clamp(MIN_SCALE, MAX_SCALE),
        }
    }
}
