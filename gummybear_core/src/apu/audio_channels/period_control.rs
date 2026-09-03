mod period;

use period::Period;

pub use period::MAX_PERIOD_VALUE;

const UNUSED_HIGH_BIT_MASK: u8 = 0b1011_1111;

const LENGTH_ENABLED_SHIFT: u8 = 6;
const LENGTH_ENABLED_MASK: u8 = 1 << LENGTH_ENABLED_SHIFT;
const TRIGGERED_SHIFT: u8 = 7;
const TRIGGERED_MASK: u8 = 1 << TRIGGERED_SHIFT;

#[derive(Clone, Copy, Default)]
pub struct PeriodControl {
    pub period: Period,
    pub length_enabled: bool,
    pub triggered: bool,
}

impl PeriodControl {
    pub fn read_high(&self) -> u8 {
        let mut result = 0;

        result |= (self.length_enabled as u8) << LENGTH_ENABLED_SHIFT;
        result |= UNUSED_HIGH_BIT_MASK;

        result
    }

    pub fn write_low(&mut self, value: u8) {
        self.period.set_low(value);
    }

    pub fn write_high(&mut self, value: u8) {
        self.period.set_high(value);
        self.length_enabled = (value & LENGTH_ENABLED_MASK) != 0;
        self.triggered = (value & TRIGGERED_MASK) != 0;
    }
}
