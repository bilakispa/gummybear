use sdl2::{event::Event, keyboard::Keycode, EventPump};

use gummybear_core::{ActionButton, Core, DirectionalButton, JoypadButton};

pub struct Input {
    event_pump: EventPump,
}

impl Input {
    pub fn new(event_pump: EventPump) -> Self {
        Self { event_pump }
    }

    pub fn poll_events(&mut self) -> Vec<Event> {
        self.event_pump.poll_iter().collect()
    }

    pub fn apply_joypad_events(&self, events: &[Event], core: &mut Core) {
        for event in events {
            match event {
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => {
                    if let Some(button) = keycode_to_joypad_button(*keycode) {
                        core.press_joypad_button(button);
                    }
                }
                Event::KeyUp {
                    keycode: Some(keycode),
                    ..
                } => {
                    if let Some(button) = keycode_to_joypad_button(*keycode) {
                        core.release_joypad_button(button);
                    }
                }
                _ => {}
            }
        }
    }
}

fn keycode_to_joypad_button(keycode: Keycode) -> Option<JoypadButton> {
    match keycode {
        Keycode::Right => Some(JoypadButton::Directional(DirectionalButton::Right)),
        Keycode::Left => Some(JoypadButton::Directional(DirectionalButton::Left)),
        Keycode::Up => Some(JoypadButton::Directional(DirectionalButton::Up)),
        Keycode::Down => Some(JoypadButton::Directional(DirectionalButton::Down)),

        Keycode::Z => Some(JoypadButton::Action(ActionButton::A)),
        Keycode::X => Some(JoypadButton::Action(ActionButton::B)),
        Keycode::Backspace => Some(JoypadButton::Action(ActionButton::Select)),
        Keycode::Return => Some(JoypadButton::Action(ActionButton::Start)),

        _ => None,
    }
}
