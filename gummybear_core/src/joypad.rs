mod joypad_button;

use crate::interrupts::{InterruptQueue, InterruptSource};

pub use joypad_button::{ActionButton, DirectionalButton, JoypadButton};

pub const JOYPAD_ADDR: usize = 0xFF00;

const P1_ALWAYS_SET_BITS: u8 = 0xC0;

const P1_DIRECTIONAL_BUTTONS_SELECT: u8 = 0x10;
const P1_ACTION_BUTTONS_SELECT: u8 = 0x20;
const P1_SELECT_BITS_MASK: u8 = P1_DIRECTIONAL_BUTTONS_SELECT | P1_ACTION_BUTTONS_SELECT;

const P1_BUTTON_STATE_MASK: u8 = 0x0F;
const ALL_BUTTONS_RELEASED: u8 = 0xFF;

pub struct Joypad {
    pub interrupt_queue: InterruptQueue,
    p1: u8,
    directional_buttons: u8,
    action_buttons: u8,
}

impl Default for Joypad {
    fn default() -> Self {
        Joypad {
            interrupt_queue: InterruptQueue::default(),
            p1: ALL_BUTTONS_RELEASED,
            directional_buttons: ALL_BUTTONS_RELEASED,
            action_buttons: ALL_BUTTONS_RELEASED,
        }
    }
}

impl Joypad {
    pub fn read_byte(&self) -> u8 {
        let mut result = self.p1 | P1_ALWAYS_SET_BITS;

        if (result & P1_DIRECTIONAL_BUTTONS_SELECT) == 0 {
            result |= self.directional_buttons & P1_BUTTON_STATE_MASK;
        }

        if (result & P1_ACTION_BUTTONS_SELECT) == 0 {
            result |= self.action_buttons & P1_BUTTON_STATE_MASK;
        }

        result
    }

    pub fn write_byte(&mut self, value: u8) {
        self.p1 = (value & P1_SELECT_BITS_MASK) | P1_ALWAYS_SET_BITS;
    }

    pub fn press_button(&mut self, button: JoypadButton) {
        let mut new_button_pressed = false;

        match button {
            JoypadButton::Directional(button) => {
                let result = self.directional_buttons & !button.mask();

                if result != self.directional_buttons {
                    new_button_pressed = true;
                }

                self.directional_buttons = result;
            }
            JoypadButton::Action(button) => {
                let result = self.action_buttons & !button.mask();

                if result != self.action_buttons {
                    new_button_pressed = true;
                }

                self.action_buttons = result;
            }
        }

        if new_button_pressed {
            self.interrupt_queue.raise(InterruptSource::Joypad);
        }
    }

    pub fn release_button(&mut self, button: JoypadButton) {
        match button {
            JoypadButton::Directional(button) => self.directional_buttons |= button.mask(),
            JoypadButton::Action(button) => self.action_buttons |= button.mask(),
        }
    }
}
