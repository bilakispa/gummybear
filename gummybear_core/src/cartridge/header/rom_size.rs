#[repr(u8)]
#[derive(Debug)]
pub enum RomSize {
    KB32 = 0x00,
    KB64 = 0x01,
    KB128 = 0x02,
    KB256 = 0x03,
    KB512 = 0x04,
    MB1 = 0x05,
    MB2 = 0x06,
    MB4 = 0x07,
    MB8 = 0x08,
    #[allow(dead_code)]
    Unknown(u8),
}

impl From<u8> for RomSize {
    fn from(value: u8) -> Self {
        match value {
            0x00 => Self::KB32,
            0x01 => Self::KB64,
            0x02 => Self::KB128,
            0x03 => Self::KB256,
            0x04 => Self::KB512,
            0x05 => Self::MB1,
            0x06 => Self::MB2,
            0x07 => Self::MB4,
            0x08 => Self::MB8,
            other => Self::Unknown(other),
        }
    }
}
