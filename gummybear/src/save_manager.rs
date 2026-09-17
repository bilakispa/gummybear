use log::{error, info};
use std::path::{Path, PathBuf};

use crate::file;

pub struct SaveManager {
    path: PathBuf,
}

impl SaveManager {
    pub fn new<P: AsRef<Path>>(rom_path: P) -> Self {
        Self {
            path: rom_path.as_ref().with_extension("sav"),
        }
    }

    pub fn load(&self) -> Option<Vec<u8>> {
        file::load_file(&self.path).ok()
    }

    pub fn save(&self, save_data: Option<Vec<u8>>) {
        let Some(data) = save_data else { return };

        file::save_file(&self.path, &data)
            .inspect(|_| info!("Save data written to '{}'", self.path.display()))
            .inspect_err(|e| {
                error!(
                    "Failed to write save data to '{}': {}",
                    self.path.display(),
                    e
                )
            })
            .ok();
    }
}
