use crate::cpu::CPU_CLOCK_SPEED;

const CYCLES_PER_SECOND: u64 = CPU_CLOCK_SPEED as u64;

#[derive(Default)]
pub struct Counter {
    elapsed_seconds: u64,
    sub_second_cycles: u64,
}

impl Counter {
    pub fn step(&mut self, cpu_cycles: u16) {
        self.sub_second_cycles += cpu_cycles as u64;

        while self.sub_second_cycles >= CYCLES_PER_SECOND {
            self.sub_second_cycles -= CYCLES_PER_SECOND;
            self.elapsed_seconds += 1;
        }
    }

    pub fn seconds(&self) -> u64 {
        self.elapsed_seconds
    }

    pub fn set_seconds(&mut self, value: u64) {
        self.elapsed_seconds = value;
        self.sub_second_cycles = 0;
    }
}
