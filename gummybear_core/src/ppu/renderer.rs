use crate::ppu::{lcd_control::LCDControl, VRAM_START};

pub const SCREEN_WIDTH: usize = 160;
pub const SCREEN_HEIGHT: usize = 144;

const TILE_SIZE: u8 = 8;
const BYTES_PER_TILE: usize = 16;

const TILE_MAP_WIDTH: u16 = 32;
const TILE_INDEX_SIGNED_OFFSET: i16 = 128;

pub type Framebuffer = [[u8; SCREEN_WIDTH]; SCREEN_HEIGHT];

pub struct Renderer {
    pub framebuffer: Framebuffer,
    pub scy: u8,
    pub scx: u8,
    pub bgp: u8,
}

impl Renderer {
    pub fn render_scanline(&mut self, lcdc: &mut LCDControl, vram: &[u8], ly: u8) {
        if !lcdc.background_display {
            return;
        }

        let ly = ly as usize;
        let tilemap_base = u16::from(lcdc.background_tilemap) - VRAM_START as u16;
        let use_signed_index = lcdc.tile_data_select.is_signed_address();

        let (tile_row, line) = Self::tile_location_and_offset(ly, self.scy);
        for screen_x in 0..SCREEN_WIDTH {
            let (tile_col, pixel) = Self::tile_location_and_offset(screen_x, self.scx);

            let raw_index = Self::fetch_tile_index(vram, tilemap_base, tile_row, tile_col);
            let tile_index = Self::adjust_tile_index(raw_index, use_signed_index);

            let (byte1, byte2) = Self::fetch_tile_line(vram, tile_index, line);
            let pixel_value = Self::extract_pixel_value(byte1, byte2, pixel);

            let color_index = self.apply_bg_pallete(pixel_value);

            self.framebuffer[ly][screen_x] = color_index;
        }
    }

    fn tile_location_and_offset(position: usize, scroll: u8) -> (u16, u8) {
        let coord = (position as u8).wrapping_add(scroll);

        let tile_coord = (coord / TILE_SIZE) as u16;
        let offset = coord % TILE_SIZE;

        (tile_coord, offset)
    }

    fn fetch_tile_index(vram: &[u8], base: u16, row: u16, col: u16) -> u8 {
        let address = base + (row * TILE_MAP_WIDTH + col);

        vram[address as usize]
    }

    fn adjust_tile_index(tile_index: u8, use_signed_index: bool) -> i16 {
        if use_signed_index {
            tile_index as i8 as i16 + TILE_INDEX_SIGNED_OFFSET
        } else {
            tile_index as i16
        }
    }

    fn fetch_tile_line(vram: &[u8], tile_index: i16, line: u8) -> (u8, u8) {
        let line = line as usize;
        let tile_address = (tile_index as usize) * BYTES_PER_TILE;

        let byte1 = vram[tile_address + line * 2];
        let byte2 = vram[tile_address + line * 2 + 1];

        (byte1, byte2)
    }

    fn extract_pixel_value(byte1: u8, byte2: u8, pixel: u8) -> u8 {
        let bit = 7 - pixel;
        let low = (byte1 >> bit) & 1;
        let high = (byte2 >> bit) & 1;

        (high << 1) | low
    }

    fn apply_bg_pallete(&self, pixel_value: u8) -> u8 {
        let shift = pixel_value * 2;
        (self.bgp >> shift) & 0b11
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self {
            framebuffer: [[0; SCREEN_WIDTH]; SCREEN_HEIGHT],
            scy: 0,
            scx: 0,
            bgp: 0b11111100,
        }
    }
}
