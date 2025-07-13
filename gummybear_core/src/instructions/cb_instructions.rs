use log::info;

use crate::{cpu::Cpu, instructions::helpers::store_to_register, mmu::Mmu};

use super::{
    helpers::{get_indirect_address, load_from_register, Indirect, Register},
    InstructionError,
};

pub fn execute(opcode: u8, cpu: &mut Cpu, mmu: &mut Mmu) -> Result<u16, InstructionError> {
    match opcode {
        0x00 => rlc(cpu, mmu, Register::B.into()),
        0x01 => rlc(cpu, mmu, Register::C.into()),
        0x02 => rlc(cpu, mmu, Register::D.into()),
        0x03 => rlc(cpu, mmu, Register::E.into()),
        0x04 => rlc(cpu, mmu, Register::H.into()),
        0x05 => rlc(cpu, mmu, Register::L.into()),
        0x06 => rlc(cpu, mmu, BitOpTarget::HLIndirect),
        0x07 => rlc(cpu, mmu, Register::A.into()),
        0x08 => rrc(cpu, mmu, Register::B.into()),
        0x09 => rrc(cpu, mmu, Register::C.into()),
        0x0A => rrc(cpu, mmu, Register::D.into()),
        0x0B => rrc(cpu, mmu, Register::E.into()),
        0x0C => rrc(cpu, mmu, Register::H.into()),
        0x0D => rrc(cpu, mmu, Register::L.into()),
        0x0E => rrc(cpu, mmu, BitOpTarget::HLIndirect),
        0x0F => rrc(cpu, mmu, Register::A.into()),
        0x10 => rl(cpu, mmu, Register::B.into()),
        0x11 => rl(cpu, mmu, Register::C.into()),
        0x12 => rl(cpu, mmu, Register::D.into()),
        0x13 => rl(cpu, mmu, Register::E.into()),
        0x14 => rl(cpu, mmu, Register::H.into()),
        0x15 => rl(cpu, mmu, Register::L.into()),
        0x16 => rl(cpu, mmu, BitOpTarget::HLIndirect),
        0x17 => rl(cpu, mmu, Register::A.into()),
        0x18 => rr(cpu, mmu, Register::B.into()),
        0x19 => rr(cpu, mmu, Register::C.into()),
        0x1A => rr(cpu, mmu, Register::D.into()),
        0x1B => rr(cpu, mmu, Register::E.into()),
        0x1C => rr(cpu, mmu, Register::H.into()),
        0x1D => rr(cpu, mmu, Register::L.into()),
        0x1E => rr(cpu, mmu, BitOpTarget::HLIndirect),
        0x1F => rr(cpu, mmu, Register::A.into()),
        0x20 => sla(cpu, mmu, Register::B.into()),
        0x21 => sla(cpu, mmu, Register::C.into()),
        0x22 => sla(cpu, mmu, Register::D.into()),
        0x23 => sla(cpu, mmu, Register::E.into()),
        0x24 => sla(cpu, mmu, Register::H.into()),
        0x25 => sla(cpu, mmu, Register::L.into()),
        0x26 => sla(cpu, mmu, BitOpTarget::HLIndirect),
        0x27 => sla(cpu, mmu, Register::A.into()),
        0x28 => sra(cpu, mmu, Register::B.into()),
        0x29 => sra(cpu, mmu, Register::C.into()),
        0x2A => sra(cpu, mmu, Register::D.into()),
        0x2B => sra(cpu, mmu, Register::E.into()),
        0x2C => sra(cpu, mmu, Register::H.into()),
        0x2D => sra(cpu, mmu, Register::L.into()),
        0x2E => sra(cpu, mmu, BitOpTarget::HLIndirect),
        0x2F => sra(cpu, mmu, Register::A.into()),
        0x30 => swap(cpu, mmu, Register::B.into()),
        0x31 => swap(cpu, mmu, Register::C.into()),
        0x32 => swap(cpu, mmu, Register::D.into()),
        0x33 => swap(cpu, mmu, Register::E.into()),
        0x34 => swap(cpu, mmu, Register::H.into()),
        0x35 => swap(cpu, mmu, Register::L.into()),
        0x36 => swap(cpu, mmu, BitOpTarget::HLIndirect),
        0x37 => swap(cpu, mmu, Register::A.into()),
        0x38 => srl(cpu, mmu, Register::B.into()),
        0x39 => srl(cpu, mmu, Register::C.into()),
        0x3A => srl(cpu, mmu, Register::D.into()),
        0x3B => srl(cpu, mmu, Register::E.into()),
        0x3C => srl(cpu, mmu, Register::H.into()),
        0x3D => srl(cpu, mmu, Register::L.into()),
        0x3E => srl(cpu, mmu, BitOpTarget::HLIndirect),
        0x3F => srl(cpu, mmu, Register::A.into()),
        _ => Err(InstructionError::UnknownOpcodeCB(opcode)),
    }
}

enum BitOpTarget {
    Register(Register),
    HLIndirect,
}

impl std::fmt::Debug for BitOpTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            BitOpTarget::Register(register) => write!(f, "{:?}", register),
            BitOpTarget::HLIndirect => write!(f, "(HL)"),
        }
    }
}

impl From<Register> for BitOpTarget {
    fn from(register: Register) -> Self {
        BitOpTarget::Register(register)
    }
}

fn rl(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let flags = &mut cpu.registers.af.f;
    let carry = flags.c as u8;
    let result = (value << 1) | carry;

    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 7);

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    info!("RL {:?}", target);

    Ok(cycles)
}

fn rlc(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = value.rotate_left(1);

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 7);

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    info!("RLC {:?}", target);

    Ok(cycles)
}

fn rr(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let flags = &mut cpu.registers.af.f;
    let carry_into_msb = (flags.c as u8) << 7;
    let result = (value >> 1) | carry_into_msb;

    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    info!("RR {:?}", target);

    Ok(cycles)
}

fn rrc(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = value.rotate_right(1);

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    info!("RRC {:?}", target);

    Ok(cycles)
}

fn sla(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = value << 1;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 7);

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    info!("SLA {:?}", target);

    Ok(cycles)
}

fn sra(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let msb = value & 0x80;
    let result = (value >> 1) | msb;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    info!("SRA {:?}", target);

    Ok(cycles)
}

fn srl(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = value >> 1;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    info!("SRL {:?}", target);

    Ok(cycles)
}

fn swap(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let low_nibble = value >> 4;
    let high_nibble = value << 4;
    let result = low_nibble | high_nibble;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.c = false;

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    info!("SWAP {:?}", target);

    Ok(cycles)
}
