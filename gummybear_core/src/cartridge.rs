mod header;
mod mbc;
mod ram;
mod rom;

use header::Header;
use mbc::Mbc;

use crate::UNUSED_BYTE;

pub const ROM_ADDR_START: usize = 0x0000;
pub const ROM_ADDR_END: usize = 0x7FFF;

pub const ERAM_ADDR_START: usize = 0xA000;
pub const ERAM_ADDR_END: usize = 0xBFFF;

const MINIMUM_ROM_SIZE: usize = 0x8000;

#[derive(Default)]
pub struct Cartridge {
    pub header: Option<Header>,
    pub mbc: Option<Mbc>,
}

impl Cartridge {
    pub fn load(&mut self, data: &[u8], save_data: Option<Vec<u8>>) -> Result<&Header, String> {
        if data.len() < MINIMUM_ROM_SIZE {
            return Err("Cartridge ROM size too small.".into());
        }

        let header = Header::new(data)?;

        self.mbc = Some(Mbc::new(&header, data, save_data));

        Ok(self.header.insert(header))
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        self.mbc
            .as_ref()
            .map_or(UNUSED_BYTE, |mbc| mbc.read_byte(address))
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        if let Some(mbc) = &mut self.mbc {
            mbc.write_byte(address, value);
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if let Some(mbc) = &mut self.mbc {
            mbc.step(cpu_cycles);
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<&[u8]> {
        self.mbc.as_mut()?.take_save_data(force)
    }
}
