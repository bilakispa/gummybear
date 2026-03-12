pub const APU_START_ADDRESS: usize = 0xFF10;
pub const APU_END_ADDRESS: usize = 0xFF3F;

#[derive(Default)]
pub struct Apu {}

impl Apu {
    pub fn read_byte(&self, address: usize) -> u8 {
        0xFF
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {}

    pub fn step(&mut self, cpu_cycles: u16) {}
}
