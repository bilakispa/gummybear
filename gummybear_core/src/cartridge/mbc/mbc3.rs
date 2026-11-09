use crate::{
    cartridge::rom::{
        Rom, ROM_BANK0_ADDR_END, ROM_BANK0_ADDR_START, ROM_BANKN_ADDR_END, ROM_BANKN_ADDR_START,
        ROM_BANK_SELECT_ADDR_END, ROM_BANK_SELECT_ADDR_START,
    },
    UNUSED_BYTE,
};

const ROM_BANK_MASK: u8 = 0x7F;
const DEFAULT_BANK: u8 = 1;

pub struct Mbc3 {
    rom: Rom,
    rom_bank: u8,
}

impl Mbc3 {
    pub fn new(data: &[u8]) -> Self {
        Self {
            rom: Rom::new(data),
            rom_bank: DEFAULT_BANK,
        }
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            ROM_BANK0_ADDR_START..=ROM_BANK0_ADDR_END => {
                self.rom.read_bank0(address, self.rom_bank0_index())
            }
            ROM_BANKN_ADDR_START..=ROM_BANKN_ADDR_END => {
                self.rom.read_bankn(address, self.rom_bankn_index())
            }
            _ => UNUSED_BYTE,
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            ROM_BANK_SELECT_ADDR_START..=ROM_BANK_SELECT_ADDR_END => self.set_rom_bank(value),
            _ => {}
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<&[u8]> {
        // TODO:
        None
    }

    #[inline]
    fn rom_bank0_index(&self) -> usize {
        0
    }

    #[inline]
    fn rom_bankn_index(&self) -> usize {
        self.rom_bank as usize
    }

    #[inline]
    fn set_rom_bank(&mut self, value: u8) {
        let mut bank = value & ROM_BANK_MASK;
        if bank == 0 {
            bank = DEFAULT_BANK;
        }

        self.rom_bank = bank;
    }
}
