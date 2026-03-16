mod master_volume;
mod sound_panning;
mod sound_status;

use std::{cell::Cell, rc::Rc};

use log::warn;

use master_volume::MasterVolume;
use sound_panning::SoundPanning;
use sound_status::SoundStatus;

const NR50_ADDRESS: usize = 0xFF24;
const NR51_ADDRESS: usize = 0xFF25;
const NR52_ADDRESS: usize = 0xFF26;

pub const APU_START_ADDRESS: usize = 0xFF10;
pub const APU_END_ADDRESS: usize = 0xFF3F;

pub struct Apu {
    master_volume: MasterVolume,
    sound_panning: SoundPanning,
    sound_status: SoundStatus,
}

impl Default for Apu {
    fn default() -> Self {
        let channel_1_enabled: Rc<Cell<bool>> = Default::default();
        let channel_2_enabled: Rc<Cell<bool>> = Default::default();
        let channel_3_enabled: Rc<Cell<bool>> = Default::default();
        let channel_4_enabled: Rc<Cell<bool>> = Default::default();

        Self {
            master_volume: MasterVolume::default(),
            sound_panning: SoundPanning::default(),
            sound_status: SoundStatus::new(
                Rc::clone(&channel_1_enabled),
                Rc::clone(&channel_2_enabled),
                Rc::clone(&channel_3_enabled),
                Rc::clone(&channel_4_enabled),
            ),
        }
    }
}

impl Apu {
    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            NR50_ADDRESS => self.master_volume.into(),
            NR51_ADDRESS => self.sound_panning.into(),
            NR52_ADDRESS => self.sound_status.read_byte(),
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                0xFF
            }
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        if !self.sound_status.enabled && address != NR52_ADDRESS {
            return;
        }

        match address {
            NR50_ADDRESS => self.master_volume = value.into(),
            NR51_ADDRESS => self.sound_panning = value.into(),
            NR52_ADDRESS => {
                let prev_enabled = self.sound_status.enabled;
                self.sound_status.write_byte(value);

                if prev_enabled && !self.sound_status.enabled {
                    self.power_down();
                }
            }
            _ => warn!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if !self.sound_status.enabled {
            return;
        }

        // TODO: Step logic here
    }

    fn power_down(&mut self) {
        self.master_volume = MasterVolume::default();
        self.sound_panning = SoundPanning::default();
        self.sound_status.clear_channel_flags();
    }
}
