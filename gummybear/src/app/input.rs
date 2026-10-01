use sdl2::{event::Event, keyboard::Keycode, EventPump, Sdl};

use gummybear_core::{ActionButton, Core, DirectionalButton, JoypadButton};

use super::AppAction;

pub struct Input {
    event_pump: EventPump,
}

impl Input {
    pub fn new(sdl_context: &Sdl) -> Result<Self, String> {
        let event_pump = sdl_context.event_pump().map_err(|e| e.to_string())?;
        Ok(Input { event_pump })
    }

    pub fn poll(&mut self, core: &mut Core) -> Option<AppAction> {
        for event in self.event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => return Some(AppAction::Quit),
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => {
                    if keycode == Keycode::Escape {
                        return Some(AppAction::Quit);
                    }

                    if let Some(button) = keycode_to_joypad_button(keycode) {
                        core.press_joypad_button(button);
                    }
                }
                Event::KeyUp {
                    keycode: Some(keycode),
                    ..
                } => {
                    if let Some(button) = keycode_to_joypad_button(keycode) {
                        core.release_joypad_button(button);
                    }
                }
                _ => {}
            }
        }

        None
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
