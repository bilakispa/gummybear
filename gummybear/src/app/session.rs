mod save_manager;

use log::{error, info};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

use gummybear_core::{Core, Framebuffer};

use crate::file;
use save_manager::SaveManager;

pub struct Session {
    core: Core,
    save_manager: SaveManager,
    pub last_frame: Option<Framebuffer>,
    pub rom_path: PathBuf,
    pub bios_path: Option<PathBuf>,
}

impl Session {
    pub fn load(rom: &Path, bios: Option<&Path>) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let mut core = Core::default();

        if let Some(bios_path) = bios {
            let boot_rom = file::load_file(bios_path).map_err(|e| {
                error!("Failed to load BIOS '{}': {}", bios_path.display(), e);
                e
            })?;

            core.load_boot_rom(boot_rom);
        } else {
            info!("No boot rom provided, skipping boot sequence.");
            core.skip_boot_rom();
        }

        let cartridge_rom = file::load_file(rom).map_err(|e| {
            error!("Failed to load ROM '{}': {}", rom.display(), e);
            e
        })?;
        let save_manager = SaveManager::new(rom);
        let save_data = save_manager.load();
        core.load_cartridge(cartridge_rom, save_data);

        Ok(Self {
            core,
            save_manager,
            last_frame: None,
            rom_path: rom.to_path_buf(),
            bios_path: bios.map(|p| p.to_path_buf()),
        })
    }

    pub fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    pub fn run_frame(&mut self) -> (Framebuffer, Vec<f32>) {
        let (framebuffer, audio_samples) = self.core.run_frame();
        self.last_frame = Some(framebuffer);
        self.save_manager.save(self.core.take_save_data(false));
        (framebuffer, audio_samples)
    }

    pub fn is_lcd_enabled(&self) -> bool {
        self.core.is_lcd_enabled()
    }

    pub fn flush_save_data(&mut self) {
        self.save_manager.save(self.core.take_save_data(true));
    }
}
