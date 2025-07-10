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

#[derive(Clone, Copy)]
pub enum Indirect {
    BC,
    DE,
    HL,
    HLPlus,
    HLMinus,
}

impl std::fmt::Debug for Indirect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Indirect::BC => write!(f, "(BC)"),
            Indirect::DE => write!(f, "(DE)"),
            Indirect::HL => write!(f, "(HL)"),
            Indirect::HLPlus => write!(f, "(HL+)"),
            Indirect::HLMinus => write!(f, "(HL-)"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum WordReg {
    AF,
    BC,
    DE,
    HL,
    SP,
}

pub fn read_byte_from_pc(cpu: &mut Cpu, mmu: &mut Mmu) -> u8 {
    let byte = mmu.read_byte(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);

    byte
}

pub fn read_word_from_pc(cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    let word = mmu.read_word(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(2);

    word
}

pub fn push_to_stack(cpu: &mut Cpu, mmu: &mut Mmu, value: u16) {
    cpu.registers.sp = cpu.registers.sp.wrapping_sub(2);
    mmu.write_word(cpu.registers.sp, value);
}

pub fn pop_from_stack(cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    let value = mmu.read_word(cpu.registers.sp);
    cpu.registers.sp = cpu.registers.sp.wrapping_add(2);
    value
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

pub fn load_from_word_register(cpu: &mut Cpu, word_register: WordReg) -> u16 {
    match word_register {
        WordReg::AF => cpu.registers.af.into(),
        WordReg::BC => cpu.registers.bc.into(),
        WordReg::DE => cpu.registers.de.into(),
        WordReg::HL => cpu.registers.hl.into(),
        WordReg::SP => cpu.registers.sp,
    }
}

pub fn store_to_word_register(cpu: &mut Cpu, word_register: WordReg, value: u16) {
    match word_register {
        WordReg::AF => cpu.registers.af = value.into(),
        WordReg::BC => cpu.registers.bc = value.into(),
        WordReg::DE => cpu.registers.de = value.into(),
        WordReg::HL => cpu.registers.hl = value.into(),
        WordReg::SP => cpu.registers.sp = value,
    }
}

pub fn get_indirect_address(cpu: &mut Cpu, indirect: Indirect) -> u16 {
    let address = match indirect {
        Indirect::BC => cpu.registers.bc.into(),
        Indirect::DE => cpu.registers.de.into(),
        Indirect::HL | Indirect::HLPlus | Indirect::HLMinus => cpu.registers.hl.into(),
    };

    match indirect {
        Indirect::HLPlus => cpu.registers.hl += 1,
        Indirect::HLMinus => cpu.registers.hl -= 1,
        _ => {}
    }

    address
}
