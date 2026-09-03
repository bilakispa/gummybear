#[repr(u8)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum SweepDirection {
    #[default]
    Increase = 0,
    Decrease = 1,
}

impl From<bool> for SweepDirection {
    fn from(value: bool) -> Self {
        match value {
            false => SweepDirection::Increase,
            true => SweepDirection::Decrease,
        }
    }
}
