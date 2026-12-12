mod length_counter;
mod noise_channel;
mod period_control;
mod square_channel;
mod volume_envelope;
mod wave_channel;

use std::{cell::Cell, rc::Rc};

use super::frame_sequencer::SequencerEvents;
use noise_channel::NoiseChannel;
use square_channel::SquareChannel;
use wave_channel::WaveChannel;

const NRX0_OFFSET: usize = 0;
const NRX1_OFFSET: usize = 1;
const NRX2_OFFSET: usize = 2;
const NRX3_OFFSET: usize = 3;
const NRX4_OFFSET: usize = 4;

pub const CHANNEL_1_ADDR_START: usize = 0xFF10;
const CHANNEL_1_ADDR_END: usize = 0xFF14;
const NR11_ADDRESS: usize = CHANNEL_1_ADDR_START + NRX1_OFFSET;

const CHANNEL_2_ADDR_START: usize = 0xFF15;
const CHANNEL_2_ADDR_END: usize = 0xFF19;
const NR21_ADDRESS: usize = CHANNEL_2_ADDR_START + NRX1_OFFSET;

const CHANNEL_3_ADDR_START: usize = 0xFF1A;
const CHANNEL_3_ADDR_END: usize = 0xFF1E;
const NR31_ADDRESS: usize = CHANNEL_3_ADDR_START + NRX1_OFFSET;

const CHANNEL_4_ADDR_START: usize = 0xFF1F;
pub const CHANNEL_4_ADDR_END: usize = 0xFF23;
const NR41_ADDRESS: usize = CHANNEL_4_ADDR_START + NRX1_OFFSET;

pub const WAVE_RAM_ADDR_START: usize = 0xFF30;
pub const WAVE_RAM_ADDR_END: usize = 0xFF3F;
const WAVE_RAM_SIZE: usize = WAVE_RAM_ADDR_END - WAVE_RAM_ADDR_START + 1;

pub type ChannelEnableFlags = (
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
    pub fn power_down(&mut self) {
        self.channel_1.power_down();
        self.channel_2.power_down();
        self.channel_3.power_down();
        self.channel_4.power_down();
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            CHANNEL_1_ADDR_START..=CHANNEL_1_ADDR_END => {
                let offset = address - CHANNEL_1_ADDR_START;
                self.channel_1.read_byte(offset)
            }
            CHANNEL_2_ADDR_START..=CHANNEL_2_ADDR_END => {
                let offset = address - CHANNEL_2_ADDR_START;
                self.channel_2.read_byte(offset)
            }
            CHANNEL_3_ADDR_START..=CHANNEL_3_ADDR_END => {
                let offset = address - CHANNEL_3_ADDR_START;
                self.channel_3.read_byte(offset)
            }
            CHANNEL_4_ADDR_START..=CHANNEL_4_ADDR_END => {
                let offset = address - CHANNEL_4_ADDR_START;
                self.channel_4.read_byte(offset)
            }
            WAVE_RAM_ADDR_START..=WAVE_RAM_ADDR_END => {
                let offset = address - WAVE_RAM_ADDR_START;
                self.channel_3.read_wave_ram(offset)
            }
            _ => unreachable!(),
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            CHANNEL_1_ADDR_START..=CHANNEL_1_ADDR_END => {
                let offset = address - CHANNEL_1_ADDR_START;
                self.channel_1.write_byte(offset, value);
            }
            CHANNEL_2_ADDR_START..=CHANNEL_2_ADDR_END => {
                let offset = address - CHANNEL_2_ADDR_START;
                self.channel_2.write_byte(offset, value);
            }
            CHANNEL_3_ADDR_START..=CHANNEL_3_ADDR_END => {
                let offset = address - CHANNEL_3_ADDR_START;
                self.channel_3.write_byte(offset, value);
            }
            CHANNEL_4_ADDR_START..=CHANNEL_4_ADDR_END => {
                let offset = address - CHANNEL_4_ADDR_START;
                self.channel_4.write_byte(offset, value);
            }
            WAVE_RAM_ADDR_START..=WAVE_RAM_ADDR_END => {
                let offset = address - WAVE_RAM_ADDR_START;
                self.channel_3.write_wave_ram(offset, value);
            }
            _ => unreachable!(),
        }
    }

    pub fn write_length(&mut self, address: usize, value: u8) {
        match address {
            NR11_ADDRESS => self.channel_1.write_length(value),
            NR21_ADDRESS => self.channel_2.write_length(value),
            NR31_ADDRESS => self.channel_3.write_length(value),
            NR41_ADDRESS => self.channel_4.write_length(value),
            _ => {}
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        self.channel_1.step(cpu_cycles);
        self.channel_2.step(cpu_cycles);
        self.channel_3.step(cpu_cycles);
        self.channel_4.step(cpu_cycles);
    }

    pub fn clock(&mut self, sequencer_events: SequencerEvents) {
        let SequencerEvents {
            length_tick,
            sweep_tick,
            volume_envelope_tick,
        } = sequencer_events;

        self.channel_1.clock_length(length_tick);
        self.channel_2.clock_length(length_tick);
        self.channel_3.clock_length(length_tick);
        self.channel_4.clock_length(length_tick);

        if sweep_tick {
            self.channel_1.clock_sweep();
        }

        if volume_envelope_tick {
            self.channel_1.clock_volume_envelope();
            self.channel_2.clock_volume_envelope();
            self.channel_4.clock_volume_envelope();
        }
    }

    pub fn amplitudes(&self) -> [f32; 4] {
        [
            self.channel_1.amplitude(),
            self.channel_2.amplitude(),
            self.channel_3.amplitude(),
            self.channel_4.amplitude(),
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

    pub fn skip_boot_sequence(&mut self) {
        self.channel_1.write_byte(0, 0x80);
        self.channel_1.write_byte(1, 0xBF);
        self.channel_1.write_byte(3, 0xFF);
        self.channel_1.write_byte(4, 0xBF);
        self.channel_1.write_byte(2, 0xF3); // after setting NR14 to avoid triggering a note

        self.channel_2.write_byte(1, 0x3F);
        self.channel_2.write_byte(2, 0x00);
        self.channel_2.write_byte(3, 0xFF);
        self.channel_2.write_byte(4, 0xBF);

        self.channel_3.write_byte(0, 0x7F);
        self.channel_3.write_byte(1, 0xFF);
        self.channel_3.write_byte(2, 0x9F);
        self.channel_3.write_byte(3, 0xFF);
        self.channel_3.write_byte(4, 0xBF);

        self.channel_4.write_byte(1, 0xFF);
        self.channel_4.write_byte(2, 0x00);
        self.channel_4.write_byte(3, 0x00);
        self.channel_4.write_byte(4, 0xBF);
    }
}
