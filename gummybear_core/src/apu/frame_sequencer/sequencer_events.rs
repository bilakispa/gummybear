pub const SEQUENCE_MAX_STEPS: usize = 8;

#[derive(Default, Clone, Copy)]
pub struct SequencerEvents {
    pub length_tick: bool,
    pub volume_envelope_tick: bool,
    pub sweep_tick: bool,
}

pub const SEQUENCER_STEPS: [SequencerEvents; SEQUENCE_MAX_STEPS] = [
    SequencerEvents {
        length_tick: true,
        sweep_tick: false,
        volume_envelope_tick: false,
    },
    SequencerEvents {
        length_tick: false,
        sweep_tick: false,
        volume_envelope_tick: false,
    },
    SequencerEvents {
        length_tick: true,
        sweep_tick: true,
        volume_envelope_tick: false,
    },
    SequencerEvents {
        length_tick: false,
        sweep_tick: false,
        volume_envelope_tick: false,
    },
    SequencerEvents {
        length_tick: true,
        sweep_tick: false,
        volume_envelope_tick: false,
    },
    SequencerEvents {
        length_tick: false,
        sweep_tick: false,
        volume_envelope_tick: false,
    },
    SequencerEvents {
        length_tick: true,
        sweep_tick: true,
        volume_envelope_tick: false,
    },
    SequencerEvents {
        length_tick: false,
        sweep_tick: false,
        volume_envelope_tick: true,
    },
];
