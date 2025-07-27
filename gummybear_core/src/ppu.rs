mod lcd_control;
mod lcd_status;

use lcd_control::LCDControl;
use lcd_status::LCDStatus;

pub const VRAM_START: usize = 0x8000;
pub const VRAM_END: usize = 0x9FFF;
const VRAM_SIZE: usize = VRAM_END - VRAM_START + 1;

pub const LCDC_ADDRESS: usize = 0xFF40;
pub const STAT_ADDRESS: usize = 0xFF41;

pub struct Ppu {
    clock: u16,
    pub vram: [u8; VRAM_SIZE],
    pub lcdc: LCDControl,
    pub stat: LCDStatus,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            clock: 0,
            vram: [0; VRAM_SIZE],
            lcdc: LCDControl::new(),
            stat: LCDStatus::new(),
        }
    }

    pub fn step(&mut self) {
        if !self.lcdc.lcd_enabled {
            return;
        }

        self.clock += 1;
    }
}
