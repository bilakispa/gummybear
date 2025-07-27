#[repr(u8)]
#[derive(Clone, Copy)]
pub enum PPUMode {
    HBlank = 0,
    VBlank = 1,
    OAMSearch = 2,
    PixelDrawing = 3,
}
