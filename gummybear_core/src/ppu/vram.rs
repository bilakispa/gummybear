pub const VRAM_ADDR_START: usize = 0x8000;
pub const VRAM_ADDR_END: usize = 0x9FFF;

pub const BYTES_PER_TILE: usize = 16;
pub const TILE_COUNT: usize = 384;
pub const TILE_DATA_SIZE: usize = BYTES_PER_TILE * TILE_COUNT;

const MAP_COUNT: usize = 2;
const TILE_MAPS_SIZE: usize = MAP_COUNT * MAP_SIZE;
const TILE_INDEX_SIGNED_OFFSET: i16 = 0x100;

pub const MAP_WIDTH: usize = 32;
pub const MAP_SIZE: usize = MAP_WIDTH * MAP_WIDTH;

pub struct Vram {
    tile_data: Box<[u8; TILE_DATA_SIZE]>,
    tile_maps: Box<[u8; TILE_MAPS_SIZE]>,
}

impl Default for Vram {
    fn default() -> Self {
        Self {
            tile_data: Box::new([0; TILE_DATA_SIZE]),
            tile_maps: Box::new([0; TILE_MAPS_SIZE]),
        }
    }
}

impl Vram {
    pub fn read_byte(&self, address: usize) -> u8 {
        let addr = self.normalize(address);

        match addr {
            0..TILE_DATA_SIZE => self.tile_data[addr],
            _ => self.tile_maps[addr - TILE_DATA_SIZE],
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        let addr = self.normalize(address);

        match addr {
            0..TILE_DATA_SIZE => self.tile_data[addr] = value,
            _ => self.tile_maps[addr - TILE_DATA_SIZE] = value,
        }
    }

    pub fn get_tile_data_slice_from_index(&self, tile_index: usize) -> &[u8] {
        let start = tile_index * BYTES_PER_TILE;
        let end = start + BYTES_PER_TILE;

        &self.tile_data[start..end]
    }

    pub fn get_tile_index_from_map(
        &self,
        tilemap_index: u8,
        tile_row: usize,
        tile_col: usize,
        use_signed_index: bool,
    ) -> u16 {
        let tilemap_offset = if tilemap_index == 0 { 0 } else { MAP_SIZE };
        let map_address = tilemap_offset + (tile_row * MAP_WIDTH + tile_col);

        let raw_index = self.tile_maps[map_address];
        let tile_index = if use_signed_index {
            raw_index as i8 as i16 + TILE_INDEX_SIGNED_OFFSET
        } else {
            raw_index as i16
        };

        tile_index as u16
    }

    pub fn tile_map(&self, index: u8) -> &[u8] {
        let offset = if index == 0 { 0 } else { MAP_SIZE };
        &self.tile_maps[offset..offset + MAP_SIZE]
    }

    #[inline]
    fn normalize(&self, address: usize) -> usize {
        address - VRAM_ADDR_START
    }
}
