mod clock_select;

use clock_select::ClockSelect;

const TIMER_ENABLE_SHIFT: u8 = 2;
const TIMER_ENABLE_MASK: u8 = 0b0000_0100;
const UNUSED_BITS: u8 = 0b1111_1000;

#[derive(Clone, Copy)]
pub struct TimerControl {
    pub enabled: bool,
    pub clock_select: ClockSelect,
}

impl Default for TimerControl {
    fn default() -> Self {
        Self {
            enabled: false,
            clock_select: ClockSelect::_4096,
        }
    }
}

impl From<u8> for TimerControl {
    fn from(value: u8) -> Self {
        let enabled = (value & TIMER_ENABLE_MASK) != 0;
        let clock_select = value.into();

        Self {
            enabled,
            clock_select,
        }
    }
}

impl From<TimerControl> for u8 {
    fn from(value: TimerControl) -> Self {
        let mut result = 0;

        result |= (value.enabled as u8) << TIMER_ENABLE_SHIFT;
        result |= u8::from(value.clock_select);
        result |= UNUSED_BITS;

        result
    }
}
