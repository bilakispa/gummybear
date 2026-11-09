pub const BANK_SELECT_ADDR_START: usize = 0x4000;
pub const BANK_SELECT_ADDR_END: usize = 0x5FFF;

const RAM_BANK_SELECT_START: u8 = 0x00;
const RAM_BANK_SELECT_END: u8 = 0x07;

const RTC_REGISTER_SELECT_START: u8 = 0x08;
const RTC_REGISTER_SELECT_END: u8 = 0x0C;

#[derive(Clone, Copy)]
pub enum BankSelect {
    Ram(u8),
    Rtc(u8),
}

impl Default for BankSelect {
    fn default() -> Self {
        BankSelect::Ram(0)
    }
}

impl From<u8> for BankSelect {
    fn from(value: u8) -> Self {
        match value {
            RAM_BANK_SELECT_START..=RAM_BANK_SELECT_END => BankSelect::Ram(value),
            RTC_REGISTER_SELECT_START..=RTC_REGISTER_SELECT_END => {
                BankSelect::Rtc(value - RTC_REGISTER_SELECT_START)
            }
            _ => BankSelect::Ram(0),
        }
    }
}

impl BankSelect {
    pub fn ram_bank(&self) -> Option<u8> {
        match self {
            BankSelect::Ram(bank) => Some(*bank),
            BankSelect::Rtc(_) => None,
        }
    }

    pub fn rtc_register(&self) -> Option<u8> {
        match self {
            BankSelect::Ram(_) => None,
            BankSelect::Rtc(reg) => Some(*reg),
        }
    }
}
