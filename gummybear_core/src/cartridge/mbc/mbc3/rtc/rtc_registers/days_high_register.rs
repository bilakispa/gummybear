const DAY_CARRY_BIT: u8 = 0x80;
const DAY_HALT_BIT: u8 = 0x40;
const DAY_HIGH_BIT: u8 = 0x01;
const DAYS_HIGH_MASK: u8 = DAY_CARRY_BIT | DAY_HALT_BIT | DAY_HIGH_BIT;

const MAX_DAYS: u64 = 511;

#[derive(Clone, Copy, Default)]
pub struct DaysHighRegister {
    day_high_bit: bool,
    pub halt: bool,
    carry: bool,
}

impl From<u8> for DaysHighRegister {
    fn from(value: u8) -> Self {
        let value = value & DAYS_HIGH_MASK;
        Self {
            day_high_bit: (value & DAY_HIGH_BIT) != 0,
            halt: (value & DAY_HALT_BIT) != 0,
            carry: (value & DAY_CARRY_BIT) != 0,
        }
    }
}

impl From<DaysHighRegister> for u8 {
    fn from(days_high_register: DaysHighRegister) -> Self {
        let day_high_bit = (days_high_register.day_high_bit as u8) * DAY_HIGH_BIT;
        let halt = (days_high_register.halt as u8) * DAY_HALT_BIT;
        let carry = (days_high_register.carry as u8) * DAY_CARRY_BIT;

        day_high_bit | halt | carry
    }
}

impl DaysHighRegister {
    pub fn from_days(days: u64) -> Self {
        Self {
            day_high_bit: ((days >> 8) as u8 & DAY_HIGH_BIT) != 0,
            halt: false,
            carry: days > MAX_DAYS,
        }
    }

    pub fn day_counter_high(self) -> u64 {
        (self.day_high_bit as u64) << 8
    }
}
