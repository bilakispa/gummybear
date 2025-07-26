mod interrupt_master_enable;
pub mod registers;

use interrupt_master_enable::InterruptMasterEnable;
use registers::Registers;

pub const CPU_CLOCK_SPEED: usize = 4_194_304; // 4.194304 MHz

pub struct Cpu {
    pub registers: Registers,
    pub ime: InterruptMasterEnable,
    pub halted: bool,
    pub halt_bug: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            registers: Registers::new(),
            ime: InterruptMasterEnable::new(),
            halted: false,
            halt_bug: false,
        }
    }
}
