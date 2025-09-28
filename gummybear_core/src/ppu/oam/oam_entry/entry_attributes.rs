#[derive(Default, Clone, Copy)]
pub struct EntryAttributes {
    pub bg_priority: bool,
    pub y_flip: bool,
    pub x_flip: bool,
    pub dmg_palette: bool,
}

impl From<u8> for EntryAttributes {
    fn from(attributes_byte: u8) -> Self {
        Self {
            bg_priority: (attributes_byte & 0x80) != 0,
            y_flip: (attributes_byte & 0x40) != 0,
            x_flip: (attributes_byte & 0x20) != 0,
            dmg_palette: (attributes_byte & 0x10) != 0,
        }
    }
}

impl From<EntryAttributes> for u8 {
    fn from(attributes: EntryAttributes) -> Self {
        (attributes.bg_priority as u8) << 7
            | (attributes.y_flip as u8) << 6
            | (attributes.x_flip as u8) << 5
            | (attributes.dmg_palette as u8) << 4
    }
}
