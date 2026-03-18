const CHANNEL_1_RIGHT_SHIFT: u8 = 0;
const CHANNEL_2_RIGHT_SHIFT: u8 = 1;
const CHANNEL_3_RIGHT_SHIFT: u8 = 2;
const CHANNEL_4_RIGHT_SHIFT: u8 = 3;
const CHANNEL_1_LEFT_SHIFT: u8 = 4;
const CHANNEL_2_LEFT_SHIFT: u8 = 5;
const CHANNEL_3_LEFT_SHIFT: u8 = 6;
const CHANNEL_4_LEFT_SHIFT: u8 = 7;

const CHANNEL_1_RIGHT_MASK: u8 = 1 << CHANNEL_1_RIGHT_SHIFT;
const CHANNEL_2_RIGHT_MASK: u8 = 1 << CHANNEL_2_RIGHT_SHIFT;
const CHANNEL_3_RIGHT_MASK: u8 = 1 << CHANNEL_3_RIGHT_SHIFT;
const CHANNEL_4_RIGHT_MASK: u8 = 1 << CHANNEL_4_RIGHT_SHIFT;
const CHANNEL_1_LEFT_MASK: u8 = 1 << CHANNEL_1_LEFT_SHIFT;
const CHANNEL_2_LEFT_MASK: u8 = 1 << CHANNEL_2_LEFT_SHIFT;
const CHANNEL_3_LEFT_MASK: u8 = 1 << CHANNEL_3_LEFT_SHIFT;
const CHANNEL_4_LEFT_MASK: u8 = 1 << CHANNEL_4_LEFT_SHIFT;

#[derive(Clone, Copy, Default)]
pub struct SoundPanning {
    channel_1_right: bool,
    channel_2_right: bool,
    channel_3_right: bool,
    channel_4_right: bool,
    channel_1_left: bool,
    channel_2_left: bool,
    channel_3_left: bool,
    channel_4_left: bool,
}

impl From<u8> for SoundPanning {
    fn from(value: u8) -> Self {
        Self {
            channel_1_right: (value & CHANNEL_1_RIGHT_MASK) != 0,
            channel_2_right: (value & CHANNEL_2_RIGHT_MASK) != 0,
            channel_3_right: (value & CHANNEL_3_RIGHT_MASK) != 0,
            channel_4_right: (value & CHANNEL_4_RIGHT_MASK) != 0,
            channel_1_left: (value & CHANNEL_1_LEFT_MASK) != 0,
            channel_2_left: (value & CHANNEL_2_LEFT_MASK) != 0,
            channel_3_left: (value & CHANNEL_3_LEFT_MASK) != 0,
            channel_4_left: (value & CHANNEL_4_LEFT_MASK) != 0,
        }
    }
}

impl From<SoundPanning> for u8 {
    fn from(value: SoundPanning) -> Self {
        let mut result = 0;

        result |= (value.channel_1_right as u8) << CHANNEL_1_RIGHT_SHIFT;
        result |= (value.channel_2_right as u8) << CHANNEL_2_RIGHT_SHIFT;
        result |= (value.channel_3_right as u8) << CHANNEL_3_RIGHT_SHIFT;
        result |= (value.channel_4_right as u8) << CHANNEL_4_RIGHT_SHIFT;
        result |= (value.channel_1_left as u8) << CHANNEL_1_LEFT_SHIFT;
        result |= (value.channel_2_left as u8) << CHANNEL_2_LEFT_SHIFT;
        result |= (value.channel_3_left as u8) << CHANNEL_3_LEFT_SHIFT;
        result |= (value.channel_4_left as u8) << CHANNEL_4_LEFT_SHIFT;

        result
    }
}

impl SoundPanning {
    pub fn channel_panning(&self, channel_index: usize) -> (f32, f32) {
        match channel_index {
            0 => (
                self.channel_1_left as u8 as f32,
                self.channel_1_right as u8 as f32,
            ),
            1 => (
                self.channel_2_left as u8 as f32,
                self.channel_2_right as u8 as f32,
            ),
            2 => (
                self.channel_3_left as u8 as f32,
                self.channel_3_right as u8 as f32,
            ),
            3 => (
                self.channel_4_left as u8 as f32,
                self.channel_4_right as u8 as f32,
            ),
            _ => unreachable!(),
        }
    }
}
