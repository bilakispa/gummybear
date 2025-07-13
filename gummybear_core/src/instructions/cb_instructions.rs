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
        0x06 => rlc(cpu, mmu, BitOperationTarget::HLIndirect),
        0x07 => rlc(cpu, mmu, Register::A.into()),
        0x08 => rrc(cpu, mmu, Register::B.into()),
        0x09 => rrc(cpu, mmu, Register::C.into()),
        0x0A => rrc(cpu, mmu, Register::D.into()),
        0x0B => rrc(cpu, mmu, Register::E.into()),
        0x0C => rrc(cpu, mmu, Register::H.into()),
        0x0D => rrc(cpu, mmu, Register::L.into()),
        0x0E => rrc(cpu, mmu, BitOperationTarget::HLIndirect),
        0x0F => rrc(cpu, mmu, Register::A.into()),
        0x10 => rl(cpu, mmu, Register::B.into()),
        0x11 => rl(cpu, mmu, Register::C.into()),
        0x12 => rl(cpu, mmu, Register::D.into()),
        0x13 => rl(cpu, mmu, Register::E.into()),
        0x14 => rl(cpu, mmu, Register::H.into()),
        0x15 => rl(cpu, mmu, Register::L.into()),
        0x16 => rl(cpu, mmu, BitOperationTarget::HLIndirect),
        0x17 => rl(cpu, mmu, Register::A.into()),
        0x18 => rr(cpu, mmu, Register::B.into()),
        0x19 => rr(cpu, mmu, Register::C.into()),
        0x1A => rr(cpu, mmu, Register::D.into()),
        0x1B => rr(cpu, mmu, Register::E.into()),
        0x1C => rr(cpu, mmu, Register::H.into()),
        0x1D => rr(cpu, mmu, Register::L.into()),
        0x1E => rr(cpu, mmu, BitOperationTarget::HLIndirect),
        0x1F => rr(cpu, mmu, Register::A.into()),
        _ => Err(InstructionError::UnknownOpcodeCB(opcode)),
    }
}

enum BitOperationTarget {
    Register(Register),
    HLIndirect,
}

impl std::fmt::Debug for BitOperationTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            BitOperationTarget::Register(register) => write!(f, "{:?}", register),
            BitOperationTarget::HLIndirect => write!(f, "(HL)"),
        }
    }
}

impl From<Register> for BitOperationTarget {
    fn from(register: Register) -> Self {
        BitOperationTarget::Register(register)
    }
}

fn rl(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOperationTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOperationTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOperationTarget::HLIndirect => {
            (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL)))
        }
    };

    let flags = &mut cpu.registers.af.f;
    let carry = flags.c as u8;
    let result = (value << 1) | carry;

    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 7);

    match target {
        BitOperationTarget::Register(register) => store_to_register(cpu, register, result),
        BitOperationTarget::HLIndirect => {
            mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result)
        }
    }

    info!("RL {:?}", target);

    Ok(cycles)
}

fn rlc(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOperationTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOperationTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOperationTarget::HLIndirect => {
            (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL)))
        }
    };

    let result = value.rotate_left(1);

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 7);

    match target {
        BitOperationTarget::Register(register) => store_to_register(cpu, register, result),
        BitOperationTarget::HLIndirect => {
            mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result)
        }
    }

    info!("RLC {:?}", target);

    Ok(cycles)
}

fn rr(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOperationTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOperationTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOperationTarget::HLIndirect => {
            (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL)))
        }
    };

    let flags = &mut cpu.registers.af.f;
    let carry = flags.c as u8;
    let result = (value >> 1) | (carry << 7);

    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    match target {
        BitOperationTarget::Register(register) => store_to_register(cpu, register, result),
        BitOperationTarget::HLIndirect => {
            mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result)
        }
    }

    info!("RR {:?}", target);

    Ok(cycles)
}

fn rrc(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOperationTarget) -> Result<u16, InstructionError> {
    let (cycles, value) = match target {
        BitOperationTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOperationTarget::HLIndirect => {
            (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL)))
        }
    };

    let result = value.rotate_right(1);

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    match target {
        BitOperationTarget::Register(register) => store_to_register(cpu, register, result),
        BitOperationTarget::HLIndirect => {
            mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result)
        }
    }

    info!("RRC {:?}", target);

    Ok(cycles)
}
