mod sequencer_events;

use crate::cpu::CPU_CLOCK_SPEED;

use sequencer_events::{SequencerEvents, SEQUENCER_STEPS, SEQUENCE_MAX_STEPS};

const FRAME_SEQUENCER_FREQUENCY: usize = 512;
const FRAME_SEQUENCER_PERIOD: u32 = (CPU_CLOCK_SPEED / FRAME_SEQUENCER_FREQUENCY) as u32;

#[derive(Default)]
pub struct FrameSequencer {
    sequence_counter: u8,
    clock: u32,
}

impl FrameSequencer {
    pub fn step<T>(&mut self, cpu_cycles: u16, mut on_tick: T)
    where
        T: FnMut(SequencerEvents),
    {
        self.clock += cpu_cycles as u32;

        while self.clock >= FRAME_SEQUENCER_PERIOD {
            self.clock -= FRAME_SEQUENCER_PERIOD;

            let events = self.check_events();
            on_tick(events);

            self.sequence_counter = (self.sequence_counter + 1) % SEQUENCE_MAX_STEPS as u8;
        }
    }

    fn check_events(&self) -> SequencerEvents {
        SEQUENCER_STEPS[self.sequence_counter as usize]
    }
}
