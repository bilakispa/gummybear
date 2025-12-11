#[repr(u8)]
#[derive(Clone, Copy)]
pub enum ClockSelect {
    _4096 = 0b00,
    _262144 = 0b01,
    _65536 = 0b10,
    _16384 = 0b11,
}

impl From<u8> for ClockSelect {
    fn from(value: u8) -> Self {
        match value & 0b11 {
            0b00 => ClockSelect::_4096,
            0b01 => ClockSelect::_262144,
            0b10 => ClockSelect::_65536,
            0b11 => ClockSelect::_16384,
            _ => unreachable!(),
        }
    }
}

impl From<ClockSelect> for u8 {
    fn from(value: ClockSelect) -> Self {
        value as u8
    }
}

impl ClockSelect {
    pub fn to_div_mask(self) -> u16 {
        match self {
            ClockSelect::_4096 => 1 << 9,
            ClockSelect::_262144 => 1 << 3,
            ClockSelect::_65536 => 1 << 5,
            ClockSelect::_16384 => 1 << 7,
        }
    }
}
