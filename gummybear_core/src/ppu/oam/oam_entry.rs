mod entry_attributes;

use crate::ppu::{lcd_control::OBJSize, renderer::TILE_SIZE};
use entry_attributes::EntryAttributes;

pub const OAM_ENTRY_SIZE: usize = 4;
pub const OBJECT_Y_MIN_OFFSET: u8 = 16;
pub const OBJECT_X_MIN_OFFSET: u8 = 8;

const LSB_MASK: u8 = 0xFE;

#[derive(Default, Clone, Copy)]
pub struct OamEntry {
    pub y: u8,
    pub x: u8,
    pub tile_index: u8,
    pub attributes: EntryAttributes,
}

impl From<&[u8; 4]> for OamEntry {
    fn from(data: &[u8; 4]) -> Self {
        Self {
            y: data[0],
            x: data[1],
            tile_index: data[2],
            attributes: EntryAttributes::from(data[3]),
        }
    }
}

impl OamEntry {
    pub fn read_byte(&self, index: usize) -> u8 {
        match index {
            0 => self.y,
            1 => self.x,
            2 => self.tile_index,
            3 => self.attributes.into(),
            _ => unreachable!(),
        }
    }

    pub fn write_byte(&mut self, index: usize, value: u8) {
        match index {
            0 => self.y = value,
            1 => self.x = value,
            2 => self.tile_index = value,
            3 => self.attributes = EntryAttributes::from(value),
            _ => unreachable!(),
        }
    }

    pub fn is_visible(&self, obj_size: OBJSize, ly: u8) -> bool {
        let object_height = obj_size.height();

        let sprite_top = self.y.wrapping_sub(OBJECT_Y_MIN_OFFSET);
        let sprite_bottom = sprite_top.wrapping_add(object_height);

        ly >= sprite_top && ly < sprite_bottom
    }

    pub fn tile_index_for_row(&self, obj_size: OBJSize, row: u8) -> u8 {
        let top_tile_index = self.tile_index & LSB_MASK;

        match obj_size {
            OBJSize::_8x8 => self.tile_index,
            OBJSize::_8x16 => {
                let tile_offset = row / TILE_SIZE as u8;
                let offset = if self.attributes.y_flip {
                    1 - tile_offset
                } else {
                    tile_offset
                };

                top_tile_index + offset
            }
        }
    }
}
