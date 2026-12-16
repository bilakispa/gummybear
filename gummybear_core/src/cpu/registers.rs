mod flags_register;
mod word_register;

use flags_register::FlagsRegister;
use word_register::impl_word_register;

#[derive(Clone, Copy, Default)]
pub struct RegisterAF {
    pub a: u8,
    pub f: FlagsRegister,
}

impl From<u16> for RegisterAF {
    fn from(value: u16) -> Self {
        Self {
            a: (value >> 8) as u8,
            f: ((value & 0xF0) as u8).into(),
        }
    }
}

impl From<RegisterAF> for u16 {
    fn from(value: RegisterAF) -> Self {
        ((value.a as u16) << 8) | (u16::from(value.f))
    }
}

#[derive(Clone, Copy, Default)]
pub struct RegisterBC {
    pub b: u8,
    pub c: u8,
}

impl_word_register!(RegisterBC, b, c);

#[derive(Clone, Copy, Default)]
pub struct RegisterDE {
    pub d: u8,
    pub e: u8,
}

impl_word_register!(RegisterDE, d, e);

#[derive(Clone, Copy, Default)]
pub struct RegisterHL {
    pub h: u8,
    pub l: u8,
}

impl_word_register!(RegisterHL, h, l);

// Temporary register for carrying data between an instruction's M-Cycles
#[derive(Clone, Copy, Default)]
pub struct RegisterWZ {
    pub w: u8,
    pub z: u8,
}

impl_word_register!(RegisterWZ, w, z);

#[derive(Default)]
pub struct Registers {
    pub pc: u16,
    pub sp: u16,

    pub af: RegisterAF,
    pub bc: RegisterBC,
    pub de: RegisterDE,
    pub hl: RegisterHL,
    pub wz: RegisterWZ,
}
