pub const WRAM_ADDR_START: usize = 0xC000;
pub const WRAM_ADDR_END: usize = 0xDFFF;
const WRAM_MASK: usize = WRAM_ADDR_END - WRAM_ADDR_START;
const WRAM_SIZE: usize = WRAM_MASK + 1;

pub const ECHO_RAM_ADDR_START: usize = 0xE000;
pub const ECHO_RAM_ADDR_END: usize = 0xFDFF;

pub struct Wram {
    data: Box<[u8; WRAM_SIZE]>,
}

impl Default for Wram {
    fn default() -> Self {
        Self {
            data: Box::new([0; WRAM_SIZE]),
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
