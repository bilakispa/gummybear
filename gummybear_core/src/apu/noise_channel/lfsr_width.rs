#[derive(Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum LfsrWidth {
    #[default]
    Bit15 = 0,
    Bit7 = 1,
}

impl From<bool> for LfsrWidth {
    fn from(value: bool) -> Self {
        match value {
            false => LfsrWidth::Bit15,
            true => LfsrWidth::Bit7,
        }
    }
}
