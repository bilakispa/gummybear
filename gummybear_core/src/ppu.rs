mod lcd_control;

use lcd_control::LCDControl;

pub const VRAM_START: usize = 0x8000;
pub const VRAM_END: usize = 0x9FFF;
const VRAM_SIZE: usize = VRAM_END - VRAM_START + 1;

pub const LCDC_ADDRESS: usize = 0xFF40;

pub struct Ppu {
    pub vram: [u8; VRAM_SIZE],
    pub lcdc: LCDControl,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            vram: [0; VRAM_SIZE],
            lcdc: LCDControl::new(),
        }
    }

    pub fn step(&mut self) {}
}
