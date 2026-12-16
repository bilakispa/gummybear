mod volume_control;
mod wave_pattern;
mod wave_ram;

use std::{cell::Cell, mem, rc::Rc};

use super::{
    length_counter::WaveLength, period_control::PeriodControl, NRX0_OFFSET, NRX1_OFFSET,
    NRX2_OFFSET, NRX3_OFFSET, NRX4_OFFSET,
};
use crate::{apu::MAX_VOLUME, UNUSED_BYTE};
use volume_control::VolumeControl;
use wave_pattern::WavePattern;
use wave_ram::WaveRam;

const DAC_ENABLED_MASK: u8 = 0x80;
const NR30_REST_UNUSED: u8 = UNUSED_BYTE & !DAC_ENABLED_MASK;

#[derive(Default)]
pub struct WaveChannel {
    pub enabled: Rc<Cell<bool>>,
    dac_enabled: bool,
    wave_pattern: WavePattern,
    wave_ram: WaveRam,
    length_counter: WaveLength,
    period_control: PeriodControl,
    volume_control: VolumeControl,
}

impl WaveChannel {
    pub fn power_down(&mut self) {
        *self = Self {
            wave_ram: mem::take(&mut self.wave_ram),
            ..Self::default()
        };
    }

    pub fn read_byte(&self, offset: usize) -> u8 {
        match offset {
            NRX0_OFFSET => {
                let dac_enabled_bit = if self.dac_enabled {
                    DAC_ENABLED_MASK
                } else {
                    0
                };

                dac_enabled_bit | NR30_REST_UNUSED
            }
            NRX1_OFFSET => UNUSED_BYTE,
            NRX2_OFFSET => self.volume_control.read_byte(),
            NRX3_OFFSET => UNUSED_BYTE,
            NRX4_OFFSET => self.period_control.read_high(),
            _ => unreachable!(),
        }
    }

    pub fn write_byte(&mut self, offset: usize, value: u8) {
        match offset {
            NRX0_OFFSET => {
                self.dac_enabled = (value & DAC_ENABLED_MASK) != 0;

                if !self.dac_enabled {
                    self.enabled.set(false);
                }
            }
            NRX1_OFFSET => self.length_counter.write_byte(value),
            NRX2_OFFSET => self.volume_control.write_byte(value),
            NRX3_OFFSET => self.period_control.write_low(value),
            NRX4_OFFSET => {
                let length_was_enabled = self.period_control.length_enabled;
                self.period_control.write_high(value);

                if !length_was_enabled {
                    self.clock_length(self.length_counter.ticked_last_step);
                }

                if self.period_control.triggered {
                    self.trigger();
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if !self.enabled.get() {
            return;
        }

        self.wave_pattern
            .step(self.period_control.period.into(), cpu_cycles);
    }

    pub fn write_length(&mut self, value: u8) {
        self.length_counter.write_byte(value);
    }

    pub fn clock_length(&mut self, length_tick: bool) {
        self.length_counter
            .tick(length_tick, self.period_control.length_enabled);

        if self.length_counter.is_expired() {
            self.enabled.set(false);
        }
    }

    pub fn amplitude(&self) -> f32 {
        if !self.enabled.get() || !self.dac_enabled {
            return 0.0;
        }

        let raw_sample = self.wave_ram.sample(self.wave_pattern.sample_index());

        let output_sample = self.volume_control.apply_volume(raw_sample);

        output_sample as f32 / (MAX_VOLUME as f32)
    }

    pub fn read_wave_ram(&self, offset: usize) -> u8 {
        if !self.enabled.get() {
            return self.wave_ram.read_byte(offset);
        }

        match self.wave_pattern.last_read_byte() {
            Some(byte_index) => self.wave_ram.read_byte(byte_index),
            None => UNUSED_BYTE,
        }
    }

    pub fn write_wave_ram(&mut self, offset: usize, value: u8) {
        if !self.enabled.get() {
            self.wave_ram.write_byte(offset, value);
            return;
        }

        if let Some(byte_index) = self.wave_pattern.last_read_byte() {
            self.wave_ram.write_byte(byte_index, value);
        }
    }

    fn trigger(&mut self) {
        self.corrupt_wave_ram_on_retrigger();

        if self.dac_enabled {
            self.enabled.set(true);
        }

        self.wave_pattern.reset(self.period_control.period.into());

        if self.length_counter.is_expired() {
            self.length_counter.reset();
            self.clock_length(self.length_counter.ticked_last_step);
        }
    }

    fn corrupt_wave_ram_on_retrigger(&mut self) {
        if !self.enabled.get() {
            return;
        }

        if let Some(byte_index) = self.wave_pattern.next_read_byte() {
            self.wave_ram.corrupt(byte_index);
        }
    }
}
