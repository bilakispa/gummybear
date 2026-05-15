use super::interrupt_source::InterruptSource;

#[derive(Default)]
pub struct InterruptQueue {
    mask: u8,
}

impl InterruptQueue {
    pub fn raise(&mut self, source: InterruptSource) {
        self.mask |= 1 << (source as u8);
    }

    pub fn flush(&mut self) -> u8 {
        let value = self.mask;
        self.mask = 0;
        value
    }
}
