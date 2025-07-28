pub mod interrupt_source;

use crate::{cpu::Cpu, mmu::Mmu, utils::push_to_stack};
use interrupt_source::InterruptSource;

pub const INTERRUPT_ENABLE: usize = 0xFF0F;
pub const INTERRUPT_FLAG: usize = 0xFFFF;

const INTERRUPT_TRIGGERED_CYCLES: u16 = 20;

pub struct Interrupts {
    pub enable: u8,
    pub flag: u8,
}

impl Interrupts {
    pub fn new() -> Self {
        Self { enable: 0, flag: 0 }
    }

    pub fn has_pending(&self) -> bool {
        self.pending() != 0
    }

    pub fn request(&mut self, source: InterruptSource) {
        let interrupt = 1 << source as u8;
        self.flag |= interrupt;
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
