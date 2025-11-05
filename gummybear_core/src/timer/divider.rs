#[derive(Default)]
pub struct Divider {
    pub clock: u16,
}

impl Divider {
    pub fn step(&mut self, cpu_cycles: u16) {
        self.clock = self.clock.wrapping_add(cpu_cycles);
    }

    pub fn read(&self) -> u8 {
        (self.clock >> 8) as u8
    }

    pub fn write(&mut self) {
        self.clock = 0;
    }
}
