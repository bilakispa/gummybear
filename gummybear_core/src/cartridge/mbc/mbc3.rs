mod bank_select;
mod rtc;

use crate::{
    cartridge::{
        ram::{Ram, RAM_BANK_ADDR_END, RAM_BANK_ADDR_START},
        rom::{
            Rom, ROM_BANK0_ADDR_END, ROM_BANK0_ADDR_START, ROM_BANKN_ADDR_END,
            ROM_BANKN_ADDR_START, ROM_BANK_SELECT_ADDR_END, ROM_BANK_SELECT_ADDR_START,
        },
    },
    UNUSED_BYTE,
};
use bank_select::{BankSelect, BANK_SELECT_ADDR_END, BANK_SELECT_ADDR_START};
use rtc::{Rtc, RTC_LATCH_ADDR_END, RTC_LATCH_ADDR_START, RTC_LATCH_TRIGGER};

const ROM_BANK_MASK: u8 = 0x7F;
const ROM_BANK_MASK_MBC30: u8 = 0xFF;
const DEFAULT_BANK: u8 = 1;

const RAM_ENABLE_ADDR_START: usize = 0x0000;
const RAM_ENABLE_ADDR_END: usize = 0x1FFF;

const RAM_ENABLE_MASK: u8 = 0x0F;
const RAM_ENABLED_VALUE: u8 = 0x0A;

pub struct Mbc3 {
    rom: Rom,
    ram: Ram,
    rtc: Option<Rtc>,
    rom_bank: u8,
    bank_select: BankSelect,
    is_mbc30: bool,
}

impl Mbc3 {
    pub fn new(
        data: &[u8],
        ram_size: usize,
        save_data: Option<Vec<u8>>,
        has_rtc: bool,
        is_mbc30: bool,
    ) -> Self {
        Self {
            rom: Rom::new(data),
            ram: Ram::new(ram_size, save_data),
            rtc: if has_rtc { Some(Rtc::default()) } else { None },
            rom_bank: DEFAULT_BANK,
            bank_select: BankSelect::default(),
            is_mbc30,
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
            RAM_BANK_ADDR_START..=RAM_BANK_ADDR_END => self.read_ram(address),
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
            BANK_SELECT_ADDR_START..=BANK_SELECT_ADDR_END => self.bank_select = value.into(),
            RTC_LATCH_ADDR_START..=RTC_LATCH_ADDR_END => self.latch_rtc(value),
            RAM_BANK_ADDR_START..=RAM_BANK_ADDR_END => self.write_ram(address, value),
            _ => {}
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if let Some(rtc) = &mut self.rtc {
            rtc.step(cpu_cycles);
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<&[u8]> {
        self.ram.take_save_data(force)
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
        let mask = if self.is_mbc30 {
            ROM_BANK_MASK_MBC30
        } else {
            ROM_BANK_MASK
        };

        let mut bank = value & mask;
        if bank == 0 {
            bank = DEFAULT_BANK;
        }

        self.rom_bank = bank;
    }

    fn read_ram(&self, address: usize) -> u8 {
        match self.bank_select {
            BankSelect::Ram(bank) => self.ram.read_bank(address, bank as usize),
            BankSelect::Rtc(register) => {
                let Some(rtc) = &self.rtc else {
                    return UNUSED_BYTE;
                };

                rtc.read_byte(register)
            }
        }
    }

    fn write_ram(&mut self, address: usize, value: u8) {
        match self.bank_select {
            BankSelect::Ram(bank) => self.ram.write_bank(address, value, bank as usize),
            BankSelect::Rtc(register) => {
                if let Some(rtc) = &mut self.rtc {
                    rtc.write_byte(register, value);
                }
            }
        }
    }

    fn latch_rtc(&mut self, value: u8) {
        if value == RTC_LATCH_TRIGGER {
            if let Some(rtc) = &mut self.rtc {
                rtc.latch();
            }
        }
    }
}
