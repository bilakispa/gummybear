mod interrupt_queue;
mod interrupt_source;

use log::warn;

use crate::{cpu::Cpu, mmu::Mmu, utils::push_to_stack, UNUSED_BYTE};

pub use interrupt_queue::InterruptQueue;
pub use interrupt_source::InterruptSource;

pub const INTERRUPT_FLAG_ADDR: usize = 0xFF0F;
pub const INTERRUPT_ENABLE_ADDR: usize = 0xFFFF;

const INTERRUPT_TRIGGERED_CYCLES: u16 = 20;

#[derive(Default)]
pub struct Interrupts {
    enable: u8,
    flag: u8,
}

impl Interrupts {
    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            INTERRUPT_FLAG_ADDR => self.flag,
            INTERRUPT_ENABLE_ADDR => self.enable,
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            INTERRUPT_FLAG_ADDR => self.flag = value,
            INTERRUPT_ENABLE_ADDR => self.enable = value,
            _ => warn!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }
    }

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

    pub fn skip_boot_sequence(&mut self) {
        self.enable = 0x00;
        self.flag = 0xE1;
    }

    fn pending(&self) -> u8 {
        self.enable & self.flag
    }
}
