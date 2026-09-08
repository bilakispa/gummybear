pub mod ppu_mode;

use ppu_mode::PPUMode;

#[derive(Clone, Copy)]
pub struct LCDStatus {
    pub ppu_mode: PPUMode,
    coincidence_flag: bool,
    h_blank_select: bool,
    v_blank_select: bool,
    oam_search_select: bool,
    coincidence_select: bool,
}

impl Default for LCDStatus {
    fn default() -> Self {
        Self {
            ppu_mode: PPUMode::OAMSearch,
            coincidence_flag: true,
            h_blank_select: false,
            v_blank_select: false,
            oam_search_select: false,
            coincidence_select: false,
        }
    }
}

impl From<LCDStatus> for u8 {
    fn from(status: LCDStatus) -> Self {
        status.ppu_mode as u8
            | (status.coincidence_flag as u8) << 2
            | (status.h_blank_select as u8) << 3
            | (status.v_blank_select as u8) << 4
            | (status.oam_search_select as u8) << 5
            | (status.coincidence_select as u8) << 6
            | 0x80
    }
}

impl LCDStatus {
    pub fn write_byte(&mut self, value: u8) {
        self.h_blank_select = (value & 0x08) != 0;
        self.v_blank_select = (value & 0x10) != 0;
        self.oam_search_select = (value & 0x20) != 0;
        self.coincidence_select = (value & 0x40) != 0;
    }

    pub fn update_coincidence(&mut self, ly: u8, lyc: u8) {
        self.coincidence_flag = ly == lyc;
    }

    pub fn should_trigger_interrupt(&self) -> bool {
        if self.coincidence_flag && self.coincidence_select {
            return true;
        }

        match self.ppu_mode {
            PPUMode::HBlank => self.h_blank_select,
            PPUMode::VBlank => self.v_blank_select,
            PPUMode::OAMSearch => self.oam_search_select,
            PPUMode::Drawing => false,
        }
    }
}
