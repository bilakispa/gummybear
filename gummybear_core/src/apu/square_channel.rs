use std::{cell::Cell, rc::Rc};

use super::length_counter::SquareLength;
use super::period_control::PeriodControl;
use super::UNUSED_BYTE;

const NRX0_OFFSET: usize = 0;
const NRX1_OFFSET: usize = 1;
const NRX2_OFFSET: usize = 2;
const NRX3_OFFSET: usize = 3;
const NRX4_OFFSET: usize = 4;

#[derive(Default)]
pub struct SquareChannel {
    pub enabled: Rc<Cell<bool>>,
    length_counter: SquareLength,
    period_control: PeriodControl,
}

impl SquareChannel {
    pub fn read_byte(&self, offset: usize) -> u8 {
        match offset {
            NRX0_OFFSET => UNUSED_BYTE, // TODO:
            NRX1_OFFSET => UNUSED_BYTE | self.length_counter.timer_mask,
            NRX2_OFFSET => UNUSED_BYTE, // TODO:
            NRX3_OFFSET => UNUSED_BYTE,
            NRX4_OFFSET => self.period_control.read_high(),
            _ => unreachable!(),
        }
    }

    pub fn write_byte(&mut self, offset: usize, value: u8) {
        match offset {
            NRX0_OFFSET => {} // TODO:
            NRX2_OFFSET => {} // TODO:
            NRX1_OFFSET => {
                // TODO: square_wave.write_byte
                self.length_counter.write_byte(value);
            }
            NRX3_OFFSET => self.period_control.write_low(value),
            NRX4_OFFSET => {
                self.period_control.write_high(value);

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

        // TODO:
    }

    pub fn clock_length(&mut self) {
        if self.period_control.length_enabled {
            self.length_counter.tick();

            if self.length_counter.is_expired() {
                self.enabled.set(false);
            }
        }
    }

    pub fn clock_volume_envelope(&mut self) {
        // TODO:
    }

    pub fn get_amplitude(&self) -> f32 {
        if !self.enabled.get() {
            return 0.0;
        }

        return 0.0; // TODO:
    }

    fn trigger(&mut self) {
    }
}
