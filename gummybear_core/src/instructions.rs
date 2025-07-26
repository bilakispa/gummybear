mod basic_instructions;
mod cb_instructions;
mod helpers;

use log::error;

use crate::{cpu::Cpu, mmu::Mmu};

use helpers::read_byte_from_pc;

#[derive(Debug)]
pub enum OpcodeTable {
    Basic,
    CB,
}

pub enum InstructionError {
    UnknownOpcode(u8),
}

pub fn step_instruction(cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    cpu.ime.process_scheduled();

    let (table, opcode) = fetch(cpu, mmu);
    let result = execute(table, opcode, cpu, mmu);

    match result {
        Ok(cycles) => cycles,
        Err(InstructionError::UnknownOpcode(opcode)) => {
            error!(
                "Unknown opcode: 0x{:02x} skipping. (PC: {:x})",
                opcode, cpu.registers.pc
            );
            1
        }
    }
}

fn fetch(cpu: &mut Cpu, mmu: &mut Mmu) -> (OpcodeTable, u8) {
    let mut table = OpcodeTable::Basic;
    let mut opcode = mmu.read_byte(cpu.registers.pc);

    if cpu.halt_bug {
        cpu.halt_bug = false;
    } else {
        cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    }

    if opcode == 0xCB {
        table = OpcodeTable::CB;
        opcode = read_byte_from_pc(cpu, mmu);
    }

    (table, opcode)
}

fn execute(
    table: OpcodeTable,
    opcode: u8,
    cpu: &mut Cpu,
    mmu: &mut Mmu,
) -> Result<u16, InstructionError> {
    match table {
        OpcodeTable::Basic => basic_instructions::execute(opcode, cpu, mmu),
        OpcodeTable::CB => cb_instructions::execute(opcode, cpu, mmu),
    }
}
