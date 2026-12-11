use std::{cell::Cell, rc::Rc};

use super::audio_channels::ChannelEnableFlags;

const UNUSED_BITS_MASK: u8 = 0b0111_0000;

const CHANNEL_1_ENABLED_SHIFT: u8 = 0;
const CHANNEL_2_ENABLED_SHIFT: u8 = 1;
const CHANNEL_3_ENABLED_SHIFT: u8 = 2;
const CHANNEL_4_ENABLED_SHIFT: u8 = 3;
const ENABLED_SHIFT: u8 = 7;

const ENABLED_MASK: u8 = 1 << ENABLED_SHIFT;

pub struct SoundStatus {
    pub enabled: bool,
    channel_1_enabled: Rc<Cell<bool>>,
    channel_2_enabled: Rc<Cell<bool>>,
    channel_3_enabled: Rc<Cell<bool>>,
    channel_4_enabled: Rc<Cell<bool>>,
}

impl SoundStatus {
    pub fn new(channel_handles: ChannelEnableFlags) -> Self {
        let (channel_1_enabled, channel_2_enabled, channel_3_enabled, channel_4_enabled) =
            channel_handles;

        Self {
            enabled: false,
            channel_1_enabled,
            channel_2_enabled,
            channel_3_enabled,
            channel_4_enabled,
        }
    }

    pub fn read_byte(&self) -> u8 {
        let mut result = UNUSED_BITS_MASK;

        if self.enabled {
            result |= (self.channel_1_enabled.get() as u8) << CHANNEL_1_ENABLED_SHIFT;
            result |= (self.channel_2_enabled.get() as u8) << CHANNEL_2_ENABLED_SHIFT;
            result |= (self.channel_3_enabled.get() as u8) << CHANNEL_3_ENABLED_SHIFT;
            result |= (self.channel_4_enabled.get() as u8) << CHANNEL_4_ENABLED_SHIFT;
            result |= 1 << ENABLED_SHIFT;
        }

        result
    }

    pub fn write_byte(&mut self, value: u8) {
        self.enabled = (value & ENABLED_MASK) != 0;
    }
}
