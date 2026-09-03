use super::super::period_control::MAX_PERIOD_VALUE;
use crate::apu::APU_CLOCK_SPEED;
use crate::cpu::CPU_CLOCK_SPEED;

const WAVE_CLOCK_DIVIDER: u16 = ((CPU_CLOCK_SPEED / APU_CLOCK_SPEED) / 2) as u16;
const TOTAL_SAMPLES: usize = 32;

#[derive(Default)]
pub struct WavePattern {
    sample_index: usize,
    timer: u16,
}

impl WavePattern {
    pub fn step(&mut self, period: u16, cpu_cycles: u16) {
        let reload_value = self.get_timer_reload(period);

        if reload_value == 0 {
            return;
        }

        let mut cycles = cpu_cycles;
        while cycles > 0 {
            if cycles >= self.timer {
                cycles -= self.timer;

                self.sample_index = (self.sample_index + 1) % TOTAL_SAMPLES;
                self.timer = reload_value;
            } else {
                self.timer -= cycles;

                cycles = 0;
            }
        }
    }

    pub fn reset(&mut self, period: u16) {
        self.timer = self.get_timer_reload(period);
        self.sample_index = 0;
    }

    pub fn sample_index(&self) -> usize {
        self.sample_index
    }

    fn get_timer_reload(&self, period: u16) -> u16 {
        (MAX_PERIOD_VALUE - period) * WAVE_CLOCK_DIVIDER
    }
}
