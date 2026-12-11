mod sweep_direction;
mod sweep_settings;

use super::super::period_control::MAX_PERIOD_VALUE;
use sweep_direction::SweepDirection;
use sweep_settings::SweepSettings;

#[derive(Default)]
pub struct Sweep {
    pub enabled: bool,
    pub overflow: bool,
    negate_used: bool,
    sweep_settings: SweepSettings,
    timer: u8,
    shadow_period: u16,
}

impl Sweep {
    pub fn read_byte(&self) -> u8 {
        self.sweep_settings.into()
    }

    pub fn write_byte(&mut self, value: u8) {
        self.sweep_settings = value.into();
    }

    pub fn exited_negate(&self) -> bool {
        self.negate_used && self.sweep_settings.direction == SweepDirection::Increase
    }

    pub fn tick(&mut self) -> Option<u16> {
        if !self.enabled {
            return None;
        }

        self.timer -= 1;
        if self.timer > 0 {
            return None;
        }

        self.timer = self.sweep_settings.timer_reload_value();

        if self.sweep_settings.pace == 0 {
            return None;
        }

        if let Some(next_period) = self.calculate_next_period() {
            if self.sweep_settings.individual_step > 0 {
                self.shadow_period = next_period;

                self.calculate_next_period();

                return Some(next_period);
            }
        }

        None
    }

    pub fn trigger(&mut self, initial_period: u16) {
        self.shadow_period = initial_period;
        self.overflow = false;
        self.negate_used = false;

        let pace = self.sweep_settings.pace;
        let individual_step = self.sweep_settings.individual_step;

        self.timer = self.sweep_settings.timer_reload_value();
        self.enabled = pace > 0 || individual_step > 0;

        if individual_step > 0 {
            self.calculate_next_period();
        }
    }

    fn calculate_next_period(&mut self) -> Option<u16> {
        let step = self.sweep_settings.individual_step;
        let delta = self.shadow_period >> step;

        let next_period = match self.sweep_settings.direction {
            SweepDirection::Increase => self.shadow_period.wrapping_add(delta),
            SweepDirection::Decrease => {
                self.negate_used = true;
                self.shadow_period.saturating_sub(delta)
            }
        };

        if next_period >= MAX_PERIOD_VALUE {
            self.enabled = false;
            self.overflow = true;
            return None;
        }

        Some(next_period)
    }
}
