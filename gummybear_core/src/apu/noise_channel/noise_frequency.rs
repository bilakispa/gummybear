use super::lfsr_width::LfsrWidth;

const CLOCK_DIVIDERS: [u16; 8] = [8, 16, 32, 48, 64, 80, 96, 112];

const CLOCK_DIVIDER_MASK: u8 = 0b111;
const LFSR_WIDTH_SHIFT: u8 = 3;
const CLOCK_SHIFT_MASK: u8 = 0b1111;
const CLOCK_SHIFT_SHIFT: u8 = 4;

const MAX_VALID_CLOCK_SHIFT: u8 = 13;

#[derive(Default)]
pub struct NoiseFrequency {
    timer: u16,
    clock_divider: u8,
    pub lfsr_width: LfsrWidth,
    clock_shift: u8,

    pub expired: bool,
}

impl NoiseFrequency {
    pub fn read_byte(&self) -> u8 {
        let mut result = 0;

        result |= self.clock_divider & CLOCK_DIVIDER_MASK;
        result |= (self.lfsr_width as u8) << LFSR_WIDTH_SHIFT;
        result |= (self.clock_shift & CLOCK_SHIFT_MASK) << CLOCK_SHIFT_SHIFT;

        result
    }

    pub fn write_byte(&mut self, value: u8) {
        self.clock_divider = value & CLOCK_DIVIDER_MASK;
        self.lfsr_width = LfsrWidth::from((value & (1 << LFSR_WIDTH_SHIFT)) != 0);
        self.clock_shift = (value >> CLOCK_SHIFT_SHIFT) & CLOCK_SHIFT_MASK;
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        self.expired = false;

        if self.clock_shift > MAX_VALID_CLOCK_SHIFT {
            return;
        }

        if self.timer > cpu_cycles {
            self.timer -= cpu_cycles;
            return;
        }

        let remaining_cycles = cpu_cycles - self.timer;
        self.timer = self.period().saturating_sub(remaining_cycles);
        self.expired = true;
    }

    pub fn reset(&mut self) {
        self.timer = self.period();
        self.expired = false;
    }

    fn period(&self) -> u16 {
        let clock_divider = CLOCK_DIVIDERS[self.clock_divider as usize];

        clock_divider << self.clock_shift
    }
}
