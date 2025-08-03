use std::{cell::RefCell, rc::Rc};

use log::warn;

use crate::boot_rom::{BootRom, BOOT_ROM_END, BOOT_ROM_START};
use crate::cartridge::{Cartridge, BANK0_END, BANK0_START, BANKN_END, BANKN_START};
use crate::interrupts::{Interrupts, INTERRUPT_ENABLE, INTERRUPT_FLAG};
use crate::ppu::{
    Ppu, LCDC_ADDRESS, LYC_ADDRESS, LY_ADDRESS, SCX_ADDRESS, SCY_ADDRESS, STAT_ADDRESS, VRAM_END,
    VRAM_START,
};

pub struct Mmu {
    boot_rom_enabled: bool,
    boot_rom: Rc<RefCell<BootRom>>,
    cartridge: Rc<RefCell<Cartridge>>,
    interrupts: Rc<RefCell<Interrupts>>,
    ppu: Rc<RefCell<Ppu>>,
}

impl Mmu {
    pub fn new(
        boot_rom: Rc<RefCell<BootRom>>,
        cartridge: Rc<RefCell<Cartridge>>,
        interrupts: Rc<RefCell<Interrupts>>,
        ppu: Rc<RefCell<Ppu>>,
    ) -> Self {
        Self {
            boot_rom_enabled: true,
            boot_rom,
            cartridge,
            interrupts,
            ppu,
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
            VRAM_START..=VRAM_END => self.ppu.borrow().vram[address - VRAM_START],
            LCDC_ADDRESS => self.ppu.borrow().lcdc.into(),
            STAT_ADDRESS => self.ppu.borrow().stat.into(),
            SCY_ADDRESS => self.ppu.borrow().renderer.scy,
            SCX_ADDRESS => self.ppu.borrow().renderer.scx,
            LY_ADDRESS => self.ppu.borrow().ly,
            LYC_ADDRESS => self.ppu.borrow().lyc,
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
            VRAM_START..=VRAM_END => self.ppu.borrow_mut().vram[address - VRAM_START] = value,
            LCDC_ADDRESS => self.ppu.borrow_mut().lcdc = value.into(),
            STAT_ADDRESS => self.ppu.borrow_mut().stat.write(value),
            SCY_ADDRESS => self.ppu.borrow_mut().renderer.scy = value,
            SCX_ADDRESS => self.ppu.borrow_mut().renderer.scx = value,
            LY_ADDRESS => {
                warn!(
                    "Cannot write to to read-only LY register at address: 0x{:04x} value: 0x{:x}",
                    address, value
                );
            }
            LYC_ADDRESS => self.ppu.borrow_mut().lyc = value,
            INTERRUPT_ENABLE => self.interrupts.borrow_mut().enable = value,
            INTERRUPT_FLAG => self.interrupts.borrow_mut().flag = value,
            _ => warn!(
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
