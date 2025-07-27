#[derive(Clone, Copy)]
#[repr(u8)]
pub enum InterruptSource {
    VBlank,
    LCDStat,
    Timer,
    Serial,
    Joypad,
}

impl InterruptSource {
    pub fn address(self) -> u16 {
        match self {
            InterruptSource::VBlank => 0x40,
            InterruptSource::LCDStat => 0x48,
            InterruptSource::Timer => 0x50,
            InterruptSource::Serial => 0x58,
            InterruptSource::Joypad => 0x60,
        }
    }

    pub fn all() -> [InterruptSource; 5] {
        [
            InterruptSource::VBlank,
            InterruptSource::LCDStat,
            InterruptSource::Timer,
            InterruptSource::Serial,
            InterruptSource::Joypad,
        ]
    }
}
