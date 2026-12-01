mod keybinds;

use sdl2::{event::Event, keyboard::Keycode, EventPump};
use std::collections::HashMap;

use gummybear_core::{Core, JoypadButton};

pub use keybinds::{Binding, Keybinds};

pub struct Input {
    event_pump: EventPump,
    keymap: HashMap<Keycode, JoypadButton>,
}

impl Input {
    pub fn new(event_pump: EventPump, keybinds: &Keybinds) -> Self {
        Self {
            event_pump,
            keymap: keybinds.to_map(),
        }
    }

    pub fn poll_events(&mut self) -> Vec<Event> {
        self.event_pump.poll_iter().collect()
    }

    pub fn apply_joypad_events(&self, events: &[Event], core: &mut Core) {
        for event in events {
            match event {
                Event::KeyDown {
                    keycode: Some(keycode),
                    repeat: false,
                    ..
                } => {
                    if let Some(&button) = self.keymap.get(keycode) {
                        core.press_joypad_button(button);
                    }
                }
                Event::KeyUp {
                    keycode: Some(keycode),
                    ..
                } => {
                    if let Some(&button) = self.keymap.get(keycode) {
                        core.release_joypad_button(button);
                    }
                }
                _ => {}
            }
        }
    }

    pub fn set_keybinds(&mut self, keybinds: &Keybinds) {
        self.keymap = keybinds.to_map();
    }
}
