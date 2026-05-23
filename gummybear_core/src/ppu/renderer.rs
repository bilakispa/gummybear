mod palette;
mod tile_cache;

use crate::ppu::oam::{Oam, OBJECT_X_MIN_OFFSET, OBJECT_Y_MIN_OFFSET};
use crate::ppu::{lcd_control::LCDControl, Vram};

use palette::Palette;
use tile_cache::TileCache;

pub use palette::COLOR_MASK;
pub use tile_cache::cached_tile::TILE_SIZE;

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
    pub fn render_scanline(&mut self, ly: u8, lcdc: &mut LCDControl, vram: &Vram, oam: &Oam) {
        self.clear_scanline(ly);

        if lcdc.background_display {
            self.render_background(ly, lcdc, vram);
        }

        if lcdc.obj_enabled {
            self.render_objects(ly, lcdc, vram, oam);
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
        let mut lx = 0;
        while lx < SCREEN_WIDTH {
            let (tile_col, tile_x) = Self::tile_location_and_offset(lx, self.scx);

            let cached_tile =
                self.get_cached_tile(vram, tilemap_index, tile_row, tile_col, use_signed_index);
            let cached_tile_row = cached_tile[tile_y];

            let pixels_drawn = self.draw_tile_span(&cached_tile_row, tile_x, lx, ly);

            lx += pixels_drawn;
        }
    }

    fn render_objects(&mut self, ly: u8, lcdc: &mut LCDControl, vram: &Vram, oam: &Oam) {
        let pixel_y = ly as usize;

        let visible_objects = oam.visible_entries(lcdc.obj_size, ly);
        for object in visible_objects.iter() {
            let attributes = object.attributes;

            let object_y_start = object.y.wrapping_sub(OBJECT_Y_MIN_OFFSET);
            let row_in_object = ly.saturating_sub(object_y_start);

            let tile_index = object.tile_index_for_row(lcdc.obj_size, row_in_object);
            let tile = self.tile_cache.get_or_cache_tile(vram, tile_index as usize);

            let row_in_tile = row_in_object % TILE_SIZE as u8;
            let row_index = if attributes.y_flip {
                7 - row_in_tile
            } else {
                row_in_tile
            };

            let row_data = tile[row_index as usize];
            for col_in_tile in 0..TILE_SIZE {
                let pixel_x = (object.x.wrapping_sub(OBJECT_X_MIN_OFFSET) as usize) + col_in_tile;

                if pixel_x >= SCREEN_WIDTH {
                    continue;
                }

                if attributes.bg_priority && self.framebuffer[pixel_y][pixel_x] != 0 {
                    continue;
                }

                let col_index = if attributes.x_flip {
                    7 - col_in_tile
                } else {
                    col_in_tile
                };

                let pixel_color = row_data[col_index];

                if pixel_color == 0 {
                    continue; // Transparent pixel
                }

                let palette = if attributes.dmg_palette {
                    self.obp1
                } else {
                    self.obp0
                };

                let color_index = palette.apply_color(pixel_color);

                self.framebuffer[pixel_y][pixel_x] = color_index;
            }
        }
    }

    fn get_cached_tile(
        &mut self,
        vram: &Vram,
        tilemap_index: u8,
        tile_row: usize,
        tile_col: usize,
        use_signed_index: bool,
    ) -> &Tile {
        let tile_index =
            vram.get_tile_index_from_map(tilemap_index, tile_row, tile_col, use_signed_index);
        self.tile_cache.get_or_cache_tile(vram, tile_index as usize)
    }

    fn draw_tile_span(
        &mut self,
        cached_tile_row: &[u8; TILE_SIZE],
        tile_x_start: usize,
        lx: usize,
        ly: usize,
    ) -> usize {
        let pixels_left_in_tile = TILE_SIZE - tile_x_start;
        let drawn_pixels = std::cmp::min(pixels_left_in_tile, SCREEN_WIDTH - lx);

        for i in 0..drawn_pixels {
            let pixel = cached_tile_row[tile_x_start + i];
            let color_index = self.bgp.apply_color(pixel);
            self.framebuffer[ly][lx + i] = color_index;
        }

        drawn_pixels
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
