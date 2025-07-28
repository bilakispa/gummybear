pub const OAM_CYCLES: u16 = 80;
pub const DRAWING_CYCLES: u16 = 172;
pub const HBLANK_CYCLES: u16 = 204;
pub const VBLANK_CYCLES: u16 = OAM_CYCLES + DRAWING_CYCLES + HBLANK_CYCLES;

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum PPUMode {
    HBlank = 0,
    VBlank = 1,
    OAMSearch = 2,
    Drawing = 3,
}
