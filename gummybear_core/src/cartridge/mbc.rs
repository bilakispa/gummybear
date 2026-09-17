mod mbc1;
mod rom_only;

use log::warn;

use super::header::{Header, MbcType};
use mbc1::Mbc1;
use rom_only::RomOnly;

pub enum Mbc {
    RomOnly(RomOnly),
    Mbc1(Mbc1),
}

impl Mbc {
    pub fn new(header: &Header, data: &[u8], save_data: Option<Vec<u8>>) -> Self {
        let ram_size = header.ram_size.into();

        match header.mbc_type {
            MbcType::RomOnly => Mbc::RomOnly(RomOnly::new(data)),
            MbcType::Mbc1 | MbcType::Mbc1Ram | MbcType::Mbc1RamBattery => {
                Mbc::Mbc1(Mbc1::new(data, ram_size, save_data))
            }
            MbcType::Unsupported(code) => {
                warn!(
                    "Unsupported MBC type: 0x{:02X}. Fallback to RomOnly type.",
                    code
                );
                Mbc::RomOnly(RomOnly::new(data))
            }
        }
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        match self {
            Mbc::RomOnly(mbc) => mbc.read_byte(address),
            Mbc::Mbc1(mbc) => mbc.read_byte(address),
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match self {
            Mbc::RomOnly(mbc) => mbc.write_byte(address, value),
            Mbc::Mbc1(mbc) => mbc.write_byte(address, value),
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<&[u8]> {
        match self {
            Mbc::Mbc1(mbc) => mbc.take_save_data(force),
            Mbc::RomOnly(_) => None,
        }
    }
}
