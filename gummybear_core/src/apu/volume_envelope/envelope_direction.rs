#[repr(u8)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum EnvelopeDirection {
    #[default]
    Decrease = 0,
    Increase = 1,
}

impl From<bool> for EnvelopeDirection {
    fn from(value: bool) -> Self {
        match value {
            false => EnvelopeDirection::Decrease,
            true => EnvelopeDirection::Increase,
        }
    }
}
