use log::trace;

use super::{
    helpers::{
        get_indirect_address, load_from_register, load_from_word_register, read_byte_from_pc,
        read_word_from_pc, store_to_register, store_to_word_register, Indirect, Register, WordReg,
    },
    InstructionError,
};
use crate::{
    cpu::Cpu,
    mmu::Mmu,
    utils::{pop_from_stack, push_to_stack},
};

pub fn execute(opcode: u8, cpu: &mut Cpu, mmu: &mut Mmu) -> Result<u16, InstructionError> {
    match opcode {
        0x00 => nop(),
        0x01 => ld_word(cpu, mmu, WordRegNoAF::BC.into(), LDWordSource::Immediate),
        0x02 => ldi_write(cpu, mmu, Indirect::BC.into(), Register::A.into()),
        0x03 => inc_word(cpu, WordRegNoAF::BC),
        0x04 => inc_byte(cpu, mmu, Register::B.into()),
        0x05 => dec_byte(cpu, mmu, Register::B.into()),
        0x06 => ld_byte(cpu, mmu, Register::B, LDByteSource::Immediate),
        0x07 => rlca(cpu),
        0x08 => ld_word(cpu, mmu, LDWordTarget::Immediate, LDWordSource::SP),
        0x09 => add_hl(cpu, WordRegNoAF::BC),
        0x0A => ldi_read(cpu, mmu, Register::A, Indirect::BC.into()),
        0x0B => dec_word(cpu, WordRegNoAF::BC),
        0x0C => inc_byte(cpu, mmu, Register::C.into()),
        0x0D => dec_byte(cpu, mmu, Register::C.into()),
        0x0E => ld_byte(cpu, mmu, Register::C, LDByteSource::Immediate),
        0x0F => rrca(cpu),
        0x10 => stop(cpu),
        0x11 => ld_word(cpu, mmu, WordRegNoAF::DE.into(), LDWordSource::Immediate),
        0x12 => ldi_write(cpu, mmu, Indirect::DE.into(), Register::A.into()),
        0x13 => inc_word(cpu, WordRegNoAF::DE),
        0x14 => inc_byte(cpu, mmu, Register::D.into()),
        0x15 => dec_byte(cpu, mmu, Register::D.into()),
        0x16 => ld_byte(cpu, mmu, Register::D, LDByteSource::Immediate),
        0x17 => rla(cpu),
        0x18 => jr(cpu, mmu, None),
        0x19 => add_hl(cpu, WordRegNoAF::DE),
        0x1A => ldi_read(cpu, mmu, Register::A, Indirect::DE.into()),
        0x1B => dec_word(cpu, WordRegNoAF::DE),
        0x1C => inc_byte(cpu, mmu, Register::E.into()),
        0x1D => dec_byte(cpu, mmu, Register::E.into()),
        0x1E => ld_byte(cpu, mmu, Register::E, LDByteSource::Immediate),
        0x1F => rra(cpu),
        0x20 => jr(cpu, mmu, Some(JumpCondition::NZ)),
        0x21 => ld_word(cpu, mmu, WordRegNoAF::HL.into(), LDWordSource::Immediate),
        0x22 => ldi_write(cpu, mmu, Indirect::HLPlus.into(), Register::A.into()),
        0x23 => inc_word(cpu, WordRegNoAF::HL),
        0x24 => inc_byte(cpu, mmu, Register::H.into()),
        0x25 => dec_byte(cpu, mmu, Register::H.into()),
        0x26 => ld_byte(cpu, mmu, Register::H, LDByteSource::Immediate),
        0x27 => daa(cpu),
        0x28 => jr(cpu, mmu, Some(JumpCondition::Z)),
        0x29 => add_hl(cpu, WordRegNoAF::HL),
        0x2A => ldi_read(cpu, mmu, Register::A, Indirect::HLPlus.into()),
        0x2B => dec_word(cpu, WordRegNoAF::HL),
        0x2C => inc_byte(cpu, mmu, Register::L.into()),
        0x2D => dec_byte(cpu, mmu, Register::L.into()),
        0x2E => ld_byte(cpu, mmu, Register::L, LDByteSource::Immediate),
        0x2F => cpl(cpu),
        0x30 => jr(cpu, mmu, Some(JumpCondition::NC)),
        0x31 => ld_word(cpu, mmu, WordRegNoAF::SP.into(), LDWordSource::Immediate),
        0x32 => ldi_write(cpu, mmu, Indirect::HLMinus.into(), Register::A.into()),
        0x33 => inc_word(cpu, WordRegNoAF::SP),
        0x34 => inc_byte(cpu, mmu, IncDecTarget::HLIndirect),
        0x35 => dec_byte(cpu, mmu, IncDecTarget::HLIndirect),
        0x36 => ldi_write(cpu, mmu, Indirect::HL.into(), LDIWriteSource::Immediate),
        0x37 => scf(cpu),
        0x38 => jr(cpu, mmu, Some(JumpCondition::C)),
        0x39 => add_hl(cpu, WordRegNoAF::SP),
        0x3A => ldi_read(cpu, mmu, Register::A, Indirect::HLMinus.into()),
        0x3B => dec_word(cpu, WordRegNoAF::SP),
        0x3C => inc_byte(cpu, mmu, Register::A.into()),
        0x3D => dec_byte(cpu, mmu, Register::A.into()),
        0x3E => ld_byte(cpu, mmu, Register::A, LDByteSource::Immediate),
        0x3F => ccf(cpu),
        0x40 => ld_byte(cpu, mmu, Register::B, Register::B.into()),
        0x41 => ld_byte(cpu, mmu, Register::B, Register::C.into()),
        0x42 => ld_byte(cpu, mmu, Register::B, Register::D.into()),
        0x43 => ld_byte(cpu, mmu, Register::B, Register::E.into()),
        0x44 => ld_byte(cpu, mmu, Register::B, Register::H.into()),
        0x45 => ld_byte(cpu, mmu, Register::B, Register::L.into()),
        0x46 => ldi_read(cpu, mmu, Register::B, Indirect::HL.into()),
        0x47 => ld_byte(cpu, mmu, Register::B, Register::A.into()),
        0x48 => ld_byte(cpu, mmu, Register::C, Register::B.into()),
        0x49 => ld_byte(cpu, mmu, Register::C, Register::C.into()),
        0x4A => ld_byte(cpu, mmu, Register::C, Register::D.into()),
        0x4B => ld_byte(cpu, mmu, Register::C, Register::E.into()),
        0x4C => ld_byte(cpu, mmu, Register::C, Register::H.into()),
        0x4D => ld_byte(cpu, mmu, Register::C, Register::L.into()),
        0x4E => ldi_read(cpu, mmu, Register::C, Indirect::HL.into()),
        0x4F => ld_byte(cpu, mmu, Register::C, Register::A.into()),
        0x50 => ld_byte(cpu, mmu, Register::D, Register::B.into()),
        0x51 => ld_byte(cpu, mmu, Register::D, Register::C.into()),
        0x52 => ld_byte(cpu, mmu, Register::D, Register::D.into()),
        0x53 => ld_byte(cpu, mmu, Register::D, Register::E.into()),
        0x54 => ld_byte(cpu, mmu, Register::D, Register::H.into()),
        0x55 => ld_byte(cpu, mmu, Register::D, Register::L.into()),
        0x56 => ldi_read(cpu, mmu, Register::D, Indirect::HL.into()),
        0x57 => ld_byte(cpu, mmu, Register::D, Register::A.into()),
        0x58 => ld_byte(cpu, mmu, Register::E, Register::B.into()),
        0x59 => ld_byte(cpu, mmu, Register::E, Register::C.into()),
        0x5A => ld_byte(cpu, mmu, Register::E, Register::D.into()),
        0x5B => ld_byte(cpu, mmu, Register::E, Register::E.into()),
        0x5C => ld_byte(cpu, mmu, Register::E, Register::H.into()),
        0x5D => ld_byte(cpu, mmu, Register::E, Register::L.into()),
        0x5E => ldi_read(cpu, mmu, Register::E, Indirect::HL.into()),
        0x5F => ld_byte(cpu, mmu, Register::E, Register::A.into()),
        0x60 => ld_byte(cpu, mmu, Register::H, Register::B.into()),
        0x61 => ld_byte(cpu, mmu, Register::H, Register::C.into()),
        0x62 => ld_byte(cpu, mmu, Register::H, Register::D.into()),
        0x63 => ld_byte(cpu, mmu, Register::H, Register::E.into()),
        0x64 => ld_byte(cpu, mmu, Register::H, Register::H.into()),
        0x65 => ld_byte(cpu, mmu, Register::H, Register::L.into()),
        0x66 => ldi_read(cpu, mmu, Register::H, Indirect::HL.into()),
        0x67 => ld_byte(cpu, mmu, Register::H, Register::A.into()),
        0x68 => ld_byte(cpu, mmu, Register::L, Register::B.into()),
        0x69 => ld_byte(cpu, mmu, Register::L, Register::C.into()),
        0x6A => ld_byte(cpu, mmu, Register::L, Register::D.into()),
        0x6B => ld_byte(cpu, mmu, Register::L, Register::E.into()),
        0x6C => ld_byte(cpu, mmu, Register::L, Register::H.into()),
        0x6D => ld_byte(cpu, mmu, Register::L, Register::L.into()),
        0x6E => ldi_read(cpu, mmu, Register::L, Indirect::HL.into()),
        0x6F => ld_byte(cpu, mmu, Register::L, Register::A.into()),
        0x70 => ldi_write(cpu, mmu, Indirect::HL.into(), Register::B.into()),
        0x71 => ldi_write(cpu, mmu, Indirect::HL.into(), Register::C.into()),
        0x72 => ldi_write(cpu, mmu, Indirect::HL.into(), Register::D.into()),
        0x73 => ldi_write(cpu, mmu, Indirect::HL.into(), Register::E.into()),
        0x74 => ldi_write(cpu, mmu, Indirect::HL.into(), Register::H.into()),
        0x75 => ldi_write(cpu, mmu, Indirect::HL.into(), Register::L.into()),
        0x76 => halt(cpu),
        0x77 => ldi_write(cpu, mmu, Indirect::HL.into(), Register::A.into()),
        0x78 => ld_byte(cpu, mmu, Register::A, Register::B.into()),
        0x79 => ld_byte(cpu, mmu, Register::A, Register::C.into()),
        0x7A => ld_byte(cpu, mmu, Register::A, Register::D.into()),
        0x7B => ld_byte(cpu, mmu, Register::A, Register::E.into()),
        0x7C => ld_byte(cpu, mmu, Register::A, Register::H.into()),
        0x7D => ld_byte(cpu, mmu, Register::A, Register::L.into()),
        0x7E => ldi_read(cpu, mmu, Register::A, Indirect::HL.into()),
        0x7F => ld_byte(cpu, mmu, Register::A, Register::A.into()),
        0x80 => add(cpu, mmu, Register::B.into()),
        0x81 => add(cpu, mmu, Register::C.into()),
        0x82 => add(cpu, mmu, Register::D.into()),
        0x83 => add(cpu, mmu, Register::E.into()),
        0x84 => add(cpu, mmu, Register::H.into()),
        0x85 => add(cpu, mmu, Register::L.into()),
        0x86 => add(cpu, mmu, ArithmeticSource::HLIndirect),
        0x87 => add(cpu, mmu, Register::A.into()),
        0x88 => adc(cpu, mmu, Register::B.into()),
        0x89 => adc(cpu, mmu, Register::C.into()),
        0x8A => adc(cpu, mmu, Register::D.into()),
        0x8B => adc(cpu, mmu, Register::E.into()),
        0x8C => adc(cpu, mmu, Register::H.into()),
        0x8D => adc(cpu, mmu, Register::L.into()),
        0x8E => adc(cpu, mmu, ArithmeticSource::HLIndirect),
        0x8F => adc(cpu, mmu, Register::A.into()),
        0x90 => sub(cpu, mmu, Register::B.into()),
        0x91 => sub(cpu, mmu, Register::C.into()),
        0x92 => sub(cpu, mmu, Register::D.into()),
        0x93 => sub(cpu, mmu, Register::E.into()),
        0x94 => sub(cpu, mmu, Register::H.into()),
        0x95 => sub(cpu, mmu, Register::L.into()),
        0x96 => sub(cpu, mmu, ArithmeticSource::HLIndirect),
        0x97 => sub(cpu, mmu, Register::A.into()),
        0x98 => sbc(cpu, mmu, Register::B.into()),
        0x99 => sbc(cpu, mmu, Register::C.into()),
        0x9A => sbc(cpu, mmu, Register::D.into()),
        0x9B => sbc(cpu, mmu, Register::E.into()),
        0x9C => sbc(cpu, mmu, Register::H.into()),
        0x9D => sbc(cpu, mmu, Register::L.into()),
        0x9E => sbc(cpu, mmu, ArithmeticSource::HLIndirect),
        0x9F => sbc(cpu, mmu, Register::A.into()),
        0xA0 => and(cpu, mmu, Register::B.into()),
        0xA1 => and(cpu, mmu, Register::C.into()),
        0xA2 => and(cpu, mmu, Register::D.into()),
        0xA3 => and(cpu, mmu, Register::E.into()),
        0xA4 => and(cpu, mmu, Register::H.into()),
        0xA5 => and(cpu, mmu, Register::L.into()),
        0xA6 => and(cpu, mmu, ArithmeticSource::HLIndirect),
        0xA7 => and(cpu, mmu, Register::A.into()),
        0xA8 => xor(cpu, mmu, Register::B.into()),
        0xA9 => xor(cpu, mmu, Register::C.into()),
        0xAA => xor(cpu, mmu, Register::D.into()),
        0xAB => xor(cpu, mmu, Register::E.into()),
        0xAC => xor(cpu, mmu, Register::H.into()),
        0xAD => xor(cpu, mmu, Register::L.into()),
        0xAE => xor(cpu, mmu, ArithmeticSource::HLIndirect),
        0xAF => xor(cpu, mmu, Register::A.into()),
        0xB0 => or(cpu, mmu, Register::B.into()),
        0xB1 => or(cpu, mmu, Register::C.into()),
        0xB2 => or(cpu, mmu, Register::D.into()),
        0xB3 => or(cpu, mmu, Register::E.into()),
        0xB4 => or(cpu, mmu, Register::H.into()),
        0xB5 => or(cpu, mmu, Register::L.into()),
        0xB6 => or(cpu, mmu, ArithmeticSource::HLIndirect),
        0xB7 => or(cpu, mmu, Register::A.into()),
        0xB8 => cp(cpu, mmu, Register::B.into()),
        0xB9 => cp(cpu, mmu, Register::C.into()),
        0xBA => cp(cpu, mmu, Register::D.into()),
        0xBB => cp(cpu, mmu, Register::E.into()),
        0xBC => cp(cpu, mmu, Register::H.into()),
        0xBD => cp(cpu, mmu, Register::L.into()),
        0xBE => cp(cpu, mmu, ArithmeticSource::HLIndirect),
        0xBF => cp(cpu, mmu, Register::A.into()),
        0xC0 => ret(cpu, mmu, Some(JumpCondition::NZ)),
        0xC1 => pop(cpu, mmu, PushPopTarget::BC),
        0xC2 => jp(cpu, mmu, Some(JumpCondition::NZ)),
        0xC3 => jp(cpu, mmu, None),
        0xC4 => call(cpu, mmu, Some(JumpCondition::NZ)),
        0xC5 => push(cpu, mmu, PushPopTarget::BC),
        0xC6 => add(cpu, mmu, ArithmeticSource::Immediate),
        0xC7 => rst(cpu, mmu, RstAddress::H00),
        0xC8 => ret(cpu, mmu, Some(JumpCondition::Z)),
        0xC9 => ret(cpu, mmu, None),
        0xCA => jp(cpu, mmu, Some(JumpCondition::Z)),
        0xCC => call(cpu, mmu, Some(JumpCondition::Z)),
        0xCD => call(cpu, mmu, None),
        0xCE => adc(cpu, mmu, ArithmeticSource::Immediate),
        0xCF => rst(cpu, mmu, RstAddress::H08),
        0xD0 => ret(cpu, mmu, Some(JumpCondition::NC)),
        0xD1 => pop(cpu, mmu, PushPopTarget::DE),
        0xD2 => jp(cpu, mmu, Some(JumpCondition::NC)),
        0xD4 => call(cpu, mmu, Some(JumpCondition::NC)),
        0xD5 => push(cpu, mmu, PushPopTarget::DE),
        0xD6 => sub(cpu, mmu, ArithmeticSource::Immediate),
        0xD7 => rst(cpu, mmu, RstAddress::H10),
        0xD8 => ret(cpu, mmu, Some(JumpCondition::C)),
        0xD9 => reti(cpu, mmu),
        0xDA => jp(cpu, mmu, Some(JumpCondition::C)),
        0xDC => call(cpu, mmu, Some(JumpCondition::C)),
        0xDE => sbc(cpu, mmu, ArithmeticSource::Immediate),
        0xDF => rst(cpu, mmu, RstAddress::H18),
        0xE0 => ldh_write(cpu, mmu, LDHOffset::Immediate),
        0xE1 => pop(cpu, mmu, PushPopTarget::HL),
        0xE2 => ldh_write(cpu, mmu, LDHOffset::C),
        0xE5 => push(cpu, mmu, PushPopTarget::HL),
        0xE6 => and(cpu, mmu, ArithmeticSource::Immediate),
        0xE7 => rst(cpu, mmu, RstAddress::H20),
        0xE8 => add_sp_e8(cpu, mmu),
        0xE9 => jp_hl(cpu),
        0xEA => ldi_write(cpu, mmu, LDIOffset::Immediate, Register::A.into()),
        0xEE => xor(cpu, mmu, ArithmeticSource::Immediate),
        0xEF => rst(cpu, mmu, RstAddress::H28),
        0xF0 => ldh_read(cpu, mmu, LDHOffset::Immediate),
        0xF1 => pop(cpu, mmu, PushPopTarget::AF),
        0xF2 => ldh_read(cpu, mmu, LDHOffset::C),
        0xF3 => di(cpu),
        0xF5 => push(cpu, mmu, PushPopTarget::AF),
        0xF6 => or(cpu, mmu, ArithmeticSource::Immediate),
        0xF7 => rst(cpu, mmu, RstAddress::H30),
        0xF8 => ld_hl_sp_e8(cpu, mmu),
        0xF9 => ld_word(cpu, mmu, WordRegNoAF::SP.into(), LDWordSource::HL),
        0xFA => ldi_read(cpu, mmu, Register::A, LDIOffset::Immediate),
        0xFB => ei(cpu),
        0xFE => cp(cpu, mmu, ArithmeticSource::Immediate),
        0xFF => rst(cpu, mmu, RstAddress::H38),
        _ => Err(InstructionError::UnknownOpcode(opcode)),
    }
}

fn nop() -> Result<u16, InstructionError> {
    trace!("NOP");

    Ok(4)
}

fn halt(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("HALT");

    cpu.halted = true;

    Ok(4)
}

fn stop(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("STOP");

    cpu.stopped = true;

    Ok(4)
}

fn ei(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("EI");

    cpu.ime.schedule_enable();

    Ok(4)
}

fn di(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("DI");

    cpu.ime.disable();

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

impl From<Register> for LDByteSource {
    fn from(register: Register) -> Self {
        LDByteSource::Register(register)
    }
}

fn ld_byte(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    target: Register,
    source: LDByteSource,
) -> Result<u16, InstructionError> {
    trace!("LD {:?}, {:?}", target, source);

    let (cycles, value) = match source {
        LDByteSource::Register(register) => (4, load_from_register(cpu, register)),
        LDByteSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
    };

    store_to_register(cpu, target, value);

    Ok(cycles)
}

enum LDIOffset {
    Indirect(Indirect),
    Immediate,
}

impl std::fmt::Debug for LDIOffset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LDIOffset::Indirect(indirect) => write!(f, "{:?}", indirect),
            LDIOffset::Immediate => write!(f, "(u16)"),
        }
    }
}

impl From<Indirect> for LDIOffset {
    fn from(indirect: Indirect) -> Self {
        LDIOffset::Indirect(indirect)
    }
}

fn ldi_read(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    target: Register,
    source: LDIOffset,
) -> Result<u16, InstructionError> {
    trace!("LD {:?}, {:?}", target, source);

    let (cycles, address) = match source {
        LDIOffset::Indirect(indirect) => (8, get_indirect_address(cpu, indirect)),
        LDIOffset::Immediate => (16, read_word_from_pc(cpu, mmu)),
    };

    let value = mmu.read_byte(address);
    store_to_register(cpu, target, value);

    Ok(cycles)
}

enum LDIWriteSource {
    Register(Register),
    Immediate,
}

impl std::fmt::Debug for LDIWriteSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LDIWriteSource::Register(register) => write!(f, "{:?}", register),
            LDIWriteSource::Immediate => write!(f, "u8"),
        }
    }
}

impl From<Register> for LDIWriteSource {
    fn from(register: Register) -> Self {
        LDIWriteSource::Register(register)
    }
}

fn ldi_write(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    target: LDIOffset,
    source: LDIWriteSource,
) -> Result<u16, InstructionError> {
    trace!("LD {:?}, {:?}", target, source);

    let address = match target {
        LDIOffset::Indirect(indirect) => get_indirect_address(cpu, indirect),
        LDIOffset::Immediate => read_word_from_pc(cpu, mmu),
    };

    let value = match source {
        LDIWriteSource::Register(register) => load_from_register(cpu, register),
        LDIWriteSource::Immediate => read_byte_from_pc(cpu, mmu),
    };

    mmu.write_byte(address, value);

    let cycles = match (target, source) {
        (LDIOffset::Immediate, _) => 16,
        (_, LDIWriteSource::Immediate) => 12,
        _ => 8,
    };

    Ok(cycles)
}

enum LDHOffset {
    C,
    Immediate,
}

impl std::fmt::Debug for LDHOffset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LDHOffset::C => write!(f, "(FF00+C)"),
            LDHOffset::Immediate => write!(f, "(FF00+u8)"),
        }
    }
}

fn ldh_read(cpu: &mut Cpu, mmu: &mut Mmu, source: LDHOffset) -> Result<u16, InstructionError> {
    trace!("LDH A, {:?}", source);

    let memory_offset = 0xFF00;
    let (cycles, address) = match source {
        LDHOffset::C => (8, memory_offset + cpu.registers.bc.c as u16),
        LDHOffset::Immediate => (12, memory_offset + read_byte_from_pc(cpu, mmu) as u16),
    };

    cpu.registers.af.a = mmu.read_byte(address);

    Ok(cycles)
}

fn ldh_write(cpu: &mut Cpu, mmu: &mut Mmu, target: LDHOffset) -> Result<u16, InstructionError> {
    trace!("LDH {:?}, A", target);

    let memory_offset = 0xFF00;
    let (cycles, address) = match target {
        LDHOffset::C => (8, memory_offset + cpu.registers.bc.c as u16),
        LDHOffset::Immediate => (12, memory_offset + read_byte_from_pc(cpu, mmu) as u16),
    };

    mmu.write_byte(address, cpu.registers.af.a);

    Ok(cycles)
}

#[derive(Debug, Clone, Copy)]
enum WordRegNoAF {
    BC,
    DE,
    HL,
    SP,
}

impl From<WordRegNoAF> for WordReg {
    fn from(target: WordRegNoAF) -> Self {
        match target {
            WordRegNoAF::BC => WordReg::BC,
            WordRegNoAF::DE => WordReg::DE,
            WordRegNoAF::HL => WordReg::HL,
            WordRegNoAF::SP => WordReg::SP,
        }
    }
}

enum LDWordTarget {
    WordRegNoAF(WordRegNoAF),
    Immediate,
}

impl std::fmt::Debug for LDWordTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LDWordTarget::WordRegNoAF(word_register) => write!(f, "{:?}", word_register),
            LDWordTarget::Immediate => write!(f, "(u16)"),
        }
    }
}

impl From<WordRegNoAF> for LDWordTarget {
    fn from(word_register: WordRegNoAF) -> Self {
        LDWordTarget::WordRegNoAF(word_register)
    }
}

enum LDWordSource {
    HL,
    SP,
    Immediate,
}

impl std::fmt::Debug for LDWordSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            LDWordSource::HL => write!(f, "HL"),
            LDWordSource::SP => write!(f, "SP"),
            LDWordSource::Immediate => write!(f, "u16"),
        }
    }
}

fn ld_word(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    target: LDWordTarget,
    source: LDWordSource,
) -> Result<u16, InstructionError> {
    trace!("LD {:?}, {:?}", target, source);

    let (cycles, value) = match source {
        LDWordSource::HL => (8, cpu.registers.hl.into()),
        LDWordSource::SP => (20, cpu.registers.sp),
        LDWordSource::Immediate => (12, read_word_from_pc(cpu, mmu)),
    };

    match target {
        LDWordTarget::WordRegNoAF(word_register) => {
            let word_register: WordReg = word_register.into();
            store_to_word_register(cpu, word_register, value);
        }
        LDWordTarget::Immediate => {
            let address = read_word_from_pc(cpu, mmu);
            mmu.write_word(address, value);
        }
    };

    Ok(cycles)
}

#[derive(Debug)]
enum PushPopTarget {
    AF,
    BC,
    DE,
    HL,
}

impl From<PushPopTarget> for WordReg {
    fn from(target: PushPopTarget) -> Self {
        match target {
            PushPopTarget::AF => WordReg::AF,
            PushPopTarget::BC => WordReg::BC,
            PushPopTarget::DE => WordReg::DE,
            PushPopTarget::HL => WordReg::HL,
        }
    }
}

fn push(cpu: &mut Cpu, mmu: &mut Mmu, target: PushPopTarget) -> Result<u16, InstructionError> {
    trace!("PUSH {:?}", target);

    let word_register: WordReg = target.into();
    let value = load_from_word_register(cpu, word_register);
    push_to_stack(cpu, mmu, value);

    Ok(16)
}

fn pop(cpu: &mut Cpu, mmu: &mut Mmu, target: PushPopTarget) -> Result<u16, InstructionError> {
    trace!("POP {:?}", target);

    let word_register: WordReg = target.into();
    let value = pop_from_stack(cpu, mmu);
    store_to_word_register(cpu, word_register, value);

    Ok(12)
}

enum IncDecTarget {
    Register(Register),
    HLIndirect,
}

impl std::fmt::Debug for IncDecTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            IncDecTarget::Register(register) => write!(f, "{:?}", register),
            IncDecTarget::HLIndirect => write!(f, "(HL)"),
        }
    }
}

impl From<Register> for IncDecTarget {
    fn from(register: Register) -> Self {
        IncDecTarget::Register(register)
    }
}

fn inc_byte(cpu: &mut Cpu, mmu: &mut Mmu, target: IncDecTarget) -> Result<u16, InstructionError> {
    trace!("INC {:?}", target);

    let (cycles, value) = match target {
        IncDecTarget::Register(register) => (4, load_from_register(cpu, register)),
        IncDecTarget::HLIndirect => (12, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = value.wrapping_add(1);

    match target {
        IncDecTarget::Register(register) => store_to_register(cpu, register, result),
        IncDecTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.check_zero(result);
    flags.check_half_carry_add(value, 1);

    Ok(cycles)
}

fn dec_byte(cpu: &mut Cpu, mmu: &mut Mmu, target: IncDecTarget) -> Result<u16, InstructionError> {
    trace!("DEC {:?}", target);

    let (cycles, value) = match target {
        IncDecTarget::Register(register) => (4, load_from_register(cpu, register)),
        IncDecTarget::HLIndirect => (12, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = value.wrapping_sub(1);

    match target {
        IncDecTarget::Register(register) => store_to_register(cpu, register, result),
        IncDecTarget::HLIndirect => mmu.write_byte(get_indirect_address(cpu, Indirect::HL), result),
    }

    let flags = &mut cpu.registers.af.f;
    flags.n = true;
    flags.check_zero(result);
    flags.check_half_carry_sub(value, 1);

    Ok(cycles)
}

fn inc_word(cpu: &mut Cpu, target: WordRegNoAF) -> Result<u16, InstructionError> {
    trace!("INC {:?}", target);

    let word_register: WordReg = target.into();
    let value = load_from_word_register(cpu, word_register);

    let result = value.wrapping_add(1);
    store_to_word_register(cpu, word_register, result);

    Ok(8)
}

fn dec_word(cpu: &mut Cpu, target: WordRegNoAF) -> Result<u16, InstructionError> {
    trace!("DEC {:?}", target);

    let word_register: WordReg = target.into();
    let value = load_from_word_register(cpu, word_register);

    let result = value.wrapping_sub(1);
    store_to_word_register(cpu, word_register, result);

    Ok(8)
}

enum ArithmeticSource {
    Register(Register),
    Immediate,
    HLIndirect,
}

impl std::fmt::Debug for ArithmeticSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            ArithmeticSource::Register(register) => write!(f, "{:?}", register),
            ArithmeticSource::Immediate => write!(f, "u8"),
            ArithmeticSource::HLIndirect => write!(f, "(HL)"),
        }
    }
}

impl From<Register> for ArithmeticSource {
    fn from(register: Register) -> Self {
        ArithmeticSource::Register(register)
    }
}

fn add(cpu: &mut Cpu, mmu: &mut Mmu, source: ArithmeticSource) -> Result<u16, InstructionError> {
    trace!("ADD A, {:?}", source);

    let (cycles, value) = match source {
        ArithmeticSource::Register(register) => (4, load_from_register(cpu, register)),
        ArithmeticSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
        ArithmeticSource::HLIndirect => (8, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let (result, carry) = cpu.registers.af.a.overflowing_add(value);

    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.check_zero(result);
    flags.check_half_carry_add(cpu.registers.af.a, value);
    flags.c = carry;

    cpu.registers.af.a = result;

    Ok(cycles)
}

fn adc(cpu: &mut Cpu, mmu: &mut Mmu, source: ArithmeticSource) -> Result<u16, InstructionError> {
    trace!("ADC A, {:?}", source);

    let (cycles, value) = match source {
        ArithmeticSource::Register(register) => (4, load_from_register(cpu, register)),
        ArithmeticSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
        ArithmeticSource::HLIndirect => (8, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let flags = &mut cpu.registers.af.f;

    let carry = if flags.c { 1 } else { 0 };
    let (value_with_carry, carry_overflow) = value.overflowing_add(carry);
    let (result, overflow) = cpu.registers.af.a.overflowing_add(value_with_carry);

    flags.n = false;
    flags.check_zero(result);
    flags.check_half_carry_add_with_carry(cpu.registers.af.a, value, carry);
    flags.c = carry_overflow || overflow;

    cpu.registers.af.a = result;

    Ok(cycles)
}

fn sub(cpu: &mut Cpu, mmu: &mut Mmu, source: ArithmeticSource) -> Result<u16, InstructionError> {
    trace!("SUB A, {:?}", source);

    let (cycles, value) = match source {
        ArithmeticSource::Register(register) => (4, load_from_register(cpu, register)),
        ArithmeticSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
        ArithmeticSource::HLIndirect => (8, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let (result, borrow) = cpu.registers.af.a.overflowing_sub(value);

    let flags = &mut cpu.registers.af.f;
    flags.n = true;
    flags.check_zero(result);
    flags.check_half_carry_sub(cpu.registers.af.a, value);
    flags.c = borrow;

    cpu.registers.af.a = result;

    Ok(cycles)
}

fn sbc(cpu: &mut Cpu, mmu: &mut Mmu, source: ArithmeticSource) -> Result<u16, InstructionError> {
    trace!("SBC A, {:?}", source);

    let (cycles, value) = match source {
        ArithmeticSource::Register(register) => (4, load_from_register(cpu, register)),
        ArithmeticSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
        ArithmeticSource::HLIndirect => (8, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let flags = &mut cpu.registers.af.f;

    let borrow = if flags.c { 1 } else { 0 };
    let (value_with_borrow, borrow_overflow) = value.overflowing_add(borrow);
    let (result, overflow) = cpu.registers.af.a.overflowing_sub(value_with_borrow);

    flags.n = true;
    flags.check_zero(result);
    flags.check_half_carry_sub_with_borrow(cpu.registers.af.a, value, borrow);
    flags.c = borrow_overflow || overflow;

    cpu.registers.af.a = result;

    Ok(cycles)
}

fn and(cpu: &mut Cpu, mmu: &mut Mmu, source: ArithmeticSource) -> Result<u16, InstructionError> {
    trace!("AND A, {:?}", source);

    let (cycles, value) = match source {
        ArithmeticSource::Register(register) => (4, load_from_register(cpu, register)),
        ArithmeticSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
        ArithmeticSource::HLIndirect => (8, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = cpu.registers.af.a & value;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = true;
    flags.c = false;

    cpu.registers.af.a = result;

    Ok(cycles)
}

fn xor(cpu: &mut Cpu, mmu: &mut Mmu, source: ArithmeticSource) -> Result<u16, InstructionError> {
    trace!("XOR A, {:?}", source);

    let (cycles, value) = match source {
        ArithmeticSource::Register(register) => (4, load_from_register(cpu, register)),
        ArithmeticSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
        ArithmeticSource::HLIndirect => (8, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = cpu.registers.af.a ^ value;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.c = false;

    cpu.registers.af.a = result;

    Ok(cycles)
}

fn or(cpu: &mut Cpu, mmu: &mut Mmu, source: ArithmeticSource) -> Result<u16, InstructionError> {
    trace!("OR A, {:?}", source);

    let (cycles, value) = match source {
        ArithmeticSource::Register(register) => (4, load_from_register(cpu, register)),
        ArithmeticSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
        ArithmeticSource::HLIndirect => (8, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let result = cpu.registers.af.a | value;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.c = false;

    cpu.registers.af.a = result;

    Ok(cycles)
}

fn cp(cpu: &mut Cpu, mmu: &mut Mmu, source: ArithmeticSource) -> Result<u16, InstructionError> {
    trace!("CP A, {:?}", source);

    let (cycles, value) = match source {
        ArithmeticSource::Register(register) => (4, load_from_register(cpu, register)),
        ArithmeticSource::Immediate => (8, read_byte_from_pc(cpu, mmu)),
        ArithmeticSource::HLIndirect => (8, mmu.read_byte(get_indirect_address(cpu, Indirect::HL))),
    };

    let (result, borrow) = cpu.registers.af.a.overflowing_sub(value);

    let flags = &mut cpu.registers.af.f;
    flags.n = true;
    flags.check_zero(result);
    flags.check_half_carry_sub(cpu.registers.af.a, value);
    flags.c = borrow;

    Ok(cycles)
}

fn add_hl(cpu: &mut Cpu, source: WordRegNoAF) -> Result<u16, InstructionError> {
    trace!("ADD HL, {:?}", source);

    let word_register: WordReg = source.into();
    let value = load_from_word_register(cpu, word_register);
    let hl: u16 = cpu.registers.hl.into();

    let (result, carry) = hl.overflowing_add(value);

    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.check_half_carry_add_word(hl, value);
    flags.c = carry;

    cpu.registers.hl = result.into();

    Ok(8)
}

fn add_sp_e8(cpu: &mut Cpu, mmu: &mut Mmu) -> Result<u16, InstructionError> {
    trace!("ADD SP, i8");

    let value = read_byte_from_pc(cpu, mmu);
    let signed_value = value as i8 as i16;
    let sp: u16 = cpu.registers.sp;

    let result = (sp as i16).wrapping_add(signed_value);

    let flags = &mut cpu.registers.af.f;
    flags.z = false;
    flags.n = false;
    flags.check_half_carry_add(sp as u8, value);
    flags.check_carry_add_low_byte(sp, value);

    cpu.registers.sp = result as u16;

    Ok(16)
}

fn ld_hl_sp_e8(cpu: &mut Cpu, mmu: &mut Mmu) -> Result<u16, InstructionError> {
    trace!("LD HL, SP+i8");

    let value = read_byte_from_pc(cpu, mmu);
    let signed_value = value as i8 as i16;
    let sp: u16 = cpu.registers.sp;

    let result = (sp as i16).wrapping_add(signed_value);

    let flags = &mut cpu.registers.af.f;
    flags.z = false;
    flags.n = false;
    flags.check_half_carry_add(sp as u8, value);
    flags.check_carry_add_low_byte(sp, value);

    cpu.registers.hl = (result as u16).into();

    Ok(12)
}

#[derive(Debug)]
enum JumpCondition {
    C,
    Z,
    NC,
    NZ,
}

fn jr(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    condition: Option<JumpCondition>,
) -> Result<u16, InstructionError> {
    if let Some(cond) = &condition {
        trace!("JR {:?}, i8", cond);
    } else {
        trace!("JR i8");
    }

    let offset = read_byte_from_pc(cpu, mmu) as i8;

    let should_jump = match condition {
        None => true,
        Some(JumpCondition::C) => cpu.registers.af.f.c,
        Some(JumpCondition::Z) => cpu.registers.af.f.z,
        Some(JumpCondition::NC) => !cpu.registers.af.f.c,
        Some(JumpCondition::NZ) => !cpu.registers.af.f.z,
    };

    let mut cycles = 8;
    if should_jump {
        cycles = 12;
        cpu.registers.pc = cpu.registers.pc.wrapping_add(offset as u16);
    }

    Ok(cycles)
}

fn jp(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    condition: Option<JumpCondition>,
) -> Result<u16, InstructionError> {
    if let Some(cond) = &condition {
        trace!("JP {:?}, u16", cond);
    } else {
        trace!("JP u16");
    }

    let address = read_word_from_pc(cpu, mmu);

    let should_jump = match condition {
        None => true,
        Some(JumpCondition::C) => cpu.registers.af.f.c,
        Some(JumpCondition::Z) => cpu.registers.af.f.z,
        Some(JumpCondition::NC) => !cpu.registers.af.f.c,
        Some(JumpCondition::NZ) => !cpu.registers.af.f.z,
    };

    let mut cycles = 12;
    if should_jump {
        cycles = 16;
        cpu.registers.pc = address;
    }

    Ok(cycles)
}

fn jp_hl(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("JP (HL)");

    cpu.registers.pc = cpu.registers.hl.into();

    Ok(4)
}

fn call(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    condition: Option<JumpCondition>,
) -> Result<u16, InstructionError> {
    if let Some(cond) = &condition {
        trace!("CALL {:?}, u16", cond);
    } else {
        trace!("CALL u16");
    }

    let address = read_word_from_pc(cpu, mmu);

    let should_call = match condition {
        None => true,
        Some(JumpCondition::C) => cpu.registers.af.f.c,
        Some(JumpCondition::Z) => cpu.registers.af.f.z,
        Some(JumpCondition::NC) => !cpu.registers.af.f.c,
        Some(JumpCondition::NZ) => !cpu.registers.af.f.z,
    };

    let mut cycles = 12;
    if should_call {
        cycles = 24;
        push_to_stack(cpu, mmu, cpu.registers.pc);
        cpu.registers.pc = address;
    }

    Ok(cycles)
}

fn ret(
    cpu: &mut Cpu,
    mmu: &mut Mmu,
    condition: Option<JumpCondition>,
) -> Result<u16, InstructionError> {
    if let Some(cond) = &condition {
        trace!("RET {:?}", cond);
    } else {
        trace!("RET");
    }

    let should_return = match condition {
        None => true,
        Some(JumpCondition::C) => cpu.registers.af.f.c,
        Some(JumpCondition::Z) => cpu.registers.af.f.z,
        Some(JumpCondition::NC) => !cpu.registers.af.f.c,
        Some(JumpCondition::NZ) => !cpu.registers.af.f.z,
    };

    let mut cycles = 8;
    if should_return {
        cycles = if condition.is_some() { 20 } else { 16 };
        cpu.registers.pc = pop_from_stack(cpu, mmu);
    }

    Ok(cycles)
}

fn reti(cpu: &mut Cpu, mmu: &mut Mmu) -> Result<u16, InstructionError> {
    trace!("RETI");

    cpu.registers.pc = pop_from_stack(cpu, mmu);
    cpu.ime.enable();

    Ok(16)
}

#[derive(Clone, Copy)]
enum RstAddress {
    H00 = 0x00,
    H08 = 0x08,
    H10 = 0x10,
    H18 = 0x18,
    H20 = 0x20,
    H28 = 0x28,
    H30 = 0x30,
    H38 = 0x38,
}

impl std::fmt::Debug for RstAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            RstAddress::H00 => write!(f, "00h"),
            RstAddress::H08 => write!(f, "08h"),
            RstAddress::H10 => write!(f, "10h"),
            RstAddress::H18 => write!(f, "18h"),
            RstAddress::H20 => write!(f, "20h"),
            RstAddress::H28 => write!(f, "28h"),
            RstAddress::H30 => write!(f, "30h"),
            RstAddress::H38 => write!(f, "38h"),
        }
    }
}

fn rst(cpu: &mut Cpu, mmu: &mut Mmu, address: RstAddress) -> Result<u16, InstructionError> {
    trace!("RST {:?}", address);

    push_to_stack(cpu, mmu, cpu.registers.pc);
    cpu.registers.pc = address as u16;

    Ok(16)
}

fn rla(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("RLA");

    let flags = &mut cpu.registers.af.f;
    let carry = flags.c as u8;

    flags.z = false;
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(cpu.registers.af.a, 7);

    cpu.registers.af.a = (cpu.registers.af.a << 1) | carry;

    Ok(4)
}

fn rlca(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("RLCA");

    let flags = &mut cpu.registers.af.f;
    flags.z = false;
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(cpu.registers.af.a, 7);

    cpu.registers.af.a = cpu.registers.af.a.rotate_left(1);

    Ok(4)
}

fn rra(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("RRA");

    let flags = &mut cpu.registers.af.f;
    let carry = flags.c as u8;

    flags.z = false;
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(cpu.registers.af.a, 0);

    cpu.registers.af.a = (cpu.registers.af.a >> 1) | (carry << 7);

    Ok(4)
}

fn rrca(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("RRCA");

    let flags = &mut cpu.registers.af.f;
    flags.z = false;
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(cpu.registers.af.a, 0);

    cpu.registers.af.a = cpu.registers.af.a.rotate_right(1);

    Ok(4)
}

fn daa(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("DAA");

    let flags = &mut cpu.registers.af.f;
    let mut correction = 0;
    let mut carry = false;

    if (!flags.n && (cpu.registers.af.a & 0xF) > 0x9) || flags.h {
        correction |= 0x06;
    }

    if (!flags.n && cpu.registers.af.a > 0x99) || flags.c {
        correction |= 0x60;
        carry = true;
    }

    cpu.registers.af.a = if !flags.n {
        cpu.registers.af.a.wrapping_add(correction)
    } else {
        cpu.registers.af.a.wrapping_sub(correction)
    };

    flags.check_zero(cpu.registers.af.a);
    flags.h = false;
    if !flags.n {
        flags.c = carry
    };

    Ok(4)
}

fn cpl(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("CPL");

    cpu.registers.af.a = !cpu.registers.af.a;

    let flags = &mut cpu.registers.af.f;
    flags.n = true;
    flags.h = true;

    Ok(4)
}

fn scf(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("SCF");

    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.h = false;
    flags.c = true;

    Ok(4)
}

fn ccf(cpu: &mut Cpu) -> Result<u16, InstructionError> {
    trace!("CCF");

    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.h = false;
    flags.c = !flags.c;

    Ok(4)
}
