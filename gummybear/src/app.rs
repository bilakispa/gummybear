mod action;
mod audio;
mod display;
mod input;
mod save_manager;
mod state;

use log::{error, info};
use sdl2::Sdl;
use std::{error::Error, path::Path, thread::sleep, time::Duration};

use gummybear_core::Core;

use crate::{args::Args, file};
use audio::Audio;
use display::Display;
use input::Input;
use save_manager::SaveManager;
use state::AppState;

pub use action::AppAction;

pub struct App {
    state: AppState,
    core: Core,
    input: Input,
    display: Display,
    audio: Audio,
    save_manager: Option<SaveManager>,
}

impl App {
    pub fn new(args: &Args, sdl_context: &Sdl) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let core = Core::default();
        let input = Input::new(sdl_context)?;
        let display = Display::new(sdl_context, &args.display)?;
        let audio = Audio::new(sdl_context, &args.audio)?;

        Ok(Self {
            state: AppState::Running,
            core,
            input,
            display,
            audio,
            save_manager: None,
        })
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        'running: loop {
            if let Some(action) = self.input.poll(&mut self.core) {
                match action {
                    AppAction::Quit => break 'running,
                }
            }

            match self.state {
                AppState::Running => self.step()?,
            }

            while self.audio.should_wait() {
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
        self.state = AppState::Running;

        Ok(())
    }

    fn step(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let (framebuffer, audio_samples) = self.core.run_frame();

        if let Some(save_manager) = &self.save_manager {
            save_manager.save(self.core.take_save_data(false));
        }

        self.display
            .render_frame(&framebuffer, self.core.is_lcd_enabled())?;
        self.audio.play_samples(audio_samples)?;

        Ok(())
    }

    fn flush_save_data(&mut self) {
        if let Some(save_manager) = &self.save_manager {
            save_manager.save(self.core.take_save_data(true));
        }
    }
}
