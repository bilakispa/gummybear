mod master_volume;

use log::warn;

use master_volume::MasterVolume;

const NR50_ADDRESS: usize = 0xFF24;

pub const APU_START_ADDRESS: usize = 0xFF10;
pub const APU_END_ADDRESS: usize = 0xFF3F;

#[derive(Default)]
pub struct Apu {
    master_volume: MasterVolume,
}

impl Apu {
    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            NR50_ADDRESS => self.master_volume.into(),
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                0xFF
            }
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            NR50_ADDRESS => self.master_volume = value.into(),
            _ => warn!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {}
}
