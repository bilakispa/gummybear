use std::{cell::RefCell, rc::Rc};

use log::error;

use crate::boot_rom::{BootRom, BOOT_ROM_END, BOOT_ROM_START};
use crate::cartridge::{Cartridge, BANK0_END, BANK0_START, BANKN_END, BANKN_START};

pub struct Mmu {
    boot_rom_enabled: bool,
    boot_rom: Rc<RefCell<BootRom>>,
    cartridge: Rc<RefCell<Cartridge>>,
}

impl Mmu {
    pub fn new(boot_rom: Rc<RefCell<BootRom>>, cartridge: Rc<RefCell<Cartridge>>) -> Self {
        Self {
            boot_rom_enabled: true,
            boot_rom,
            cartridge,
        }
    }

    pub fn read_byte(&self, address: u16) -> u8 {
        let address = address as usize;

        match address {
            BOOT_ROM_START..=BOOT_ROM_END if self.boot_rom_enabled => {
                self.boot_rom.borrow_mut().data[address - BOOT_ROM_START]
            }
            BANK0_START..=BANK0_END => self.cartridge.borrow_mut().bank0[address - BANK0_START],
            BANKN_START..=BANKN_END => self.cartridge.borrow_mut().bankn[address - BANKN_START],
            _ => 0,
        }
    }

    pub fn read_word(&self, address: u16) -> u16 {
        let high_byte = self.read_byte(address);
        let low_byte = self.read_byte(address + 1);

        ((high_byte as u16) << 8) | (low_byte as u16)
    }

    pub fn write_byte(&mut self, address: u16, value: u8) {
        let address = address as usize;

        match address {
            BANK0_START..=BANK0_END => {
                self.cartridge.borrow_mut().bank0[address - BANK0_START] = value
            }
            BANKN_START..=BANKN_END => {
                self.cartridge.borrow_mut().bankn[address - BANKN_START] = value
            }
            _ => error!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }
    }

    pub fn write_word(&mut self, address: u16, value: u16) {
        let high_byte = (value >> 8) as u8;
        let low_byte = (value & 0xFF) as u8;

        self.write_byte(address, high_byte);
        self.write_byte(address + 1, low_byte);
    }
}
