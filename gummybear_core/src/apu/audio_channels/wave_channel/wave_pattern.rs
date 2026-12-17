use super::super::period_control::MAX_PERIOD_VALUE;
use crate::{apu::APU_CLOCK_SPEED, cpu::CPU_CLOCK_SPEED};

const WAVE_CLOCK_DIVIDER: u16 = ((CPU_CLOCK_SPEED / APU_CLOCK_SPEED) / 2) as u16;
const TOTAL_SAMPLES: usize = 32;
const TRIGGER_DELAY: u16 = 3;

#[derive(Default)]
pub struct WavePattern {
    sample_index: usize,
    timer: u16,
    last_read_byte: Option<usize>,
}

impl WavePattern {
    pub fn step(&mut self, period: u16, cpu_cycles: u16) {
        let mut wave_clocks = cpu_cycles / WAVE_CLOCK_DIVIDER;

        while wave_clocks > self.timer {
            wave_clocks -= self.timer + 1;

            self.timer = self.get_timer_reload(period);
            self.sample_index = (self.sample_index + 1) % TOTAL_SAMPLES;
            self.last_read_byte = Some(self.sample_index / 2);
        }

        if wave_clocks > 0 {
            self.timer -= wave_clocks;
            self.last_read_byte = None;
        }
    }

    pub fn reset(&mut self, period: u16) {
        self.timer = self.get_timer_reload(period) + TRIGGER_DELAY;
        self.sample_index = 0;
        self.last_read_byte = None;
    }

    pub fn sample_index(&self) -> usize {
        self.sample_index
    }

    pub fn last_read_byte(&self) -> Option<usize> {
        self.last_read_byte
    }

    pub fn next_read_byte(&self) -> Option<usize> {
        if self.timer != 0 {
            return None;
        }

        Some(((self.sample_index + 1) % TOTAL_SAMPLES) / 2)
    }

    fn get_timer_reload(&self, period: u16) -> u16 {
        MAX_PERIOD_VALUE - 1 - period
    }
}
