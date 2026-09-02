mod frame_sequencer;
mod length_counter;
mod master_volume;
mod noise_channel;
mod period_control;
mod sample_buffer;
mod sound_panning;
mod sound_status;
mod square_channel;
mod volume_envelope;
mod wave_channel;

use std::rc::Rc;

use log::warn;

use crate::UNUSED_BYTE;
use frame_sequencer::FrameSequencer;
use master_volume::MasterVolume;
use noise_channel::NoiseChannel;
use sample_buffer::SampleBuffer;
use sound_panning::SoundPanning;
use sound_status::SoundStatus;
use square_channel::SquareChannel;
use wave_channel::WaveChannel;

pub const APU_CLOCK_SPEED: usize = 1_048_576; // 1.048576 MHz

const CHANNEL_1_START_ADDRESS: usize = 0xFF10;
const CHANNEL_1_END_ADDRESS: usize = 0xFF14;
const CHANNEL_2_START_ADDRESS: usize = 0xFF15;
const CHANNEL_2_END_ADDRESS: usize = 0xFF19;
const CHANNEL_3_START_ADDRESS: usize = 0xFF1A;
const CHANNEL_3_END_ADDRESS: usize = 0xFF1E;
const CHANNEL_4_START_ADDRESS: usize = 0xFF20;
const CHANNEL_4_END_ADDRESS: usize = 0xFF23;

const NR50_ADDRESS: usize = 0xFF24;
const NR51_ADDRESS: usize = 0xFF25;
const NR52_ADDRESS: usize = 0xFF26;

const WAVE_RAM_START_ADDRESS: usize = 0xFF30;
const WAVE_RAM_END_ADDRESS: usize = 0xFF3F;
const WAVE_RAM_SIZE: usize = WAVE_RAM_END_ADDRESS - WAVE_RAM_START_ADDRESS + 1;

pub const APU_START_ADDRESS: usize = CHANNEL_1_START_ADDRESS;
pub const APU_END_ADDRESS: usize = WAVE_RAM_END_ADDRESS;

const CHANNEL_COUNT: usize = 4;
const OUTPUT_GAIN: f32 = 1.0 / CHANNEL_COUNT as f32;

pub const MAX_VOLUME: u8 = 15;

pub const SAMPLE_BUFFER_SIZE: u16 = 1024;
pub const SAMPLE_RATE: i32 = 44100;

pub struct Apu {
    pub sample_buffer: SampleBuffer,

    frame_sequencer: FrameSequencer,

    channel_1: SquareChannel,
    channel_2: SquareChannel,
    channel_3: WaveChannel,
    channel_4: NoiseChannel,

    master_volume: MasterVolume,
    sound_panning: SoundPanning,
    sound_status: SoundStatus,
}

impl Default for Apu {
    fn default() -> Self {
        let channel_1 = SquareChannel::default().with_sweep();
        let channel_2 = SquareChannel::default();
        let channel_3 = WaveChannel::default();
        let channel_4 = NoiseChannel::default();

        let channel_1_enabled = Rc::clone(&channel_1.enabled);
        let channel_2_enabled = Rc::clone(&channel_2.enabled);
        let channel_3_enabled = Rc::clone(&channel_3.enabled);
        let channel_4_enabled = Rc::clone(&channel_4.enabled);

        Self {
            sample_buffer: SampleBuffer::default(),
            frame_sequencer: FrameSequencer::default(),
            channel_1,
            channel_2,
            channel_3,
            channel_4,
            master_volume: MasterVolume::default(),
            sound_panning: SoundPanning::default(),
            sound_status: SoundStatus::new(
                channel_1_enabled,
                channel_2_enabled,
                channel_3_enabled,
                channel_4_enabled,
            ),
        }
    }
}

impl Apu {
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
            NR50_ADDRESS => self.master_volume.into(),
            NR51_ADDRESS => self.sound_panning.into(),
            NR52_ADDRESS => self.sound_status.read_byte(),
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        if !self.sound_status.enabled && address != NR52_ADDRESS {
            return;
        }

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
            NR50_ADDRESS => self.master_volume = value.into(),
            NR51_ADDRESS => self.sound_panning = value.into(),
            NR52_ADDRESS => {
                let prev_enabled = self.sound_status.enabled;
                self.sound_status.write_byte(value);

                if prev_enabled && !self.sound_status.enabled {
                    self.power_down();
                }
            }
            _ => warn!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if !self.sound_status.enabled {
            return;
        }

        self.frame_sequencer.step(cpu_cycles, |sequencer_events| {
            if sequencer_events.length_tick {
                self.channel_1.clock_length();
                self.channel_2.clock_length();
                self.channel_3.clock_length();
                self.channel_4.clock_length();
            }

            if sequencer_events.sweep_tick {
                self.channel_1.clock_sweep();
            }

            if sequencer_events.volume_envelope_tick {
                self.channel_1.clock_volume_envelope();
                self.channel_2.clock_volume_envelope();
                self.channel_4.clock_volume_envelope();
            }
        });

        self.channel_1.step(cpu_cycles);
        self.channel_2.step(cpu_cycles);
        self.channel_3.step(cpu_cycles);
        self.channel_4.step(cpu_cycles);

        self.sample_buffer.step(cpu_cycles);
        for _ in 0..self.sample_buffer.flush_queue() {
            let (left, right) = self.mix_sample();
            self.sample_buffer.push_sample(left, right);
        }
    }

    fn mix_sample(&mut self) -> (f32, f32) {
        let channel_outputs = [
            self.channel_1.get_amplitude(),
            self.channel_2.get_amplitude(),
            self.channel_3.get_amplitude(),
            self.channel_4.get_amplitude(),
        ];

        let mut left = 0.0;
        let mut right = 0.0;

        for (i, &output) in channel_outputs.iter().enumerate() {
            let (left_panning, right_panning) = self.sound_panning.channel_panning(i);
            left += output * left_panning;
            right += output * right_panning;
        }

        let (left_gain, right_gain) = self.master_volume.gains();

        let left_output = left * left_gain * OUTPUT_GAIN;
        let right_output = right * right_gain * OUTPUT_GAIN;

        (left_output, right_output)
    }

    fn power_down(&mut self) {
        self.master_volume = MasterVolume::default();
        self.sound_panning = SoundPanning::default();
        self.sound_status.clear_channel_flags();

        self.frame_sequencer = FrameSequencer::default();

        self.channel_1 = SquareChannel::default().with_sweep();
        self.channel_2 = SquareChannel::default();
        self.channel_3 = WaveChannel::default();
        self.channel_4 = NoiseChannel::default();

        self.sample_buffer.clear();
    }
}
