use crate::UNUSED_BYTE;

pub struct RomOnly {
    rom: Vec<u8>,
}

impl RomOnly {
    pub fn new(rom: Vec<u8>) -> Self {
        Self { rom }
    }

    pub fn read_byte(&self, address: usize) -> u8 {
        self.rom.get(address).copied().unwrap_or(UNUSED_BYTE)
    }

    pub fn write_byte(&mut self, _address: usize, _value: u8) {
        // Ignore writes
    }
}
