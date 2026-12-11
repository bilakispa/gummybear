mod lfsr;
mod lfsr_width;
mod noise_frequency;

use std::{cell::Cell, rc::Rc};

use super::{
    length_counter::NoiseLength, period_control::PeriodControl, volume_envelope::VolumeEnvelope,
};
use crate::UNUSED_BYTE;
use lfsr::Lfsr;
use noise_frequency::NoiseFrequency;

const NRX0_OFFSET: usize = 0; // UNUSED
const NRX1_OFFSET: usize = 1;
const NRX2_OFFSET: usize = 2;
const NRX3_OFFSET: usize = 3;
const NRX4_OFFSET: usize = 4;

#[derive(Default)]
pub struct NoiseChannel {
    pub enabled: Rc<Cell<bool>>,
    noise_frequency: NoiseFrequency,
    lfsr: Lfsr,
    volume_envelope: VolumeEnvelope,
    length_counter: NoiseLength,
    period_control: PeriodControl,
}

impl NoiseChannel {
    pub fn power_down(&mut self) {
        *self = Self::default();
    }

    pub fn read_byte(&self, offset: usize) -> u8 {
        match offset {
            NRX0_OFFSET => UNUSED_BYTE,
            NRX1_OFFSET => UNUSED_BYTE,
            NRX2_OFFSET => self.volume_envelope.read_byte(),
            NRX3_OFFSET => self.noise_frequency.read_byte(),
            NRX4_OFFSET => self.period_control.read_high(),
            _ => unreachable!(),
        }
    }

    pub fn write_byte(&mut self, offset: usize, value: u8) {
        match offset {
            NRX0_OFFSET => {}
            NRX1_OFFSET => self.length_counter.write_byte(value),
            NRX2_OFFSET => {
                self.volume_envelope.write_byte(value);

                if !self.volume_envelope.is_dac_enabled() {
                    self.enabled.set(false);
                }
            }
            NRX3_OFFSET => self.noise_frequency.write_byte(value),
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

        self.noise_frequency.step(cpu_cycles);

        if self.noise_frequency.expired {
            self.lfsr.tick(self.noise_frequency.lfsr_width);
        }
    }

    pub fn clock_length(&mut self, length_tick: bool) {
        self.length_counter
            .tick(length_tick, self.period_control.length_enabled);

        if self.length_counter.is_expired() {
            self.enabled.set(false);
        }
    }

    pub fn clock_volume_envelope(&mut self) {
        self.volume_envelope.tick();
    }

    pub fn amplitude(&self) -> f32 {
        if !self.enabled.get() || !self.lfsr.is_output_active() {
            return 0.0;
        }

        self.volume_envelope.get_amplitude()
    }

    fn trigger(&mut self) {
        if !self.volume_envelope.is_dac_enabled() {
            return;
        }

        self.enabled.set(true);

        if self.length_counter.is_expired() {
            self.length_counter.reset();
            self.clock_length(self.length_counter.ticked_last_step);
        }

        self.volume_envelope.reset();
        self.noise_frequency.reset();
        self.lfsr.reset();

        self.period_control.triggered = false;
    }
}
