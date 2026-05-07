use log::trace;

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
        0x40 => bit(cpu, mmu, SelectedBit::Bit0, Register::B.into()),
        0x41 => bit(cpu, mmu, SelectedBit::Bit0, Register::C.into()),
        0x42 => bit(cpu, mmu, SelectedBit::Bit0, Register::D.into()),
        0x43 => bit(cpu, mmu, SelectedBit::Bit0, Register::E.into()),
        0x44 => bit(cpu, mmu, SelectedBit::Bit0, Register::H.into()),
        0x45 => bit(cpu, mmu, SelectedBit::Bit0, Register::L.into()),
        0x46 => bit(cpu, mmu, SelectedBit::Bit0, BitOpTarget::HLIndirect),
        0x47 => bit(cpu, mmu, SelectedBit::Bit0, Register::A.into()),
        0x48 => bit(cpu, mmu, SelectedBit::Bit1, Register::B.into()),
        0x49 => bit(cpu, mmu, SelectedBit::Bit1, Register::C.into()),
        0x4A => bit(cpu, mmu, SelectedBit::Bit1, Register::D.into()),
        0x4B => bit(cpu, mmu, SelectedBit::Bit1, Register::E.into()),
        0x4C => bit(cpu, mmu, SelectedBit::Bit1, Register::H.into()),
        0x4D => bit(cpu, mmu, SelectedBit::Bit1, Register::L.into()),
        0x4E => bit(cpu, mmu, SelectedBit::Bit1, BitOpTarget::HLIndirect),
        0x4F => bit(cpu, mmu, SelectedBit::Bit1, Register::A.into()),
        0x50 => bit(cpu, mmu, SelectedBit::Bit2, Register::B.into()),
        0x51 => bit(cpu, mmu, SelectedBit::Bit2, Register::C.into()),
        0x52 => bit(cpu, mmu, SelectedBit::Bit2, Register::D.into()),
        0x53 => bit(cpu, mmu, SelectedBit::Bit2, Register::E.into()),
        0x54 => bit(cpu, mmu, SelectedBit::Bit2, Register::H.into()),
        0x55 => bit(cpu, mmu, SelectedBit::Bit2, Register::L.into()),
        0x56 => bit(cpu, mmu, SelectedBit::Bit2, BitOpTarget::HLIndirect),
        0x57 => bit(cpu, mmu, SelectedBit::Bit2, Register::A.into()),
        0x58 => bit(cpu, mmu, SelectedBit::Bit3, Register::B.into()),
        0x59 => bit(cpu, mmu, SelectedBit::Bit3, Register::C.into()),
        0x5A => bit(cpu, mmu, SelectedBit::Bit3, Register::D.into()),
        0x5B => bit(cpu, mmu, SelectedBit::Bit3, Register::E.into()),
        0x5C => bit(cpu, mmu, SelectedBit::Bit3, Register::H.into()),
        0x5D => bit(cpu, mmu, SelectedBit::Bit3, Register::L.into()),
        0x5E => bit(cpu, mmu, SelectedBit::Bit3, BitOpTarget::HLIndirect),
        0x5F => bit(cpu, mmu, SelectedBit::Bit3, Register::A.into()),
        0x60 => bit(cpu, mmu, SelectedBit::Bit4, Register::B.into()),
        0x61 => bit(cpu, mmu, SelectedBit::Bit4, Register::C.into()),
        0x62 => bit(cpu, mmu, SelectedBit::Bit4, Register::D.into()),
        0x63 => bit(cpu, mmu, SelectedBit::Bit4, Register::E.into()),
        0x64 => bit(cpu, mmu, SelectedBit::Bit4, Register::H.into()),
        0x65 => bit(cpu, mmu, SelectedBit::Bit4, Register::L.into()),
        0x66 => bit(cpu, mmu, SelectedBit::Bit4, BitOpTarget::HLIndirect),
        0x67 => bit(cpu, mmu, SelectedBit::Bit4, Register::A.into()),
        0x68 => bit(cpu, mmu, SelectedBit::Bit5, Register::B.into()),
        0x69 => bit(cpu, mmu, SelectedBit::Bit5, Register::C.into()),
        0x6A => bit(cpu, mmu, SelectedBit::Bit5, Register::D.into()),
        0x6B => bit(cpu, mmu, SelectedBit::Bit5, Register::E.into()),
        0x6C => bit(cpu, mmu, SelectedBit::Bit5, Register::H.into()),
        0x6D => bit(cpu, mmu, SelectedBit::Bit5, Register::L.into()),
        0x6E => bit(cpu, mmu, SelectedBit::Bit5, BitOpTarget::HLIndirect),
        0x6F => bit(cpu, mmu, SelectedBit::Bit5, Register::A.into()),
        0x70 => bit(cpu, mmu, SelectedBit::Bit6, Register::B.into()),
        0x71 => bit(cpu, mmu, SelectedBit::Bit6, Register::C.into()),
        0x72 => bit(cpu, mmu, SelectedBit::Bit6, Register::D.into()),
        0x73 => bit(cpu, mmu, SelectedBit::Bit6, Register::E.into()),
        0x74 => bit(cpu, mmu, SelectedBit::Bit6, Register::H.into()),
        0x75 => bit(cpu, mmu, SelectedBit::Bit6, Register::L.into()),
        0x76 => bit(cpu, mmu, SelectedBit::Bit6, BitOpTarget::HLIndirect),
        0x77 => bit(cpu, mmu, SelectedBit::Bit6, Register::A.into()),
        0x78 => bit(cpu, mmu, SelectedBit::Bit7, Register::B.into()),
        0x79 => bit(cpu, mmu, SelectedBit::Bit7, Register::C.into()),
        0x7A => bit(cpu, mmu, SelectedBit::Bit7, Register::D.into()),
        0x7B => bit(cpu, mmu, SelectedBit::Bit7, Register::E.into()),
        0x7C => bit(cpu, mmu, SelectedBit::Bit7, Register::H.into()),
        0x7D => bit(cpu, mmu, SelectedBit::Bit7, Register::L.into()),
        0x7E => bit(cpu, mmu, SelectedBit::Bit7, BitOpTarget::HLIndirect),
        0x7F => bit(cpu, mmu, SelectedBit::Bit7, Register::A.into()),
        0x80 => res(cpu, mmu, SelectedBit::Bit0, Register::B.into()),
        0x81 => res(cpu, mmu, SelectedBit::Bit0, Register::C.into()),
        0x82 => res(cpu, mmu, SelectedBit::Bit0, Register::D.into()),
        0x83 => res(cpu, mmu, SelectedBit::Bit0, Register::E.into()),
        0x84 => res(cpu, mmu, SelectedBit::Bit0, Register::H.into()),
        0x85 => res(cpu, mmu, SelectedBit::Bit0, Register::L.into()),
        0x86 => res(cpu, mmu, SelectedBit::Bit0, BitOpTarget::HLIndirect),
        0x87 => res(cpu, mmu, SelectedBit::Bit0, Register::A.into()),
        0x88 => res(cpu, mmu, SelectedBit::Bit1, Register::B.into()),
        0x89 => res(cpu, mmu, SelectedBit::Bit1, Register::C.into()),
        0x8A => res(cpu, mmu, SelectedBit::Bit1, Register::D.into()),
        0x8B => res(cpu, mmu, SelectedBit::Bit1, Register::E.into()),
        0x8C => res(cpu, mmu, SelectedBit::Bit1, Register::H.into()),
        0x8D => res(cpu, mmu, SelectedBit::Bit1, Register::L.into()),
        0x8E => res(cpu, mmu, SelectedBit::Bit1, BitOpTarget::HLIndirect),
        0x8F => res(cpu, mmu, SelectedBit::Bit1, Register::A.into()),
        0x90 => res(cpu, mmu, SelectedBit::Bit2, Register::B.into()),
        0x91 => res(cpu, mmu, SelectedBit::Bit2, Register::C.into()),
        0x92 => res(cpu, mmu, SelectedBit::Bit2, Register::D.into()),
        0x93 => res(cpu, mmu, SelectedBit::Bit2, Register::E.into()),
        0x94 => res(cpu, mmu, SelectedBit::Bit2, Register::H.into()),
        0x95 => res(cpu, mmu, SelectedBit::Bit2, Register::L.into()),
        0x96 => res(cpu, mmu, SelectedBit::Bit2, BitOpTarget::HLIndirect),
        0x97 => res(cpu, mmu, SelectedBit::Bit2, Register::A.into()),
        0x98 => res(cpu, mmu, SelectedBit::Bit3, Register::B.into()),
        0x99 => res(cpu, mmu, SelectedBit::Bit3, Register::C.into()),
        0x9A => res(cpu, mmu, SelectedBit::Bit3, Register::D.into()),
        0x9B => res(cpu, mmu, SelectedBit::Bit3, Register::E.into()),
        0x9C => res(cpu, mmu, SelectedBit::Bit3, Register::H.into()),
        0x9D => res(cpu, mmu, SelectedBit::Bit3, Register::L.into()),
        0x9E => res(cpu, mmu, SelectedBit::Bit3, BitOpTarget::HLIndirect),
        0x9F => res(cpu, mmu, SelectedBit::Bit3, Register::A.into()),
        0xA0 => res(cpu, mmu, SelectedBit::Bit4, Register::B.into()),
        0xA1 => res(cpu, mmu, SelectedBit::Bit4, Register::C.into()),
        0xA2 => res(cpu, mmu, SelectedBit::Bit4, Register::D.into()),
        0xA3 => res(cpu, mmu, SelectedBit::Bit4, Register::E.into()),
        0xA4 => res(cpu, mmu, SelectedBit::Bit4, Register::H.into()),
        0xA5 => res(cpu, mmu, SelectedBit::Bit4, Register::L.into()),
        0xA6 => res(cpu, mmu, SelectedBit::Bit4, BitOpTarget::HLIndirect),
        0xA7 => res(cpu, mmu, SelectedBit::Bit4, Register::A.into()),
        0xA8 => res(cpu, mmu, SelectedBit::Bit5, Register::B.into()),
        0xA9 => res(cpu, mmu, SelectedBit::Bit5, Register::C.into()),
        0xAA => res(cpu, mmu, SelectedBit::Bit5, Register::D.into()),
        0xAB => res(cpu, mmu, SelectedBit::Bit5, Register::E.into()),
        0xAC => res(cpu, mmu, SelectedBit::Bit5, Register::H.into()),
        0xAD => res(cpu, mmu, SelectedBit::Bit5, Register::L.into()),
        0xAE => res(cpu, mmu, SelectedBit::Bit5, BitOpTarget::HLIndirect),
        0xAF => res(cpu, mmu, SelectedBit::Bit5, Register::A.into()),
        0xB0 => res(cpu, mmu, SelectedBit::Bit6, Register::B.into()),
        0xB1 => res(cpu, mmu, SelectedBit::Bit6, Register::C.into()),
        0xB2 => res(cpu, mmu, SelectedBit::Bit6, Register::D.into()),
        0xB3 => res(cpu, mmu, SelectedBit::Bit6, Register::E.into()),
        0xB4 => res(cpu, mmu, SelectedBit::Bit6, Register::H.into()),
        0xB5 => res(cpu, mmu, SelectedBit::Bit6, Register::L.into()),
        0xB6 => res(cpu, mmu, SelectedBit::Bit6, BitOpTarget::HLIndirect),
        0xB7 => res(cpu, mmu, SelectedBit::Bit6, Register::A.into()),
        0xB8 => res(cpu, mmu, SelectedBit::Bit7, Register::B.into()),
        0xB9 => res(cpu, mmu, SelectedBit::Bit7, Register::C.into()),
        0xBA => res(cpu, mmu, SelectedBit::Bit7, Register::D.into()),
        0xBB => res(cpu, mmu, SelectedBit::Bit7, Register::E.into()),
        0xBC => res(cpu, mmu, SelectedBit::Bit7, Register::H.into()),
        0xBD => res(cpu, mmu, SelectedBit::Bit7, Register::L.into()),
        0xBE => res(cpu, mmu, SelectedBit::Bit7, BitOpTarget::HLIndirect),
        0xBF => res(cpu, mmu, SelectedBit::Bit7, Register::A.into()),
        0xC0 => set(cpu, mmu, SelectedBit::Bit0, Register::B.into()),
        0xC1 => set(cpu, mmu, SelectedBit::Bit0, Register::C.into()),
        0xC2 => set(cpu, mmu, SelectedBit::Bit0, Register::D.into()),
        0xC3 => set(cpu, mmu, SelectedBit::Bit0, Register::E.into()),
        0xC4 => set(cpu, mmu, SelectedBit::Bit0, Register::H.into()),
        0xC5 => set(cpu, mmu, SelectedBit::Bit0, Register::L.into()),
        0xC6 => set(cpu, mmu, SelectedBit::Bit0, BitOpTarget::HLIndirect),
        0xC7 => set(cpu, mmu, SelectedBit::Bit0, Register::A.into()),
        0xC8 => set(cpu, mmu, SelectedBit::Bit1, Register::B.into()),
        0xC9 => set(cpu, mmu, SelectedBit::Bit1, Register::C.into()),
        0xCA => set(cpu, mmu, SelectedBit::Bit1, Register::D.into()),
        0xCB => set(cpu, mmu, SelectedBit::Bit1, Register::E.into()),
        0xCC => set(cpu, mmu, SelectedBit::Bit1, Register::H.into()),
        0xCD => set(cpu, mmu, SelectedBit::Bit1, Register::L.into()),
        0xCE => set(cpu, mmu, SelectedBit::Bit1, BitOpTarget::HLIndirect),
        0xCF => set(cpu, mmu, SelectedBit::Bit1, Register::A.into()),
        0xD0 => set(cpu, mmu, SelectedBit::Bit2, Register::B.into()),
        0xD1 => set(cpu, mmu, SelectedBit::Bit2, Register::C.into()),
        0xD2 => set(cpu, mmu, SelectedBit::Bit2, Register::D.into()),
        0xD3 => set(cpu, mmu, SelectedBit::Bit2, Register::E.into()),
        0xD4 => set(cpu, mmu, SelectedBit::Bit2, Register::H.into()),
        0xD5 => set(cpu, mmu, SelectedBit::Bit2, Register::L.into()),
        0xD6 => set(cpu, mmu, SelectedBit::Bit2, BitOpTarget::HLIndirect),
        0xD7 => set(cpu, mmu, SelectedBit::Bit2, Register::A.into()),
        0xD8 => set(cpu, mmu, SelectedBit::Bit3, Register::B.into()),
        0xD9 => set(cpu, mmu, SelectedBit::Bit3, Register::C.into()),
        0xDA => set(cpu, mmu, SelectedBit::Bit3, Register::D.into()),
        0xDB => set(cpu, mmu, SelectedBit::Bit3, Register::E.into()),
        0xDC => set(cpu, mmu, SelectedBit::Bit3, Register::H.into()),
        0xDD => set(cpu, mmu, SelectedBit::Bit3, Register::L.into()),
        0xDE => set(cpu, mmu, SelectedBit::Bit3, BitOpTarget::HLIndirect),
        0xDF => set(cpu, mmu, SelectedBit::Bit3, Register::A.into()),
        0xE0 => set(cpu, mmu, SelectedBit::Bit4, Register::B.into()),
        0xE1 => set(cpu, mmu, SelectedBit::Bit4, Register::C.into()),
        0xE2 => set(cpu, mmu, SelectedBit::Bit4, Register::D.into()),
        0xE3 => set(cpu, mmu, SelectedBit::Bit4, Register::E.into()),
        0xE4 => set(cpu, mmu, SelectedBit::Bit4, Register::H.into()),
        0xE5 => set(cpu, mmu, SelectedBit::Bit4, Register::L.into()),
        0xE6 => set(cpu, mmu, SelectedBit::Bit4, BitOpTarget::HLIndirect),
        0xE7 => set(cpu, mmu, SelectedBit::Bit4, Register::A.into()),
        0xE8 => set(cpu, mmu, SelectedBit::Bit5, Register::B.into()),
        0xE9 => set(cpu, mmu, SelectedBit::Bit5, Register::C.into()),
        0xEA => set(cpu, mmu, SelectedBit::Bit5, Register::D.into()),
        0xEB => set(cpu, mmu, SelectedBit::Bit5, Register::E.into()),
        0xEC => set(cpu, mmu, SelectedBit::Bit5, Register::H.into()),
        0xED => set(cpu, mmu, SelectedBit::Bit5, Register::L.into()),
        0xEE => set(cpu, mmu, SelectedBit::Bit5, BitOpTarget::HLIndirect),
        0xEF => set(cpu, mmu, SelectedBit::Bit5, Register::A.into()),
        0xF0 => set(cpu, mmu, SelectedBit::Bit6, Register::B.into()),
        0xF1 => set(cpu, mmu, SelectedBit::Bit6, Register::C.into()),
        0xF2 => set(cpu, mmu, SelectedBit::Bit6, Register::D.into()),
        0xF3 => set(cpu, mmu, SelectedBit::Bit6, Register::E.into()),
        0xF4 => set(cpu, mmu, SelectedBit::Bit6, Register::H.into()),
        0xF5 => set(cpu, mmu, SelectedBit::Bit6, Register::L.into()),
        0xF6 => set(cpu, mmu, SelectedBit::Bit6, BitOpTarget::HLIndirect),
        0xF7 => set(cpu, mmu, SelectedBit::Bit6, Register::A.into()),
        0xF8 => set(cpu, mmu, SelectedBit::Bit7, Register::B.into()),
        0xF9 => set(cpu, mmu, SelectedBit::Bit7, Register::C.into()),
        0xFA => set(cpu, mmu, SelectedBit::Bit7, Register::D.into()),
        0xFB => set(cpu, mmu, SelectedBit::Bit7, Register::E.into()),
        0xFC => set(cpu, mmu, SelectedBit::Bit7, Register::H.into()),
        0xFD => set(cpu, mmu, SelectedBit::Bit7, Register::L.into()),
        0xFE => set(cpu, mmu, SelectedBit::Bit7, BitOpTarget::HLIndirect),
        0xFF => set(cpu, mmu, SelectedBit::Bit7, Register::A.into()),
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
    trace!("RL {:?}", target);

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

    Ok(cycles)
}

fn rlc(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    trace!("RLC {:?}", target);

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

    Ok(cycles)
}

fn rr(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    trace!("RR {:?}", target);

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

    Ok(cycles)
}

fn rrc(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    trace!("RRC {:?}", target);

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

    Ok(cycles)
}

fn sla(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    trace!("SLA {:?}", target);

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

    Ok(cycles)
}

fn sra(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    trace!("SRA {:?}", target);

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

    Ok(cycles)
}

fn srl(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    trace!("SRL {:?}", target);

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

    Ok(cycles)
}

fn swap(cpu: &mut Cpu, mmu: &mut Mmu, target: BitOpTarget) -> Result<u16, InstructionError> {
    trace!("SWAP {:?}", target);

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

    Ok(cycles)
}

#[repr(u8)]
#[derive(Clone, Copy)]
enum SelectedBit {
    Bit0,
    Bit1,
    Bit2,
    Bit3,
    Bit4,
    Bit5,
    Bit6,
    Bit7,
}

impl std::fmt::Debug for SelectedBit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", *self as u8)
    }
}

fn bit(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    bit: SelectedBit,
    target: BitOpTarget,
) -> Result<u16, InstructionError> {
    trace!("BIT {:?}, {:?}", bit, target);

    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let mask = 1 << bit as u8;
    let result = value & mask;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = true;

    Ok(cycles)
}

fn res(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    bit: SelectedBit,
    target: BitOpTarget,
) -> Result<u16, InstructionError> {
    trace!("RES {:?}, {:?}", bit, target);

    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let mask = !(1 << bit as u8);
    let result = value & mask;

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    Ok(cycles)
}

fn set(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    bit: SelectedBit,
    target: BitOpTarget,
) -> Result<u16, InstructionError> {
    trace!("SET {:?}, {:?}", bit, target);

    let (cycles, value) = match target {
        BitOpTarget::Register(register) => (8, load_from_register(cpu, register)),
        BitOpTarget::HLIndirect => (16, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let mask = 1 << bit as u8;
    let result = value | mask;

    match target {
        BitOpTarget::Register(register) => store_to_register(cpu, register, result),
        BitOpTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    Ok(cycles)
}
