mod instruction_register;
mod interrupt_master_enable;
pub mod registers;

use instruction_register::InstructionRegister;
use interrupt_master_enable::InterruptMasterEnable;
use registers::Registers;

pub const CPU_CLOCK_SPEED: usize = 4_194_304; // 4.194304 MHz
pub const T_CYCLES_PER_M_CYCLE: u16 = 4;

#[derive(Default)]
pub struct Cpu {
    pub registers: Registers,
    pub ir: InstructionRegister,
    pub ime: InterruptMasterEnable,
    pub halted: bool,
    pub halt_bug: bool,
    pub stopped: bool,
}

impl Cpu {
    pub fn skip_boot_sequence(&mut self) {
        self.registers.pc = 0x0100;
        self.registers.sp = 0xFFFE;

        self.registers.af = 0x01B0.into();
        self.registers.bc = 0x0013.into();
        self.registers.de = 0x00D8.into();
        self.registers.hl = 0x014D.into();
    }
}
