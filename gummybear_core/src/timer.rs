mod divider;
mod timer_control;
mod timer_counter;

use log::warn;

use crate::{
    interrupts::{InterruptQueue, InterruptSource},
    UNUSED_BYTE,
};
use divider::Divider;
use timer_control::TimerControl;
use timer_counter::TimerCounter;

const DIV_ADDR: usize = 0xFF04;
const TIMA_ADDR: usize = 0xFF05;
const TMA_ADDR: usize = 0xFF06;
const TAC_ADDR: usize = 0xFF07;

pub const TIMER_ADDR_START: usize = DIV_ADDR;
pub const TIMER_ADDR_END: usize = TAC_ADDR;

#[derive(Default)]
pub struct Timer {
    pub div: Divider,
    pub counter: TimerCounter,
    pub tac: TimerControl,
    pub interrupt_queue: InterruptQueue,
}

impl Timer {
    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            DIV_ADDR => self.div.read(),
            TIMA_ADDR => self.counter.tima,
            TMA_ADDR => self.counter.tma,
            TAC_ADDR => self.tac.into(),
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        let div_mask = self.tac.clock_select.to_div_mask();

        let prev_clock_bit_high = self.div.is_clock_bit_high(div_mask);

        match address {
            DIV_ADDR => self.div.write(),
            TIMA_ADDR => self.counter.tima = value,
            TMA_ADDR => self.counter.tma = value,
            TAC_ADDR => self.tac = value.into(),
            _ => warn!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }

        if address == TAC_ADDR || address == DIV_ADDR {
            let curr_clock_bit_high = self.div.is_clock_bit_high(div_mask);

            let falling_edge_detected = prev_clock_bit_high && !curr_clock_bit_high;

            if self.tac.enabled && falling_edge_detected {
                let overflow = self.counter.increment();
                if overflow {
                    self.interrupt_queue.raise(InterruptSource::Timer);
                }
            }
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if !self.tac.enabled {
            self.div.step(cpu_cycles);
            return;
        }

        let div_mask = self.tac.clock_select.to_div_mask();

        for _ in 0..cpu_cycles {
            let prev_clock_bit_high = self.div.is_clock_bit_high(div_mask);
            self.div.step(cpu_cycles);
            let curr_clock_bit_high = self.div.is_clock_bit_high(div_mask);

            let falling_edge_detected = prev_clock_bit_high && !curr_clock_bit_high;

            if falling_edge_detected {
                let overflow = self.counter.increment();
                if overflow {
                    self.interrupt_queue.raise(InterruptSource::Timer);
                }
            }
        }
    }

    pub fn skip_boot_sequence(&mut self) {
        self.div.clock = 0xAB00;
        self.counter.tima = 0x00;
        self.counter.tma = 0x00;
        self.tac = 0xF8.into();
    }
}
