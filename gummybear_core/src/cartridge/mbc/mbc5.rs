mod rumble;

use crate::{
    cartridge::{
        ram::{Ram, RAM_BANK_ADDR_END, RAM_BANK_ADDR_START},
        rom::{
            Rom, ROM_BANK0_ADDR_END, ROM_BANK0_ADDR_START, ROM_BANKN_ADDR_END, ROM_BANKN_ADDR_START,
        },
    },
    UNUSED_BYTE,
};
use rumble::Rumble;

const ROM_BANK_LOW_ADDR_START: usize = 0x2000;
const ROM_BANK_LOW_ADDR_END: usize = 0x2FFF;

const ROM_BANK_HIGH_ADDR_START: usize = 0x3000;
const ROM_BANK_HIGH_ADDR_END: usize = 0x3FFF;

const ROM_BANK_LOW_MASK: u16 = 0x00FF;
const ROM_BANK_LOW_SHIFT: u8 = 0;

const ROM_BANK_HIGH_MASK: u16 = 0x0100;
const ROM_BANK_HIGH_SHIFT: u8 = 8;

const DEFAULT_ROM_BANK: u16 = 1;
const DEFAULT_RAM_BANK: u8 = 0;

const RAM_ENABLE_ADDR_START: usize = 0x0000;
const RAM_ENABLE_ADDR_END: usize = 0x1FFF;

const RAM_ENABLE_MASK: u8 = 0x0F;
const RAM_ENABLED_VALUE: u8 = 0x0A;

const RAM_BANK_SELECT_ADDR_START: usize = 0x4000;
const RAM_BANK_SELECT_ADDR_END: usize = 0x5FFF;

pub struct Mbc5 {
    rom: Rom,
    ram: Ram,
    rom_bank: u16,
    ram_bank: u8,
    rumble: Option<Rumble>,
}

impl Mbc5 {
    pub fn new(data: &[u8], ram_size: usize, save_data: Option<Vec<u8>>, has_rumble: bool) -> Self {
        Self {
            rom: Rom::new(data),
            ram: Ram::new(ram_size, save_data),
            rom_bank: DEFAULT_ROM_BANK,
            ram_bank: DEFAULT_RAM_BANK,
            rumble: if has_rumble {
                Some(Rumble::default())
            } else {
                None
            },
        }
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            ROM_BANK0_ADDR_START..=ROM_BANK0_ADDR_END => self.rom.read_bank0(address, 0),
            ROM_BANKN_ADDR_START..=ROM_BANKN_ADDR_END => {
                self.rom.read_bankn(address, self.rom_bank as usize)
            }
            RAM_BANK_ADDR_START..=RAM_BANK_ADDR_END => {
                self.ram.read_bank(address, self.ram_bank as usize)
            }
            _ => UNUSED_BYTE,
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            RAM_ENABLE_ADDR_START..=RAM_ENABLE_ADDR_END => {
                let enabled = (value & RAM_ENABLE_MASK) == RAM_ENABLED_VALUE;
                self.ram.set_enabled(enabled);
            }
            ROM_BANK_LOW_ADDR_START..=ROM_BANK_LOW_ADDR_END => {
                self.set_rom_bank(value as u16, ROM_BANK_LOW_MASK, ROM_BANK_LOW_SHIFT);
            }
            ROM_BANK_HIGH_ADDR_START..=ROM_BANK_HIGH_ADDR_END => {
                self.set_rom_bank(value as u16, ROM_BANK_HIGH_MASK, ROM_BANK_HIGH_SHIFT);

                if let Some(rumble) = &mut self.rumble {
                    rumble.write(value);
                }
            }
            RAM_BANK_SELECT_ADDR_START..=RAM_BANK_SELECT_ADDR_END => {
                self.ram_bank = value;
            }
            RAM_BANK_ADDR_START..=RAM_BANK_ADDR_END => {
                self.ram.write_bank(address, value, self.ram_bank as usize);
            }
            _ => {}
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<&[u8]> {
        self.ram.take_save_data(force)
    }

    pub fn is_rumble_active(&self) -> bool {
        self.rumble.as_ref().is_some_and(Rumble::is_active)
    }

    #[inline]
    fn set_rom_bank(&mut self, value: u16, mask: u16, shift: u8) {
        let value = (value << shift) & mask;

        self.rom_bank = (self.rom_bank & !mask) | value;
    }
}
