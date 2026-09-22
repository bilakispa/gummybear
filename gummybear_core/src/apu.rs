mod audio_channels;
mod frame_sequencer;
mod master_volume;
mod sample_buffer;
mod sound_panning;
mod sound_status;

use log::warn;

use crate::UNUSED_BYTE;
use audio_channels::{
    AudioChannels, CHANNEL_1_ADDR_START, CHANNEL_4_ADDR_END, WAVE_RAM_ADDR_END, WAVE_RAM_ADDR_START,
};
use frame_sequencer::FrameSequencer;
use master_volume::MasterVolume;
use sample_buffer::SampleBuffer;
use sound_panning::SoundPanning;
use sound_status::SoundStatus;

pub const APU_CLOCK_SPEED: usize = 1_048_576; // 1.048576 MHz

const NR50_ADDRESS: usize = 0xFF24;
const NR51_ADDRESS: usize = 0xFF25;
const NR52_ADDRESS: usize = 0xFF26;

pub const APU_ADDR_START: usize = CHANNEL_1_ADDR_START;
pub const APU_ADDR_END: usize = WAVE_RAM_ADDR_END;

const CHANNEL_COUNT: usize = 4;
const OUTPUT_GAIN: f32 = 1.0 / CHANNEL_COUNT as f32;

pub const MAX_VOLUME: u8 = 15;

pub const SAMPLE_BUFFER_SIZE: u16 = 1024;
pub const SAMPLE_RATE: i32 = 44100;

pub struct Apu {
    pub sample_buffer: SampleBuffer,

    frame_sequencer: FrameSequencer,

    audio_channels: AudioChannels,

    master_volume: MasterVolume,
    sound_panning: SoundPanning,
    sound_status: SoundStatus,
}

impl Default for Apu {
    fn default() -> Self {
        let audio_channels = AudioChannels::default();
        let (channel_1_enabled, channel_2_enabled, channel_3_enabled, channel_4_enabled) =
            audio_channels.enabled_handles();

        Self {
            sample_buffer: SampleBuffer::default(),
            frame_sequencer: FrameSequencer::default(),
            audio_channels,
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
            CHANNEL_1_ADDR_START..=CHANNEL_4_ADDR_END | WAVE_RAM_ADDR_START..=WAVE_RAM_ADDR_END => {
                self.audio_channels.read_byte(address)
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
            CHANNEL_1_ADDR_START..=CHANNEL_4_ADDR_END | WAVE_RAM_ADDR_START..=WAVE_RAM_ADDR_END => {
                self.audio_channels.write_byte(address, value)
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
                self.audio_channels.clock_length();
            }

            if sequencer_events.sweep_tick {
                self.audio_channels.clock_sweep();
            }

            if sequencer_events.volume_envelope_tick {
                self.audio_channels.clock_envelope();
            }
        });

        self.audio_channels.step(cpu_cycles);

        self.sample_buffer.step(cpu_cycles);
        for _ in 0..self.sample_buffer.flush_queue() {
            let (left, right) = self.mix_sample();
            self.sample_buffer.push_sample(left, right);
        }
    }

    pub fn skip_boot_sequence(&mut self) {
        self.audio_channels.skip_boot_sequence();

        self.master_volume = 0x77.into();
        self.sound_panning = 0xF3.into();
        self.sound_status.write_byte(0xF1);
    }

    fn mix_sample(&mut self) -> (f32, f32) {
        let channel_outputs = self.audio_channels.amplitudes();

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

        self.audio_channels = AudioChannels::default();

        self.sample_buffer.clear();
    }
}
