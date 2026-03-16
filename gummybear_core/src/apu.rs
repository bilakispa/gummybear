mod master_volume;
mod sound_panning;

use log::warn;

use master_volume::MasterVolume;
use sound_panning::SoundPanning;

const NR50_ADDRESS: usize = 0xFF24;
const NR51_ADDRESS: usize = 0xFF25;

pub const APU_START_ADDRESS: usize = 0xFF10;
pub const APU_END_ADDRESS: usize = 0xFF3F;

#[derive(Default)]
pub struct Apu {
    master_volume: MasterVolume,
    sound_panning: SoundPanning,
}

impl Apu {
    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            NR50_ADDRESS => self.master_volume.into(),
            NR51_ADDRESS => self.sound_panning.into(),
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                0xFF
            }
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            NR50_ADDRESS => self.master_volume = value.into(),
            NR51_ADDRESS => self.sound_panning = value.into(),
            _ => warn!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {}
}
