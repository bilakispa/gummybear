use super::super::WAVE_RAM_SIZE;

const CORRUPTED_BYTES: usize = 4;
const HIGH_NIBBLE_SHIFT: u8 = 4;
const LOW_NIBBLE_MASK: u8 = 0x0F;

#[derive(Default)]
pub struct WaveRam {
    ram: [u8; WAVE_RAM_SIZE],
}

impl WaveRam {
    pub fn read_byte(&self, offset: usize) -> u8 {
        self.ram[offset]
    }

    pub fn write_byte(&mut self, offset: usize, value: u8) {
        self.ram[offset] = value;
    }

    pub fn corrupt(&mut self, byte_index: usize) {
        if byte_index < CORRUPTED_BYTES {
            self.ram[0] = self.ram[byte_index];
            return;
        }

        let block_start = byte_index - byte_index % CORRUPTED_BYTES;
        let block_end = block_start + CORRUPTED_BYTES;
        self.ram.copy_within(block_start..block_end, 0);
    }

    pub fn sample(&self, index: usize) -> u8 {
        let byte_index = index / 2;
        let byte = self.ram[byte_index];

        let is_high_nibble = index.is_multiple_of(2);
        if is_high_nibble {
            (byte >> HIGH_NIBBLE_SHIFT) & LOW_NIBBLE_MASK
        } else {
            byte & LOW_NIBBLE_MASK
        }
    }
}
