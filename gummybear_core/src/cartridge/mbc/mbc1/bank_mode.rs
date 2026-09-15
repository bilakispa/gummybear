pub const BANK_MODE_SELECT_ADDR_START: usize = 0x6000;
pub const BANK_MODE_SELECT_ADDR_END: usize = 0x7FFF;

#[repr(u8)]
#[derive(Default)]
pub enum BankMode {
    #[default]
    Simple = 0,
    Advanced,
}

impl From<u8> for BankMode {
    fn from(value: u8) -> Self {
        if (value & 0x01) != 0 {
            Self::Advanced
        } else {
            Self::Simple
        }
    }
}
