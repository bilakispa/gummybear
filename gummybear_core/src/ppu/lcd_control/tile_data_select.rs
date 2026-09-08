#[repr(u8)]
#[derive(Clone, Copy)]
pub enum TileDataSelect {
    _8800 = 0,
    _8000 = 1,
}

impl From<bool> for TileDataSelect {
    fn from(value: bool) -> Self {
        match value {
            false => TileDataSelect::_8800,
            true => TileDataSelect::_8000,
        }
    }
}

impl TileDataSelect {
    pub fn is_signed_address(&self) -> bool {
        matches!(self, TileDataSelect::_8800)
    }
}
