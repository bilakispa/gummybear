mod basic_instructions;
mod cb_instructions;
mod helpers;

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

pub fn fetch(cpu: &mut Cpu, mmu: &mut Mmu) -> (OpcodeTable, u8) {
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

pub fn execute(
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
