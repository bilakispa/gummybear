use super::envelope_direction::EnvelopeDirection;

const SWEEP_PACE_MASK: u8 = 0b111;
const DIRECTION_SHIFT: u8 = 3;
const DIRECTION_MASK: u8 = 1 << DIRECTION_SHIFT;
const INITIAL_VOLUME_SHIFT: u8 = 4;
const INITIAL_VOLUME_BIT_MASK: u8 = 0b1111;

#[derive(Clone, Copy, Default)]
pub struct EnvelopeSettings {
    pub sweep_pace: u8,
    pub direction: EnvelopeDirection,
    pub initial_volume: u8,
}

impl From<u8> for EnvelopeSettings {
    fn from(value: u8) -> Self {
        Self {
            sweep_pace: value & SWEEP_PACE_MASK,
            direction: EnvelopeDirection::from((value & DIRECTION_MASK) != 0),
            initial_volume: (value >> INITIAL_VOLUME_SHIFT) & INITIAL_VOLUME_BIT_MASK,
        }
    }
}

impl From<EnvelopeSettings> for u8 {
    fn from(value: EnvelopeSettings) -> Self {
        let sweep_pace = value.sweep_pace & SWEEP_PACE_MASK;
        let initial_volume =
            (value.initial_volume & INITIAL_VOLUME_BIT_MASK) << INITIAL_VOLUME_SHIFT;
        let direction = (value.direction as u8) << DIRECTION_SHIFT;

        sweep_pace | initial_volume | direction
    }
}
