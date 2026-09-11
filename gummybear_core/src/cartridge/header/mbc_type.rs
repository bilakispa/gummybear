#[derive(Debug)]
pub enum MbcType {
    RomOnly,
    Mbc1,
    Mbc1Ram,
    Unsupported(u8),
}

impl From<u8> for MbcType {
    fn from(value: u8) -> Self {
        match value {
            0x00 => MbcType::RomOnly,
            0x01 => MbcType::Mbc1,
            0x02 => MbcType::Mbc1Ram,
            other => MbcType::Unsupported(other),
        }
    }
}
