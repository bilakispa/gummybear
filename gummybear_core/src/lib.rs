mod boot_rom;
mod cartridge;
mod cpu;
mod instructions;
mod interrupts;
mod mmu;
mod ppu;
mod utils;

use std::{cell::RefCell, rc::Rc};

use log::{error, info};

use boot_rom::BootRom;
use cartridge::Cartridge;
use cpu::{Cpu, CPU_CLOCK_SPEED};
use instructions::{execute, fetch, InstructionError};
use interrupts::Interrupts;
use mmu::Mmu;
use ppu::Ppu;

const FRAME_PER_SECOND: usize = 60;
const CYCLES_PER_FRAME: usize = CPU_CLOCK_SPEED / FRAME_PER_SECOND;

const HALT_CYCLES: usize = 4;

pub struct Core {
    boot_rom: Rc<RefCell<BootRom>>,
    cartridge: Rc<RefCell<Cartridge>>,
    interrupts: Rc<RefCell<Interrupts>>,
    ppu: Rc<RefCell<Ppu>>,
    cpu: Cpu,
    mmu: Mmu,
}

impl Core {
    pub fn new() -> Self {
        let boot_rom = Rc::new(RefCell::new(BootRom::new()));
        let cartridge = Rc::new(RefCell::new(Cartridge::new()));
        let interrupts = Rc::new(RefCell::new(Interrupts::new()));
        let ppu = Rc::new(RefCell::new(Ppu::new()));

        Self {
            boot_rom: boot_rom.clone(),
            cartridge: cartridge.clone(),
            interrupts: interrupts.clone(),
            ppu: ppu.clone(),
            cpu: Cpu::new(),
            mmu: Mmu::new(boot_rom, cartridge, interrupts, ppu),
        }
    }

    pub fn load_boot_rom(&mut self, data: Vec<u8>) {
        match self.boot_rom.borrow_mut().load(&data) {
            Ok(_) => info!("Boot ROM loaded"),
            Err(e) => error!("Failed to load boot ROM: {}", e),
        }
    }

    pub fn load_cartridge(&mut self, data: Vec<u8>) {
        match self.cartridge.borrow_mut().load(&data) {
            Ok(_) => info!("Cartridge loaded"),
            Err(e) => error!("Failed to load cartridge: {}", e),
        }
    }

    pub fn step(&mut self) {
        let mut cycles_this_frame = 0;

        while cycles_this_frame < CYCLES_PER_FRAME {
            if self.cpu.halted {
                if self.interrupts.borrow().has_pending() {
                    self.cpu.halt_bug = !self.cpu.ime.is_enabled();
                    self.cpu.halted = false;
                } else {
                    cycles_this_frame += HALT_CYCLES;
                    continue;
                }
            }

            if self.cpu.ime.is_enabled() {
                let mut interrupts = self.interrupts.borrow_mut();
                if let Some(cycles) = interrupts.handle(&mut self.cpu, &mut self.mmu) {
                    cycles_this_frame += cycles as usize;
                    continue;
                }
            }

            self.cpu.ime.process_scheduled();

            let (table, opcode) = fetch(&mut self.cpu, &mut self.mmu);
            let result = execute(table, opcode, &mut self.cpu, &mut self.mmu);

            match result {
                Ok(cycles) => {
                    cycles_this_frame += cycles as usize;
                }
                Err(InstructionError::UnknownOpcode(opcode)) => {
                    error!(
                        "Unknown opcode: 0x{:02x} skipping. (PC: {:x})",
                        opcode, self.cpu.registers.pc
                    );
                }
            }
        }
    }
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}
