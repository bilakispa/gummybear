use std::ops::{Deref, DerefMut};

const SQUARE_MAX_LENGTH: u16 = 64;
const WAVE_MAX_LENGTH: u16 = 256;
const NOISE_MAX_LENGTH: u16 = 64;

pub struct LengthCounter {
    pub timer_mask: u8,
    pub ticked_last_step: bool,
    max_length: u16,
    timer: u16,
}

impl LengthCounter {
    pub fn new(max_length: u16) -> Self {
        Self {
            timer_mask: (max_length - 1) as u8,
            ticked_last_step: false,
            max_length,
            timer: 0,
        }
    }

    pub fn write_byte(&mut self, value: u8) {
        let initial_timer = (value & self.timer_mask) as u16;

        self.timer = self.max_length - initial_timer;
    }

    pub fn tick(&mut self, length_tick: bool, length_enabled: bool) {
        self.ticked_last_step = length_tick;

        if length_tick && length_enabled && self.timer > 0 {
            self.timer -= 1;
        }
    }

    pub fn reset(&mut self) {
        self.timer = self.max_length;
    }

    pub fn is_expired(&self) -> bool {
        self.timer == 0
    }
}

macro_rules! impl_length_counter_wrapper {
    ($type:ident, $max_length:expr) => {
        impl Default for $type {
            fn default() -> Self {
                Self(LengthCounter::new($max_length))
            }
        }

        impl Deref for $type {
            type Target = LengthCounter;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl DerefMut for $type {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }
    };
}

pub struct SquareLength(LengthCounter);

impl_length_counter_wrapper!(SquareLength, SQUARE_MAX_LENGTH);

pub struct WaveLength(LengthCounter);

impl_length_counter_wrapper!(WaveLength, WAVE_MAX_LENGTH);

pub struct NoiseLength(LengthCounter);

impl_length_counter_wrapper!(NoiseLength, NOISE_MAX_LENGTH);
