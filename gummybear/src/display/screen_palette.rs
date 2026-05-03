use gummybear_core::COLOR_MASK;

pub struct ScreenPalette {
    pub off_color: [u8; 3],
    pub colors: [[u8; 3]; 4],
}

impl ScreenPalette {
    pub fn new(off: u32, lightest: u32, light: u32, dark: u32, darkest: u32) -> Self {
        Self {
            off_color: Self::u32_to_rgb(off),
            colors: [
                Self::u32_to_rgb(lightest),
                Self::u32_to_rgb(light),
                Self::u32_to_rgb(dark),
                Self::u32_to_rgb(darkest),
            ],
        }
    }

    pub fn rgb(&self, color_index: u8) -> [u8; 3] {
        self.colors[(color_index & COLOR_MASK) as usize]
    }

    fn u32_to_rgb(color: u32) -> [u8; 3] {
        let bytes = color.to_be_bytes();
        [bytes[1], bytes[2], bytes[3]]
    }
}
