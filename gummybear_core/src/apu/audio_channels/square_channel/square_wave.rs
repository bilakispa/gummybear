mod duty;

use super::super::period_control::MAX_PERIOD_VALUE;
use crate::apu::APU_CLOCK_SPEED;
use crate::cpu::CPU_CLOCK_SPEED;
use duty::Duty;

const APU_CLOCK_DIVIDER: u16 = (CPU_CLOCK_SPEED / APU_CLOCK_SPEED) as u16;

#[derive(Default)]
pub struct SquareWave {
    duty: Duty,
    timer: u16,
}

impl SquareWave {
    pub fn read_byte(&self) -> u8 {
        self.duty.into()
    }

    pub fn write_byte(&mut self, value: u8) {
        self.duty = value.into();
    }

    pub fn step(&mut self, period: u16, cpu_cycles: u16) {
        let reload_value = self.get_timer_reload(period);
        if reload_value == 0 {
            return;
        }

        let mut cycles = cpu_cycles;
        while cycles > 0 {
            if cycles >= self.timer {
                cycles -= self.timer;

                self.duty.next_step();
                self.timer = reload_value;
            } else {
                self.timer -= cycles;

                cycles = 0;
            }
        }
    }

    pub fn reset(&mut self, period: u16) {
        self.timer = self.get_timer_reload(period);
    }

    pub fn is_output_active(&self) -> bool {
        self.duty.get_value() != 0
    }

    fn get_timer_reload(&self, period: u16) -> u16 {
        (MAX_PERIOD_VALUE - period) * APU_CLOCK_DIVIDER
    }
}
