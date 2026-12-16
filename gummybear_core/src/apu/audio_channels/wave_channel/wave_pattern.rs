use super::super::period_control::MAX_PERIOD_VALUE;
use crate::{apu::APU_CLOCK_SPEED, cpu::CPU_CLOCK_SPEED};

const WAVE_CLOCK_DIVIDER: u16 = ((CPU_CLOCK_SPEED / APU_CLOCK_SPEED) / 2) as u16;
const TOTAL_SAMPLES: usize = 32;
const TRIGGER_DELAY: u16 = 3;

#[derive(Default)]
pub struct WavePattern {
    sample_index: usize,
    timer: u16,
}

impl WavePattern {
    pub fn step(&mut self, period: u16, cpu_cycles: u16) {
        let mut wave_clocks = cpu_cycles / WAVE_CLOCK_DIVIDER;

        while wave_clocks > self.timer {
            wave_clocks -= self.timer + 1;

            self.timer = self.get_timer_reload(period);
            self.sample_index = (self.sample_index + 1) % TOTAL_SAMPLES;
        }

        self.timer -= wave_clocks;
    }

    pub fn reset(&mut self, period: u16) {
        self.timer = self.get_timer_reload(period) + TRIGGER_DELAY;
        self.sample_index = 0;
    }

    pub fn sample_index(&self) -> usize {
        self.sample_index
    }

    fn get_timer_reload(&self, period: u16) -> u16 {
        MAX_PERIOD_VALUE - 1 - period
    }
}
