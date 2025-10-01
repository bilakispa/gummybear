use sdl2::keyboard::Keycode;

use gummybear_core::{ActionButton, DirectionalButton, JoypadButton};

pub fn keycode_to_joypad_button(keycode: Keycode) -> Option<JoypadButton> {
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
