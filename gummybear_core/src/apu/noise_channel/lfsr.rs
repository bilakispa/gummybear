use super::lfsr_width::LfsrWidth;

const DEFAULT_LFSR: u16 = 0x7FFF;

const BIT0_MASK: u16 = 0x01;
const BIT1_MASK: u16 = 0x02;
const BIT1_SHIFT: u16 = 1;
const BIT6_SHIFT: u16 = 6;
const BIT14_SHIFT: u16 = 14;

pub struct Lfsr {
    shift_register: u16,
}

impl Default for Lfsr {
    fn default() -> Self {
        Self {
            shift_register: DEFAULT_LFSR,
        }
    }
}

impl Lfsr {
    pub fn reset(&mut self) {
        self.shift_register = DEFAULT_LFSR;
    }

    pub fn tick(&mut self, lfsr_width: LfsrWidth) {
        let bit0 = self.shift_register & BIT0_MASK;
        let bit1 = (self.shift_register & BIT1_MASK) >> BIT1_SHIFT;
        let feedback_bit = bit0 ^ bit1;

        self.shift_register >>= 1;

        self.shift_register |= feedback_bit << BIT14_SHIFT;

        if lfsr_width == LfsrWidth::Bit7 {
            self.shift_register &= !(1 << BIT6_SHIFT);
            self.shift_register |= feedback_bit << BIT6_SHIFT;
        }
    }

    pub fn is_output_active(&self) -> bool {
        (self.shift_register & BIT0_MASK) == 0
    }
}
