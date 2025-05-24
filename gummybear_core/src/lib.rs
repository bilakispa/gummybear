mod boot_rom;
mod cartridge;
mod cpu;

use log::{error, info};

use boot_rom::BootRom;
use cartridge::Cartridge;
use cpu::Cpu;

pub struct Core {
    boot_rom: BootRom,
    cartridge: Cartridge,
    _cpu: Cpu,
}

impl Core {
    pub fn new() -> Self {
        Self {
            boot_rom: BootRom::new(),
            cartridge: Cartridge::new(),
            _cpu: Cpu::new(),
        }
    }

    pub fn load_boot_rom(&mut self, data: Vec<u8>) {
        match self.boot_rom.load(&data) {
            Ok(_) => info!("Boot ROM loaded"),
            Err(e) => error!("Failed to load boot ROM: {}", e),
        }
    }

    pub fn load_cartridge(&mut self, data: Vec<u8>) {
        match self.cartridge.load(&data) {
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
