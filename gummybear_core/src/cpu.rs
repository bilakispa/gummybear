mod registers;

use registers::Registers;

pub struct Cpu {
    pub _registers: Registers,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            _registers: Registers::new(),
        }
    }
}
