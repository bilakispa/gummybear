mod palette;
mod tile_cache;

use crate::ppu::{
    lcd_control::LCDControl,
    oam::{Oam, OBJECT_X_MIN_OFFSET, OBJECT_Y_MIN_OFFSET},
    Vram,
};
use palette::Palette;
use tile_cache::{Tile, TileCache};

pub use palette::COLOR_MASK;
pub use tile_cache::TILE_SIZE;

pub const SCREEN_WIDTH: usize = 160;
pub const SCREEN_HEIGHT: usize = 144;

pub type Framebuffer = [[u8; SCREEN_WIDTH]; SCREEN_HEIGHT];

const WINDOW_X_OFFSET: u8 = 7;

pub struct Renderer {
    pub framebuffer: Box<Framebuffer>,
    pub scy: u8,
    pub scx: u8,
    pub wy: u8,
    pub wx: u8,
    pub window_line: u8,
    pub bgp: Palette,
    pub obp0: Palette,
    pub obp1: Palette,
    pub tile_cache: TileCache,
}

impl Default for Renderer {
    fn default() -> Self {
        Self {
            framebuffer: Box::new([[0; SCREEN_WIDTH]; SCREEN_HEIGHT]),
            scy: 0,
            scx: 0,
            wy: 0,
            wx: 0,
            window_line: 0,
            bgp: Palette::new(0b11111100),
            obp0: Palette::new(0b11111111),
            obp1: Palette::new(0b11111111),
            tile_cache: TileCache::default(),
        }
    }
}

impl Renderer {
    pub fn render_scanline(&mut self, ly: u8, lcdc: &mut LCDControl, vram: &Vram, oam: &Oam) {
        self.clear_scanline(ly);

        if lcdc.background_display {
            let is_window_active = lcdc.window_enabled && ly >= self.wy;
            let scx_end = if is_window_active {
                std::cmp::min(
                    self.wx.saturating_sub(WINDOW_X_OFFSET) as usize,
                    SCREEN_WIDTH,
                )
            } else {
                SCREEN_WIDTH
            };

            let lx = self.render_background(ly, scx_end, lcdc, vram);

            if lx < SCREEN_WIDTH {
                self.render_window(ly, lx, vram, lcdc);

                self.window_line = self.window_line.wrapping_add(1);
            }
        } else {
            let ly = ly as usize;
            let blank_color = self.bgp.apply_color(0);
            for lx in 0..SCREEN_WIDTH {
                self.framebuffer[ly][lx] = blank_color;
            }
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

    fn render_background(
        &mut self,
        ly: u8,
        scx_end: usize,
        lcdc: &mut LCDControl,
        vram: &Vram,
    ) -> usize {
        let ly = ly as usize;
        let tilemap_index = lcdc.background_tilemap as u8;
        let use_signed_index = lcdc.tile_data_select.is_signed_address();

        let (tile_row, tile_y) = Self::tile_location_and_offset(ly, self.scy);

        let mut lx = 0;
        while lx < scx_end {
            let (tile_col, tile_x) = Self::tile_location_and_offset(lx, self.scx);

            let cached_tile =
                self.get_cached_tile(vram, tilemap_index, tile_row, tile_col, use_signed_index);
            let cached_tile_row = cached_tile[tile_y];

            let pixels_drawn = self.draw_tile_span(&cached_tile_row, tile_x, lx, ly, scx_end);

            lx += pixels_drawn;
        }

        lx
    }

    fn render_window(&mut self, ly: u8, mut lx: usize, vram: &Vram, lcdc: &mut LCDControl) {
        let ly = ly as usize;
        let tilemap_index = lcdc.window_tilemap as u8;
        let use_signed_index = lcdc.tile_data_select.is_signed_address();

        let (tile_row, tile_y) = Self::tile_location_and_offset(self.window_line as usize, 0);
        let wx_start = self.wx.saturating_sub(WINDOW_X_OFFSET) as usize;

        while lx < SCREEN_WIDTH {
            let wx_offset = lx.saturating_sub(wx_start);
            let (tile_col, tile_x) = Self::tile_location_and_offset(wx_offset, 0);

            let cached_tile =
                self.get_cached_tile(vram, tilemap_index, tile_row, tile_col, use_signed_index);
            let cached_tile_row = cached_tile[tile_y];

            let pixels_drawn = self.draw_tile_span(&cached_tile_row, tile_x, lx, ly, SCREEN_WIDTH);

            lx += pixels_drawn;
        }
    }

    fn render_objects(&mut self, ly: u8, lcdc: &mut LCDControl, vram: &Vram, oam: &Oam) {
        let pixel_y = ly as usize;

        let mut pixel_occupied = [false; SCREEN_WIDTH];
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
            let obj_x_start = (object.x as i16) - (OBJECT_X_MIN_OFFSET as i16);

            for col_in_tile in 0..TILE_SIZE {
                let pixel_x_signed = obj_x_start + col_in_tile as i16;

                if pixel_x_signed < 0 || pixel_x_signed >= SCREEN_WIDTH as i16 {
                    continue;
                }

                let pixel_x = pixel_x_signed as usize;

                if pixel_occupied[pixel_x] {
                    continue;
                }

                let col_index = if attributes.x_flip {
                    7 - col_in_tile
                } else {
                    col_in_tile
                };

                let pixel_color = row_data[col_index];

                if pixel_color == 0 {
                    continue;
                }

                let blank_color = self.bgp.apply_color(0);
                let current_bg_color = self.framebuffer[pixel_y][pixel_x];
                if attributes.bg_priority && current_bg_color != blank_color {
                    pixel_occupied[pixel_x] = true;
                    continue;
                }

                let palette = if attributes.dmg_palette {
                    self.obp1
                } else {
                    self.obp0
                };

                let color_index = palette.apply_color(pixel_color);
                self.framebuffer[pixel_y][pixel_x] = color_index;

                pixel_occupied[pixel_x] = true;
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
        lx_end: usize,
    ) -> usize {
        let pixels_left_in_tile = TILE_SIZE - tile_x_start;
        let drawn_pixels = std::cmp::min(pixels_left_in_tile, lx_end - lx);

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
