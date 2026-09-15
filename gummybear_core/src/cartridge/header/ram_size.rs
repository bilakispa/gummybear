const BYTES_IN_KB: usize = 1024;

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum RamSize {
    None = 0x00,
    Unused = 0x01,
    KB8 = 0x02,
    KB32 = 0x03,
    KB128 = 0x04,
    KB64 = 0x05,
    Unknown(u8),
}

impl From<u8> for RamSize {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::None,
            0x01 => Self::Unused,
            0x02 => Self::KB8,
            0x03 => Self::KB32,
            0x04 => Self::KB128,
            0x05 => Self::KB64,
            other => Self::Unknown(other),
        }
    }
}

impl From<RamSize> for usize {
    fn from(value: RamSize) -> Self {
        match value {
            RamSize::KB8 => 8 * BYTES_IN_KB,
            RamSize::KB32 => 32 * BYTES_IN_KB,
            RamSize::KB128 => 128 * BYTES_IN_KB,
            RamSize::KB64 => 64 * BYTES_IN_KB,
            _ => 0,
        }
    }
}
