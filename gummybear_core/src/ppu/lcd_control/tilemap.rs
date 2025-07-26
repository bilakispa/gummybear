#[repr(u8)]
#[derive(Clone, Copy)]
pub enum Tilemap {
    _9800 = 0,
    _9C00 = 1,
}

impl From<bool> for Tilemap {
    fn from(value: bool) -> Self {
        match value {
            false => Tilemap::_9800,
            true => Tilemap::_9C00,
        }
    }
}
