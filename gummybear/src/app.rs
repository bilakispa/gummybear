mod action;
mod audio;
mod display;
mod input;
mod save_manager;

use log::{debug, error, info};
use sdl2::Sdl;
use std::{error::Error, thread::sleep, time::Duration};

use gummybear_core::Core;

use crate::{args::Args, file};
use audio::Audio;
use display::Display;
use input::Input;
use save_manager::SaveManager;

pub use action::AppAction;

pub struct App {
    core: Core,
    input: Input,
    display: Display,
    audio: Audio,
    save_manager: SaveManager,
}

impl App {
    pub fn new(args: &Args, sdl_context: &Sdl) -> Result<Self, Box<dyn Error>> {
        let mut core = Core::default();

        if let Some(bios_path) = &args.bios {
            let boot_rom = file::load_file(bios_path).map_err(|e| {
                error!("Failed to load BIOS '{}': {}", bios_path.display(), e);
                e
            })?;

            core.load_boot_rom(boot_rom);
        } else {
            info!("No boot rom provided, skipping boot sequence.");
            core.skip_boot_rom();
        }

        let cartridge_rom = file::load_file(&args.rom).map_err(|e| {
            error!("Failed to load ROM '{}': {}", args.rom.display(), e);
            e
        })?;

        let save_manager = SaveManager::new(&args.rom);
        let save_data = save_manager.load();

        core.load_cartridge(cartridge_rom, save_data);

        let input = Input::new(sdl_context)?;
        let display = Display::new(sdl_context, &args.display)?;
        let audio = Audio::new(sdl_context, &args.audio)?;

        Ok(Self {
            core,
            input,
            display,
            audio,
            save_manager,
        })
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error>> {
        let mut current_frame: u64 = 0;

        'running: loop {
            if current_frame.is_multiple_of(60) {
                debug!("Running frame: {}", current_frame);
            }

            if let Some(action) = self.input.poll(&mut self.core) {
                match action {
                    AppAction::Quit => break 'running,
                }
            }

            let (framebuffer, audio_samples) = self.core.run_frame();

            self.save_manager.save(self.core.take_save_data(false));

            self.display
                .render_frame(&framebuffer, self.core.is_lcd_enabled())?;
            self.audio.play_samples(audio_samples)?;

            current_frame += 1;

            while self.audio.should_wait() {
                sleep(Duration::from_millis(1));
            }
        }

        self.save_manager.save(self.core.take_save_data(true));

        Ok(())
    }
}
