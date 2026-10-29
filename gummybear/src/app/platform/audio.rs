use sdl2::{
    audio::{AudioQueue, AudioSpecDesired},
    AudioSubsystem,
};

use gummybear_core::{SAMPLE_BUFFER_SIZE, SAMPLE_RATE};

use crate::{app::constants::DEFAULT_VOLUME, args::AudioArgs};

const MAX_AUDIO_QUEUE_SIZE: u32 = SAMPLE_BUFFER_SIZE as u32 * 8;

pub struct Audio {
    device: AudioQueue<f32>,
    pub muted: bool,
    pub volume: f32,
}

impl Audio {
    pub fn new(audio_subsystem: AudioSubsystem, audio_args: &AudioArgs) -> Result<Self, String> {
        let desired_spec = AudioSpecDesired {
            freq: Some(SAMPLE_RATE),
            channels: Some(2),
            samples: Some(SAMPLE_BUFFER_SIZE),
        };

        let device = audio_subsystem.open_queue(None, &desired_spec)?;

        device.resume();

        Ok(Self {
            device,
            muted: audio_args.mute,
            volume: DEFAULT_VOLUME,
        })
    }

    pub fn play_samples(&mut self, audio_samples: Vec<f32>) -> Result<(), String> {
        let gain = if self.muted { 0.0 } else { self.volume };

        let samples = match gain {
            0.0 => vec![0.0; audio_samples.len()],
            1.0 => audio_samples,
            _ => audio_samples.iter().map(|s| s * gain).collect(),
        };

        self.device.queue_audio(&samples)?;

        Ok(())
    }

    pub fn should_wait(&self) -> bool {
        self.device.size() >= MAX_AUDIO_QUEUE_SIZE
    }
}
