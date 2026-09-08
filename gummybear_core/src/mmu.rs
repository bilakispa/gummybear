mod hram;
mod wram;

use log::{info, warn};
use std::{cell::RefCell, rc::Rc};

use crate::{
    apu::{Apu, APU_ADDR_END, APU_ADDR_START},
    boot_rom::{BootRom, BOOT_ROM_ADDR_END, BOOT_ROM_ADDR_START},
    cartridge::{Cartridge, BANK0_ADDR_END, BANK0_ADDR_START, BANKN_ADDR_END, BANKN_ADDR_START},
    dma::{Dma, DMA_ADDR},
    interrupts::{Interrupts, INTERRUPT_ENABLE_ADDR, INTERRUPT_FLAG_ADDR},
    joypad::Joypad,
    ppu::{
        Ppu, OAM_ADDR_END, OAM_ADDR_START, PPU_IO_ADDR_END, PPU_IO_ADDR_START, VRAM_ADDR_END,
        VRAM_ADDR_START,
    },
    timer::{Timer, DIV_ADDR, TAC_ADDR, TIMA_ADDR, TMA_ADDR},
    UNUSED_BYTE,
};
use hram::{Hram, HRAM_ADDR_END, HRAM_ADDR_START};
use wram::{Wram, ECHO_RAM_ADDR_END, ECHO_RAM_ADDR_START, WRAM_ADDR_END, WRAM_ADDR_START};

const JOYPAD_ADDR: usize = 0xFF00;
const BOOT_ROM_DISABLE_ADDR: usize = 0xFF50;

pub struct Mmu {
    boot_rom_enabled: bool,
    apu: Rc<RefCell<Apu>>,
    boot_rom: Rc<RefCell<BootRom>>,
    cartridge: Rc<RefCell<Cartridge>>,
    dma: Rc<RefCell<Dma>>,
    interrupts: Rc<RefCell<Interrupts>>,
    joypad: Rc<RefCell<Joypad>>,
    ppu: Rc<RefCell<Ppu>>,
    timer: Rc<RefCell<Timer>>,
    wram: Wram,
    hram: Hram,
}

impl Mmu {
    #![allow(clippy::too_many_arguments)]
    pub fn new(
        apu: Rc<RefCell<Apu>>,
        boot_rom: Rc<RefCell<BootRom>>,
        cartridge: Rc<RefCell<Cartridge>>,
        dma: Rc<RefCell<Dma>>,
        interrupts: Rc<RefCell<Interrupts>>,
        joypad: Rc<RefCell<Joypad>>,
        ppu: Rc<RefCell<Ppu>>,
        timer: Rc<RefCell<Timer>>,
    ) -> Self {
        Self {
            boot_rom_enabled: true,
            apu,
            boot_rom,
            cartridge,
            dma,
            interrupts,
            joypad,
            ppu,
            timer,
            wram: Wram::default(),
            hram: Hram::default(),
        }
    }

    pub fn read_byte(&self, address: u16) -> u8 {
        let address = address as usize;

        match address {
            BOOT_ROM_ADDR_START..=BOOT_ROM_ADDR_END if self.boot_rom_enabled => {
                self.boot_rom.borrow().data[address - BOOT_ROM_ADDR_START]
            }
            BANK0_ADDR_START..=BANK0_ADDR_END => {
                self.cartridge.borrow().bank0[address - BANK0_ADDR_START]
            }
            BANKN_ADDR_START..=BANKN_ADDR_END => {
                self.cartridge.borrow().bankn[address - BANKN_ADDR_START]
            }
            VRAM_ADDR_START..=VRAM_ADDR_END => self.ppu.borrow().read_vram(address),
            WRAM_ADDR_START..=WRAM_ADDR_END | ECHO_RAM_ADDR_START..=ECHO_RAM_ADDR_END => {
                self.wram.read_byte(address)
            }
            OAM_ADDR_START..=OAM_ADDR_END => self.ppu.borrow().read_oam(address),
            JOYPAD_ADDR => self.joypad.borrow().read_byte(),
            DIV_ADDR => self.timer.borrow().div.read(),
            TIMA_ADDR => self.timer.borrow().counter.tima,
            TMA_ADDR => self.timer.borrow().counter.tma,
            TAC_ADDR => self.timer.borrow().tac.into(),
            INTERRUPT_FLAG_ADDR => self.interrupts.borrow().flag,
            APU_ADDR_START..=APU_ADDR_END => self.apu.borrow().read_byte(address),
            DMA_ADDR => self.dma.borrow().transfer_value,
            PPU_IO_ADDR_START..=PPU_IO_ADDR_END => self.ppu.borrow().read_io(address),
            BOOT_ROM_DISABLE_ADDR => 0xFF,
            HRAM_ADDR_START..=HRAM_ADDR_END => self.hram.read_byte(address),
            INTERRUPT_ENABLE_ADDR => self.interrupts.borrow().enable,
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
        }
    }

    pub fn write_byte(&mut self, address: u16, value: u8) {
        let address = address as usize;

        match address {
            VRAM_ADDR_START..=VRAM_ADDR_END => self.ppu.borrow_mut().write_vram(address, value),
            WRAM_ADDR_START..=WRAM_ADDR_END | ECHO_RAM_ADDR_START..=ECHO_RAM_ADDR_END => {
                self.wram.write_byte(address, value)
            }
            OAM_ADDR_START..=OAM_ADDR_END => self.ppu.borrow_mut().write_oam(address, value),
            JOYPAD_ADDR => self.joypad.borrow_mut().write_byte(value),
            DIV_ADDR..=TAC_ADDR => self.timer.borrow_mut().write_byte(address, value),
            INTERRUPT_FLAG_ADDR => self.interrupts.borrow_mut().flag = value,
            APU_ADDR_START..=APU_ADDR_END => self.apu.borrow_mut().write_byte(address, value),
            DMA_ADDR => self.dma.borrow_mut().start_transfer(value),
            PPU_IO_ADDR_START..=PPU_IO_ADDR_END => {
                self.ppu.borrow_mut().write_io(address, value);
            }
            BOOT_ROM_DISABLE_ADDR => {
                if value != 0 {
                    info!("Boot ROM disabled. Entry point reached.");
                    self.boot_rom_enabled = false;
                }
            }
            HRAM_ADDR_START..=HRAM_ADDR_END => self.hram.write_byte(address, value),
            INTERRUPT_ENABLE_ADDR => self.interrupts.borrow_mut().enable = value,
            _ => warn!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }
    }

    pub fn read_word(&self, address: u16) -> u16 {
        let low = self.read_byte(address);
        let high = self.read_byte(address.wrapping_add(1));

        u16::from_le_bytes([low, high])
    }

    pub fn write_word(&mut self, address: u16, value: u16) {
        let [low, high] = value.to_le_bytes();

        self.write_byte(address, low);
        self.write_byte(address.wrapping_add(1), high);
    }
}
