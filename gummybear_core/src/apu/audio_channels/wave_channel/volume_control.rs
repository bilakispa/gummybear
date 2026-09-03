mod output_level;

use crate::UNUSED_BYTE;

use output_level::OutputLevel;

const OUTPUT_LEVEL_BITS: u8 = 0b11;
const OUTPUT_LEVEL_SHIFT: u8 = 5;
const REST_BITS_UNUSED: u8 = UNUSED_BYTE & !(OUTPUT_LEVEL_BITS << OUTPUT_LEVEL_SHIFT);

#[derive(Default)]
pub struct VolumeControl {
    output_level: OutputLevel,
}

impl VolumeControl {
    pub fn read_byte(&self) -> u8 {
        (self.output_level as u8) << OUTPUT_LEVEL_SHIFT | REST_BITS_UNUSED
    }

    pub fn write_byte(&mut self, value: u8) {
        self.output_level = (value >> OUTPUT_LEVEL_SHIFT & OUTPUT_LEVEL_BITS).into();
    }

    pub fn apply_volume(&self, sample: u8) -> u8 {
        match self.output_level {
            OutputLevel::Mute => 0,
            OutputLevel::Full => sample,
            OutputLevel::Half => sample >> 1,
            OutputLevel::Quarter => sample >> 2,
        }
    }
}
