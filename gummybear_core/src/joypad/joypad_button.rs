#[repr(u8)]
#[derive(Copy, Clone)]
pub enum DirectionalButton {
    Right,
    Left,
    Up,
    Down,
}

#[repr(u8)]
#[derive(Copy, Clone)]
pub enum ActionButton {
    A,
    B,
    Select,
    Start,
}

#[derive(Clone, Copy)]
pub enum JoypadButton {
    Directional(DirectionalButton),
    Action(ActionButton),
}

macro_rules! impl_button_mask {
    ($name: ident) => {
        impl $name {
            pub fn mask(&self) -> u8 {
                1 << (*self as u8)
            }
        }
    };
}

impl_button_mask!(DirectionalButton);
impl_button_mask!(ActionButton);
