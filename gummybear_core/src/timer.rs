mod divider;

use divider::Divider;

pub const DIV_ADDRESS: usize = 0xFF04;

#[derive(Default)]
pub struct Timer {
    pub divider: Divider,
}

impl Timer {
    pub fn step(&mut self, cpu_cycles: u16) {
        self.divider.step(cpu_cycles);
    }
}
