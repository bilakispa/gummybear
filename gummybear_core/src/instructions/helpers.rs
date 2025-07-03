use crate::{cpu::Cpu, mmu::Mmu};

pub fn read_byte_from_pc(cpu: &mut Cpu, mmu: &mut Mmu) -> u8 {
    let byte = mmu.read_byte(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);

    byte
}
