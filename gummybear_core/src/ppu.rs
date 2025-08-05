mod lcd_control;
mod lcd_status;
pub mod renderer;

use lcd_control::LCDControl;
use lcd_status::{
    ppu_mode::{PPUMode, DRAWING_CYCLES, HBLANK_CYCLES, OAM_CYCLES, VBLANK_CYCLES},
    LCDStatus,
};

use renderer::{Renderer, SCREEN_HEIGHT};

use crate::interrupts::{interrupt_source::InterruptSource, Interrupts};

pub const VRAM_START: usize = 0x8000;
pub const VRAM_END: usize = 0x9FFF;
const VRAM_SIZE: usize = VRAM_END - VRAM_START + 1;

pub const OAM_START: usize = 0xFE00;
pub const OAM_END: usize = 0xFE9F;
pub const OAM_SIZE: usize = OAM_END - OAM_START + 1;

pub const LCDC_ADDRESS: usize = 0xFF40;
pub const STAT_ADDRESS: usize = 0xFF41;
pub const SCY_ADDRESS: usize = 0xFF42;
pub const SCX_ADDRESS: usize = 0xFF43;
pub const LY_ADDRESS: usize = 0xFF44;
pub const LYC_ADDRESS: usize = 0xFF45;
pub const BGP_ADDRESS: usize = 0xFF47;

const TOTAL_SCANLINES: u8 = 154;

pub struct Ppu {
    clock: u16,
    pub renderer: Renderer,
    pub vram: [u8; VRAM_SIZE],
    pub oam: [u8; OAM_SIZE],
    pub lcdc: LCDControl,
    pub stat: LCDStatus,
    pub ly: u8,
    pub lyc: u8,
}

impl Ppu {
    pub fn step(&mut self, interrupts: &mut Interrupts) {
        if !self.lcdc.lcd_enabled {
            return;
        }

        self.clock += 1;

        match self.stat.ppu_mode {
            PPUMode::HBlank if self.clock >= HBLANK_CYCLES => self.handle_h_blank(interrupts),
            PPUMode::VBlank if self.clock >= VBLANK_CYCLES => self.handle_v_blank(interrupts),
            PPUMode::OAMSearch if self.clock >= OAM_CYCLES => self.handle_oam_search(),
            PPUMode::Drawing if self.clock >= DRAWING_CYCLES => self.handle_drawing(),
            _ => {}
        }
    }

    fn handle_h_blank(&mut self, interrupts: &mut Interrupts) {
        self.clock = 0;

        self.ly += 1;
        if self.stat.check_coincidence(self.ly, self.lyc) {
            interrupts.request(InterruptSource::LCDStat);
        }

        if self.ly == SCREEN_HEIGHT as u8 {
            self.stat.ppu_mode = PPUMode::VBlank;

            interrupts.request(InterruptSource::VBlank);
        } else {
            self.stat.ppu_mode = PPUMode::OAMSearch;
        }
    }

    fn handle_v_blank(&mut self, interrupts: &mut Interrupts) {
        self.clock = 0;

        self.ly += 1;
        if self.stat.check_coincidence(self.ly, self.lyc) {
            interrupts.request(InterruptSource::LCDStat);
        }

        if self.ly >= TOTAL_SCANLINES {
            self.ly = 0;
            self.stat.ppu_mode = PPUMode::OAMSearch;
        }
    }

    fn handle_oam_search(&mut self) {
        self.clock = 0;
        self.stat.ppu_mode = PPUMode::Drawing;
    }

    fn handle_drawing(&mut self) {
        self.clock = 0;
        self.stat.ppu_mode = PPUMode::HBlank;

        self.renderer
            .render_scanline(&mut self.lcdc, &self.vram, self.ly);
    }
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            clock: 0,
            renderer: Renderer::default(),
            vram: [0; VRAM_SIZE],
            oam: [0; OAM_SIZE],
            lcdc: LCDControl::default(),
            stat: LCDStatus::default(),
            ly: 0,
            lyc: 0,
        }
    }
}
