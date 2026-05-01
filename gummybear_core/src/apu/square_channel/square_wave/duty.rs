const DUTY_CYCLE_SHIFT: u8 = 6;
const DUTY_CYCLE_BIT_MASK: u8 = 0b11;

const DUTY_PATTERN_LENGTH: usize = 8;
const DUTY_PATTERNS: [[u8; DUTY_PATTERN_LENGTH]; 4] = [
    [0, 0, 0, 0, 0, 0, 0, 1], // 12.5%
    [1, 0, 0, 0, 0, 0, 0, 1], // 25%
    [1, 0, 0, 0, 0, 1, 1, 1], // 50%
    [0, 1, 1, 1, 1, 1, 1, 0], // 75%
];

#[derive(Clone, Copy, Default)]
pub struct Duty {
    pattern_index: u8,
    step: usize,
}

impl From<u8> for Duty {
    fn from(value: u8) -> Self {
        Self {
            pattern_index: (value >> DUTY_CYCLE_SHIFT) & DUTY_CYCLE_BIT_MASK,
            step: 0,
        }
    }
}

impl From<Duty> for u8 {
    fn from(duty: Duty) -> Self {
        (duty.pattern_index & DUTY_CYCLE_BIT_MASK) << DUTY_CYCLE_SHIFT
    }
}

impl Duty {
    pub fn next_step(&mut self) {
        self.step = (self.step + 1) % DUTY_PATTERN_LENGTH;
    }

    pub fn get_value(&self) -> u8 {
        DUTY_PATTERNS[self.pattern_index as usize][self.step]
    }
}
