use crate::{cpu::Cpu, mmu::Mmu};

use super::InstructionError;

pub fn execute(opcode: u8, cpu: &mut Cpu, mmu: &mut Mmu) -> Result<u16, InstructionError> {
    Err(InstructionError::UnknownOpcodeCB(opcode))
}
