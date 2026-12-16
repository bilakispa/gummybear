mod hram;
mod wram;

use log::warn;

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

#[derive(Default)]
pub struct Mmu {
    pub apu: Apu,
    pub boot_rom: BootRom,
    pub cartridge: Cartridge,
    pub dma: Dma,
    pub interrupts: Interrupts,
    pub joypad: Joypad,
    pub ppu: Ppu,
    pub timer: Timer,
    pub serial: Serial,
    wram: Wram,
    hram: Hram,
}

impl Mmu {
    pub fn read_byte(&self, address: u16) -> u8 {
        let address = address as usize;

        match address {
            BOOT_ROM_ADDR_START..=BOOT_ROM_ADDR_END if self.boot_rom.is_enabled() => {
                self.boot_rom.read_byte(address)
            }
            BOOT_ROM_DISABLE_ADDR => UNUSED_BYTE,
            ROM_ADDR_START..=ROM_ADDR_END | ERAM_ADDR_START..=ERAM_ADDR_END => {
                self.cartridge.read_byte(address)
            }
            DMA_ADDR => self.dma.read_byte(),
            VRAM_ADDR_START..=VRAM_ADDR_END
            | OAM_ADDR_START..=OAM_ADDR_END
            | PPU_IO_ADDR_START..=PPU_IO_ADDR_END => self.ppu.read_byte(address),
            WRAM_ADDR_START..=WRAM_ADDR_END | ECHO_RAM_ADDR_START..=ECHO_RAM_ADDR_END => {
                self.wram.read_byte(address)
            }
            PROHIBITED_OAM_ADDR_START..=PROHIBITED_OAM_ADDR_END => {
                if self.dma.active {
                    UNUSED_BYTE
                } else {
                    0x00
                }
            }
            JOYPAD_ADDR => self.joypad.read_byte(),
            SERIAL_ADDR_START..=SERIAL_ADDR_END => self.serial.read_byte(address),
            TIMER_ADDR_START..=TIMER_ADDR_END => self.timer.read_byte(address),
            INTERRUPT_FLAG_ADDR | INTERRUPT_ENABLE_ADDR => self.interrupts.read_byte(address),
            APU_ADDR_START..=APU_ADDR_END => self.apu.read_byte(address),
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
                    self.boot_rom.disable();
                }
            }
            ROM_ADDR_START..=ROM_ADDR_END | ERAM_ADDR_START..=ERAM_ADDR_END => {
                self.cartridge.write_byte(address, value);
            }
            DMA_ADDR => self.dma.write_byte(value),
            VRAM_ADDR_START..=VRAM_ADDR_END
            | OAM_ADDR_START..=OAM_ADDR_END
            | PPU_IO_ADDR_START..=PPU_IO_ADDR_END => self.ppu.write_byte(address, value),
            WRAM_ADDR_START..=WRAM_ADDR_END | ECHO_RAM_ADDR_START..=ECHO_RAM_ADDR_END => {
                self.wram.write_byte(address, value)
            }
            PROHIBITED_OAM_ADDR_START..=PROHIBITED_OAM_ADDR_END => {
                // Ignore writes
            }
            JOYPAD_ADDR => self.joypad.write_byte(value),
            SERIAL_ADDR_START..=SERIAL_ADDR_END => self.serial.write_byte(address, value),
            TIMER_ADDR_START..=TIMER_ADDR_END => self.timer.write_byte(address, value),
            INTERRUPT_FLAG_ADDR | INTERRUPT_ENABLE_ADDR => {
                self.interrupts.write_byte(address, value)
            }
            APU_ADDR_START..=APU_ADDR_END => self.apu.write_byte(address, value),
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

    pub fn skip_boot_sequence(&mut self) {
        self.boot_rom.skip_boot_sequence();
        self.timer.skip_boot_sequence();
        self.apu.skip_boot_sequence();
        self.ppu.skip_boot_sequence();
        self.interrupts.skip_boot_sequence();
        self.serial.skip_boot_sequence();
    }

    pub fn step(&mut self, cpu_cycles: u16, cpu_stopped: bool) {
        self.ppu.step(cpu_cycles);
        self.apu.step(cpu_cycles);
        self.serial.step(cpu_cycles);
        self.cartridge.step(cpu_cycles);

        if !cpu_stopped {
            self.timer.step(cpu_cycles);
        }

        let mut pending_interrupts: u8 = 0;

        pending_interrupts |= self.ppu.interrupt_queue.flush();
        pending_interrupts |= self.timer.interrupt_queue.flush();
        pending_interrupts |= self.joypad.interrupt_queue.flush();
        pending_interrupts |= self.serial.interrupt_queue.flush();

        self.interrupts.request(pending_interrupts);
    }

    pub fn step_dma(&mut self) {
        if let Some((source, destination)) = self.dma.next_transfer() {
            let value = self.read_byte(source);
            self.write_byte(destination, value);
        }
    }
}
