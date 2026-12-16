use crate::{cpu::Cpu, mmu::Mmu};

pub trait Operand<T> {
    const VALUE: T;
}

macro_rules! impl_operand {
    ($enum:ident, $($variant:ident),*) => {
        $(
            pub struct $variant;

            impl super::Operand<super::$enum> for $variant {
                const VALUE: super::$enum = super::$enum::$variant;
            }
        )*
    };
}

#[derive(Debug, Clone, Copy)]
pub enum ByteRegister {
    A,
    F,
    B,
    C,
    D,
    E,
    H,
    L,
    W,
    Z,
    SPHigh,
    SPLow,
    PCHigh,
    PCLow,
}

pub mod reg {
    impl_operand!(ByteRegister, A, F, B, C, D, E, H, L, W, Z);
    impl_operand!(ByteRegister, SPHigh, SPLow, PCHigh, PCLow);
}

const LDH_OFFSET: u16 = 0xFF00;

#[derive(Clone, Copy)]
pub enum Indirect {
    BC,
    DE,
    HL,
    HLPlus,
    HLMinus,
    SP,
    SPPlus,
    SPMinus,
    WZ,
    WZPlus,
    FF00PlusC,
    FF00PlusZ,
}

impl std::fmt::Debug for Indirect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Indirect::BC => write!(f, "(BC)"),
            Indirect::DE => write!(f, "(DE)"),
            Indirect::HL => write!(f, "(HL)"),
            Indirect::HLPlus => write!(f, "(HL+)"),
            Indirect::HLMinus => write!(f, "(HL-)"),
            Indirect::SP => write!(f, "(SP)"),
            Indirect::SPPlus => write!(f, "(SP+)"),
            Indirect::SPMinus => write!(f, "(SP-)"),
            Indirect::WZ => write!(f, "(u16)"),
            Indirect::WZPlus => write!(f, "(u16+)"),
            Indirect::FF00PlusC => write!(f, "(FF00+C)"),
            Indirect::FF00PlusZ => write!(f, "(FF00+u8)"),
        }
    }
}

pub mod ind {
    impl_operand!(
        Indirect, BC, DE, HL, HLPlus, HLMinus, SP, SPPlus, SPMinus, WZ, WZPlus, FF00PlusC,
        FF00PlusZ
    );
}

#[derive(Debug, Clone, Copy)]
pub enum WordRegister {
    AF,
    BC,
    DE,
    HL,
    SP,
    PC,
    WZ,
}

pub mod word_reg {
    impl_operand!(WordRegister, AF, BC, DE, HL, SP, PC, WZ);
}

#[derive(Clone, Copy)]
pub enum RstAddress {
    H00 = 0x00,
    H08 = 0x08,
    H10 = 0x10,
    H18 = 0x18,
    H20 = 0x20,
    H28 = 0x28,
    H30 = 0x30,
    H38 = 0x38,
}

pub mod rst {
    impl_operand!(RstAddress, H00, H08, H10, H18, H20, H28, H30, H38);
}

#[derive(Debug)]
pub enum JumpCondition {
    C,
    Z,
    NC,
    NZ,
}

pub mod cond {
    impl_operand!(JumpCondition, C, Z, NC, NZ);
}

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum SelectedBit {
    Bit0,
    Bit1,
    Bit2,
    Bit3,
    Bit4,
    Bit5,
    Bit6,
    Bit7,
}

pub mod bit {
    impl_operand!(SelectedBit, Bit0, Bit1, Bit2, Bit3, Bit4, Bit5, Bit6, Bit7);
}

pub fn read_byte_from_pc(cpu: &mut Cpu, mmu: &Mmu) -> u8 {
    let byte = mmu.read_byte(cpu.registers.pc);
    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);

    byte
}

pub fn load_from_register(cpu: &mut Cpu, register: ByteRegister) -> u8 {
    match register {
        ByteRegister::A => cpu.registers.af.a,
        ByteRegister::F => cpu.registers.af.f.into(),
        ByteRegister::B => cpu.registers.bc.b,
        ByteRegister::C => cpu.registers.bc.c,
        ByteRegister::D => cpu.registers.de.d,
        ByteRegister::E => cpu.registers.de.e,
        ByteRegister::H => cpu.registers.hl.h,
        ByteRegister::L => cpu.registers.hl.l,
        ByteRegister::W => cpu.registers.wz.w,
        ByteRegister::Z => cpu.registers.wz.z,
        ByteRegister::SPHigh => (cpu.registers.sp >> 8) as u8,
        ByteRegister::SPLow => cpu.registers.sp as u8,
        ByteRegister::PCHigh => (cpu.registers.pc >> 8) as u8,
        ByteRegister::PCLow => cpu.registers.pc as u8,
    }
}

pub fn store_to_register(cpu: &mut Cpu, register: ByteRegister, value: u8) {
    match register {
        ByteRegister::A => cpu.registers.af.a = value,
        ByteRegister::F => cpu.registers.af.f = value.into(),
        ByteRegister::B => cpu.registers.bc.b = value,
        ByteRegister::C => cpu.registers.bc.c = value,
        ByteRegister::D => cpu.registers.de.d = value,
        ByteRegister::E => cpu.registers.de.e = value,
        ByteRegister::H => cpu.registers.hl.h = value,
        ByteRegister::L => cpu.registers.hl.l = value,
        ByteRegister::W => cpu.registers.wz.w = value,
        ByteRegister::Z => cpu.registers.wz.z = value,
        ByteRegister::SPHigh => {
            cpu.registers.sp = (cpu.registers.sp & 0x00FF) | ((value as u16) << 8)
        }
        ByteRegister::SPLow => cpu.registers.sp = (cpu.registers.sp & 0xFF00) | value as u16,
        ByteRegister::PCHigh => {
            cpu.registers.pc = (cpu.registers.pc & 0x00FF) | ((value as u16) << 8)
        }
        ByteRegister::PCLow => cpu.registers.pc = (cpu.registers.pc & 0xFF00) | value as u16,
    }
}

pub fn load_from_word_register(cpu: &mut Cpu, word_register: WordRegister) -> u16 {
    match word_register {
        WordRegister::AF => cpu.registers.af.into(),
        WordRegister::BC => cpu.registers.bc.into(),
        WordRegister::DE => cpu.registers.de.into(),
        WordRegister::HL => cpu.registers.hl.into(),
        WordRegister::SP => cpu.registers.sp,
        WordRegister::PC => cpu.registers.pc,
        WordRegister::WZ => cpu.registers.wz.into(),
    }
}

pub fn store_to_word_register(cpu: &mut Cpu, word_register: WordRegister, value: u16) {
    match word_register {
        WordRegister::AF => cpu.registers.af = value.into(),
        WordRegister::BC => cpu.registers.bc = value.into(),
        WordRegister::DE => cpu.registers.de = value.into(),
        WordRegister::HL => cpu.registers.hl = value.into(),
        WordRegister::SP => cpu.registers.sp = value,
        WordRegister::PC => cpu.registers.pc = value,
        WordRegister::WZ => cpu.registers.wz = value.into(),
    }
}

pub fn get_indirect_address(cpu: &mut Cpu, indirect: Indirect) -> u16 {
    let address = match indirect {
        Indirect::BC => cpu.registers.bc.into(),
        Indirect::DE => cpu.registers.de.into(),
        Indirect::HL | Indirect::HLPlus | Indirect::HLMinus => cpu.registers.hl.into(),
        Indirect::SP | Indirect::SPPlus | Indirect::SPMinus => cpu.registers.sp,
        Indirect::WZ | Indirect::WZPlus => cpu.registers.wz.into(),
        Indirect::FF00PlusC => LDH_OFFSET + cpu.registers.bc.c as u16,
        Indirect::FF00PlusZ => LDH_OFFSET + cpu.registers.wz.z as u16,
    };

    match indirect {
        Indirect::HLPlus => cpu.registers.hl += 1,
        Indirect::HLMinus => cpu.registers.hl -= 1,
        Indirect::SPPlus => cpu.registers.sp = cpu.registers.sp.wrapping_add(1),
        Indirect::SPMinus => cpu.registers.sp = cpu.registers.sp.wrapping_sub(1),
        Indirect::WZPlus => cpu.registers.wz = u16::from(cpu.registers.wz).wrapping_add(1).into(),
        _ => {}
    }

    address
}

pub fn ld_r_r<T: Operand<ByteRegister>, S: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, S::VALUE);
    store_to_register(cpu, T::VALUE, value);
}

pub fn ld_r_u8<R: Operand<ByteRegister>>(cpu: &mut Cpu, mmu: &Mmu) {
    let value = read_byte_from_pc(cpu, mmu);
    store_to_register(cpu, R::VALUE, value);
}

pub fn ld_r_indirect<R: Operand<ByteRegister>, I: Operand<Indirect>>(cpu: &mut Cpu, mmu: &Mmu) {
    let address = get_indirect_address(cpu, I::VALUE);
    let value = mmu.read_byte(address);
    store_to_register(cpu, R::VALUE, value);
}

pub fn ld_indirect_r<I: Operand<Indirect>, R: Operand<ByteRegister>>(cpu: &mut Cpu, mmu: &mut Mmu) {
    let address = get_indirect_address(cpu, I::VALUE);
    let value = load_from_register(cpu, R::VALUE);
    mmu.write_byte(address, value);
}

pub fn ld_rr_rr<T: Operand<WordRegister>, S: Operand<WordRegister>>(cpu: &mut Cpu) {
    let value = load_from_word_register(cpu, S::VALUE);
    store_to_word_register(cpu, T::VALUE, value);
}

pub fn inc_rr<RR: Operand<WordRegister>>(cpu: &mut Cpu) {
    let value = load_from_word_register(cpu, RR::VALUE).wrapping_add(1);
    store_to_word_register(cpu, RR::VALUE, value);
}

pub fn dec_rr<RR: Operand<WordRegister>>(cpu: &mut Cpu) {
    let value = load_from_word_register(cpu, RR::VALUE).wrapping_sub(1);
    store_to_word_register(cpu, RR::VALUE, value);
}

pub fn add_a_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let (result, carry) = cpu.registers.af.a.overflowing_add(value);

    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.check_zero(result);
    flags.check_half_carry_add(cpu.registers.af.a, value);
    flags.c = carry;

    cpu.registers.af.a = result;
}

pub fn adc_a_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let flags = &mut cpu.registers.af.f;

    let carry = if flags.c { 1 } else { 0 };
    let (value_with_carry, carry_overflow) = value.overflowing_add(carry);
    let (result, overflow) = cpu.registers.af.a.overflowing_add(value_with_carry);

    flags.n = false;
    flags.check_zero(result);
    flags.check_half_carry_add_with_carry(cpu.registers.af.a, value, carry);
    flags.c = carry_overflow || overflow;

    cpu.registers.af.a = result;
}

pub fn sub_a_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let (result, borrow) = cpu.registers.af.a.overflowing_sub(value);

    let flags = &mut cpu.registers.af.f;
    flags.n = true;
    flags.check_zero(result);
    flags.check_half_carry_sub(cpu.registers.af.a, value);
    flags.c = borrow;

    cpu.registers.af.a = result;
}

pub fn sbc_a_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let flags = &mut cpu.registers.af.f;

    let borrow = if flags.c { 1 } else { 0 };
    let (value_with_borrow, borrow_overflow) = value.overflowing_add(borrow);
    let (result, overflow) = cpu.registers.af.a.overflowing_sub(value_with_borrow);

    flags.n = true;
    flags.check_zero(result);
    flags.check_half_carry_sub_with_borrow(cpu.registers.af.a, value, borrow);
    flags.c = borrow_overflow || overflow;

    cpu.registers.af.a = result;
}

pub fn and_a_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let result = cpu.registers.af.a & value;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = true;
    flags.c = false;

    cpu.registers.af.a = result;
}

pub fn xor_a_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let result = cpu.registers.af.a ^ value;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.c = false;

    cpu.registers.af.a = result;
}

pub fn or_a_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let result = cpu.registers.af.a | value;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.c = false;

    cpu.registers.af.a = result;
}

pub fn cp_a_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let (result, borrow) = cpu.registers.af.a.overflowing_sub(value);

    let flags = &mut cpu.registers.af.f;
    flags.n = true;
    flags.check_zero(result);
    flags.check_half_carry_sub(cpu.registers.af.a, value);
    flags.c = borrow;
}

pub fn add_hl_rr<RR: Operand<WordRegister>>(cpu: &mut Cpu) {
    let value = load_from_word_register(cpu, RR::VALUE);
    let hl: u16 = cpu.registers.hl.into();

    let (result, carry) = hl.overflowing_add(value);

    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.check_half_carry_add_word(hl, value);
    flags.c = carry;

    cpu.registers.hl = result.into();
}

pub fn ld_rr_sp_plus_z<RR: Operand<WordRegister>>(cpu: &mut Cpu) {
    let value = cpu.registers.wz.z;
    let sp = cpu.registers.sp;

    let flags = &mut cpu.registers.af.f;
    flags.z = false;
    flags.n = false;
    flags.check_half_carry_add(sp as u8, value);
    flags.check_carry_add_low_byte(sp, value);

    let result = sp.wrapping_add(value as i8 as u16);
    store_to_word_register(cpu, RR::VALUE, result);
}

pub fn inc_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);
    let result = value.wrapping_add(1);

    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.check_zero(result);
    flags.check_half_carry_add(value, 1);

    store_to_register(cpu, R::VALUE, result);
}

pub fn dec_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);
    let result = value.wrapping_sub(1);

    let flags = &mut cpu.registers.af.f;
    flags.n = true;
    flags.check_zero(result);
    flags.check_half_carry_sub(value, 1);

    store_to_register(cpu, R::VALUE, result);
}

pub fn rlca(cpu: &mut Cpu) {
    let flags = &mut cpu.registers.af.f;
    flags.z = false;
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(cpu.registers.af.a, 7);

    cpu.registers.af.a = cpu.registers.af.a.rotate_left(1);
}

pub fn rrca(cpu: &mut Cpu) {
    let flags = &mut cpu.registers.af.f;
    flags.z = false;
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(cpu.registers.af.a, 0);

    cpu.registers.af.a = cpu.registers.af.a.rotate_right(1);
}

pub fn rla(cpu: &mut Cpu) {
    let flags = &mut cpu.registers.af.f;
    let carry = flags.c as u8;

    flags.z = false;
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(cpu.registers.af.a, 7);

    cpu.registers.af.a = (cpu.registers.af.a << 1) | carry;
}

pub fn rra(cpu: &mut Cpu) {
    let flags = &mut cpu.registers.af.f;
    let carry = flags.c as u8;

    flags.z = false;
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(cpu.registers.af.a, 0);

    cpu.registers.af.a = (cpu.registers.af.a >> 1) | (carry << 7);
}

pub fn daa(cpu: &mut Cpu) {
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
}

pub fn cpl(cpu: &mut Cpu) {
    cpu.registers.af.a = !cpu.registers.af.a;

    let flags = &mut cpu.registers.af.f;
    flags.n = true;
    flags.h = true;
}

pub fn scf(cpu: &mut Cpu) {
    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.h = false;
    flags.c = true;
}

pub fn ccf(cpu: &mut Cpu) {
    let flags = &mut cpu.registers.af.f;
    flags.n = false;
    flags.h = false;
    flags.c = !flags.c;
}

pub fn rlc_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let result = value.rotate_left(1);

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 7);

    store_to_register(cpu, R::VALUE, result);
}

pub fn rrc_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let result = value.rotate_right(1);

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    store_to_register(cpu, R::VALUE, result);
}

pub fn rl_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let flags = &mut cpu.registers.af.f;
    let carry = flags.c as u8;
    let result = (value << 1) | carry;

    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 7);

    store_to_register(cpu, R::VALUE, result);
}

pub fn rr_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let flags = &mut cpu.registers.af.f;
    let carry_into_msb = (flags.c as u8) << 7;
    let result = (value >> 1) | carry_into_msb;

    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    store_to_register(cpu, R::VALUE, result);
}

pub fn sla_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let result = value << 1;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 7);

    store_to_register(cpu, R::VALUE, result);
}

pub fn sra_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let msb = value & 0x80;
    let result = (value >> 1) | msb;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    store_to_register(cpu, R::VALUE, result);
}

pub fn swap_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let low_nibble = value >> 4;
    let high_nibble = value << 4;
    let result = low_nibble | high_nibble;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.c = false;

    store_to_register(cpu, R::VALUE, result);
}

pub fn srl_r<R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let result = value >> 1;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = false;
    flags.set_carry_from_bit(value, 0);

    store_to_register(cpu, R::VALUE, result);
}

pub fn bit_b_r<B: Operand<SelectedBit>, R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let mask = 1 << B::VALUE as u8;
    let result = value & mask;

    let flags = &mut cpu.registers.af.f;
    flags.check_zero(result);
    flags.n = false;
    flags.h = true;
}

pub fn res_b_r<B: Operand<SelectedBit>, R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let mask = !(1 << B::VALUE as u8);
    let result = value & mask;

    store_to_register(cpu, R::VALUE, result);
}

pub fn set_b_r<B: Operand<SelectedBit>, R: Operand<ByteRegister>>(cpu: &mut Cpu) {
    let value = load_from_register(cpu, R::VALUE);

    let mask = 1 << B::VALUE as u8;
    let result = value | mask;

    store_to_register(cpu, R::VALUE, result);
}

pub fn jr_z(cpu: &mut Cpu) {
    cpu.registers.pc = cpu
        .registers
        .pc
        .wrapping_add(cpu.registers.wz.z as i8 as u16);
}

pub fn jp_rr<RR: Operand<WordRegister>>(cpu: &mut Cpu) {
    cpu.registers.pc = load_from_word_register(cpu, RR::VALUE);
}

pub fn jp_rst<A: Operand<RstAddress>>(cpu: &mut Cpu) {
    cpu.registers.pc = A::VALUE as u16;
}

pub fn condition<C: Operand<JumpCondition>>(cpu: &Cpu) -> bool {
    match C::VALUE {
        JumpCondition::C => cpu.registers.af.f.c,
        JumpCondition::Z => cpu.registers.af.f.z,
        JumpCondition::NC => !cpu.registers.af.f.c,
        JumpCondition::NZ => !cpu.registers.af.f.z,
    }
}

pub fn fetch_opcode(cpu: &mut Cpu, mmu: &Mmu) {
    cpu.ir = mmu.read_byte(cpu.registers.pc).into();

    if cpu.halted && !cpu.ime.is_enabled() && mmu.interrupts.has_pending() {
        cpu.halted = false;
        return;
    }

    cpu.registers.pc = cpu.registers.pc.wrapping_add(1);
}

pub fn idle(_cpu: &mut Cpu) {}

pub fn stop(cpu: &mut Cpu) {
    cpu.stopped = true;
}

pub fn halt(cpu: &mut Cpu) {
    cpu.halted = true;
}

pub fn di(cpu: &mut Cpu) {
    cpu.ime.disable();
}

pub fn ei(cpu: &mut Cpu) {
    cpu.ime.schedule_enable();
}
