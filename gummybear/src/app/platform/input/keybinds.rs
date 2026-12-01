mod binding;

use log::warn;
use sdl2::keyboard::Keycode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use gummybear_core::{ActionButton, DirectionalButton, JoypadButton};

use crate::app::constants::{
    DEFAULT_KEY_A, DEFAULT_KEY_B, DEFAULT_KEY_DOWN, DEFAULT_KEY_LEFT, DEFAULT_KEY_RIGHT,
    DEFAULT_KEY_SELECT, DEFAULT_KEY_START, DEFAULT_KEY_UP,
};

pub use binding::Binding;

#[derive(Clone, PartialEq)]
pub struct Keybinds {
    pub up: Keycode,
    pub down: Keycode,
    pub left: Keycode,
    pub right: Keycode,
    pub a: Keycode,
    pub b: Keycode,
    pub select: Keycode,
    pub start: Keycode,
}

impl Default for Keybinds {
    fn default() -> Self {
        Self {
            up: DEFAULT_KEY_UP,
            down: DEFAULT_KEY_DOWN,
            left: DEFAULT_KEY_LEFT,
            right: DEFAULT_KEY_RIGHT,
            a: DEFAULT_KEY_A,
            b: DEFAULT_KEY_B,
            select: DEFAULT_KEY_SELECT,
            start: DEFAULT_KEY_START,
        }
    }
}

impl Keybinds {
    pub fn to_map(&self) -> HashMap<Keycode, JoypadButton> {
        HashMap::from([
            (self.up, JoypadButton::Directional(DirectionalButton::Up)),
            (
                self.down,
                JoypadButton::Directional(DirectionalButton::Down),
            ),
            (
                self.left,
                JoypadButton::Directional(DirectionalButton::Left),
            ),
            (
                self.right,
                JoypadButton::Directional(DirectionalButton::Right),
            ),
            (self.a, JoypadButton::Action(ActionButton::A)),
            (self.b, JoypadButton::Action(ActionButton::B)),
            (self.select, JoypadButton::Action(ActionButton::Select)),
            (self.start, JoypadButton::Action(ActionButton::Start)),
        ])
    }

    pub fn get(&self, binding: Binding) -> Keycode {
        match binding {
            Binding::Up => self.up,
            Binding::Down => self.down,
            Binding::Left => self.left,
            Binding::Right => self.right,
            Binding::A => self.a,
            Binding::B => self.b,
            Binding::Select => self.select,
            Binding::Start => self.start,
        }
    }

    pub fn set(&mut self, binding: Binding, key: Keycode) {
        match binding {
            Binding::Up => self.up = key,
            Binding::Down => self.down = key,
            Binding::Left => self.left = key,
            Binding::Right => self.right = key,
            Binding::A => self.a = key,
            Binding::B => self.b = key,
            Binding::Select => self.select = key,
            Binding::Start => self.start = key,
        }
    }

    pub fn rebind(&mut self, binding: Binding, key: Keycode) {
        if let Some(previous) = self.owner_of(key) {
            if previous != binding {
                let displaced = self.get(binding);
                self.set(previous, displaced);
            }
        }

        self.set(binding, key);
    }

    fn owner_of(&self, key: Keycode) -> Option<Binding> {
        Binding::ALL
            .into_iter()
            .find(|&binding| self.get(binding) == key)
    }
}

#[derive(Serialize, Deserialize)]
struct KeybindsRepr {
    up: String,
    down: String,
    left: String,
    right: String,
    a: String,
    b: String,
    select: String,
    start: String,
}

impl Serialize for Keybinds {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        KeybindsRepr {
            up: self.up.name(),
            down: self.down.name(),
            left: self.left.name(),
            right: self.right.name(),
            a: self.a.name(),
            b: self.b.name(),
            select: self.select.name(),
            start: self.start.name(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Keybinds {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let repr = KeybindsRepr::deserialize(deserializer)?;
        let defaults = Keybinds::default();

        let parse = |name: &str, fallback: Keycode| {
            Keycode::from_name(name).unwrap_or_else(|| {
                warn!("Unknown keybind '{}' in config, using default", name);
                fallback
            })
        };

        Ok(Keybinds {
            up: parse(&repr.up, defaults.up),
            down: parse(&repr.down, defaults.down),
            left: parse(&repr.left, defaults.left),
            right: parse(&repr.right, defaults.right),
            a: parse(&repr.a, defaults.a),
            b: parse(&repr.b, defaults.b),
            select: parse(&repr.select, defaults.select),
            start: parse(&repr.start, defaults.start),
        })
    }
}
