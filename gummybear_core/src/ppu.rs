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

pub use oam::{Oam, OAM_ADDR_END, OAM_ADDR_START};
pub use vram::{
    Vram, MAP_SIZE as TILE_MAP_SIZE, MAP_WIDTH as TILE_MAP_WIDTH, VRAM_ADDR_END, VRAM_ADDR_START,
};

const LCDC_ADDR: usize = 0xFF40;
const STAT_ADDR: usize = 0xFF41;
const SCY_ADDR: usize = 0xFF42;
const SCX_ADDR: usize = 0xFF43;
const LY_ADDR: usize = 0xFF44;
const LYC_ADDR: usize = 0xFF45;
// 0xFF46 is DMA_ADDR at Dma
const BGP_ADDR: usize = 0xFF47;
const OBP0_ADDR: usize = 0xFF48;
const OBP1_ADDR: usize = 0xFF49;
const WY_ADDR: usize = 0xFF4A;
const WX_ADDR: usize = 0xFF4B;
const UNMAPPED_IO_ADDR_START: usize = 0xFF4C;
const UNMAPPED_IO_ADDR_END: usize = 0xFF7F;

pub const PPU_IO_ADDR_START: usize = LCDC_ADDR;
pub const PPU_IO_ADDR_END: usize = UNMAPPED_IO_ADDR_END;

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
    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            VRAM_ADDR_START..=VRAM_ADDR_END => self.vram.read_byte(address),
            OAM_ADDR_START..=OAM_ADDR_END => self.oam.read_byte(address),
            PPU_IO_ADDR_START..=PPU_IO_ADDR_END => self.read_io(address),
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            VRAM_ADDR_START..=VRAM_ADDR_END => {
                self.vram.write_byte(address, value);
                self.renderer.tile_cache.invalidate_tile(address);
            }
            OAM_ADDR_START..=OAM_ADDR_END => self.oam.write_byte(address, value),
            PPU_IO_ADDR_START..=PPU_IO_ADDR_END => self.write_io(address, value),
            _ => warn!(
                "Cannot write to address: 0x{:04x} value: 0x{:x}",
                address, value
            ),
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

    pub fn skip_boot_sequence(&mut self) {
        self.clock = 0;
        self.lcdc = 0x91.into();
        self.stat.write_byte(0x85);
        self.renderer.scy = 0x00;
        self.renderer.scx = 0x00;
        self.ly = 0x00;
        self.lyc = 0x00;
        self.renderer.bgp = 0xFC.into();
        self.renderer.obp0 = 0xFF.into();
        self.renderer.obp1 = 0xFF.into();
        self.renderer.wy = 0x00;
        self.renderer.wx = 0x00;
    }

    pub fn background_tile_map(&self) -> &[u8] {
        let index = self.lcdc.background_tilemap as u8;
        self.vram.tile_map(index)
    }

    fn read_io(&self, address: usize) -> u8 {
        match address {
            LCDC_ADDR => self.lcdc.into(),
            STAT_ADDR => self.stat.into(),
            SCY_ADDR => self.renderer.scy,
            SCX_ADDR => self.renderer.scx,
            LY_ADDR => self.ly,
            LYC_ADDR => self.lyc,
            BGP_ADDR => self.renderer.bgp.into(),
            OBP0_ADDR => self.renderer.obp0.into(),
            OBP1_ADDR => self.renderer.obp1.into(),
            WY_ADDR => self.renderer.wy,
            WX_ADDR => self.renderer.wx,
            UNMAPPED_IO_ADDR_START..=UNMAPPED_IO_ADDR_END => UNUSED_BYTE,
            _ => {
                warn!("Cannot read from address: 0x{:04x}", address);
                UNUSED_BYTE
            }
        }
    }

    fn write_io(&mut self, address: usize, value: u8) {
        match address {
            LCDC_ADDR => {
                let previous_lcdc = self.lcdc;
                self.lcdc = value.into();

                if previous_lcdc.lcd_enabled && !self.lcdc.lcd_enabled {
                    self.reset();
                }
            }
            STAT_ADDR => self.stat.write_byte(value),
            SCY_ADDR => self.renderer.scy = value,
            SCX_ADDR => self.renderer.scx = value,
            LY_ADDR => {
                trace!(
                    "Attempted to write to read-only LY register, value: 0x{:x}",
                    value
                );
            }
            LYC_ADDR => {
                self.lyc = value;

                self.stat.update_coincidence(self.ly, self.lyc);
                if self.stat.should_trigger_interrupt() {
                    self.interrupt_queue.raise(InterruptSource::LCDStat);
                }
            }
            BGP_ADDR => self.renderer.bgp = value.into(),
            OBP0_ADDR => self.renderer.obp0 = value.into(),
            OBP1_ADDR => self.renderer.obp1 = value.into(),
            WY_ADDR => self.renderer.wy = value,
            WX_ADDR => self.renderer.wx = value,
            UNMAPPED_IO_ADDR_START..=UNMAPPED_IO_ADDR_END => {}
            _ => {
                warn!(
                    "Cannot write to address: 0x{:04x} value: 0x{:x}",
                    address, value
                );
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
