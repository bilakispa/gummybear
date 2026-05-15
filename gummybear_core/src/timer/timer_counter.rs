#[derive(Default)]
pub struct TimerCounter {
    pub tima: u8,
    pub tma: u8,
}

impl TimerCounter {
    pub fn increment(&mut self) -> bool {
        let (new_tima, overflow) = self.tima.overflowing_add(1);

        self.tima = if overflow { self.tma } else { new_tima };

        overflow
    }
}
