mod oam_entry;

use crate::ppu::lcd_control::OBJSize;
use oam_entry::{OamEntry, OAM_ENTRY_SIZE};

pub use oam_entry::{OBJECT_X_MIN_OFFSET, OBJECT_Y_MIN_OFFSET};

pub const OAM_ADDR_START: usize = 0xFE00;
pub const OAM_ADDR_END: usize = 0xFE9F;
pub const OAM_SIZE: usize = OAM_ADDR_END - OAM_ADDR_START + 1;

pub const OAM_ENTRIES: usize = OAM_SIZE / OAM_ENTRY_SIZE;

const MAX_ENTRIES_PER_SCANLINE: usize = 10;

pub struct Oam {
    entries: [OamEntry; OAM_ENTRIES],
}

impl Default for Oam {
    fn default() -> Self {
        Self {
            entries: [OamEntry::default(); OAM_ENTRIES],
        }
    }
}

impl Oam {
    pub fn read_byte(&self, address: usize) -> u8 {
        let (entry_index, entry_byte) = self.normalize(address);
        self.entries[entry_index].read_byte(entry_byte)
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        let (entry_index, entry_byte) = self.normalize(address);
        self.entries[entry_index].write_byte(entry_byte, value);
    }

    pub fn visible_entries(&self, obj_size: OBJSize, ly: u8) -> Vec<OamEntry> {
        let mut visible_entries: Vec<(usize, OamEntry)> = self
            .entries
            .into_iter()
            .enumerate()
            .filter(|(_, entry)| entry.is_visible(obj_size, ly))
            .take(MAX_ENTRIES_PER_SCANLINE)
            .collect();

        visible_entries.sort_by(|(index_a, entry_a), (index_b, entry_b)| {
            let x_cmp = entry_a.x.cmp(&entry_b.x);

            if x_cmp != std::cmp::Ordering::Equal {
                return x_cmp;
            }

            index_a.cmp(index_b)
        });

        visible_entries
            .into_iter()
            .map(|(_, entry)| entry)
            .collect()
    }

    #[inline]
    fn normalize(&self, address: usize) -> (usize, usize) {
        let addr = address - OAM_ADDR_START;
        (addr / OAM_ENTRY_SIZE, addr % OAM_ENTRY_SIZE)
    }
}
