mod lcd_control;
mod lcd_status;
mod oam;
pub mod renderer;
mod vram;

use log::{trace, warn};

use crate::{
    interrupts::{InterruptQueue, InterruptSource},
    UNUSED_BYTE,
};
use lcd_control::LCDControl;
use lcd_status::{
    ppu_mode::{PPUMode, DRAWING_CYCLES, HBLANK_CYCLES, OAM_CYCLES, VBLANK_CYCLES},
    LCDStatus,
};
use renderer::{Renderer, SCREEN_HEIGHT};

pub use oam::{Oam, OAM_END, OAM_START};
pub use vram::{Vram, VRAM_END, VRAM_START};

const LCDC_ADDRESS: usize = 0xFF40;
const STAT_ADDRESS: usize = 0xFF41;
const SCY_ADDRESS: usize = 0xFF42;
const SCX_ADDRESS: usize = 0xFF43;
const LY_ADDRESS: usize = 0xFF44;
const LYC_ADDRESS: usize = 0xFF45;
const BGP_ADDRESS: usize = 0xFF47;
const OBP0_ADDRESS: usize = 0xFF48;
const OBP1_ADDRESS: usize = 0xFF49;
const WY_ADDRESS: usize = 0xFF4A;
const WX_ADDRESS: usize = 0xFF4B;

pub const PPU_IO_START_ADDRESS: usize = LCDC_ADDRESS;
pub const PPU_IO_END_ADDRESS: usize = 0xFF4B; // TODO: move that to constant

const TOTAL_SCANLINES: u8 = 154;

#[derive(Default)]
pub struct Ppu {
    pub renderer: Renderer,
    pub interrupt_queue: InterruptQueue,
    pub lcdc: LCDControl,
    clock: u16,
    vram: Vram,
    oam: Oam,
    stat: LCDStatus,
    ly: u8,
    lyc: u8,
}

impl Ppu {
    pub fn read_vram(&self, address: usize) -> u8 {
        self.vram.read_byte(address - VRAM_START)
    }

    pub fn read_oam(&self, address: usize) -> u8 {
        self.oam.read_byte(address - OAM_START)
    }

    pub fn read_io(&self, address: usize) -> u8 {
        match address {
            LCDC_ADDRESS => self.lcdc.into(),
            STAT_ADDRESS => self.stat.into(),
            SCY_ADDRESS => self.renderer.scy,
            SCX_ADDRESS => self.renderer.scx,
            LY_ADDRESS => self.ly,
            LYC_ADDRESS => self.lyc,
            BGP_ADDRESS => self.renderer.bgp.into(),
            OBP0_ADDRESS => self.renderer.obp0.into(),
            OBP1_ADDRESS => self.renderer.obp1.into(),
            WY_ADDRESS => self.renderer.wy,
            WX_ADDRESS => self.renderer.wx,
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
        }
    }

    pub fn write_vram(&mut self, address: usize, value: u8) {
        let offset = address - VRAM_START;

        self.vram.write_byte(offset, value);
        self.renderer.tile_cache.invalidate_tile(offset);
    }

    pub fn write_oam(&mut self, address: usize, value: u8) {
        self.oam.write_byte(address - OAM_START, value);
    }

    pub fn write_io(&mut self, address: usize, value: u8) {
        match address {
            LCDC_ADDRESS => {
                let previous_lcdc = self.lcdc;
                self.lcdc = value.into();

                if previous_lcdc.lcd_enabled && !self.lcdc.lcd_enabled {
                    self.reset();
                }
            }
            STAT_ADDRESS => self.stat.write_byte(value),
            SCY_ADDRESS => self.renderer.scy = value,
            SCX_ADDRESS => self.renderer.scx = value,
            LY_ADDRESS => {
                trace!(
                    "Attempted to write to read-only LY register, value: 0x{:x}",
                    value
                );
            }
            LYC_ADDRESS => {
                self.lyc = value;

                self.stat.update_coincidence(self.ly, self.lyc);
                if self.stat.should_trigger_interrupt() {
                    self.interrupt_queue.raise(InterruptSource::LCDStat);
                }
            }
            BGP_ADDRESS => self.renderer.bgp = value.into(),
            OBP0_ADDRESS => self.renderer.obp0 = value.into(),
            OBP1_ADDRESS => self.renderer.obp1 = value.into(),
            WY_ADDRESS => self.renderer.wy = value,
            WX_ADDRESS => self.renderer.wx = value,
            _ => {
                warn!(
                    "Cannot write to address: 0x{:04x} value: 0x{:x}",
                    address, value
                );
            }
        }
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if !self.lcdc.lcd_enabled {
            return;
        }

        self.clock += cpu_cycles;

        while self.clock > 0 {
            let event_occurred = match self.stat.ppu_mode {
                PPUMode::HBlank => self.handle_event(HBLANK_CYCLES, |ppu| ppu.handle_h_blank()),
                PPUMode::VBlank => self.handle_event(VBLANK_CYCLES, |ppu| ppu.handle_v_blank()),
                PPUMode::OAMSearch => self.handle_event(OAM_CYCLES, |ppu| ppu.handle_oam_search()),
                PPUMode::Drawing => self.handle_event(DRAWING_CYCLES, |ppu| ppu.handle_drawing()),
            };

            if !event_occurred {
                break;
            }
        }
    }

    fn reset(&mut self) {
        self.clock = 0;
        self.ly = 0;
        self.stat.ppu_mode = PPUMode::HBlank;

        self.stat.update_coincidence(self.ly, self.lyc);
        if self.stat.should_trigger_interrupt() {
            self.interrupt_queue.raise(InterruptSource::LCDStat);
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

    fn handle_h_blank(&mut self) {
        self.ly += 1;
        self.stat.update_coincidence(self.ly, self.lyc);

        if self.ly == SCREEN_HEIGHT as u8 {
            self.stat.ppu_mode = PPUMode::VBlank;

            self.interrupt_queue.raise(InterruptSource::VBlank);
        } else {
            self.stat.ppu_mode = PPUMode::OAMSearch;
        }

        if self.stat.should_trigger_interrupt() {
            self.interrupt_queue.raise(InterruptSource::LCDStat);
        }
    }

    fn handle_v_blank(&mut self) {
        self.ly += 1;
        self.stat.update_coincidence(self.ly, self.lyc);

        if self.ly >= TOTAL_SCANLINES {
            self.ly = 0;
            self.renderer.window_line = 0;
            self.stat.ppu_mode = PPUMode::OAMSearch;
        }

        if self.stat.should_trigger_interrupt() {
            self.interrupt_queue.raise(InterruptSource::LCDStat);
        }
    }

    fn handle_oam_search(&mut self) {
        self.stat.ppu_mode = PPUMode::Drawing;
    }

    fn handle_drawing(&mut self) {
        self.stat.update_coincidence(self.ly, self.lyc);

        self.stat.ppu_mode = PPUMode::HBlank;

        if self.stat.should_trigger_interrupt() {
            self.interrupt_queue.raise(InterruptSource::LCDStat);
        }

        self.renderer
            .render_scanline(self.ly, &mut self.lcdc, &self.vram, &self.oam);
    }
}
