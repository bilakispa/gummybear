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

impl LCDStatus {
    pub fn new() -> Self {
        Self {
            ppu_mode: PPUMode::HBlank,
            coincidence_flag: false,
            h_blank_select: false,
            v_blank_select: false,
            oam_search_select: false,
            coincidence_select: false,
        }
    }

    pub fn write(&mut self, value: u8) {
        self.h_blank_select = (value & 0x08) != 0;
        self.v_blank_select = (value & 0x10) != 0;
        self.oam_search_select = (value & 0x20) != 0;
        self.coincidence_select = (value & 0x40) != 0;
    }

    pub fn check_coincidence(&mut self, ly: u8, lyc: u8) -> bool {
        self.coincidence_flag = ly == lyc;
        self.coincidence_flag && self.coincidence_select
    }
}

impl Default for LCDStatus {
    fn default() -> Self {
        Self::new()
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
    }
}
