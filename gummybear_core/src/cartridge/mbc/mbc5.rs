use crate::{
    cartridge::rom::{
        Rom, ROM_BANK0_ADDR_END, ROM_BANK0_ADDR_START, ROM_BANKN_ADDR_END, ROM_BANKN_ADDR_START,
    },
    UNUSED_BYTE,
};

const ROM_BANK_LOW_ADDR_START: usize = 0x2000;
const ROM_BANK_LOW_ADDR_END: usize = 0x2FFF;

const ROM_BANK_HIGH_ADDR_START: usize = 0x3000;
const ROM_BANK_HIGH_ADDR_END: usize = 0x3FFF;

const ROM_BANK_LOW_MASK: u16 = 0x00FF;
const ROM_BANK_LOW_SHIFT: u8 = 0;

const ROM_BANK_HIGH_MASK: u16 = 0x0100;
const ROM_BANK_HIGH_SHIFT: u8 = 8;

const DEFAULT_BANK: u16 = 1;

pub struct Mbc5 {
    rom: Rom,
    rom_bank: u16,
}

impl Mbc5 {
    pub fn new(data: &[u8]) -> Self {
        Self {
            rom: Rom::new(data),
            rom_bank: DEFAULT_BANK,
        }
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            ROM_BANK0_ADDR_START..=ROM_BANK0_ADDR_END => self.rom.read_bank0(address, 0),
            ROM_BANKN_ADDR_START..=ROM_BANKN_ADDR_END => {
                self.rom.read_bankn(address, self.rom_bank as usize)
            }
            _ => UNUSED_BYTE,
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            ROM_BANK_LOW_ADDR_START..=ROM_BANK_LOW_ADDR_END => {
                self.set_rom_bank(value as u16, ROM_BANK_LOW_MASK, ROM_BANK_LOW_SHIFT);
            }
            ROM_BANK_HIGH_ADDR_START..=ROM_BANK_HIGH_ADDR_END => {
                self.set_rom_bank(value as u16, ROM_BANK_HIGH_MASK, ROM_BANK_HIGH_SHIFT);
            }
            _ => {}
        }
    }

    #[inline]
    fn set_rom_bank(&mut self, value: u16, mask: u16, shift: u8) {
        let value = (value << shift) & mask;

        self.rom_bank = (self.rom_bank & !mask) | value;
    }
}
