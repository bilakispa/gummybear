const PERIOD_HIGH_SHIFT: u8 = 8;
const PERIOD_HIGH_BIT_MASK: u16 = 0b0000_0111;

#[derive(Clone, Copy, Default)]
pub struct Period {
    low: u8,
    high: u8,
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
        self.high = value & (PERIOD_HIGH_BIT_MASK as u8);
    }
}
