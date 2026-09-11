use crate::UNUSED_BYTE;

const ROM_BANK0_ADDR_START: usize = 0x0000;
const ROM_BANK0_ADDR_END: usize = 0x3FFF;
const ROM_BANK_SIZE: usize = ROM_BANK0_ADDR_END - ROM_BANK0_ADDR_START + 1;

const ROM_BANK1_ADDR_START: usize = 0x4000;
const ROM_BANK1_ADDR_END: usize = 0x7FFF;

const ROM_BANK_SELECT_ADDR_START: usize = 0x2000;
const ROM_BANK_SELECT_ADDR_END: usize = 0x3FFF;

const ROM_BANK_MASK: u8 = 0x1F;

pub struct Mbc1 {
    rom: Vec<u8>,
    rom_bank: u8,
}

impl Mbc1 {
    pub fn new(data: &[u8]) -> Self {
        Self {
            rom: data.to_vec(),
            rom_bank: 1,
        }
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            ROM_BANK0_ADDR_START..=ROM_BANK0_ADDR_END => {
                self.rom.get(address).copied().unwrap_or(UNUSED_BYTE)
            }
            ROM_BANK1_ADDR_START..=ROM_BANK1_ADDR_END => {
                let rom_addr = self.rom_address(address);
                self.rom.get(rom_addr).copied().unwrap_or(UNUSED_BYTE)
            }
            _ => UNUSED_BYTE,
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            ROM_BANK_SELECT_ADDR_START..=ROM_BANK_SELECT_ADDR_END => {
                let mut bank = value & ROM_BANK_MASK;
                if bank == 0 {
                    bank = 1;
                }

                self.rom_bank = bank;
            }
            _ => {}
        }
    }

    #[inline]
    fn rom_address(&self, address: usize) -> usize {
        let bank = self.rom_bank as usize;
        (bank * ROM_BANK_SIZE) + (address - ROM_BANK1_ADDR_START)
    }
}
