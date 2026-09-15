pub const BANK_SELECT_ADDR_START: usize = 0x4000;
pub const BANK_SELECT_ADDR_END: usize = 0x5FFF;

const BANK_SELECT_BIT_MASK: u8 = 0x03;

#[derive(Clone, Copy, Default)]
pub struct BankSelect(u8);

impl From<u8> for BankSelect {
    fn from(value: u8) -> Self {
        Self(value & BANK_SELECT_BIT_MASK)
    }
}

impl From<BankSelect> for usize {
    fn from(value: BankSelect) -> Self {
        value.0 as usize
    }
}

impl BankSelect {
    pub fn rom_high_bits(&self) -> usize {
        (self.0 as usize) << 5
    }
}
