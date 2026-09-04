pub const HRAM_START: usize = 0xFF80;
pub const HRAM_END: usize = 0xFFFE;

const HRAM_MASK: usize = HRAM_END - HRAM_START;
const HRAM_SIZE: usize = HRAM_MASK + 1;

pub struct Hram {
    data: [u8; HRAM_SIZE],
}

impl Default for Hram {
    fn default() -> Self {
        Self {
            data: [0; HRAM_SIZE],
        }
    }
}

impl Hram {
    pub fn read_byte(&self, address: usize) -> u8 {
        self.data[self.normalize(address)]
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        self.data[self.normalize(address)] = value;
    }

    #[inline]
    fn normalize(&self, address: usize) -> usize {
        address & HRAM_MASK
    }
}
