#[derive(Debug)]
pub enum MbcType {
    RomOnly,
    Mbc1,
    Unsupported(u8),
}

impl From<u8> for MbcType {
    fn from(value: u8) -> Self {
        match value {
            0x00 => MbcType::RomOnly,
            0x01 => MbcType::Mbc1,
            other => MbcType::Unsupported(other),
        }
    }
}
