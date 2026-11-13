mod bank_mode;
mod bank_select;

use super::super::{
    ram::{Ram, RAM_BANK_ADDR_END, RAM_BANK_ADDR_START},
    rom::{
        Rom, ROM_BANK0_ADDR_END, ROM_BANK0_ADDR_START, ROM_BANKN_ADDR_END, ROM_BANKN_ADDR_START,
        ROM_BANK_SELECT_ADDR_END, ROM_BANK_SELECT_ADDR_START,
    },
};
use crate::UNUSED_BYTE;
use bank_mode::{BankMode, BANK_MODE_SELECT_ADDR_END, BANK_MODE_SELECT_ADDR_START};
use bank_select::{BankSelect, BANK_SELECT_ADDR_END, BANK_SELECT_ADDR_START};

const ROM_BANK_MASK: u8 = 0x1F;
const DEFAULT_BANK: u8 = 1;

const RAM_ENABLE_ADDR_START: usize = 0x0000;
const RAM_ENABLE_ADDR_END: usize = 0x1FFF;

const RAM_ENABLE_MASK: u8 = 0x0F;
const RAM_ENABLED_VALUE: u8 = 0x0A;

pub struct Mbc1 {
    rom: Rom,
    ram: Ram,
    rom_bank: u8,
    bank_select: BankSelect,
    bank_mode: BankMode,
}

impl Mbc1 {
    pub fn new(data: &[u8], ram_size: usize, save_data: Option<Vec<u8>>) -> Self {
        Self {
            rom: Rom::new(data),
            ram: Ram::new(ram_size, save_data),
            rom_bank: DEFAULT_BANK,
            bank_select: BankSelect::default(),
            bank_mode: BankMode::default(),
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
            RAM_BANK_ADDR_START..=RAM_BANK_ADDR_END => {
                self.ram.read_bank(address, self.ram_bank_index())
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
            ROM_BANK_SELECT_ADDR_START..=ROM_BANK_SELECT_ADDR_END => self.set_rom_bank(value),
            BANK_SELECT_ADDR_START..=BANK_SELECT_ADDR_END => {
                self.bank_select = value.into();
            }
            BANK_MODE_SELECT_ADDR_START..=BANK_MODE_SELECT_ADDR_END => {
                self.bank_mode = value.into();
            }
            RAM_BANK_ADDR_START..=RAM_BANK_ADDR_END => {
                self.ram.write_bank(address, value, self.ram_bank_index());
            }
            _ => {}
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<&[u8]> {
        self.ram.take_save_data(force)
    }

    fn rom_bank0_index(&self) -> usize {
        match self.bank_mode {
            BankMode::Simple => 0,
            BankMode::Advanced => self.bank_select.rom_high_bits(),
        }
    }

    fn rom_bankn_index(&self) -> usize {
        self.bank_select.rom_high_bits() | (self.rom_bank as usize)
    }

    #[inline]
    fn set_rom_bank(&mut self, value: u8) {
        let mut bank = value & ROM_BANK_MASK;
        if bank == 0 {
            bank = DEFAULT_BANK;
        }

        self.rom_bank = bank;
    }

    fn ram_bank_index(&self) -> usize {
        match self.bank_mode {
            BankMode::Simple => 0,
            BankMode::Advanced => self.bank_select.into(),
        }
    }
}
