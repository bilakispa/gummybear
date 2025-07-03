use crate::{cpu::Cpu, mmu::Mmu};

#[derive(Debug, Clone, Copy)]
pub enum Register {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}

pub fn read_byte_from_pc(cpu: &mut Cpu, mmu: &mut Mmu) -> u8 {
    let byte = mmu.read_byte(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);

    byte
}

pub fn load_from_register(cpu: &mut Cpu, register: Register) -> u8 {
    match register {
        Register::A => cpu.registers.af.a,
        Register::B => cpu.registers.bc.b,
        Register::C => cpu.registers.bc.c,
        Register::D => cpu.registers.de.d,
        Register::E => cpu.registers.de.e,
        Register::H => cpu.registers.hl.h,
        Register::L => cpu.registers.hl.l,
    }
}

pub fn store_to_register(cpu: &mut Cpu, register: Register, value: u8) {
    match register {
        Register::A => cpu.registers.af.a = value,
        Register::B => cpu.registers.bc.b = value,
        Register::C => cpu.registers.bc.c = value,
        Register::D => cpu.registers.de.d = value,
        Register::E => cpu.registers.de.e = value,
        Register::H => cpu.registers.hl.h = value,
        Register::L => cpu.registers.hl.l = value,
    }
}
