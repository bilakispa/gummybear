const VOLUME_BIT_MASK: u8 = 0b111;
const VIN_BIT_SHIFT: u8 = 3;
const VIN_BIT_MASK: u8 = 1 << VIN_BIT_SHIFT;

const RIGHT_SHIFT: u8 = 0;
const LEFT_SHIFT: u8 = 4;

const VOLUME_RIGHT_MASK: u8 = VOLUME_BIT_MASK << RIGHT_SHIFT;
const VIN_RIGHT_SHIFT: u8 = VIN_BIT_SHIFT + RIGHT_SHIFT;
const VIN_RIGHT_MASK: u8 = VIN_BIT_MASK << RIGHT_SHIFT;
const VOLUME_LEFT_MASK: u8 = VOLUME_BIT_MASK << LEFT_SHIFT;
const VIN_LEFT_SHIFT: u8 = VIN_BIT_SHIFT + LEFT_SHIFT;
const VIN_LEFT_MASK: u8 = VIN_BIT_MASK << LEFT_SHIFT;

const MIN_GAIN: f32 = 1.0;
const MAX_GAIN: f32 = 8.0;

#[derive(Default, Clone, Copy)]
pub struct MasterVolume {
    volume_right: u8,
    vin_right: bool,
    volume_left: u8,
    vin_left: bool,
}

impl From<u8> for MasterVolume {
    fn from(value: u8) -> Self {
        Self {
            volume_right: (value & VOLUME_RIGHT_MASK) >> RIGHT_SHIFT,
            vin_right: (value & VIN_RIGHT_MASK) != 0,
            volume_left: (value & VOLUME_LEFT_MASK) >> LEFT_SHIFT,
            vin_left: (value & VIN_LEFT_MASK) != 0,
        }
    }
}

impl From<MasterVolume> for u8 {
    fn from(master_volume: MasterVolume) -> Self {
        let mut result = 0;

        result |= (master_volume.volume_right << RIGHT_SHIFT) & VOLUME_RIGHT_MASK;
        result |= ((master_volume.vin_right as u8) << VIN_RIGHT_SHIFT) & VIN_RIGHT_MASK;
        result |= (master_volume.volume_left << LEFT_SHIFT) & VOLUME_LEFT_MASK;
        result |= ((master_volume.vin_left as u8) << VIN_LEFT_SHIFT) & VIN_LEFT_MASK;

        result
    }
}

impl MasterVolume {
    pub fn gains(&self) -> (f32, f32) {
        let left_gain = (self.volume_left as f32 + MIN_GAIN) / MAX_GAIN;
        let right_gain = (self.volume_right as f32 + MIN_GAIN) / MAX_GAIN;

        (left_gain, right_gain)
    }
}
