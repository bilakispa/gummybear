use std::{cell::RefCell, rc::Rc};

use log::error;

use crate::boot_rom::{BootRom, BOOT_ROM_END, BOOT_ROM_START};
use crate::cartridge::{Cartridge, BANK0_END, BANK0_START, BANKN_END, BANKN_START};
use crate::interrupts::{Interrupts, INTERRUPT_ENABLE, INTERRUPT_FLAG};

pub struct Mmu {
    boot_rom_enabled: bool,
    boot_rom: Rc<RefCell<BootRom>>,
    cartridge: Rc<RefCell<Cartridge>>,
    interrupts: Rc<RefCell<Interrupts>>,
}

impl Mmu {
    pub fn new(
        boot_rom: Rc<RefCell<BootRom>>,
        cartridge: Rc<RefCell<Cartridge>>,
        interrupts: Rc<RefCell<Interrupts>>,
    ) -> Self {
        Self {
            boot_rom_enabled: true,
            boot_rom,
            cartridge,
            interrupts,
        }
    }

    pub fn read_byte(&self, address: u16) -> u8 {
        let address = address as usize;

        match address {
            BOOT_ROM_START..=BOOT_ROM_END if self.boot_rom_enabled => {
                self.boot_rom.borrow().data[address - BOOT_ROM_START]
            }
            BANK0_START..=BANK0_END => self.cartridge.borrow().bank0[address - BANK0_START],
            BANKN_START..=BANKN_END => self.cartridge.borrow().bankn[address - BANKN_START],
            INTERRUPT_ENABLE => self.interrupts.borrow().enable,
            INTERRUPT_FLAG => self.interrupts.borrow().flag,
            _ => 0,
        }
    }

    pub fn read_word(&self, address: u16) -> u16 {
        let low = self.read_byte(address);
        let high = self.read_byte(address.wrapping_add(1));

        u16::from_le_bytes([low, high])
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
            INTERRUPT_ENABLE => self.interrupts.borrow_mut().enable = value,
            INTERRUPT_FLAG => self.interrupts.borrow_mut().flag = value,
            _ => error!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }
    }

    pub fn write_word(&mut self, address: u16, value: u16) {
        let [low, high] = value.to_le_bytes();

        self.write_byte(address, low);
        self.write_byte(address.wrapping_add(1), high);
    }
}
