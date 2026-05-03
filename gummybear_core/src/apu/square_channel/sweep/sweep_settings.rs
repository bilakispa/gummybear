use super::sweep_direction::SweepDirection;

const INDIVIDUAL_STEP_MASK: u8 = 0b111;
const DIRECTION_SHIFT: u8 = 3;
const DIRECTION_MASK: u8 = 0b1;
const PACE_SHIFT: u8 = 4;
const PACE_MASK: u8 = 0b111;
const UNUSED_BIT: u8 = 0b1000_0000;

const PACE_RELOAD_VALUE: u8 = 8;

#[derive(Clone, Copy, Default)]
pub struct SweepSettings {
    pub individual_step: u8,
    pub direction: SweepDirection,
    pub pace: u8,
}

impl From<u8> for SweepSettings {
    fn from(value: u8) -> Self {
        Self {
            individual_step: value & INDIVIDUAL_STEP_MASK,
            direction: SweepDirection::from(((value >> DIRECTION_SHIFT) & DIRECTION_MASK) != 0),
            pace: (value >> PACE_SHIFT) & PACE_MASK,
        }
    }
}

impl From<SweepSettings> for u8 {
    fn from(value: SweepSettings) -> Self {
        let individual_step = value.individual_step & INDIVIDUAL_STEP_MASK;
        let direction = (value.direction as u8 & DIRECTION_MASK) << DIRECTION_SHIFT;
        let pace = (value.pace & PACE_MASK) << PACE_SHIFT;

        individual_step | direction | pace | UNUSED_BIT
    }
}

impl SweepSettings {
    pub fn timer_reload_value(&self) -> u8 {
        if self.pace > 0 {
            self.pace
        } else {
            PACE_RELOAD_VALUE
        }
    }
}
