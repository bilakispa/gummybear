#[repr(u8)]
#[derive(Clone, Copy)]
pub enum OBJSize {
    _8x8 = 0,
    _8x16 = 1,
}

impl From<bool> for OBJSize {
    fn from(value: bool) -> Self {
        match value {
            false => OBJSize::_8x8,
            true => OBJSize::_8x16,
        }
    }
}
