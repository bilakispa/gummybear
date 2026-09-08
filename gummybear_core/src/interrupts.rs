mod interrupt_queue;
mod interrupt_source;

use crate::{cpu::Cpu, mmu::Mmu, utils::push_to_stack};

pub use interrupt_queue::InterruptQueue;
pub use interrupt_source::InterruptSource;

pub const INTERRUPT_FLAG_ADDR: usize = 0xFF0F;
pub const INTERRUPT_ENABLE_ADDR: usize = 0xFFFF;

const INTERRUPT_TRIGGERED_CYCLES: u16 = 20;

#[derive(Default)]
pub struct Interrupts {
    pub enable: u8,
    pub flag: u8,
}

impl Interrupts {
    pub fn has_pending(&self) -> bool {
        self.pending() != 0
    }

    pub fn request(&mut self, pending_interrupts: u8) {
        self.flag |= pending_interrupts;
    }

    pub fn handle(&mut self, cpu: &mut Cpu, mmu: &mut Mmu) -> Option<u16> {
        let pending_interrupts = self.pending();

        if pending_interrupts == 0 {
            return None;
        }

        for source in InterruptSource::all() {
            let interrupt = 1 << source as u8;
            let interrupt_triggered = (pending_interrupts & interrupt) != 0;

            if interrupt_triggered {
                self.flag &= !interrupt;

                cpu.ime.disable();

                push_to_stack(cpu, mmu, cpu.registers.pc);

                cpu.registers.pc = source.address();

                return Some(INTERRUPT_TRIGGERED_CYCLES);
            }
        }

        None
    }

    fn pending(&self) -> u8 {
        self.enable & self.flag
    }
}
