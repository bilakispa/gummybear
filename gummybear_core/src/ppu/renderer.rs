mod palette;
mod tile_cache;

use crate::ppu::{lcd_control::LCDControl, Vram};

use palette::Palette;
use tile_cache::{cached_tile::TILE_SIZE, TileCache};

pub const SCREEN_WIDTH: usize = 160;
pub const SCREEN_HEIGHT: usize = 144;

pub type Framebuffer = [[u8; SCREEN_WIDTH]; SCREEN_HEIGHT];

pub struct Renderer {
    pub framebuffer: Framebuffer,
    pub scy: u8,
    pub scx: u8,
    pub bgp: Palette,
    pub obp0: Palette,
    pub obp1: Palette,
    pub tile_cache: TileCache,
}

impl Renderer {
    pub fn render_scanline(&mut self, ly: u8, lcdc: &mut LCDControl, vram: &Vram) {
        self.clear_scanline(ly);

        if lcdc.background_display {
            self.render_background(ly, lcdc, vram);
        }
    }

    fn clear_scanline(&mut self, ly: u8) {
        let ly = ly as usize;
        for lx in 0..SCREEN_WIDTH {
            self.framebuffer[ly][lx] = 0;
        }
    }

    fn render_background(&mut self, ly: u8, lcdc: &mut LCDControl, vram: &Vram) {
        let ly = ly as usize;
        let tilemap_index = lcdc.background_tilemap as u8;
        let use_signed_index = lcdc.tile_data_select.is_signed_address();

        let (tile_row, tile_y) = Self::tile_location_and_offset(ly, self.scy);
        for lx in 0..SCREEN_WIDTH {
            let (tile_col, tile_x) = Self::tile_location_and_offset(lx, self.scx);

            let tile_index =
                vram.get_tile_index_from_map(tilemap_index, tile_row, tile_col, use_signed_index);

            let cached_tile = self.tile_cache.get_or_cache_tile(vram, tile_index as usize);
            let pixel = cached_tile[tile_y][tile_x];

            let color_index = self.bgp.apply_color(pixel);

            self.framebuffer[ly][lx] = color_index;
        }
    }

    fn tile_location_and_offset(position: usize, scroll: u8) -> (usize, usize) {
        let coord = (position as u8).wrapping_add(scroll) as usize;

        let tile_coord = coord / TILE_SIZE;
        let offset = coord % TILE_SIZE;

        (tile_coord, offset)
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self {
            framebuffer: [[0; SCREEN_WIDTH]; SCREEN_HEIGHT],
            scy: 0,
            scx: 0,
            bgp: Palette::new(0b11111100),
            obp0: Palette::new(0b11111111),
            obp1: Palette::new(0b11111111),
            tile_cache: TileCache::default(),
        }
    }
}
