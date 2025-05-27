use log::info;

use crate::{cpu::Cpu, mmu::Mmu};

use super::InstructionError;

pub fn execute(opcode: u8, cpu: &mut Cpu, mmu: &mut Mmu) -> Result<u16, InstructionError> {
    match opcode {
        0x00 => nop(),
        _ => Err(InstructionError::UnknownOpcode(opcode)),
    }
}

fn nop() -> Result<u16, InstructionError> {
    info!("NOP");

    Ok(4)
}
