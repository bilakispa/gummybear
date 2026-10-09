mod action;
mod dialog;
mod platform;
mod save_manager;
mod state;

use log::{error, info};
use sdl2::Sdl;
use std::{
    error::Error,
    path::{Path, PathBuf},
    thread::sleep,
    time::Duration,
};

use gummybear_core::Core;

use crate::{args::Args, file};

use platform::Platform;
use save_manager::SaveManager;

pub use action::AppAction;
pub use state::AppState;

pub struct App {
    state: AppState,
    platform: Platform,
    core: Core,
    save_manager: Option<SaveManager>,
    current_bios: Option<PathBuf>,
    current_rom: Option<PathBuf>,
}

impl App {
    pub fn new(args: &Args, sdl_context: &Sdl) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let platform = Platform::new(sdl_context, args)?;
        let core = Core::default();

        Ok(Self {
            state: AppState::Running,
            platform,
            core,
            save_manager: None,
            current_bios: None,
            current_rom: None,
        })
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        'running: loop {
            let mut actions = self.platform.handle_events(&mut self.core);
            actions.extend(self.platform.update_ui(&self.state));

            for action in actions {
                match action {
                    AppAction::Quit => break 'running,
                    AppAction::LoadRom(path) => {
                        let bios = self.current_bios.clone();
                        if let Err(e) = self.load_game(&path, bios.as_deref()) {
                            error!("Failed to load ROM: {}", e);
                        }
                    }
                }
            }

            match self.state {
                AppState::Running => self.step()?,
            }

            self.platform.present();

            while self.platform.audio.should_wait() {
                sleep(Duration::from_millis(1));
            }
        }

        self.flush_save_data();

        Ok(())
    }

    pub fn load_game(
        &mut self,
        rom: &Path,
        bios: Option<&Path>,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        self.flush_save_data();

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

        self.core = core;
        self.save_manager = Some(save_manager);
        self.current_bios = bios.map(|p| p.to_path_buf());
        self.current_rom = Some(rom.to_path_buf());
        self.state = AppState::Running;

        Ok(())
    }

    fn step(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let (framebuffer, audio_samples) = self.core.run_frame();

        if let Some(save_manager) = &self.save_manager {
            save_manager.save(self.core.take_save_data(false));
        }

        let lcd_enabled = self.core.is_lcd_enabled();
        self.platform.display.draw(&framebuffer, lcd_enabled)?;
        self.platform.audio.play_samples(audio_samples)?;

        Ok(())
    }

    fn flush_save_data(&mut self) {
        if let Some(save_manager) = &self.save_manager {
            save_manager.save(self.core.take_save_data(true));
        }
    }
}
