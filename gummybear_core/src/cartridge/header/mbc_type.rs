#[derive(Debug)]
pub enum MbcType {
    RomOnly,
    Mbc1,
    Mbc1Ram,
    Mbc1RamBattery,
    Mbc3TimerBattery,
    Mbc3TimerRamBattery,
    Mbc3,
    Mbc3Ram,
    Mbc3RamBattery,
    Mbc5,
    Mbc5Ram,
    Mbc5RamBattery,
    Mbc5Rumble,
    Mbc5RumbleRam,
    Mbc5RumbleRamBattery,
    Unsupported(u8),
}

impl From<u8> for MbcType {
    fn from(value: u8) -> Self {
        match value {
            0x00 => MbcType::RomOnly,
            0x01 => MbcType::Mbc1,
            0x02 => MbcType::Mbc1Ram,
            0x03 => MbcType::Mbc1RamBattery,
            0x0F => MbcType::Mbc3TimerBattery,
            0x10 => MbcType::Mbc3TimerRamBattery,
            0x11 => MbcType::Mbc3,
            0x12 => MbcType::Mbc3Ram,
            0x13 => MbcType::Mbc3RamBattery,
            0x19 => MbcType::Mbc5,
            0x1A => MbcType::Mbc5Ram,
            0x1B => MbcType::Mbc5RamBattery,
            0x1C => MbcType::Mbc5Rumble,
            0x1D => MbcType::Mbc5RumbleRam,
            0x1E => MbcType::Mbc5RumbleRamBattery,
            other => MbcType::Unsupported(other),
        }
    }
}
