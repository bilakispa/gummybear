const PERIOD_LOW_BIT_MASK: u8 = 0b1111_1111;
const PERIOD_HIGH_SHIFT: u8 = 8;
const PERIOD_HIGH_BIT_MASK: u8 = 0b0000_0111;

pub const MAX_PERIOD_VALUE: u16 = ((PERIOD_HIGH_BIT_MASK + 1) as u16) << (PERIOD_HIGH_SHIFT as u16);

#[derive(Clone, Copy, Default)]
pub struct Period {
    low: u8,
    high: u8,
}

impl From<u16> for Period {
    fn from(value: u16) -> Self {
        let low = value as u8 & PERIOD_LOW_BIT_MASK;
        let high = ((value >> PERIOD_HIGH_SHIFT) as u8) & PERIOD_HIGH_BIT_MASK;
        Self { low, high }
    }
}

impl From<Period> for u16 {
    fn from(period: Period) -> Self {
        let low = period.low as u16;
        let high = (period.high as u16) << PERIOD_HIGH_SHIFT;
        low | high
    }
}

impl Period {
    pub fn set_low(&mut self, value: u8) {
        self.low = value;
    }

    pub fn set_high(&mut self, value: u8) {
        self.high = value & PERIOD_HIGH_BIT_MASK;
    }
}
