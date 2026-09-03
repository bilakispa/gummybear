mod length_counter;
mod noise_channel;
mod period_control;
mod square_channel;
mod volume_envelope;
mod wave_channel;

use std::{cell::Cell, rc::Rc};

use noise_channel::NoiseChannel;
use square_channel::SquareChannel;
use wave_channel::WaveChannel;

pub const CHANNEL_1_START_ADDRESS: usize = 0xFF10;
const CHANNEL_1_END_ADDRESS: usize = 0xFF14;
const CHANNEL_2_START_ADDRESS: usize = 0xFF15;
const CHANNEL_2_END_ADDRESS: usize = 0xFF19;
const CHANNEL_3_START_ADDRESS: usize = 0xFF1A;
const CHANNEL_3_END_ADDRESS: usize = 0xFF1E;
const CHANNEL_4_START_ADDRESS: usize = 0xFF1F;
pub const CHANNEL_4_END_ADDRESS: usize = 0xFF23;

pub const WAVE_RAM_START_ADDRESS: usize = 0xFF30;
pub const WAVE_RAM_END_ADDRESS: usize = 0xFF3F;

const WAVE_RAM_SIZE: usize = WAVE_RAM_END_ADDRESS - WAVE_RAM_START_ADDRESS + 1;

type ChannelEnableFlags = (
    Rc<Cell<bool>>,
    Rc<Cell<bool>>,
    Rc<Cell<bool>>,
    Rc<Cell<bool>>,
);

pub struct AudioChannels {
    channel_1: SquareChannel,
    channel_2: SquareChannel,
    channel_3: WaveChannel,
    channel_4: NoiseChannel,
}

impl Default for AudioChannels {
    fn default() -> Self {
        Self {
            channel_1: SquareChannel::default().with_sweep(),
            channel_2: SquareChannel::default(),
            channel_3: WaveChannel::default(),
            channel_4: NoiseChannel::default(),
        }
    }
}

impl AudioChannels {
    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            CHANNEL_1_START_ADDRESS..=CHANNEL_1_END_ADDRESS => {
                let offset = address - CHANNEL_1_START_ADDRESS;
                self.channel_1.read_byte(offset)
            }
            CHANNEL_2_START_ADDRESS..=CHANNEL_2_END_ADDRESS => {
                let offset = address - CHANNEL_2_START_ADDRESS;
                self.channel_2.read_byte(offset)
            }
            CHANNEL_3_START_ADDRESS..=CHANNEL_3_END_ADDRESS => {
                let offset = address - CHANNEL_3_START_ADDRESS;
                self.channel_3.read_byte(offset)
            }
            CHANNEL_4_START_ADDRESS..=CHANNEL_4_END_ADDRESS => {
                let offset = address - CHANNEL_4_START_ADDRESS;
                self.channel_4.read_byte(offset)
            }
            WAVE_RAM_START_ADDRESS..=WAVE_RAM_END_ADDRESS => {
                let offset = address - WAVE_RAM_START_ADDRESS;
                self.channel_3.read_wave_ram(offset)
            }
            _ => unreachable!(),
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            CHANNEL_1_START_ADDRESS..=CHANNEL_1_END_ADDRESS => {
                let offset = address - CHANNEL_1_START_ADDRESS;
                self.channel_1.write_byte(offset, value);
            }
            CHANNEL_2_START_ADDRESS..=CHANNEL_2_END_ADDRESS => {
                let offset = address - CHANNEL_2_START_ADDRESS;
                self.channel_2.write_byte(offset, value);
            }
            CHANNEL_3_START_ADDRESS..=CHANNEL_3_END_ADDRESS => {
                let offset = address - CHANNEL_3_START_ADDRESS;
                self.channel_3.write_byte(offset, value);
            }
            CHANNEL_4_START_ADDRESS..=CHANNEL_4_END_ADDRESS => {
                let offset = address - CHANNEL_4_START_ADDRESS;
                self.channel_4.write_byte(offset, value);
            }
            WAVE_RAM_START_ADDRESS..=WAVE_RAM_END_ADDRESS => {
                let offset = address - WAVE_RAM_START_ADDRESS;
                self.channel_3.write_wave_ram(offset, value);
            }
            _ => unreachable!(),
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        self.channel_1.step(cpu_cycles);
        self.channel_2.step(cpu_cycles);
        self.channel_3.step(cpu_cycles);
        self.channel_4.step(cpu_cycles);
    }

    pub fn clock_length(&mut self) {
        self.channel_1.clock_length();
        self.channel_2.clock_length();
        self.channel_3.clock_length();
        self.channel_4.clock_length();
    }

    pub fn clock_sweep(&mut self) {
        self.channel_1.clock_sweep();
    }

    pub fn clock_envelope(&mut self) {
        self.channel_1.clock_volume_envelope();
        self.channel_2.clock_volume_envelope();
        self.channel_4.clock_volume_envelope();
    }

    pub fn amplitudes(&self) -> [f32; 4] {
        [
            self.channel_1.get_amplitude(),
            self.channel_2.get_amplitude(),
            self.channel_3.get_amplitude(),
            self.channel_4.get_amplitude(),
        ]
    }

    pub fn enabled_handles(&self) -> ChannelEnableFlags {
        (
            Rc::clone(&self.channel_1.enabled),
            Rc::clone(&self.channel_2.enabled),
            Rc::clone(&self.channel_3.enabled),
            Rc::clone(&self.channel_4.enabled),
        )
    }
}
