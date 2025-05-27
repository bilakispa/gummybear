use crate::{cpu::registers::Registers, mmu::Mmu};

pub fn read_byte_from_pc(registers: &mut Registers, mmu: &mut Mmu) -> u8 {
    let byte = mmu.read_byte(registers.pc);
    registers.pc = registers.pc.wrapping_add(1);

    byte
}
