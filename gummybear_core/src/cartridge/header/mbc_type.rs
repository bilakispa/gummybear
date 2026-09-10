#[derive(Debug)]
pub enum MbcType {
    RomOnly,
    Unsupported(u8),
}

impl From<u8> for MbcType {
    fn from(value: u8) -> Self {
        match value {
            0x00 => MbcType::RomOnly,
            other => MbcType::Unsupported(other),
        }
    }
}
