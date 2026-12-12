mod square_wave;
mod sweep;

use std::{cell::Cell, rc::Rc};

use super::{
    length_counter::SquareLength, period_control::PeriodControl, volume_envelope::VolumeEnvelope,
    NRX0_OFFSET, NRX1_OFFSET, NRX2_OFFSET, NRX3_OFFSET, NRX4_OFFSET,
};
use crate::UNUSED_BYTE;
use square_wave::SquareWave;
use sweep::Sweep;

#[derive(Default)]
pub struct SquareChannel {
    pub enabled: Rc<Cell<bool>>,
    square_wave: SquareWave,
    sweep: Option<Sweep>,
    length_counter: SquareLength,
    volume_envelope: VolumeEnvelope,
    period_control: PeriodControl,
}

impl SquareChannel {
    pub fn with_sweep(mut self) -> Self {
        self.sweep = Some(Sweep::default());
        self
    }

    pub fn power_down(&mut self) {
        *self = Self {
            sweep: self.sweep.as_ref().map(|_| Sweep::default()),
            ..Self::default()
        };
    }

    pub fn read_byte(&self, offset: usize) -> u8 {
        match offset {
            NRX0_OFFSET => self
                .sweep
                .as_ref()
                .map_or(UNUSED_BYTE, |sweep| sweep.read_byte()),
            NRX1_OFFSET => self.square_wave.read_byte() | self.length_counter.timer_mask,
            NRX2_OFFSET => self.volume_envelope.read_byte(),
            NRX3_OFFSET => UNUSED_BYTE,
            NRX4_OFFSET => self.period_control.read_high(),
            _ => unreachable!(),
        }
    }

    pub fn write_byte(&mut self, offset: usize, value: u8) {
        match offset {
            NRX0_OFFSET => {
                if let Some(sweep) = self.sweep.as_mut() {
                    sweep.write_byte(value);

                    if sweep.exited_negate() {
                        self.enabled.set(false);
                    }
                }
            }
            NRX1_OFFSET => {
                self.square_wave.write_byte(value);
                self.length_counter.write_byte(value);
            }
            NRX2_OFFSET => {
                self.volume_envelope.write_byte(value);

                if !self.volume_envelope.is_dac_enabled() {
                    self.enabled.set(false);
                }
            }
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

        self.square_wave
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

    pub fn clock_sweep(&mut self) {
        let Some(sweep) = self.sweep.as_mut() else {
            return;
        };

        if let Some(next_period) = sweep.tick() {
            self.period_control.period = next_period.into();
        }

        if sweep.overflow {
            self.enabled.set(false);
        }
    }

    pub fn clock_volume_envelope(&mut self) {
        self.volume_envelope.tick();
    }

    pub fn amplitude(&self) -> f32 {
        if !self.enabled.get() || !self.square_wave.is_output_active() {
            return 0.0;
        }

        self.volume_envelope.get_amplitude()
    }

    fn trigger(&mut self) {
        if self.volume_envelope.is_dac_enabled() {
            self.enabled.set(true);
        }

        self.square_wave.reset(self.period_control.period.into());

        if self.length_counter.is_expired() {
            self.length_counter.reset();
            self.clock_length(self.length_counter.ticked_last_step);
        }

        self.volume_envelope.reset();

        if let Some(sweep) = self.sweep.as_mut() {
            sweep.trigger(self.period_control.period.into());
            if sweep.overflow {
                self.enabled.set(false);
            }
        }

        self.period_control.triggered = false;
    }
}
