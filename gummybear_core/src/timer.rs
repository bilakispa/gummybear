mod divider;
mod timer_control;
mod timer_counter;

use crate::interrupts::{InterruptQueue, InterruptSource};

use divider::Divider;
use timer_control::TimerControl;
use timer_counter::TimerCounter;

pub const DIV_ADDRESS: usize = 0xFF04;
pub const TIMA_ADDRESS: usize = 0xFF05;
pub const TMA_ADDRESS: usize = 0xFF06;
pub const TAC_ADDRESS: usize = 0xFF07;

#[derive(Default)]
pub struct Timer {
    pub div: Divider,
    pub counter: TimerCounter,
    pub tac: TimerControl,
    pub interrupt_queue: InterruptQueue,
}

impl Timer {
    pub fn step(&mut self, cpu_cycles: u16) {
        let div_mask = self.tac.clock_select.to_div_mask();

        let prev_clock_bit_high = self.div.is_clock_bit_high(div_mask);
        self.div.step(cpu_cycles);
        let curr_clock_bit_high = self.div.is_clock_bit_high(div_mask);

        let falling_edge_detected = prev_clock_bit_high && !curr_clock_bit_high;

        if self.tac.enabled && falling_edge_detected {
            let overflow = self.counter.increment();
            if overflow {
                self.interrupt_queue.raise(InterruptSource::Timer);
            }
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        let div_mask = self.tac.clock_select.to_div_mask();

        let prev_clock_bit_high = self.div.is_clock_bit_high(div_mask);

        match address {
            DIV_ADDRESS => self.div.write(),
            TIMA_ADDRESS => self.counter.tima = value,
            TMA_ADDRESS => self.counter.tma = value,
            TAC_ADDRESS => self.tac = value.into(),
            _ => {}
        }

        if address == TAC_ADDRESS || address == DIV_ADDRESS {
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
}
