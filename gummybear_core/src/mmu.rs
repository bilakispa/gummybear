mod hram;
mod wram;

use log::warn;
use std::{cell::RefCell, rc::Rc};

use crate::{
    apu::{Apu, APU_ADDR_END, APU_ADDR_START},
    boot_rom::{BootRom, BOOT_ROM_ADDR_END, BOOT_ROM_ADDR_START, BOOT_ROM_DISABLE_ADDR},
    cartridge::{Cartridge, ERAM_ADDR_END, ERAM_ADDR_START, ROM_ADDR_END, ROM_ADDR_START},
    dma::{Dma, DMA_ADDR},
    interrupts::{Interrupts, INTERRUPT_ENABLE_ADDR, INTERRUPT_FLAG_ADDR},
    joypad::{Joypad, JOYPAD_ADDR},
    ppu::{
        Ppu, OAM_ADDR_END, OAM_ADDR_START, PPU_IO_ADDR_END, PPU_IO_ADDR_START, VRAM_ADDR_END,
        VRAM_ADDR_START,
    },
    serial::{Serial, SERIAL_ADDR_END, SERIAL_ADDR_START},
    timer::{Timer, TIMER_ADDR_END, TIMER_ADDR_START},
    UNUSED_BYTE,
};
use hram::{Hram, HRAM_ADDR_END, HRAM_ADDR_START};
use wram::{Wram, ECHO_RAM_ADDR_END, ECHO_RAM_ADDR_START, WRAM_ADDR_END, WRAM_ADDR_START};

const PROHIBITED_OAM_ADDR_START: usize = 0xFEA0;
const PROHIBITED_OAM_ADDR_END: usize = 0xFEFF;

pub struct Mmu {
    apu: Rc<RefCell<Apu>>,
    boot_rom: Rc<RefCell<BootRom>>,
    cartridge: Rc<RefCell<Cartridge>>,
    dma: Rc<RefCell<Dma>>,
    interrupts: Rc<RefCell<Interrupts>>,
    joypad: Rc<RefCell<Joypad>>,
    ppu: Rc<RefCell<Ppu>>,
    timer: Rc<RefCell<Timer>>,
    serial: Rc<RefCell<Serial>>,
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
        serial: Rc<RefCell<Serial>>,
    ) -> Self {
        Self {
            apu,
            boot_rom,
            cartridge,
            dma,
            interrupts,
            joypad,
            ppu,
            timer,
            serial,
            wram: Wram::default(),
            hram: Hram::default(),
        }
    }

    pub fn read_byte(&self, address: u16) -> u8 {
        let address = address as usize;

        match address {
            BOOT_ROM_ADDR_START..=BOOT_ROM_ADDR_END if self.boot_rom.borrow().is_enabled() => {
                self.boot_rom.borrow().read_byte(address)
            }
            BOOT_ROM_DISABLE_ADDR => UNUSED_BYTE,
            ROM_ADDR_START..=ROM_ADDR_END | ERAM_ADDR_START..=ERAM_ADDR_END => {
                self.cartridge.borrow().read_byte(address)
            }
            DMA_ADDR => self.dma.borrow().read_byte(),
            VRAM_ADDR_START..=VRAM_ADDR_END
            | OAM_ADDR_START..=OAM_ADDR_END
            | PPU_IO_ADDR_START..=PPU_IO_ADDR_END => self.ppu.borrow().read_byte(address),
            WRAM_ADDR_START..=WRAM_ADDR_END | ECHO_RAM_ADDR_START..=ECHO_RAM_ADDR_END => {
                self.wram.read_byte(address)
            }
            PROHIBITED_OAM_ADDR_START..=PROHIBITED_OAM_ADDR_END => {
                if self.dma.borrow().active {
                    UNUSED_BYTE
                } else {
                    0x00
                }
            }
            JOYPAD_ADDR => self.joypad.borrow().read_byte(),
            SERIAL_ADDR_START..=SERIAL_ADDR_END => self.serial.borrow().read_byte(address),
            TIMER_ADDR_START..=TIMER_ADDR_END => self.timer.borrow().read_byte(address),
            INTERRUPT_FLAG_ADDR | INTERRUPT_ENABLE_ADDR => {
                self.interrupts.borrow().read_byte(address)
            }
            APU_ADDR_START..=APU_ADDR_END => self.apu.borrow().read_byte(address),
            HRAM_ADDR_START..=HRAM_ADDR_END => self.hram.read_byte(address),
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
        }
    }

    pub fn write_byte(&mut self, address: u16, value: u8) {
        let address = address as usize;

        match address {
            BOOT_ROM_DISABLE_ADDR => {
                if value != 0 {
                    self.boot_rom.borrow_mut().disable();
                }
            }
            ROM_ADDR_START..=ROM_ADDR_END | ERAM_ADDR_START..=ERAM_ADDR_END => {
                self.cartridge.borrow_mut().write_byte(address, value);
            }
            DMA_ADDR => self.dma.borrow_mut().write_byte(value),
            VRAM_ADDR_START..=VRAM_ADDR_END
            | OAM_ADDR_START..=OAM_ADDR_END
            | PPU_IO_ADDR_START..=PPU_IO_ADDR_END => {
                self.ppu.borrow_mut().write_byte(address, value)
            }
            WRAM_ADDR_START..=WRAM_ADDR_END | ECHO_RAM_ADDR_START..=ECHO_RAM_ADDR_END => {
                self.wram.write_byte(address, value)
            }
            PROHIBITED_OAM_ADDR_START..=PROHIBITED_OAM_ADDR_END => {
                // Ignore writes
            }
            JOYPAD_ADDR => self.joypad.borrow_mut().write_byte(value),
            SERIAL_ADDR_START..=SERIAL_ADDR_END => {
                self.serial.borrow_mut().write_byte(address, value)
            }
            TIMER_ADDR_START..=TIMER_ADDR_END => self.timer.borrow_mut().write_byte(address, value),
            INTERRUPT_FLAG_ADDR | INTERRUPT_ENABLE_ADDR => {
                self.interrupts.borrow_mut().write_byte(address, value)
            }
            APU_ADDR_START..=APU_ADDR_END => self.apu.borrow_mut().write_byte(address, value),
            HRAM_ADDR_START..=HRAM_ADDR_END => self.hram.write_byte(address, value),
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

    pub fn step_dma(&mut self) {
        let transfer = self.dma.borrow_mut().next_transfer();

        if let Some((source, destination)) = transfer {
            let value = self.read_byte(source);
            self.write_byte(destination, value);
        }
    }
}
