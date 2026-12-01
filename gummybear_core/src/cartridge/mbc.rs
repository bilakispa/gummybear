mod mbc1;
mod mbc3;
mod mbc5;
mod rom_only;

use log::warn;

use super::header::{Header, MbcType};
use mbc1::Mbc1;
use mbc3::Mbc3;
use mbc5::Mbc5;
use rom_only::RomOnly;

pub enum Mbc {
    RomOnly(RomOnly),
    Mbc1(Mbc1),
    Mbc3(Mbc3),
    Mbc5(Mbc5),
}

impl Mbc {
    pub fn new(header: &Header, data: &[u8], save_data: Option<Vec<u8>>) -> Self {
        let ram_size = header.ram_size.into();

        match header.mbc_type {
            MbcType::RomOnly => Mbc::RomOnly(RomOnly::new(data)),
            MbcType::Mbc1 | MbcType::Mbc1Ram | MbcType::Mbc1RamBattery => {
                Mbc::Mbc1(Mbc1::new(data, ram_size, save_data))
            }
            MbcType::Mbc3TimerBattery | MbcType::Mbc3TimerRamBattery => {
                let is_mbc30 = detect_mbc30(ram_size, data.len());
                Mbc::Mbc3(Mbc3::new(data, ram_size, save_data, true, is_mbc30))
            }
            MbcType::Mbc3 | MbcType::Mbc3Ram | MbcType::Mbc3RamBattery => {
                let is_mbc30 = detect_mbc30(ram_size, data.len());
                Mbc::Mbc3(Mbc3::new(data, ram_size, save_data, false, is_mbc30))
            }
            MbcType::Mbc5 | MbcType::Mbc5Ram | MbcType::Mbc5RamBattery => {
                Mbc::Mbc5(Mbc5::new(data, ram_size, save_data, false))
            }
            MbcType::Mbc5Rumble | MbcType::Mbc5RumbleRam | MbcType::Mbc5RumbleRamBattery => {
                Mbc::Mbc5(Mbc5::new(data, ram_size, save_data, true))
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
            Mbc::Mbc3(mbc) => mbc.read_byte(address),
            Mbc::Mbc5(mbc) => mbc.read_byte(address),
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match self {
            Mbc::RomOnly(mbc) => mbc.write_byte(address, value),
            Mbc::Mbc1(mbc) => mbc.write_byte(address, value),
            Mbc::Mbc3(mbc) => mbc.write_byte(address, value),
            Mbc::Mbc5(mbc) => mbc.write_byte(address, value),
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if let Mbc::Mbc3(mbc) = self {
            mbc.step(cpu_cycles);
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<&[u8]> {
        match self {
            Mbc::RomOnly(_) => None,
            Mbc::Mbc1(mbc) => mbc.take_save_data(force),
            Mbc::Mbc3(mbc) => mbc.take_save_data(force),
            Mbc::Mbc5(mbc) => mbc.take_save_data(force),
        }
    }

    // Entry point when rumble will be supported
    #[allow(dead_code)]
    pub fn is_rumble_active(&self) -> bool {
        match self {
            Mbc::Mbc5(mbc) => mbc.is_rumble_active(),
            _ => false,
        }
    }
}

fn detect_mbc30(ram_size: usize, rom_len: usize) -> bool {
    ram_size == 64 * 1024 || rom_len > 2 * 1024 * 1024
}
