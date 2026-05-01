mod envelope_direction;
mod envelope_settings;

use envelope_direction::EnvelopeDirection;
use envelope_settings::EnvelopeSettings;

const MAX_VOLUME: u8 = 15;

#[derive(Clone, Copy, Default)]
pub struct VolumeEnvelope {
    envelope_settings: EnvelopeSettings,
    current_volume: u8,
    sweep_timer: u8,
}

impl VolumeEnvelope {
    pub fn read_byte(&self) -> u8 {
        self.envelope_settings.into()
    }

    pub fn write_byte(&mut self, value: u8) {
        self.envelope_settings = value.into();
    }

    pub fn tick(&mut self) {
        if self.envelope_settings.sweep_pace == 0 {
            return;
        }

        if self.sweep_timer > 0 {
            self.sweep_timer -= 1;
        }

        if self.sweep_timer == 0 {
            self.sweep_timer += self.envelope_settings.sweep_pace;

            self.current_volume = match self.envelope_settings.direction {
                EnvelopeDirection::Increase => {
                    self.current_volume.saturating_add(1).min(MAX_VOLUME)
                }
                EnvelopeDirection::Decrease => self.current_volume.saturating_sub(1),
            }
        }
    }

    pub fn reset(&mut self) {
        self.current_volume = self.envelope_settings.initial_volume;
        self.sweep_timer = self.envelope_settings.sweep_pace;
    }

    pub fn is_dac_enabled(&self) -> bool {
        self.envelope_settings.initial_volume > 0
            || self.envelope_settings.direction == EnvelopeDirection::Increase
    }

    pub fn get_amplitude(&self) -> f32 {
        (self.current_volume as f32) / (MAX_VOLUME as f32)
    }
}
