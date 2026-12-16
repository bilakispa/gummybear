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
use helpers::fetch_opcode;
use MCycle::Read;

pub use instruction::Instruction;
pub use interrupt_dispatch::dispatch_interrupt;
pub use m_cycle::MCycle;

#[derive(Debug)]
pub enum OpcodeTable {
    Basic,
    CB,
}

pub fn step_instruction(cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    cpu.ime.process_scheduled();

    let mut m_cycles = 0;

    let table = if cpu.ir.is_cb_prefix() {
        m_cycles += fetch(cpu, mmu);
        OpcodeTable::CB
    } else {
        OpcodeTable::Basic
    };

    let opcode = cpu.ir.into();

    match decode(&table, opcode) {
        Some(instruction) => m_cycles += execute(cpu, mmu, &instruction),
        None => error!(
            "Unknown opcode: 0x{:02x} skipping. (PC: {:x})",
            opcode, cpu.registers.pc
        ),
    }

    m_cycles += fetch(cpu, mmu);

    m_cycles * T_CYCLES_PER_M_CYCLE
}

fn fetch(cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    run_cycles(cpu, mmu, &[Read(fetch_opcode)])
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
