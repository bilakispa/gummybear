use std::{cell::RefCell, rc::Rc};

use log::{info, warn};

use crate::apu::{Apu, APU_END_ADDRESS, APU_START_ADDRESS};
use crate::boot_rom::{BootRom, BOOT_ROM_END, BOOT_ROM_START};
use crate::cartridge::{Cartridge, BANK0_END, BANK0_START, BANKN_END, BANKN_START};
use crate::dma::{Dma, DMA_ADDRESS};
use crate::interrupts::{Interrupts, INTERRUPT_ENABLE, INTERRUPT_FLAG};
use crate::joypad::Joypad;
use crate::ppu::{
    Ppu, BGP_ADDRESS, LCDC_ADDRESS, LYC_ADDRESS, LY_ADDRESS, OAM_END, OAM_START, OBP0_ADDRESS,
    OBP1_ADDRESS, SCX_ADDRESS, SCY_ADDRESS, STAT_ADDRESS, VRAM_END, VRAM_START,
};
use crate::timer::{Timer, DIV_ADDRESS, TAC_ADDRESS, TIMA_ADDRESS, TMA_ADDRESS};
use crate::UNUSED_BYTE;

const WRAM_START: usize = 0xC000;
const WRAM_END: usize = 0xDFFF;
const WRAM_SIZE: usize = WRAM_END - WRAM_START + 1;

const JOYPAD_ADDRESS: usize = 0xFF00;
const BOOT_ROM_DISABLE_ADDRESS: usize = 0xFF50;

const HRAM_START: usize = 0xFF80;
const HRAM_END: usize = 0xFFFE;
const HRAM_SIZE: usize = HRAM_END - HRAM_START + 1;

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
    wram: [u8; WRAM_SIZE],
    hram: [u8; HRAM_SIZE],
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
            wram: [0; WRAM_SIZE],
            hram: [0; HRAM_SIZE],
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
            VRAM_START..=VRAM_END => self.ppu.borrow().vram.read_byte(address - VRAM_START),
            WRAM_START..=WRAM_END => self.wram[address - WRAM_START],
            OAM_START..=OAM_END => self.ppu.borrow().oam.read_byte(address - OAM_START),
            JOYPAD_ADDRESS => self.joypad.borrow().read_byte(),
            DIV_ADDRESS => self.timer.borrow().div.read(),
            TIMA_ADDRESS => self.timer.borrow().counter.tima,
            TMA_ADDRESS => self.timer.borrow().counter.tma,
            TAC_ADDRESS => self.timer.borrow().tac.into(),
            INTERRUPT_FLAG => self.interrupts.borrow().flag,
            APU_START_ADDRESS..=APU_END_ADDRESS => self.apu.borrow().read_byte(address),
            LCDC_ADDRESS => self.ppu.borrow().lcdc.into(),
            STAT_ADDRESS => self.ppu.borrow().stat.into(),
            SCY_ADDRESS => self.ppu.borrow().renderer.scy,
            SCX_ADDRESS => self.ppu.borrow().renderer.scx,
            LY_ADDRESS => self.ppu.borrow().ly,
            LYC_ADDRESS => self.ppu.borrow().lyc,
            DMA_ADDRESS => self.dma.borrow().transfer_value,
            BGP_ADDRESS => self.ppu.borrow().renderer.bgp.into(),
            OBP0_ADDRESS => self.ppu.borrow().renderer.obp0.into(),
            OBP1_ADDRESS => self.ppu.borrow().renderer.obp1.into(),
            BOOT_ROM_DISABLE_ADDRESS => 0xFF,
            HRAM_START..=HRAM_END => self.hram[address - HRAM_START],
            INTERRUPT_ENABLE => self.interrupts.borrow().enable,
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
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
            VRAM_START..=VRAM_END => {
                let rel_address = address - VRAM_START;

                let mut ppu = self.ppu.borrow_mut();
                ppu.vram.write_byte(rel_address, value);
                ppu.renderer.tile_cache.invalidate_tile(rel_address);
            }
            WRAM_START..=WRAM_END => self.wram[address - WRAM_START] = value,
            OAM_START..=OAM_END => {
                let rel_address = address - OAM_START;

                self.ppu.borrow_mut().oam.write_byte(rel_address, value);
            }
            JOYPAD_ADDRESS => self.joypad.borrow_mut().write_byte(value),
            DIV_ADDRESS..=TAC_ADDRESS => {
                let mut interrupts = self.interrupts.borrow_mut();

                self.timer
                    .borrow_mut()
                    .write_byte(address, value, &mut interrupts);
            }
            INTERRUPT_FLAG => self.interrupts.borrow_mut().flag = value,
            APU_START_ADDRESS..=APU_END_ADDRESS => self.apu.borrow_mut().write_byte(address, value),
            LCDC_ADDRESS => self.ppu.borrow_mut().lcdc = value.into(),
            STAT_ADDRESS => self.ppu.borrow_mut().stat.write_byte(value),
            SCY_ADDRESS => self.ppu.borrow_mut().renderer.scy = value,
            SCX_ADDRESS => self.ppu.borrow_mut().renderer.scx = value,
            LY_ADDRESS => {
                warn!(
                    "Cannot write to to read-only LY register at address: 0x{:04x} value: 0x{:x}",
                    address, value
                );
            }
            LYC_ADDRESS => self.ppu.borrow_mut().lyc = value,
            DMA_ADDRESS => self.dma.borrow_mut().start_transfer(value),
            BGP_ADDRESS => self.ppu.borrow_mut().renderer.bgp = value.into(),
            OBP0_ADDRESS => self.ppu.borrow_mut().renderer.obp0 = value.into(),
            OBP1_ADDRESS => self.ppu.borrow_mut().renderer.obp1 = value.into(),
            BOOT_ROM_DISABLE_ADDRESS => {
                if value != 0 {
                    info!("Boot ROM disabled. Entry point reached.");
                    self.boot_rom_enabled = false;
                }
            }
            HRAM_START..=HRAM_END => self.hram[address - HRAM_START] = value,
            INTERRUPT_ENABLE => self.interrupts.borrow_mut().enable = value,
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
