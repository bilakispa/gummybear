mod lcd_control;
mod lcd_status;
pub mod renderer;
mod vram;

use crate::interrupts::{interrupt_source::InterruptSource, Interrupts};

use lcd_control::LCDControl;
use lcd_status::{
    ppu_mode::{PPUMode, DRAWING_CYCLES, HBLANK_CYCLES, OAM_CYCLES, VBLANK_CYCLES},
    LCDStatus,
};
use renderer::{Renderer, SCREEN_HEIGHT};
pub use vram::{Vram, VRAM_END, VRAM_START};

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
pub const OBP0_ADDRESS: usize = 0xFF48;
pub const OBP1_ADDRESS: usize = 0xFF49;

const TOTAL_SCANLINES: u8 = 154;

pub struct Ppu {
    clock: u16,
    pub renderer: Renderer,
    pub vram: Vram,
    pub oam: [u8; OAM_SIZE],
    pub lcdc: LCDControl,
    pub stat: LCDStatus,
    pub ly: u8,
    pub lyc: u8,
}

impl Ppu {
    pub fn step(&mut self, cpu_cycles: u16, interrupts: &mut Interrupts) {
        if !self.lcdc.lcd_enabled {
            return;
        }

        self.clock += cpu_cycles;

        while self.clock > 0 {
            let event_occurred = match self.stat.ppu_mode {
                PPUMode::HBlank => {
                    self.handle_event(HBLANK_CYCLES, |ppu| ppu.handle_h_blank(interrupts))
                }
                PPUMode::VBlank => {
                    self.handle_event(VBLANK_CYCLES, |ppu| ppu.handle_v_blank(interrupts))
                }
                PPUMode::OAMSearch => self.handle_event(OAM_CYCLES, |ppu| ppu.handle_oam_search()),
                PPUMode::Drawing => {
                    self.handle_event(DRAWING_CYCLES, |ppu| ppu.handle_drawing(interrupts))
                }
            };

            if !event_occurred {
                break;
            }
        }
    }

    fn handle_event(&mut self, required_cycles: u16, handler: impl FnOnce(&mut Self)) -> bool {
        if self.clock < required_cycles {
            return false;
        }

        self.clock -= required_cycles;
        handler(self);
        true
    }

    fn handle_h_blank(&mut self, interrupts: &mut Interrupts) {
        self.ly += 1;
        self.stat.update_coincidence(self.ly, self.lyc);

        if self.ly == SCREEN_HEIGHT as u8 {
            self.stat.ppu_mode = PPUMode::VBlank;

            interrupts.request(InterruptSource::VBlank);
        } else {
            self.stat.ppu_mode = PPUMode::OAMSearch;
        }

        if self.stat.should_trigger_interrupt() {
            interrupts.request(InterruptSource::LCDStat);
        }
    }

    fn handle_v_blank(&mut self, interrupts: &mut Interrupts) {
        self.ly += 1;
        self.stat.update_coincidence(self.ly, self.lyc);

        if self.ly >= TOTAL_SCANLINES {
            self.ly = 0;
            self.stat.ppu_mode = PPUMode::OAMSearch;
        }

        if self.stat.should_trigger_interrupt() {
            interrupts.request(InterruptSource::LCDStat);
        }
    }

    fn handle_oam_search(&mut self) {
        self.stat.ppu_mode = PPUMode::Drawing;
    }

    fn handle_drawing(&mut self, interrupts: &mut Interrupts) {
        self.stat.update_coincidence(self.ly, self.lyc);

        self.stat.ppu_mode = PPUMode::HBlank;

        if self.stat.should_trigger_interrupt() {
            interrupts.request(InterruptSource::LCDStat);
        }

        self.renderer
            .render_scanline(self.ly, &mut self.lcdc, &self.vram);
    }
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            clock: 0,
            renderer: Renderer::default(),
            vram: Vram::default(),
            oam: [0; OAM_SIZE],
            lcdc: LCDControl::default(),
            stat: LCDStatus::default(),
            ly: 0,
            lyc: 0,
        }
    }
}
