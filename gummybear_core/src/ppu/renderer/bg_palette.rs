#[derive(Clone, Copy)]
pub struct BGPalette {
    bgp: u8,
}

impl Default for BGPalette {
    fn default() -> Self {
        Self { bgp: 0b11111100 }
    }
}

impl From<u8> for BGPalette {
    fn from(value: u8) -> Self {
        Self { bgp: value }
    }
}

impl From<BGPalette> for u8 {
    fn from(value: BGPalette) -> Self {
        value.bgp
    }
}

impl BGPalette {
    pub fn apply_palette(&self, pixel_value: u8) -> u8 {
        let shift = pixel_value * 2;
        (self.bgp >> shift) & 0b11
    }
}
