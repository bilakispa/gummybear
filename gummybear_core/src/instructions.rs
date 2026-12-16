mod basic_instructions;
mod cb_instructions;
mod helpers;
mod instruction;
mod m_cycle;

use log::{error, trace};

use crate::{
    cpu::{Cpu, T_CYCLES_PER_M_CYCLE},
    mmu::Mmu,
};
use helpers::read_byte_from_pc;

pub use instruction::Instruction;
pub use m_cycle::MCycle;

pub const CB_PREFIX: u8 = 0xCB;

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

    match decode(&table, opcode) {
        Some(instruction) => {
            trace!("{}", instruction.name);

            let mut m_cycles = run_cycles(cpu, mmu, instruction.cycles);

            if let Some((condition, cycles)) = instruction.branch {
                if condition(cpu) {
                    m_cycles += run_cycles(cpu, mmu, cycles);
                }
            }

            if let Some(step) = instruction.overlap {
                step(cpu);
            }

            // TODO: 1 M-cycle from the fetch, until the fetch moves to the end of each instruction
            mmu.step(T_CYCLES_PER_M_CYCLE, cpu.stopped);

            (m_cycles + 1) * T_CYCLES_PER_M_CYCLE
        }
        None => {
            let cpu_cycles = execute(table, opcode, cpu, mmu);

            mmu.step(cpu_cycles, cpu.stopped);

            cpu_cycles
        }
    }
}

fn fetch(cpu: &mut Cpu, mmu: &Mmu) -> (OpcodeTable, u8) {
    let mut table = OpcodeTable::Basic;
    let mut opcode = mmu.read_byte(cpu.registers.pc);

    if cpu.halt_bug {
        cpu.halt_bug = false;
    } else {
        cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
    }

    if opcode == CB_PREFIX {
        table = OpcodeTable::CB;
        opcode = read_byte_from_pc(cpu, mmu);
    }

    (table, opcode)
}

fn decode(table: &OpcodeTable, opcode: u8) -> Option<Instruction> {
    match table {
        OpcodeTable::Basic => basic_instructions::decode(opcode),
        OpcodeTable::CB => None,
    }
}

fn run_cycles(cpu: &mut Cpu, mmu: &mut Mmu, cycles: &[MCycle]) -> u16 {
    for &cycle in cycles {
        mmu.step(T_CYCLES_PER_M_CYCLE, cpu.stopped);
        cycle.run(cpu, mmu);
    }

    cycles.len() as u16
}

// TODO: Old way, until the CB table is split into M-cycles
fn execute(table: OpcodeTable, opcode: u8, cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    let result = match table {
        OpcodeTable::Basic => Err(InstructionError::UnknownOpcode(opcode)),
        OpcodeTable::CB => cb_instructions::execute(opcode, cpu, mmu),
    };

    match result {
        Ok(cycles) => cycles,
        Err(InstructionError::UnknownOpcode(opcode)) => {
            error!(
                "Unknown opcode: 0x{:02x} skipping. (PC: {:x})",
                opcode, cpu.registers.pc
            );
            T_CYCLES_PER_M_CYCLE
        }
    }
}
