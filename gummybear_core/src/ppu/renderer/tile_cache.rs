pub mod cached_tile;

use crate::ppu::vram::{Vram, BYTES_PER_TILE, TILE_COUNT, TILE_DATA_SIZE, VRAM_ADDR_START};
use cached_tile::CachedTile;

pub use cached_tile::{Tile, TILE_SIZE};

pub struct TileCache {
    cache: Box<[CachedTile; TILE_COUNT]>,
}

impl Default for TileCache {
    fn default() -> Self {
        Self {
            cache: Box::new([CachedTile::default(); TILE_COUNT]),
        }
    }
}

impl TileCache {
    pub fn invalidate_tile(&mut self, address: usize) {
        let addr = self.normalize(address);

        if addr >= TILE_DATA_SIZE {
            return;
        }

        let tile_index = addr / BYTES_PER_TILE;
        self.cache[tile_index].valid = false;
    }

    pub fn get_or_cache_tile(&mut self, vram: &Vram, tile_index: usize) -> &Tile {
        let cached_tile = &mut self.cache[tile_index];

        if !cached_tile.valid {
            let tile_data = vram.get_tile_data_slice_from_index(tile_index);
            let decoded_tile = Self::decode_tile(tile_data);

            cached_tile.data = decoded_tile;
            cached_tile.valid = true;
        }

        &cached_tile.data
    }

    fn decode_tile(tile_data: &[u8]) -> Tile {
        let mut decoded_tile = Tile::default();

        for line in 0..TILE_SIZE {
            let byte1 = tile_data[line * 2];
            let byte2 = tile_data[line * 2 + 1];

            for pixel in 0..TILE_SIZE {
                let bit = 7 - pixel;
                let low = (byte1 >> bit) & 1;
                let high = (byte2 >> bit) & 1;

                decoded_tile[line][pixel] = (high << 1) | low;
            }
        }

        decoded_tile
    }

    #[inline]
    fn normalize(&self, address: usize) -> usize {
        address - VRAM_ADDR_START
    }
}
