mod basic_instructions;
mod cb_instructions;
mod helpers;
mod instruction;
mod interrupt_dispatch;
mod m_cycle;

use log::{error, trace};

use crate::{
    cpu::{Cpu, T_CYCLES_PER_M_CYCLE},
    mmu::Mmu,
};
use helpers::read_byte_from_pc;

pub use instruction::Instruction;
pub use interrupt_dispatch::dispatch_interrupt;
pub use m_cycle::MCycle;

pub const CB_PREFIX: u8 = 0xCB;

#[derive(Debug)]
pub enum OpcodeTable {
    Basic,
    CB,
}

pub fn step_instruction(cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    cpu.ime.process_scheduled();

    let (table, opcode) = fetch(cpu, mmu);

    let mut m_cycles = 0;

    // TODO: 1 M-cycle from the CB opcode fetch, until the fetch moves to the end of each instruction
    if let OpcodeTable::CB = table {
        mmu.step(T_CYCLES_PER_M_CYCLE, cpu.stopped);
        m_cycles += 1;
    }

    match decode(&table, opcode) {
        Some(instruction) => m_cycles += execute(cpu, mmu, &instruction),
        None => error!(
            "Unknown opcode: 0x{:02x} skipping. (PC: {:x})",
            opcode, cpu.registers.pc
        ),
    }

    // TODO: 1 M-cycle from the fetch, until the fetch moves to the end of each instruction
    mmu.step(T_CYCLES_PER_M_CYCLE, cpu.stopped);

    (m_cycles + 1) * T_CYCLES_PER_M_CYCLE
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
        OpcodeTable::CB => cb_instructions::decode(opcode),
    }
}

fn execute(cpu: &mut Cpu, mmu: &mut Mmu, instruction: &Instruction) -> u16 {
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

    m_cycles
}

fn run_cycles(cpu: &mut Cpu, mmu: &mut Mmu, cycles: &[MCycle]) -> u16 {
    for &cycle in cycles {
        mmu.step(T_CYCLES_PER_M_CYCLE, cpu.stopped);
        cycle.run(cpu, mmu);
    }

    cycles.len() as u16
}
