use sdl2::keyboard::Keycode;

use crate::args::PaletteType;

pub const MIN_SCALE: u32 = 1;
pub const MAX_SCALE: u32 = 8;

pub const DEFAULT_SCALE: u32 = 4;
pub const DEFAULT_PALETTE: PaletteType = PaletteType::DmgSameboy;
pub const DEFAULT_MUTED: bool = false;
pub const DEFAULT_VOLUME: f32 = 1.0;

pub const DEFAULT_KEY_UP: Keycode = Keycode::Up;
pub const DEFAULT_KEY_DOWN: Keycode = Keycode::Down;
pub const DEFAULT_KEY_LEFT: Keycode = Keycode::Left;
pub const DEFAULT_KEY_RIGHT: Keycode = Keycode::Right;
pub const DEFAULT_KEY_A: Keycode = Keycode::Z;
pub const DEFAULT_KEY_B: Keycode = Keycode::X;
pub const DEFAULT_KEY_SELECT: Keycode = Keycode::Backspace;
pub const DEFAULT_KEY_START: Keycode = Keycode::Return;
