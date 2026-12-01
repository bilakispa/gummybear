mod action;
pub mod constants;
mod dialog;
mod platform;
mod session;
mod settings;
mod state;

use clap::ArgMatches;
use log::error;
use sdl2::Sdl;
use std::{
    error::Error,
    path::{Path, PathBuf},
    thread::sleep,
    time::Duration,
};

use crate::args::Args;
use platform::Platform;
use session::Session;
use settings::Settings;

pub use action::AppAction;
pub use state::AppState;

pub struct App {
    state: AppState,
    platform: Platform,
    settings: Settings,
    session: Option<Session>,
    last_rom: Option<PathBuf>,
}

impl App {
    pub fn new(
        args: &Args,
        matches: &ArgMatches,
        sdl_context: &Sdl,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let settings = Settings::load().merge_with_args(args, matches);
        let platform = Platform::new(sdl_context, &settings, args.no_ui)?;

        Ok(Self {
            state: AppState::Idle,
            platform,
            settings,
            session: None,
            last_rom: None,
        })
    }

    pub fn run(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        'running: loop {
            let core = self.session.as_mut().map(|s| s.core_mut());
            let mut actions = self.platform.handle_events(&self.state, core);
            actions.extend(
                self.platform
                    .update_ui(&self.state, self.last_rom.as_deref()),
            );

            for action in actions {
                match action {
                    AppAction::Quit => break 'running,
                    AppAction::LoadRom(path) => {
                        let bios = self.settings.bios_path.clone();
                        if let Err(e) = self.load_game(&path, bios.as_deref()) {
                            error!("Failed to load ROM: {}", e);
                        }
                    }
                    AppAction::Pause => self.state = AppState::Paused,
                    AppAction::Resume => self.state = AppState::Running,
                    AppAction::Reset => {
                        if let Err(e) = self.reset_game() {
                            error!("Failed to reset: {}", e);
                        }
                    }
                    AppAction::Stop => self.stop_game(),
                    AppAction::OpenSettingsModal => self.platform.ui_open_settings(&self.settings),
                    AppAction::CloseSettingsModal => self.platform.ui_close_settings(),
                    AppAction::SaveSettings(settings) => self.save_settings(settings),
                }
            }

            match self.state {
                AppState::Running => self.step()?,
                AppState::Paused => self.draw_last_frame()?,
                _ => {}
            }

            self.platform.present();

            while self.platform.audio.should_wait() {
                sleep(Duration::from_millis(1));
            }
        }

        if let Some(session) = &mut self.session {
            session.flush_save_data();
        }

        Ok(())
    }

    pub fn load_game(
        &mut self,
        rom: &Path,
        bios: Option<&Path>,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        if let Some(session) = &mut self.session {
            session.flush_save_data();
        }

        let session = Session::load(rom, bios)?;
        self.session = Some(session);
        self.last_rom = Some(rom.to_path_buf());
        self.state = AppState::Running;

        Ok(())
    }

    fn step(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let Some(session) = &mut self.session else {
            return Ok(());
        };

        let (framebuffer, audio_samples) = session.run_frame();
        let lcd_enabled = session.is_lcd_enabled();

        self.platform.display.draw(&framebuffer, lcd_enabled)?;
        self.platform.audio.play_samples(audio_samples)?;

        Ok(())
    }

    fn draw_last_frame(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let Some(session) = &self.session else {
            return Ok(());
        };

        let Some(last_frame) = session.last_frame else {
            return Ok(());
        };

        self.platform
            .display
            .draw(&last_frame, session.is_lcd_enabled())?;

        Ok(())
    }

    fn reset_game(&mut self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let Some(session) = &self.session else {
            return Ok(());
        };

        let rom = session.rom_path.clone();
        let bios = self.settings.bios_path.clone();

        self.load_game(&rom, bios.as_deref())?;

        Ok(())
    }

    fn stop_game(&mut self) {
        if let Some(session) = &mut self.session {
            session.flush_save_data();
        }

        self.session = None;
        self.state = AppState::Idle;
    }

    fn save_settings(&mut self, new_settings: Settings) {
        let scale_changed = new_settings.scale != self.settings.scale;
        if scale_changed {
            if let Err(e) = self.platform.apply_scale(new_settings.scale) {
                error!("Failed to apply scale: {}", e);
                return;
            }
        }

        let palette_changed = new_settings.palette != self.settings.palette;
        if palette_changed {
            self.platform.apply_palette(new_settings.palette);
        }

        let muted_changed = new_settings.muted != self.settings.muted;
        if muted_changed {
            self.platform.apply_muted(new_settings.muted);
        }

        let volume_changed = new_settings.volume != self.settings.volume;
        if volume_changed {
            self.platform.apply_volume(new_settings.volume);
        }

        let keybinds_changed = new_settings.keybinds != self.settings.keybinds;
        if keybinds_changed {
            self.platform.apply_keybinds(&new_settings.keybinds);
        }

        self.settings = new_settings;
        self.settings.save();
    }
}
