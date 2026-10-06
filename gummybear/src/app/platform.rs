mod audio;
mod display;
mod input;
mod layout;
mod ui;

use sdl2::{event::Event, Sdl};
use std::error::Error;

use gummybear_core::Core;

use crate::{app::AppAction, args::Args};
use audio::Audio;
use display::Display;
use input::Input;
use layout::Layout;
use ui::Ui;

pub struct Platform {
    pub display: Display,
    pub ui: Ui,
    pub audio: Audio,
    pub input: Input,
}

impl Platform {
    pub fn new(sdl_context: &Sdl, args: &Args) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let layout = Layout::with_ui(args.display.scale);
        let (window_width, window_height) = layout.window_size;

        let video = sdl_context.video().map_err(|e| e.to_string())?;
        let window = video
            .window("GummyBear", window_width, window_height)
            .position_centered()
            .build()
            .map_err(|e| e.to_string())?;

        let display = Display::new(window, &args.display, layout.game_rect)?;
        let ui = Ui::new(&display);

        let audio_subsystem = sdl_context.audio()?;
        let audio = Audio::new(audio_subsystem, &args.audio)?;

        let event_pump = sdl_context.event_pump().map_err(|e| e.to_string())?;
        let input = Input::new(event_pump);

        Ok(Self {
            display,
            ui,
            audio,
            input,
        })
    }

    pub fn present(&mut self) {
        self.ui.draw(&mut self.display);
        self.display.present();
    }

    pub fn handle_events(&mut self, core: &mut Core) -> Vec<AppAction> {
        let events: Vec<Event> = self.input.poll_events();

        for event in &events {
            self.ui.on_event(&self.display, event);
        }

        self.input.handle_events(&events, core)
    }
}
