#[repr(u8)]
#[derive(Clone, Copy, Default)]
pub enum OutputLevel {
    #[default]
    Mute = 0,
    Full = 1,
    Half = 2,
    Quarter = 3,
}

impl From<u8> for OutputLevel {
    fn from(value: u8) -> Self {
        match value {
            0 => OutputLevel::Mute,
            1 => OutputLevel::Full,
            2 => OutputLevel::Half,
            3 => OutputLevel::Quarter,
            _ => unreachable!(),
        }
    }
}
