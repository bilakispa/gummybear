use crate::interrupts::{interrupt_source::InterruptSource, Interrupts};

#[derive(Default)]
pub struct TimerCounter {
    pub tima: u8,
    pub tma: u8,
}

impl TimerCounter {
    pub fn increment(&mut self, interrupts: &mut Interrupts) {
        let (new_tima, overflow) = self.tima.overflowing_add(1);
        self.tima = new_tima;

        if overflow {
            interrupts.request(InterruptSource::Timer);

            self.tima = self.tma;
        }
    }
}
