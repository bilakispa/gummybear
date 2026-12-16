use super::{
    helpers::{
        adc_a_r, add_a_r, add_hl_rr, and_a_r, ccf, cond, condition, cp_a_r, cpl, daa, dec_r,
        dec_rr, di, ei, halt, idle, inc_r, inc_rr, ind, jp_rr, jp_rst, jr_z, ld_indirect_r,
        ld_r_indirect, ld_r_r, ld_r_u8, ld_rr_rr, ld_rr_sp_plus_z, or_a_r, reg, rla, rlca, rra,
        rrca, rst, sbc_a_r, scf, stop, sub_a_r, word_reg, xor_a_r,
    },
    Instruction,
    MCycle::{Internal, Read, Write},
};

pub fn decode(opcode: u8) -> Option<Instruction> {
    let instruction = match opcode {
        0x00 => Instruction::new("NOP", &[]),
        0x01 => Instruction::new(
            "LD BC, u16",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(|cpu, mmu| {
                    ld_r_u8::<reg::W>(cpu, mmu);
                    ld_rr_rr::<word_reg::BC, word_reg::WZ>(cpu);
                }),
            ],
        ),
        0x02 => Instruction::new("LD (BC), A", &[Write(ld_indirect_r::<ind::BC, reg::A>)]),
        0x03 => Instruction::new("INC BC", &[Internal(inc_rr::<word_reg::BC>)]),
        0x04 => Instruction::new("INC B", &[]).overlap(inc_r::<reg::B>),
        0x05 => Instruction::new("DEC B", &[]).overlap(dec_r::<reg::B>),
        0x06 => Instruction::new("LD B, u8", &[Read(ld_r_u8::<reg::B>)]),
        0x07 => Instruction::new("RLCA", &[]).overlap(rlca),
        0x08 => Instruction::new(
            "LD (u16), SP",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(ld_r_u8::<reg::W>),
                Write(ld_indirect_r::<ind::WZPlus, reg::SPLow>),
                Write(ld_indirect_r::<ind::WZ, reg::SPHigh>),
            ],
        ),
        0x09 => Instruction::new("ADD HL, BC", &[Internal(add_hl_rr::<word_reg::BC>)]),
        0x0A => Instruction::new("LD A, (BC)", &[Read(ld_r_indirect::<reg::A, ind::BC>)]),
        0x0B => Instruction::new("DEC BC", &[Internal(dec_rr::<word_reg::BC>)]),
        0x0C => Instruction::new("INC C", &[]).overlap(inc_r::<reg::C>),
        0x0D => Instruction::new("DEC C", &[]).overlap(dec_r::<reg::C>),
        0x0E => Instruction::new("LD C, u8", &[Read(ld_r_u8::<reg::C>)]),
        0x0F => Instruction::new("RRCA", &[]).overlap(rrca),
        0x10 => Instruction::new("STOP", &[]).overlap(stop),
        0x11 => Instruction::new(
            "LD DE, u16",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(|cpu, mmu| {
                    ld_r_u8::<reg::W>(cpu, mmu);
                    ld_rr_rr::<word_reg::DE, word_reg::WZ>(cpu);
                }),
            ],
        ),
        0x12 => Instruction::new("LD (DE), A", &[Write(ld_indirect_r::<ind::DE, reg::A>)]),
        0x13 => Instruction::new("INC DE", &[Internal(inc_rr::<word_reg::DE>)]),
        0x14 => Instruction::new("INC D", &[]).overlap(inc_r::<reg::D>),
        0x15 => Instruction::new("DEC D", &[]).overlap(dec_r::<reg::D>),
        0x16 => Instruction::new("LD D, u8", &[Read(ld_r_u8::<reg::D>)]),
        0x17 => Instruction::new("RLA", &[]).overlap(rla),
        0x18 => Instruction::new("JR i8", &[Read(ld_r_u8::<reg::Z>), Internal(jr_z)]),
        0x19 => Instruction::new("ADD HL, DE", &[Internal(add_hl_rr::<word_reg::DE>)]),
        0x1A => Instruction::new("LD A, (DE)", &[Read(ld_r_indirect::<reg::A, ind::DE>)]),
        0x1B => Instruction::new("DEC DE", &[Internal(dec_rr::<word_reg::DE>)]),
        0x1C => Instruction::new("INC E", &[]).overlap(inc_r::<reg::E>),
        0x1D => Instruction::new("DEC E", &[]).overlap(dec_r::<reg::E>),
        0x1E => Instruction::new("LD E, u8", &[Read(ld_r_u8::<reg::E>)]),
        0x1F => Instruction::new("RRA", &[]).overlap(rra),
        0x20 => Instruction::new("JR NZ, i8", &[Read(ld_r_u8::<reg::Z>)])
            .branch(condition::<cond::NZ>, &[Internal(jr_z)]),
        0x21 => Instruction::new(
            "LD HL, u16",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(|cpu, mmu| {
                    ld_r_u8::<reg::W>(cpu, mmu);
                    ld_rr_rr::<word_reg::HL, word_reg::WZ>(cpu);
                }),
            ],
        ),
        0x22 => Instruction::new(
            "LD (HL+), A",
            &[Write(ld_indirect_r::<ind::HLPlus, reg::A>)],
        ),
        0x23 => Instruction::new("INC HL", &[Internal(inc_rr::<word_reg::HL>)]),
        0x24 => Instruction::new("INC H", &[]).overlap(inc_r::<reg::H>),
        0x25 => Instruction::new("DEC H", &[]).overlap(dec_r::<reg::H>),
        0x26 => Instruction::new("LD H, u8", &[Read(ld_r_u8::<reg::H>)]),
        0x27 => Instruction::new("DAA", &[]).overlap(daa),
        0x28 => Instruction::new("JR Z, i8", &[Read(ld_r_u8::<reg::Z>)])
            .branch(condition::<cond::Z>, &[Internal(jr_z)]),
        0x29 => Instruction::new("ADD HL, HL", &[Internal(add_hl_rr::<word_reg::HL>)]),
        0x2A => Instruction::new("LD A, (HL+)", &[Read(ld_r_indirect::<reg::A, ind::HLPlus>)]),
        0x2B => Instruction::new("DEC HL", &[Internal(dec_rr::<word_reg::HL>)]),
        0x2C => Instruction::new("INC L", &[]).overlap(inc_r::<reg::L>),
        0x2D => Instruction::new("DEC L", &[]).overlap(dec_r::<reg::L>),
        0x2E => Instruction::new("LD L, u8", &[Read(ld_r_u8::<reg::L>)]),
        0x2F => Instruction::new("CPL", &[]).overlap(cpl),
        0x30 => Instruction::new("JR NC, i8", &[Read(ld_r_u8::<reg::Z>)])
            .branch(condition::<cond::NC>, &[Internal(jr_z)]),
        0x31 => Instruction::new(
            "LD SP, u16",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(|cpu, mmu| {
                    ld_r_u8::<reg::W>(cpu, mmu);
                    ld_rr_rr::<word_reg::SP, word_reg::WZ>(cpu);
                }),
            ],
        ),
        0x32 => Instruction::new(
            "LD (HL-), A",
            &[Write(ld_indirect_r::<ind::HLMinus, reg::A>)],
        ),
        0x33 => Instruction::new("INC SP", &[Internal(inc_rr::<word_reg::SP>)]),
        0x34 => Instruction::new(
            "INC (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    inc_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x35 => Instruction::new(
            "DEC (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    dec_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x36 => Instruction::new(
            "LD (HL), u8",
            &[
                Read(ld_r_u8::<reg::Z>),
                Write(ld_indirect_r::<ind::HL, reg::Z>),
            ],
        ),
        0x37 => Instruction::new("SCF", &[]).overlap(scf),
        0x38 => Instruction::new("JR C, i8", &[Read(ld_r_u8::<reg::Z>)])
            .branch(condition::<cond::C>, &[Internal(jr_z)]),
        0x39 => Instruction::new("ADD HL, SP", &[Internal(add_hl_rr::<word_reg::SP>)]),
        0x3A => Instruction::new(
            "LD A, (HL-)",
            &[Read(ld_r_indirect::<reg::A, ind::HLMinus>)],
        ),
        0x3B => Instruction::new("DEC SP", &[Internal(dec_rr::<word_reg::SP>)]),
        0x3C => Instruction::new("INC A", &[]).overlap(inc_r::<reg::A>),
        0x3D => Instruction::new("DEC A", &[]).overlap(dec_r::<reg::A>),
        0x3E => Instruction::new("LD A, u8", &[Read(ld_r_u8::<reg::A>)]),
        0x3F => Instruction::new("CCF", &[]).overlap(ccf),
        0x40 => Instruction::new("LD B, B", &[]).overlap(ld_r_r::<reg::B, reg::B>),
        0x41 => Instruction::new("LD B, C", &[]).overlap(ld_r_r::<reg::B, reg::C>),
        0x42 => Instruction::new("LD B, D", &[]).overlap(ld_r_r::<reg::B, reg::D>),
        0x43 => Instruction::new("LD B, E", &[]).overlap(ld_r_r::<reg::B, reg::E>),
        0x44 => Instruction::new("LD B, H", &[]).overlap(ld_r_r::<reg::B, reg::H>),
        0x45 => Instruction::new("LD B, L", &[]).overlap(ld_r_r::<reg::B, reg::L>),
        0x46 => Instruction::new("LD B, (HL)", &[Read(ld_r_indirect::<reg::B, ind::HL>)]),
        0x47 => Instruction::new("LD B, A", &[]).overlap(ld_r_r::<reg::B, reg::A>),
        0x48 => Instruction::new("LD C, B", &[]).overlap(ld_r_r::<reg::C, reg::B>),
        0x49 => Instruction::new("LD C, C", &[]).overlap(ld_r_r::<reg::C, reg::C>),
        0x4A => Instruction::new("LD C, D", &[]).overlap(ld_r_r::<reg::C, reg::D>),
        0x4B => Instruction::new("LD C, E", &[]).overlap(ld_r_r::<reg::C, reg::E>),
        0x4C => Instruction::new("LD C, H", &[]).overlap(ld_r_r::<reg::C, reg::H>),
        0x4D => Instruction::new("LD C, L", &[]).overlap(ld_r_r::<reg::C, reg::L>),
        0x4E => Instruction::new("LD C, (HL)", &[Read(ld_r_indirect::<reg::C, ind::HL>)]),
        0x4F => Instruction::new("LD C, A", &[]).overlap(ld_r_r::<reg::C, reg::A>),
        0x50 => Instruction::new("LD D, B", &[]).overlap(ld_r_r::<reg::D, reg::B>),
        0x51 => Instruction::new("LD D, C", &[]).overlap(ld_r_r::<reg::D, reg::C>),
        0x52 => Instruction::new("LD D, D", &[]).overlap(ld_r_r::<reg::D, reg::D>),
        0x53 => Instruction::new("LD D, E", &[]).overlap(ld_r_r::<reg::D, reg::E>),
        0x54 => Instruction::new("LD D, H", &[]).overlap(ld_r_r::<reg::D, reg::H>),
        0x55 => Instruction::new("LD D, L", &[]).overlap(ld_r_r::<reg::D, reg::L>),
        0x56 => Instruction::new("LD D, (HL)", &[Read(ld_r_indirect::<reg::D, ind::HL>)]),
        0x57 => Instruction::new("LD D, A", &[]).overlap(ld_r_r::<reg::D, reg::A>),
        0x58 => Instruction::new("LD E, B", &[]).overlap(ld_r_r::<reg::E, reg::B>),
        0x59 => Instruction::new("LD E, C", &[]).overlap(ld_r_r::<reg::E, reg::C>),
        0x5A => Instruction::new("LD E, D", &[]).overlap(ld_r_r::<reg::E, reg::D>),
        0x5B => Instruction::new("LD E, E", &[]).overlap(ld_r_r::<reg::E, reg::E>),
        0x5C => Instruction::new("LD E, H", &[]).overlap(ld_r_r::<reg::E, reg::H>),
        0x5D => Instruction::new("LD E, L", &[]).overlap(ld_r_r::<reg::E, reg::L>),
        0x5E => Instruction::new("LD E, (HL)", &[Read(ld_r_indirect::<reg::E, ind::HL>)]),
        0x5F => Instruction::new("LD E, A", &[]).overlap(ld_r_r::<reg::E, reg::A>),
        0x60 => Instruction::new("LD H, B", &[]).overlap(ld_r_r::<reg::H, reg::B>),
        0x61 => Instruction::new("LD H, C", &[]).overlap(ld_r_r::<reg::H, reg::C>),
        0x62 => Instruction::new("LD H, D", &[]).overlap(ld_r_r::<reg::H, reg::D>),
        0x63 => Instruction::new("LD H, E", &[]).overlap(ld_r_r::<reg::H, reg::E>),
        0x64 => Instruction::new("LD H, H", &[]).overlap(ld_r_r::<reg::H, reg::H>),
        0x65 => Instruction::new("LD H, L", &[]).overlap(ld_r_r::<reg::H, reg::L>),
        0x66 => Instruction::new("LD H, (HL)", &[Read(ld_r_indirect::<reg::H, ind::HL>)]),
        0x67 => Instruction::new("LD H, A", &[]).overlap(ld_r_r::<reg::H, reg::A>),
        0x68 => Instruction::new("LD L, B", &[]).overlap(ld_r_r::<reg::L, reg::B>),
        0x69 => Instruction::new("LD L, C", &[]).overlap(ld_r_r::<reg::L, reg::C>),
        0x6A => Instruction::new("LD L, D", &[]).overlap(ld_r_r::<reg::L, reg::D>),
        0x6B => Instruction::new("LD L, E", &[]).overlap(ld_r_r::<reg::L, reg::E>),
        0x6C => Instruction::new("LD L, H", &[]).overlap(ld_r_r::<reg::L, reg::H>),
        0x6D => Instruction::new("LD L, L", &[]).overlap(ld_r_r::<reg::L, reg::L>),
        0x6E => Instruction::new("LD L, (HL)", &[Read(ld_r_indirect::<reg::L, ind::HL>)]),
        0x6F => Instruction::new("LD L, A", &[]).overlap(ld_r_r::<reg::L, reg::A>),
        0x70 => Instruction::new("LD (HL), B", &[Write(ld_indirect_r::<ind::HL, reg::B>)]),
        0x71 => Instruction::new("LD (HL), C", &[Write(ld_indirect_r::<ind::HL, reg::C>)]),
        0x72 => Instruction::new("LD (HL), D", &[Write(ld_indirect_r::<ind::HL, reg::D>)]),
        0x73 => Instruction::new("LD (HL), E", &[Write(ld_indirect_r::<ind::HL, reg::E>)]),
        0x74 => Instruction::new("LD (HL), H", &[Write(ld_indirect_r::<ind::HL, reg::H>)]),
        0x75 => Instruction::new("LD (HL), L", &[Write(ld_indirect_r::<ind::HL, reg::L>)]),
        0x76 => Instruction::new("HALT", &[]).overlap(halt),
        0x77 => Instruction::new("LD (HL), A", &[Write(ld_indirect_r::<ind::HL, reg::A>)]),
        0x78 => Instruction::new("LD A, B", &[]).overlap(ld_r_r::<reg::A, reg::B>),
        0x79 => Instruction::new("LD A, C", &[]).overlap(ld_r_r::<reg::A, reg::C>),
        0x7A => Instruction::new("LD A, D", &[]).overlap(ld_r_r::<reg::A, reg::D>),
        0x7B => Instruction::new("LD A, E", &[]).overlap(ld_r_r::<reg::A, reg::E>),
        0x7C => Instruction::new("LD A, H", &[]).overlap(ld_r_r::<reg::A, reg::H>),
        0x7D => Instruction::new("LD A, L", &[]).overlap(ld_r_r::<reg::A, reg::L>),
        0x7E => Instruction::new("LD A, (HL)", &[Read(ld_r_indirect::<reg::A, ind::HL>)]),
        0x7F => Instruction::new("LD A, A", &[]).overlap(ld_r_r::<reg::A, reg::A>),
        0x80 => Instruction::new("ADD A, B", &[]).overlap(add_a_r::<reg::B>),
        0x81 => Instruction::new("ADD A, C", &[]).overlap(add_a_r::<reg::C>),
        0x82 => Instruction::new("ADD A, D", &[]).overlap(add_a_r::<reg::D>),
        0x83 => Instruction::new("ADD A, E", &[]).overlap(add_a_r::<reg::E>),
        0x84 => Instruction::new("ADD A, H", &[]).overlap(add_a_r::<reg::H>),
        0x85 => Instruction::new("ADD A, L", &[]).overlap(add_a_r::<reg::L>),
        0x86 => Instruction::new("ADD A, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(add_a_r::<reg::Z>),
        0x87 => Instruction::new("ADD A, A", &[]).overlap(add_a_r::<reg::A>),
        0x88 => Instruction::new("ADC A, B", &[]).overlap(adc_a_r::<reg::B>),
        0x89 => Instruction::new("ADC A, C", &[]).overlap(adc_a_r::<reg::C>),
        0x8A => Instruction::new("ADC A, D", &[]).overlap(adc_a_r::<reg::D>),
        0x8B => Instruction::new("ADC A, E", &[]).overlap(adc_a_r::<reg::E>),
        0x8C => Instruction::new("ADC A, H", &[]).overlap(adc_a_r::<reg::H>),
        0x8D => Instruction::new("ADC A, L", &[]).overlap(adc_a_r::<reg::L>),
        0x8E => Instruction::new("ADC A, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(adc_a_r::<reg::Z>),
        0x8F => Instruction::new("ADC A, A", &[]).overlap(adc_a_r::<reg::A>),
        0x90 => Instruction::new("SUB A, B", &[]).overlap(sub_a_r::<reg::B>),
        0x91 => Instruction::new("SUB A, C", &[]).overlap(sub_a_r::<reg::C>),
        0x92 => Instruction::new("SUB A, D", &[]).overlap(sub_a_r::<reg::D>),
        0x93 => Instruction::new("SUB A, E", &[]).overlap(sub_a_r::<reg::E>),
        0x94 => Instruction::new("SUB A, H", &[]).overlap(sub_a_r::<reg::H>),
        0x95 => Instruction::new("SUB A, L", &[]).overlap(sub_a_r::<reg::L>),
        0x96 => Instruction::new("SUB A, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(sub_a_r::<reg::Z>),
        0x97 => Instruction::new("SUB A, A", &[]).overlap(sub_a_r::<reg::A>),
        0x98 => Instruction::new("SBC A, B", &[]).overlap(sbc_a_r::<reg::B>),
        0x99 => Instruction::new("SBC A, C", &[]).overlap(sbc_a_r::<reg::C>),
        0x9A => Instruction::new("SBC A, D", &[]).overlap(sbc_a_r::<reg::D>),
        0x9B => Instruction::new("SBC A, E", &[]).overlap(sbc_a_r::<reg::E>),
        0x9C => Instruction::new("SBC A, H", &[]).overlap(sbc_a_r::<reg::H>),
        0x9D => Instruction::new("SBC A, L", &[]).overlap(sbc_a_r::<reg::L>),
        0x9E => Instruction::new("SBC A, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(sbc_a_r::<reg::Z>),
        0x9F => Instruction::new("SBC A, A", &[]).overlap(sbc_a_r::<reg::A>),
        0xA0 => Instruction::new("AND A, B", &[]).overlap(and_a_r::<reg::B>),
        0xA1 => Instruction::new("AND A, C", &[]).overlap(and_a_r::<reg::C>),
        0xA2 => Instruction::new("AND A, D", &[]).overlap(and_a_r::<reg::D>),
        0xA3 => Instruction::new("AND A, E", &[]).overlap(and_a_r::<reg::E>),
        0xA4 => Instruction::new("AND A, H", &[]).overlap(and_a_r::<reg::H>),
        0xA5 => Instruction::new("AND A, L", &[]).overlap(and_a_r::<reg::L>),
        0xA6 => Instruction::new("AND A, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(and_a_r::<reg::Z>),
        0xA7 => Instruction::new("AND A, A", &[]).overlap(and_a_r::<reg::A>),
        0xA8 => Instruction::new("XOR A, B", &[]).overlap(xor_a_r::<reg::B>),
        0xA9 => Instruction::new("XOR A, C", &[]).overlap(xor_a_r::<reg::C>),
        0xAA => Instruction::new("XOR A, D", &[]).overlap(xor_a_r::<reg::D>),
        0xAB => Instruction::new("XOR A, E", &[]).overlap(xor_a_r::<reg::E>),
        0xAC => Instruction::new("XOR A, H", &[]).overlap(xor_a_r::<reg::H>),
        0xAD => Instruction::new("XOR A, L", &[]).overlap(xor_a_r::<reg::L>),
        0xAE => Instruction::new("XOR A, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(xor_a_r::<reg::Z>),
        0xAF => Instruction::new("XOR A, A", &[]).overlap(xor_a_r::<reg::A>),
        0xB0 => Instruction::new("OR A, B", &[]).overlap(or_a_r::<reg::B>),
        0xB1 => Instruction::new("OR A, C", &[]).overlap(or_a_r::<reg::C>),
        0xB2 => Instruction::new("OR A, D", &[]).overlap(or_a_r::<reg::D>),
        0xB3 => Instruction::new("OR A, E", &[]).overlap(or_a_r::<reg::E>),
        0xB4 => Instruction::new("OR A, H", &[]).overlap(or_a_r::<reg::H>),
        0xB5 => Instruction::new("OR A, L", &[]).overlap(or_a_r::<reg::L>),
        0xB6 => Instruction::new("OR A, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(or_a_r::<reg::Z>),
        0xB7 => Instruction::new("OR A, A", &[]).overlap(or_a_r::<reg::A>),
        0xB8 => Instruction::new("CP A, B", &[]).overlap(cp_a_r::<reg::B>),
        0xB9 => Instruction::new("CP A, C", &[]).overlap(cp_a_r::<reg::C>),
        0xBA => Instruction::new("CP A, D", &[]).overlap(cp_a_r::<reg::D>),
        0xBB => Instruction::new("CP A, E", &[]).overlap(cp_a_r::<reg::E>),
        0xBC => Instruction::new("CP A, H", &[]).overlap(cp_a_r::<reg::H>),
        0xBD => Instruction::new("CP A, L", &[]).overlap(cp_a_r::<reg::L>),
        0xBE => Instruction::new("CP A, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(cp_a_r::<reg::Z>),
        0xBF => Instruction::new("CP A, A", &[]).overlap(cp_a_r::<reg::A>),
        0xC0 => Instruction::new("RET NZ", &[Internal(idle)]).branch(
            condition::<cond::NZ>,
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(ld_r_indirect::<reg::W, ind::SPPlus>),
                Internal(jp_rr::<word_reg::WZ>),
            ],
        ),
        0xC1 => Instruction::new(
            "POP BC",
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(|cpu, mmu| {
                    ld_r_indirect::<reg::W, ind::SPPlus>(cpu, mmu);
                    ld_rr_rr::<word_reg::BC, word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xC2 => Instruction::new(
            "JP NZ, u16",
            &[Read(ld_r_u8::<reg::Z>), Read(ld_r_u8::<reg::W>)],
        )
        .branch(condition::<cond::NZ>, &[Internal(jp_rr::<word_reg::WZ>)]),
        0xC3 => Instruction::new(
            "JP u16",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(ld_r_u8::<reg::W>),
                Internal(jp_rr::<word_reg::WZ>),
            ],
        ),
        0xC4 => Instruction::new(
            "CALL NZ, u16",
            &[Read(ld_r_u8::<reg::Z>), Read(ld_r_u8::<reg::W>)],
        )
        .branch(
            condition::<cond::NZ>,
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rr::<word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xC5 => Instruction::new(
            "PUSH BC",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::B>),
                Write(ld_indirect_r::<ind::SP, reg::C>),
            ],
        ),
        0xC6 => {
            Instruction::new("ADD A, u8", &[Read(ld_r_u8::<reg::Z>)]).overlap(add_a_r::<reg::Z>)
        }
        0xC7 => Instruction::new(
            "RST 00h",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rst::<rst::H00>(cpu);
                }),
            ],
        ),
        0xC8 => Instruction::new("RET Z", &[Internal(idle)]).branch(
            condition::<cond::Z>,
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(ld_r_indirect::<reg::W, ind::SPPlus>),
                Internal(jp_rr::<word_reg::WZ>),
            ],
        ),
        0xC9 => Instruction::new(
            "RET",
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(ld_r_indirect::<reg::W, ind::SPPlus>),
                Internal(jp_rr::<word_reg::WZ>),
            ],
        ),
        0xCA => Instruction::new(
            "JP Z, u16",
            &[Read(ld_r_u8::<reg::Z>), Read(ld_r_u8::<reg::W>)],
        )
        .branch(condition::<cond::Z>, &[Internal(jp_rr::<word_reg::WZ>)]),
        0xCC => Instruction::new(
            "CALL Z, u16",
            &[Read(ld_r_u8::<reg::Z>), Read(ld_r_u8::<reg::W>)],
        )
        .branch(
            condition::<cond::Z>,
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rr::<word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xCD => Instruction::new(
            "CALL u16",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(ld_r_u8::<reg::W>),
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rr::<word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xCE => {
            Instruction::new("ADC A, u8", &[Read(ld_r_u8::<reg::Z>)]).overlap(adc_a_r::<reg::Z>)
        }
        0xCF => Instruction::new(
            "RST 08h",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rst::<rst::H08>(cpu);
                }),
            ],
        ),
        0xD0 => Instruction::new("RET NC", &[Internal(idle)]).branch(
            condition::<cond::NC>,
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(ld_r_indirect::<reg::W, ind::SPPlus>),
                Internal(jp_rr::<word_reg::WZ>),
            ],
        ),
        0xD1 => Instruction::new(
            "POP DE",
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(|cpu, mmu| {
                    ld_r_indirect::<reg::W, ind::SPPlus>(cpu, mmu);
                    ld_rr_rr::<word_reg::DE, word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xD2 => Instruction::new(
            "JP NC, u16",
            &[Read(ld_r_u8::<reg::Z>), Read(ld_r_u8::<reg::W>)],
        )
        .branch(condition::<cond::NC>, &[Internal(jp_rr::<word_reg::WZ>)]),
        0xD4 => Instruction::new(
            "CALL NC, u16",
            &[Read(ld_r_u8::<reg::Z>), Read(ld_r_u8::<reg::W>)],
        )
        .branch(
            condition::<cond::NC>,
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rr::<word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xD5 => Instruction::new(
            "PUSH DE",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::D>),
                Write(ld_indirect_r::<ind::SP, reg::E>),
            ],
        ),
        0xD6 => {
            Instruction::new("SUB A, u8", &[Read(ld_r_u8::<reg::Z>)]).overlap(sub_a_r::<reg::Z>)
        }
        0xD7 => Instruction::new(
            "RST 10h",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rst::<rst::H10>(cpu);
                }),
            ],
        ),
        0xD8 => Instruction::new("RET C", &[Internal(idle)]).branch(
            condition::<cond::C>,
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(ld_r_indirect::<reg::W, ind::SPPlus>),
                Internal(jp_rr::<word_reg::WZ>),
            ],
        ),
        0xD9 => Instruction::new(
            "RETI",
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(ld_r_indirect::<reg::W, ind::SPPlus>),
                Internal(|cpu| {
                    jp_rr::<word_reg::WZ>(cpu);
                    cpu.ime.enable();
                }),
            ],
        ),
        0xDA => Instruction::new(
            "JP C, u16",
            &[Read(ld_r_u8::<reg::Z>), Read(ld_r_u8::<reg::W>)],
        )
        .branch(condition::<cond::C>, &[Internal(jp_rr::<word_reg::WZ>)]),
        0xDC => Instruction::new(
            "CALL C, u16",
            &[Read(ld_r_u8::<reg::Z>), Read(ld_r_u8::<reg::W>)],
        )
        .branch(
            condition::<cond::C>,
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rr::<word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xDE => {
            Instruction::new("SBC A, u8", &[Read(ld_r_u8::<reg::Z>)]).overlap(sbc_a_r::<reg::Z>)
        }
        0xDF => Instruction::new(
            "RST 18h",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rst::<rst::H18>(cpu);
                }),
            ],
        ),
        0xE0 => Instruction::new(
            "LDH (FF00+u8), A",
            &[
                Read(ld_r_u8::<reg::Z>),
                Write(ld_indirect_r::<ind::FF00PlusZ, reg::A>),
            ],
        ),
        0xE1 => Instruction::new(
            "POP HL",
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(|cpu, mmu| {
                    ld_r_indirect::<reg::W, ind::SPPlus>(cpu, mmu);
                    ld_rr_rr::<word_reg::HL, word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xE2 => Instruction::new(
            "LDH (FF00+C), A",
            &[Write(ld_indirect_r::<ind::FF00PlusC, reg::A>)],
        ),
        0xE5 => Instruction::new(
            "PUSH HL",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::H>),
                Write(ld_indirect_r::<ind::SP, reg::L>),
            ],
        ),
        0xE6 => {
            Instruction::new("AND A, u8", &[Read(ld_r_u8::<reg::Z>)]).overlap(and_a_r::<reg::Z>)
        }
        0xE7 => Instruction::new(
            "RST 20h",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rst::<rst::H20>(cpu);
                }),
            ],
        ),
        0xE8 => Instruction::new(
            "ADD SP, i8",
            &[
                Read(ld_r_u8::<reg::Z>),
                Internal(ld_rr_sp_plus_z::<word_reg::SP>),
                Internal(idle),
            ],
        ),
        0xE9 => Instruction::new("JP HL", &[]).overlap(jp_rr::<word_reg::HL>),
        0xEA => Instruction::new(
            "LD (u16), A",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(ld_r_u8::<reg::W>),
                Write(ld_indirect_r::<ind::WZ, reg::A>),
            ],
        ),
        0xEE => {
            Instruction::new("XOR A, u8", &[Read(ld_r_u8::<reg::Z>)]).overlap(xor_a_r::<reg::Z>)
        }
        0xEF => Instruction::new(
            "RST 28h",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rst::<rst::H28>(cpu);
                }),
            ],
        ),
        0xF0 => Instruction::new(
            "LDH A, (FF00+u8)",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(ld_r_indirect::<reg::A, ind::FF00PlusZ>),
            ],
        ),
        0xF1 => Instruction::new(
            "POP AF",
            &[
                Read(ld_r_indirect::<reg::Z, ind::SPPlus>),
                Read(|cpu, mmu| {
                    ld_r_indirect::<reg::W, ind::SPPlus>(cpu, mmu);
                    ld_rr_rr::<word_reg::AF, word_reg::WZ>(cpu);
                }),
            ],
        ),
        0xF2 => Instruction::new(
            "LDH A, (FF00+C)",
            &[Read(ld_r_indirect::<reg::A, ind::FF00PlusC>)],
        ),
        0xF3 => Instruction::new("DI", &[]).overlap(di),
        0xF5 => Instruction::new(
            "PUSH AF",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::A>),
                Write(ld_indirect_r::<ind::SP, reg::F>),
            ],
        ),
        0xF6 => Instruction::new("OR A, u8", &[Read(ld_r_u8::<reg::Z>)]).overlap(or_a_r::<reg::Z>),
        0xF7 => Instruction::new(
            "RST 30h",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rst::<rst::H30>(cpu);
                }),
            ],
        ),
        0xF8 => Instruction::new(
            "LD HL, SP+i8",
            &[
                Read(ld_r_u8::<reg::Z>),
                Internal(ld_rr_sp_plus_z::<word_reg::HL>),
            ],
        ),
        0xF9 => Instruction::new(
            "LD SP, HL",
            &[Internal(ld_rr_rr::<word_reg::SP, word_reg::HL>)],
        ),
        0xFA => Instruction::new(
            "LD A, (u16)",
            &[
                Read(ld_r_u8::<reg::Z>),
                Read(ld_r_u8::<reg::W>),
                Read(ld_r_indirect::<reg::A, ind::WZ>),
            ],
        ),
        0xFB => Instruction::new("EI", &[]).overlap(ei),
        0xFE => Instruction::new("CP A, u8", &[Read(ld_r_u8::<reg::Z>)]).overlap(cp_a_r::<reg::Z>),
        0xFF => Instruction::new(
            "RST 38h",
            &[
                Internal(dec_rr::<word_reg::SP>),
                Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
                Write(|cpu, mmu| {
                    ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
                    jp_rst::<rst::H38>(cpu);
                }),
            ],
        ),
        _ => return None,
    };

    Some(instruction)
}
