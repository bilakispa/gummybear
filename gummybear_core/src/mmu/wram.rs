pub const WRAM_START: usize = 0xC000;
pub const WRAM_END: usize = 0xDFFF;
pub const ECHO_RAM_START: usize = 0xE000;
pub const ECHO_RAM_END: usize = 0xFDFF;

const WRAM_MASK: usize = WRAM_END - WRAM_START;
const WRAM_SIZE: usize = WRAM_MASK + 1;

pub struct Wram {
    data: [u8; WRAM_SIZE],
}

impl Default for Wram {
    fn default() -> Self {
        Self {
            data: [0; WRAM_SIZE],
        }
    }
}

impl Wram {
    pub fn read_byte(&self, address: usize) -> u8 {
        self.data[self.normalize(address)]
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        self.data[self.normalize(address)] = value;
    }

    #[inline]
    fn normalize(&self, address: usize) -> usize {
        address & WRAM_MASK
    }
}
