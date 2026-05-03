pub const COLOR_MASK: u8 = 0b11;

#[derive(Clone, Copy)]
pub struct Palette {
    data: u8,
}

impl From<u8> for Palette {
    fn from(value: u8) -> Self {
        Self { data: value }
    }
}

impl From<Palette> for u8 {
    fn from(palette: Palette) -> Self {
        palette.data
    }
}

impl Palette {
    pub fn new(data: u8) -> Self {
        Self { data }
    }

    pub fn apply_color(&self, pixel_value: u8) -> u8 {
        let shift = pixel_value * 2;
        (self.data >> shift) & COLOR_MASK
    }
}
