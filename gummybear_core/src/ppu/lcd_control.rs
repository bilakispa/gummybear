mod obj_size;
mod tile_data_select;
mod tilemap;

use tile_data_select::TileDataSelect;
use tilemap::Tilemap;

pub use obj_size::OBJSize;

#[derive(Clone, Copy)]
pub struct LCDControl {
    pub background_display: bool,
    pub obj_enabled: bool,
    pub obj_size: OBJSize,
    pub background_tilemap: Tilemap,
    pub tile_data_select: TileDataSelect,
    pub window_enabled: bool,
    pub window_tilemap: Tilemap,
    pub lcd_enabled: bool,
}

impl Default for LCDControl {
    fn default() -> Self {
        Self {
            background_display: true,
            obj_enabled: false,
            obj_size: OBJSize::from(false),
            background_tilemap: Tilemap::from(false),
            tile_data_select: TileDataSelect::from(true),
            window_enabled: false,
            window_tilemap: Tilemap::from(false),
            lcd_enabled: true,
        }
    }
}

impl From<u8> for LCDControl {
    fn from(value: u8) -> Self {
        Self {
            background_display: (value & 0x01) != 0,
            obj_enabled: (value & 0x02) != 0,
            obj_size: OBJSize::from((value & 0x04) != 0),
            background_tilemap: Tilemap::from((value & 0x08) != 0),
            tile_data_select: TileDataSelect::from((value & 0x10) != 0),
            window_enabled: (value & 0x20) != 0,
            window_tilemap: Tilemap::from((value & 0x40) != 0),
            lcd_enabled: (value & 0x80) != 0,
        }
    }
}

impl From<LCDControl> for u8 {
    fn from(value: LCDControl) -> Self {
        value.background_display as u8
            | (value.obj_enabled as u8) << 1
            | (value.obj_size as u8) << 2
            | (value.background_tilemap as u8) << 3
            | (value.tile_data_select as u8) << 4
            | (value.window_enabled as u8) << 5
            | (value.window_tilemap as u8) << 6
            | (value.lcd_enabled as u8) << 7
    }
}
