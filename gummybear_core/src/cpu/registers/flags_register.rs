enum Flag {
    Zero = 0b1000_0000,
    Negative = 0b100_0000,
    HalfCarry = 0b10_0000,
    Carry = 0b1_0000,
}

impl From<Flag> for u8 {
    fn from(value: Flag) -> Self {
        value as u8
    }
}

#[derive(Clone, Copy)]
pub struct FlagsRegister {
    pub z: bool,
    pub n: bool,
    pub h: bool,
    pub c: bool,
}

impl FlagsRegister {
    pub fn new() -> Self {
        Self {
            z: false,
            n: false,
            h: false,
            c: false,
        }
    }

    pub fn check_zero(&mut self, value: u8) {
        self.z = value == 0;
    }

    pub fn check_half_carry_add(&mut self, lhs: u8, rhs: u8) {
        self.h = (lhs & 0xF) + (rhs & 0xF) > 0xF;
    }

    pub fn check_half_carry_add_with_carry(&mut self, lhs: u8, rhs: u8, carry: u8) {
        self.h = (lhs & 0xF) + (rhs & 0xF) + carry > 0xF;
    }

    pub fn check_half_carry_add_word(&mut self, lhs: u16, rhs: u16) {
        self.h = (lhs & 0xFFF) + (rhs & 0xFFF) > 0xFFF;
    }

    pub fn check_half_carry_sub(&mut self, lhs: u8, rhs: u8) {
        self.h = (lhs & 0xF) < (rhs & 0xF);
    }

    pub fn check_half_carry_sub_with_borrow(&mut self, lhs: u8, rhs: u8, borrow: u8) {
        self.h = (lhs & 0xF) < (rhs & 0xF) + borrow;
    }

    pub fn set_carry_from_bit(&mut self, value: u8, bit: u8) {
        self.c = value & (1 << bit) != 0;
    }

    pub fn check_carry_add_low_byte(&mut self, lhs: u16, rhs: u8) {
        self.c = (lhs & 0xFF) + rhs as u16 > 0xFF;
    }
}

impl Default for FlagsRegister {
    fn default() -> Self {
        Self::new()
    }
}

impl From<u8> for FlagsRegister {
    fn from(value: u8) -> Self {
        Self {
            z: (value & Flag::Zero as u8) != 0,
            n: (value & Flag::Negative as u8) != 0,
            h: (value & Flag::HalfCarry as u8) != 0,
            c: (value & Flag::Carry as u8) != 0,
        }
    }
}

impl From<FlagsRegister> for u8 {
    fn from(value: FlagsRegister) -> Self {
        let zero_bit = if value.z { Flag::Zero as u8 } else { 0 };
        let negative_bit = if value.n { Flag::Negative as u8 } else { 0 };
        let half_carry_bit = if value.h { Flag::HalfCarry as u8 } else { 0 };
        let carry_bit = if value.c { Flag::Carry as u8 } else { 0 };

        zero_bit | negative_bit | half_carry_bit | carry_bit
    }
}

impl From<FlagsRegister> for u16 {
    fn from(value: FlagsRegister) -> Self {
        u16::from(u8::from(value))
    }
}
