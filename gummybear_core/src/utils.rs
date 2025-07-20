use crate::{cpu::Cpu, mmu::Mmu};

pub fn push_to_stack(cpu: &mut Cpu, mmu: &mut Mmu, value: u16) {
    cpu.registers.sp = cpu.registers.sp.wrapping_sub(2);
    mmu.write_word(cpu.registers.sp, value);
}

pub fn pop_from_stack(cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    let value = mmu.read_word(cpu.registers.sp);
    cpu.registers.sp = cpu.registers.sp.wrapping_add(2);
    value
}
