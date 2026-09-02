use super::super::WAVE_RAM_SIZE;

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

    pub fn sample(&self, index: usize) -> u8 {
        let byte_index = index / 2;
        let byte = self.ram[byte_index];

        let is_high_nibble = index % 2 == 0;
        if is_high_nibble {
            (byte >> HIGH_NIBBLE_SHIFT) & LOW_NIBBLE_MASK
        } else {
            byte & LOW_NIBBLE_MASK
        }
    }
}
