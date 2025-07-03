use log::info;

use crate::{cpu::Cpu, mmu::Mmu};

use super::{
    helpers::{load_from_register, read_byte_from_pc, store_to_register, Register},
    InstructionError,
};

pub fn execute(opcode: u8, cpu: &mut Cpu, mmu: &mut Mmu) -> Result<u16, InstructionError> {
    match opcode {
        0x00 => nop(),
        0x06 => ld_byte(cpu, mmu, Register::B, LDByteSource::Immediate),
        0x0E => ld_byte(cpu, mmu, Register::C, LDByteSource::Immediate),
        0x16 => ld_byte(cpu, mmu, Register::D, LDByteSource::Immediate),
        0x1E => ld_byte(cpu, mmu, Register::E, LDByteSource::Immediate),
        0x26 => ld_byte(cpu, mmu, Register::H, LDByteSource::Immediate),
        0x2E => ld_byte(cpu, mmu, Register::L, LDByteSource::Immediate),
        0x3E => ld_byte(cpu, mmu, Register::A, LDByteSource::Immediate),
        0x40 => ld_byte(cpu, mmu, Register::B, LDByteSource::Register(Register::B)),
        0x41 => ld_byte(cpu, mmu, Register::B, LDByteSource::Register(Register::C)),
        0x42 => ld_byte(cpu, mmu, Register::B, LDByteSource::Register(Register::D)),
        0x43 => ld_byte(cpu, mmu, Register::B, LDByteSource::Register(Register::E)),
        0x44 => ld_byte(cpu, mmu, Register::B, LDByteSource::Register(Register::H)),
        0x45 => ld_byte(cpu, mmu, Register::B, LDByteSource::Register(Register::L)),
        0x47 => ld_byte(cpu, mmu, Register::B, LDByteSource::Register(Register::A)),
        0x48 => ld_byte(cpu, mmu, Register::C, LDByteSource::Register(Register::B)),
        0x49 => ld_byte(cpu, mmu, Register::C, LDByteSource::Register(Register::C)),
        0x4A => ld_byte(cpu, mmu, Register::C, LDByteSource::Register(Register::D)),
        0x4B => ld_byte(cpu, mmu, Register::C, LDByteSource::Register(Register::E)),
        0x4C => ld_byte(cpu, mmu, Register::C, LDByteSource::Register(Register::H)),
        0x4D => ld_byte(cpu, mmu, Register::C, LDByteSource::Register(Register::L)),
        0x4F => ld_byte(cpu, mmu, Register::C, LDByteSource::Register(Register::A)),
        0x50 => ld_byte(cpu, mmu, Register::D, LDByteSource::Register(Register::B)),
        0x51 => ld_byte(cpu, mmu, Register::D, LDByteSource::Register(Register::C)),
        0x52 => ld_byte(cpu, mmu, Register::D, LDByteSource::Register(Register::D)),
        0x53 => ld_byte(cpu, mmu, Register::D, LDByteSource::Register(Register::E)),
        0x54 => ld_byte(cpu, mmu, Register::D, LDByteSource::Register(Register::H)),
        0x55 => ld_byte(cpu, mmu, Register::D, LDByteSource::Register(Register::L)),
        0x57 => ld_byte(cpu, mmu, Register::D, LDByteSource::Register(Register::A)),
        0x58 => ld_byte(cpu, mmu, Register::E, LDByteSource::Register(Register::B)),
        0x59 => ld_byte(cpu, mmu, Register::E, LDByteSource::Register(Register::C)),
        0x5A => ld_byte(cpu, mmu, Register::E, LDByteSource::Register(Register::D)),
        0x5B => ld_byte(cpu, mmu, Register::E, LDByteSource::Register(Register::E)),
        0x5C => ld_byte(cpu, mmu, Register::E, LDByteSource::Register(Register::H)),
        0x5D => ld_byte(cpu, mmu, Register::E, LDByteSource::Register(Register::L)),
        0x5F => ld_byte(cpu, mmu, Register::E, LDByteSource::Register(Register::A)),
        0x60 => ld_byte(cpu, mmu, Register::H, LDByteSource::Register(Register::B)),
        0x61 => ld_byte(cpu, mmu, Register::H, LDByteSource::Register(Register::C)),
        0x62 => ld_byte(cpu, mmu, Register::H, LDByteSource::Register(Register::D)),
        0x63 => ld_byte(cpu, mmu, Register::H, LDByteSource::Register(Register::E)),
        0x64 => ld_byte(cpu, mmu, Register::H, LDByteSource::Register(Register::H)),
        0x65 => ld_byte(cpu, mmu, Register::H, LDByteSource::Register(Register::L)),
        0x67 => ld_byte(cpu, mmu, Register::H, LDByteSource::Register(Register::A)),
        0x68 => ld_byte(cpu, mmu, Register::L, LDByteSource::Register(Register::B)),
        0x69 => ld_byte(cpu, mmu, Register::L, LDByteSource::Register(Register::C)),
        0x6A => ld_byte(cpu, mmu, Register::L, LDByteSource::Register(Register::D)),
        0x6B => ld_byte(cpu, mmu, Register::L, LDByteSource::Register(Register::E)),
        0x6C => ld_byte(cpu, mmu, Register::L, LDByteSource::Register(Register::H)),
        0x6D => ld_byte(cpu, mmu, Register::L, LDByteSource::Register(Register::L)),
        0x6F => ld_byte(cpu, mmu, Register::L, LDByteSource::Register(Register::A)),
        0x78 => ld_byte(cpu, mmu, Register::A, LDByteSource::Register(Register::B)),
        0x79 => ld_byte(cpu, mmu, Register::A, LDByteSource::Register(Register::C)),
        0x7A => ld_byte(cpu, mmu, Register::A, LDByteSource::Register(Register::D)),
        0x7B => ld_byte(cpu, mmu, Register::A, LDByteSource::Register(Register::E)),
        0x7C => ld_byte(cpu, mmu, Register::A, LDByteSource::Register(Register::H)),
        0x7D => ld_byte(cpu, mmu, Register::A, LDByteSource::Register(Register::L)),
        0x7F => ld_byte(cpu, mmu, Register::A, LDByteSource::Register(Register::A)),
        _ => Err(InstructionError::UnknownOpcode(opcode)),
    }
}

fn nop() -> Result<u16, InstructionError> {
    info!("NOP");

    Ok(4)
}

enum LDByteSource {
    Register(Register),
    Immediate,
}

impl std::fmt::Debug for LDByteSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LDByteSource::Register(register) => write!(f, "{:?}", register),
            LDByteSource::Immediate => write!(f, "u8"),
        }
    }
}

fn ld_byte(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    target: Register,
    source: LDByteSource,
) -> Result<u16, InstructionError> {
    let (cycles, value) = match source {
        LDByteSource::Register(register) => (4, load_from_register(cpu, register)),
        LDByteSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
    };

    store_to_register(cpu, target, value);

    info!("LD {:?}, {:?}", target, source);

    Ok(cycles)
}
