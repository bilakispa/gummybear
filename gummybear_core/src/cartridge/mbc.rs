mod rom_only;

use log::warn;

use super::header::{Header, MbcType};
use rom_only::RomOnly;

pub enum Mbc {
    RomOnly(RomOnly),
}

impl Mbc {
    pub fn new(header: &Header, data: &[u8]) -> Self {
        let rom = data.to_vec();

        match header.mbc_type {
            MbcType::RomOnly => Mbc::RomOnly(RomOnly::new(rom)),
            MbcType::Unsupported(code) => {
                warn!(
                    "Unsupported MBC type: 0x{:02X}. Fallback to RomOnly type.",
                    code
                );
                Mbc::RomOnly(RomOnly::new(rom))
            }
        }
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        match self {
            Mbc::RomOnly(mbc) => mbc.read_byte(address),
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match self {
            Mbc::RomOnly(mbc) => mbc.write_byte(address, value),
        }
    }
}
