use sdl2::{
    audio::{AudioQueue, AudioSpecDesired},
    Sdl,
};

use gummybear_core::{SAMPLE_BUFFER_SIZE, SAMPLE_RATE};

use crate::args::AudioArgs;

const MAX_AUDIO_QUEUE_SIZE: u32 = SAMPLE_BUFFER_SIZE as u32 * 8;

pub struct Audio {
    device: AudioQueue<f32>,
    muted: bool,
}

impl Audio {
    pub fn new(sdl_context: &Sdl, audio_args: &AudioArgs) -> Result<Self, String> {
        let audio_subsystem = sdl_context.audio()?;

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
        })
    }

    pub fn play_samples(&mut self, audio_samples: Vec<f32>) -> Result<(), String> {
        let samples = if self.muted {
            vec![0.0; audio_samples.len()]
        } else {
            audio_samples
        };

        self.device.queue_audio(&samples)?;

        Ok(())
    }

    pub fn should_wait(&self) -> bool {
        self.device.size() >= MAX_AUDIO_QUEUE_SIZE
    }
}
