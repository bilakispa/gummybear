pub mod registers;

use registers::Registers;

pub const CPU_CLOCK_SPEED: usize = 4_194_304; // 4.194304 MHz

pub struct Cpu {
    pub registers: Registers,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            registers: Registers::new(),
        }
    }
}
