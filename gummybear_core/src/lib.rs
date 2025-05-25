mod boot_rom;
mod cartridge;
mod cpu;
mod mmu;

use std::{cell::RefCell, rc::Rc};

use log::{error, info};

use boot_rom::BootRom;
use cartridge::Cartridge;
use cpu::Cpu;
use mmu::Mmu;

pub struct Core {
    boot_rom: Rc<RefCell<BootRom>>,
    cartridge: Rc<RefCell<Cartridge>>,
    _cpu: Cpu,
    _mmu: Mmu,
}

impl Core {
    pub fn new() -> Self {
        let boot_rom = Rc::new(RefCell::new(BootRom::new()));
        let cartridge = Rc::new(RefCell::new(Cartridge::new()));

        Self {
            boot_rom: boot_rom.clone(),
            cartridge: cartridge.clone(),
            _cpu: Cpu::new(),
            _mmu: Mmu::new(boot_rom, cartridge),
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
        todo!("Core step logic");
    }
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}
