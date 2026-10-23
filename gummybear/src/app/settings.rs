use std::path::PathBuf;

use crate::args::Args;

#[derive(Clone)]
pub struct Settings {
    pub bios_path: Option<PathBuf>,
}

impl Settings {
    pub fn new(args: &Args) -> Self {
        Self {
            bios_path: args.bios.clone(),
        }
    }
}
