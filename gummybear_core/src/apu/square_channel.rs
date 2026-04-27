use std::{cell::Cell, rc::Rc};

use super::UNUSED_BYTE;

const NRX0_OFFSET: usize = 0;
const NRX1_OFFSET: usize = 1;
const NRX2_OFFSET: usize = 2;
const NRX3_OFFSET: usize = 3;
const NRX4_OFFSET: usize = 4;

#[derive(Default)]
pub struct SquareChannel {
    pub enabled: Rc<Cell<bool>>,
}

impl SquareChannel {
    pub fn read_byte(&self, offset: usize) -> u8 {
        match offset {
            NRX0_OFFSET => UNUSED_BYTE, // TODO:
            NRX1_OFFSET => UNUSED_BYTE, // TODO:
            NRX2_OFFSET => UNUSED_BYTE, // TODO:
            NRX3_OFFSET => UNUSED_BYTE,
            NRX4_OFFSET => UNUSED_BYTE, // TODO:
            _ => unreachable!(),
        }
    }

    pub fn write_byte(&mut self, offset: usize, value: u8) {
        match offset {
            NRX0_OFFSET => {} // TODO:
            NRX1_OFFSET => {} // TODO:
            NRX2_OFFSET => {} // TODO:
            NRX3_OFFSET => {} // TODO:
            NRX4_OFFSET => {} // TODO:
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
        // TODO:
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
}
