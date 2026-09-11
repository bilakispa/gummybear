use crate::UNUSED_BYTE;

const ROM_BANK0_ADDR_START: usize = 0x0000;
const ROM_BANK0_ADDR_END: usize = 0x3FFF;
const ROM_BANK_SIZE: usize = ROM_BANK0_ADDR_END - ROM_BANK0_ADDR_START + 1;

const ROM_BANKN_ADDR_START: usize = 0x4000;
const ROM_BANKN_ADDR_END: usize = 0x7FFF;

const ROM_BANK_SELECT_ADDR_START: usize = 0x2000;
const ROM_BANK_SELECT_ADDR_END: usize = 0x3FFF;

const ROM_BANK_MASK: u8 = 0x1F;

const RAM_BANK_ADDR_START: usize = 0xA000;
const RAM_BANK_ADDR_END: usize = 0xBFFF;
const RAM_BANK_SIZE: usize = RAM_BANK_ADDR_END - RAM_BANK_ADDR_START + 1;

const MAX_RAM_BANKS: usize = 4;
const TOTAL_RAM_SIZE: usize = RAM_BANK_SIZE * MAX_RAM_BANKS;

const RAM_ENABLE_ADDR_START: usize = 0x0000;
const RAM_ENABLE_ADDR_END: usize = 0x1FFF;

const RAM_ENABLE_MASK: u8 = 0x0F;
const RAM_ENABLED_VALUE: u8 = 0x0A;

pub struct Mbc1 {
    rom: Vec<u8>,
    rom_bank: u8,
    ram: Vec<u8>,
    ram_enabled: bool,
}

impl Mbc1 {
    pub fn new(data: &[u8]) -> Self {
        Self {
            rom: data.to_vec(),
            rom_bank: 1,
            ram: vec![0; TOTAL_RAM_SIZE],
            ram_enabled: false,
        }
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            ROM_BANK0_ADDR_START..=ROM_BANK0_ADDR_END => {
                self.rom.get(address).copied().unwrap_or(UNUSED_BYTE)
            }
            ROM_BANKN_ADDR_START..=ROM_BANKN_ADDR_END => {
                let rom_addr = self.rom_address(address);
                self.rom.get(rom_addr).copied().unwrap_or(UNUSED_BYTE)
            }
            RAM_BANK_ADDR_START..=RAM_BANK_ADDR_END => {
                if !self.ram_enabled {
                    return UNUSED_BYTE;
                }

                let ram_addr = self.ram_address(address);
                self.ram.get(ram_addr).copied().unwrap_or(UNUSED_BYTE)
            }
            _ => UNUSED_BYTE,
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            RAM_ENABLE_ADDR_START..=RAM_ENABLE_ADDR_END => {
                self.ram_enabled = (value & RAM_ENABLE_MASK) == RAM_ENABLED_VALUE;
            }
            ROM_BANK_SELECT_ADDR_START..=ROM_BANK_SELECT_ADDR_END => {
                let mut bank = value & ROM_BANK_MASK;
                if bank == 0 {
                    bank = 1;
                }

                self.rom_bank = bank;
            }
            RAM_BANK_ADDR_START..=RAM_BANK_ADDR_END => {
                if self.ram_enabled {
                    let ram_addr = self.ram_address(address);
                    if let Some(slot) = self.ram.get_mut(ram_addr) {
                        *slot = value;
                    }
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn rom_address(&self, address: usize) -> usize {
        let bank = self.rom_bank as usize;
        (bank * ROM_BANK_SIZE) + (address - ROM_BANKN_ADDR_START)
    }

    #[inline]
    fn ram_address(&self, address: usize) -> usize {
        address - RAM_BANK_ADDR_START
    }
}
