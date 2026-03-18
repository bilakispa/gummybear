use crate::{apu::SAMPLE_BUFFER_SIZE, cpu::CPU_CLOCK_SPEED};

pub const SAMPLE_RATE: u32 = 44100;
const SAMPLE_BUFFER_CAPACITY: usize = SAMPLE_BUFFER_SIZE * 2;
const CYCLES_PER_SAMPLE: f32 = CPU_CLOCK_SPEED as f32 / SAMPLE_RATE as f32;

pub struct SampleBuffer {
    clock: f32,
    samples_queued: usize,
    samples: Vec<f32>,
}

impl Default for SampleBuffer {
    fn default() -> Self {
        SampleBuffer {
            clock: 0.0,
            samples_queued: 0,
            samples: Vec::with_capacity(SAMPLE_BUFFER_CAPACITY),
        }
    }
}

impl SampleBuffer {
    pub fn clear(&mut self) {
        self.clock = 0.0;
        self.samples_queued = 0;
        self.samples.clear();
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        self.clock += cpu_cycles as f32;

        while self.clock >= CYCLES_PER_SAMPLE {
            self.samples_queued += 1;
            self.clock -= CYCLES_PER_SAMPLE;
        }
    }

    pub fn flush_queue(&mut self) -> usize {
        let count = self.samples_queued;
        self.samples_queued = 0;
        count
    }

    pub fn push_sample(&mut self, left: f32, right: f32) {
        self.samples.push(left);
        self.samples.push(right);
    }

    pub fn take_samples(&mut self) -> Vec<f32> {
        std::mem::replace(
            &mut self.samples,
            Vec::with_capacity(SAMPLE_BUFFER_CAPACITY),
        )
    }
}
