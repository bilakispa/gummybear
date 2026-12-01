mod audio;
mod display;
mod input;
mod layout;
mod ui;

use sdl2::{
    event::Event,
    keyboard::{Keycode, Mod},
    Sdl,
};
use std::{error::Error, path::Path};

use gummybear_core::Core;

use crate::{
    app::{settings::Settings, AppAction, AppState},
    args::PaletteType,
};
use audio::Audio;
use display::Display;
use input::Input;
use layout::Layout;
use ui::Ui;

pub use input::Keybinds;

pub struct Platform {
    pub display: Display,
    pub ui: Option<Ui>,
    pub audio: Audio,
    pub input: Input,
}

impl Platform {
    pub fn new(
        sdl_context: &Sdl,
        settings: &Settings,
        no_ui: bool,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let layout = if no_ui {
            Layout::without_ui(settings.scale)
        } else {
            Layout::with_ui(settings.scale)
        };
        let (window_width, window_height) = layout.window_size;

        let video = sdl_context.video().map_err(|e| e.to_string())?;
        #[allow(unused_mut)]
        let mut window = video
            .window("GummyBear", window_width, window_height)
            .position_centered()
            .build()
            .map_err(|e| e.to_string())?;

        #[cfg(not(target_os = "windows"))]
        set_window_icon(&mut window);

        let display = Display::new(window, settings.palette, layout.game_rect)?;
        let ui = if no_ui { None } else { Some(Ui::new(&display)) };

        let audio_subsystem = sdl_context.audio()?;
        let audio = Audio::new(audio_subsystem, settings.muted, settings.volume)?;

        let event_pump = sdl_context.event_pump().map_err(|e| e.to_string())?;
        let input = Input::new(event_pump, &settings.keybinds);

        Ok(Self {
            display,
            ui,
            audio,
            input,
        })
    }

    pub fn present(&mut self) {
        if let Some(ui) = &mut self.ui {
            ui.draw(&mut self.display);
        }
        self.display.present();
    }

    pub fn handle_events(&mut self, state: &AppState, core: Option<&mut Core>) -> Vec<AppAction> {
        let events: Vec<Event> = self.input.poll_events();

        if let Some(core) = core {
            self.input.apply_joypad_events(&events, core);
        }

        if let Some(ui) = &mut self.ui {
            for event in &events {
                ui.on_event(&self.display, event);
            }
        }

        self.handle_platform_events(&events, state)
    }

    pub fn apply_scale(&mut self, new_scale: u32) -> Result<(), Box<dyn Error + Send + Sync>> {
        let layout = if self.ui.is_some() {
            Layout::with_ui(new_scale)
        } else {
            Layout::without_ui(new_scale)
        };

        self.display.resize(layout)?;

        Ok(())
    }

    pub fn apply_palette(&mut self, palette: PaletteType) {
        self.display.set_palette(palette);
    }

    pub fn apply_muted(&mut self, muted: bool) {
        self.audio.muted = muted;
    }

    pub fn apply_volume(&mut self, volume: f32) {
        self.audio.volume = volume;
    }

    pub fn apply_keybinds(&mut self, keybinds: &Keybinds) {
        self.input.set_keybinds(keybinds);
    }

    pub fn update_ui(&mut self, state: &AppState, last_rom: Option<&Path>) -> Vec<AppAction> {
        match &mut self.ui {
            Some(ui) => ui.update(state, last_rom),
            None => Vec::new(),
        }
    }

    pub fn ui_open_settings(&mut self, settings: &Settings) {
        if let Some(ui) = &mut self.ui {
            ui.settings_modal.open(settings);
        }
    }

    pub fn ui_close_settings(&mut self) {
        if let Some(ui) = &mut self.ui {
            ui.settings_modal.close();
        }
    }

    fn handle_platform_events(&self, events: &[Event], state: &AppState) -> Vec<AppAction> {
        let has_ui = self.ui.is_some();

        let mut actions = Vec::new();
        for event in events {
            match event {
                Event::Quit { .. } => actions.push(AppAction::Quit),
                Event::KeyDown {
                    keycode: Some(Keycode::Q),
                    keymod,
                    ..
                } if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
                    actions.push(AppAction::Quit);
                }
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } if has_ui => match *keycode {
                    Keycode::F8 => match *state {
                        AppState::Running => actions.push(AppAction::Pause),
                        AppState::Paused => actions.push(AppAction::Resume),
                        _ => {}
                    },
                    Keycode::F9 => actions.push(AppAction::Reset),
                    _ => {}
                },
                _ => {}
            }
        }

        actions
    }
}

#[cfg(not(target_os = "windows"))]
fn set_window_icon(window: &mut Window) {
    use image::load_from_memory;
    use log::warn;
    use sdl2::{pixels::PixelFormatEnum, surface::Surface, video::Window};

    const ICON_PNG: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icon.png"));

    let img = match load_from_memory(ICON_PNG) {
        Ok(img) => img.to_rgb8(),
        Err(e) => {
            warn!("Failed to decode icon.png: {}", e);
            return;
        }
    };

    let (width, height) = img.dimensions();
    let mut rgba = img.into_raw();

    let surface =
        match Surface::from_data(&mut rgba, width, height, width * 4, PixelFormatEnum::RGBA32) {
            Ok(s) => s,
            Err(e) => {
                warn!("Failed to create icon surface: {}", e);
                return;
            }
        };

    window.set_icon(surface);
}
