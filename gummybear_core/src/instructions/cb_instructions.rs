use super::{
    helpers::{
        bit, bit_b_r, ind, ld_indirect_r, ld_r_indirect, reg, res_b_r, rl_r, rlc_r, rr_r, rrc_r,
        set_b_r, sla_r, sra_r, srl_r, swap_r,
    },
    Instruction,
    MCycle::{Read, Write},
};

pub fn decode(opcode: u8) -> Option<Instruction> {
    let instruction = match opcode {
        0x00 => Instruction::new("RLC B", &[]).overlap(rlc_r::<reg::B>),
        0x01 => Instruction::new("RLC C", &[]).overlap(rlc_r::<reg::C>),
        0x02 => Instruction::new("RLC D", &[]).overlap(rlc_r::<reg::D>),
        0x03 => Instruction::new("RLC E", &[]).overlap(rlc_r::<reg::E>),
        0x04 => Instruction::new("RLC H", &[]).overlap(rlc_r::<reg::H>),
        0x05 => Instruction::new("RLC L", &[]).overlap(rlc_r::<reg::L>),
        0x06 => Instruction::new(
            "RLC (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    rlc_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x07 => Instruction::new("RLC A", &[]).overlap(rlc_r::<reg::A>),
        0x08 => Instruction::new("RRC B", &[]).overlap(rrc_r::<reg::B>),
        0x09 => Instruction::new("RRC C", &[]).overlap(rrc_r::<reg::C>),
        0x0A => Instruction::new("RRC D", &[]).overlap(rrc_r::<reg::D>),
        0x0B => Instruction::new("RRC E", &[]).overlap(rrc_r::<reg::E>),
        0x0C => Instruction::new("RRC H", &[]).overlap(rrc_r::<reg::H>),
        0x0D => Instruction::new("RRC L", &[]).overlap(rrc_r::<reg::L>),
        0x0E => Instruction::new(
            "RRC (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    rrc_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x0F => Instruction::new("RRC A", &[]).overlap(rrc_r::<reg::A>),
        0x10 => Instruction::new("RL B", &[]).overlap(rl_r::<reg::B>),
        0x11 => Instruction::new("RL C", &[]).overlap(rl_r::<reg::C>),
        0x12 => Instruction::new("RL D", &[]).overlap(rl_r::<reg::D>),
        0x13 => Instruction::new("RL E", &[]).overlap(rl_r::<reg::E>),
        0x14 => Instruction::new("RL H", &[]).overlap(rl_r::<reg::H>),
        0x15 => Instruction::new("RL L", &[]).overlap(rl_r::<reg::L>),
        0x16 => Instruction::new(
            "RL (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    rl_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x17 => Instruction::new("RL A", &[]).overlap(rl_r::<reg::A>),
        0x18 => Instruction::new("RR B", &[]).overlap(rr_r::<reg::B>),
        0x19 => Instruction::new("RR C", &[]).overlap(rr_r::<reg::C>),
        0x1A => Instruction::new("RR D", &[]).overlap(rr_r::<reg::D>),
        0x1B => Instruction::new("RR E", &[]).overlap(rr_r::<reg::E>),
        0x1C => Instruction::new("RR H", &[]).overlap(rr_r::<reg::H>),
        0x1D => Instruction::new("RR L", &[]).overlap(rr_r::<reg::L>),
        0x1E => Instruction::new(
            "RR (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    rr_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x1F => Instruction::new("RR A", &[]).overlap(rr_r::<reg::A>),
        0x20 => Instruction::new("SLA B", &[]).overlap(sla_r::<reg::B>),
        0x21 => Instruction::new("SLA C", &[]).overlap(sla_r::<reg::C>),
        0x22 => Instruction::new("SLA D", &[]).overlap(sla_r::<reg::D>),
        0x23 => Instruction::new("SLA E", &[]).overlap(sla_r::<reg::E>),
        0x24 => Instruction::new("SLA H", &[]).overlap(sla_r::<reg::H>),
        0x25 => Instruction::new("SLA L", &[]).overlap(sla_r::<reg::L>),
        0x26 => Instruction::new(
            "SLA (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    sla_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x27 => Instruction::new("SLA A", &[]).overlap(sla_r::<reg::A>),
        0x28 => Instruction::new("SRA B", &[]).overlap(sra_r::<reg::B>),
        0x29 => Instruction::new("SRA C", &[]).overlap(sra_r::<reg::C>),
        0x2A => Instruction::new("SRA D", &[]).overlap(sra_r::<reg::D>),
        0x2B => Instruction::new("SRA E", &[]).overlap(sra_r::<reg::E>),
        0x2C => Instruction::new("SRA H", &[]).overlap(sra_r::<reg::H>),
        0x2D => Instruction::new("SRA L", &[]).overlap(sra_r::<reg::L>),
        0x2E => Instruction::new(
            "SRA (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    sra_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x2F => Instruction::new("SRA A", &[]).overlap(sra_r::<reg::A>),
        0x30 => Instruction::new("SWAP B", &[]).overlap(swap_r::<reg::B>),
        0x31 => Instruction::new("SWAP C", &[]).overlap(swap_r::<reg::C>),
        0x32 => Instruction::new("SWAP D", &[]).overlap(swap_r::<reg::D>),
        0x33 => Instruction::new("SWAP E", &[]).overlap(swap_r::<reg::E>),
        0x34 => Instruction::new("SWAP H", &[]).overlap(swap_r::<reg::H>),
        0x35 => Instruction::new("SWAP L", &[]).overlap(swap_r::<reg::L>),
        0x36 => Instruction::new(
            "SWAP (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    swap_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x37 => Instruction::new("SWAP A", &[]).overlap(swap_r::<reg::A>),
        0x38 => Instruction::new("SRL B", &[]).overlap(srl_r::<reg::B>),
        0x39 => Instruction::new("SRL C", &[]).overlap(srl_r::<reg::C>),
        0x3A => Instruction::new("SRL D", &[]).overlap(srl_r::<reg::D>),
        0x3B => Instruction::new("SRL E", &[]).overlap(srl_r::<reg::E>),
        0x3C => Instruction::new("SRL H", &[]).overlap(srl_r::<reg::H>),
        0x3D => Instruction::new("SRL L", &[]).overlap(srl_r::<reg::L>),
        0x3E => Instruction::new(
            "SRL (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    srl_r::<reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x3F => Instruction::new("SRL A", &[]).overlap(srl_r::<reg::A>),
        0x40 => Instruction::new("BIT 0, B", &[]).overlap(bit_b_r::<bit::Bit0, reg::B>),
        0x41 => Instruction::new("BIT 0, C", &[]).overlap(bit_b_r::<bit::Bit0, reg::C>),
        0x42 => Instruction::new("BIT 0, D", &[]).overlap(bit_b_r::<bit::Bit0, reg::D>),
        0x43 => Instruction::new("BIT 0, E", &[]).overlap(bit_b_r::<bit::Bit0, reg::E>),
        0x44 => Instruction::new("BIT 0, H", &[]).overlap(bit_b_r::<bit::Bit0, reg::H>),
        0x45 => Instruction::new("BIT 0, L", &[]).overlap(bit_b_r::<bit::Bit0, reg::L>),
        0x46 => Instruction::new("BIT 0, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(bit_b_r::<bit::Bit0, reg::Z>),
        0x47 => Instruction::new("BIT 0, A", &[]).overlap(bit_b_r::<bit::Bit0, reg::A>),
        0x48 => Instruction::new("BIT 1, B", &[]).overlap(bit_b_r::<bit::Bit1, reg::B>),
        0x49 => Instruction::new("BIT 1, C", &[]).overlap(bit_b_r::<bit::Bit1, reg::C>),
        0x4A => Instruction::new("BIT 1, D", &[]).overlap(bit_b_r::<bit::Bit1, reg::D>),
        0x4B => Instruction::new("BIT 1, E", &[]).overlap(bit_b_r::<bit::Bit1, reg::E>),
        0x4C => Instruction::new("BIT 1, H", &[]).overlap(bit_b_r::<bit::Bit1, reg::H>),
        0x4D => Instruction::new("BIT 1, L", &[]).overlap(bit_b_r::<bit::Bit1, reg::L>),
        0x4E => Instruction::new("BIT 1, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(bit_b_r::<bit::Bit1, reg::Z>),
        0x4F => Instruction::new("BIT 1, A", &[]).overlap(bit_b_r::<bit::Bit1, reg::A>),
        0x50 => Instruction::new("BIT 2, B", &[]).overlap(bit_b_r::<bit::Bit2, reg::B>),
        0x51 => Instruction::new("BIT 2, C", &[]).overlap(bit_b_r::<bit::Bit2, reg::C>),
        0x52 => Instruction::new("BIT 2, D", &[]).overlap(bit_b_r::<bit::Bit2, reg::D>),
        0x53 => Instruction::new("BIT 2, E", &[]).overlap(bit_b_r::<bit::Bit2, reg::E>),
        0x54 => Instruction::new("BIT 2, H", &[]).overlap(bit_b_r::<bit::Bit2, reg::H>),
        0x55 => Instruction::new("BIT 2, L", &[]).overlap(bit_b_r::<bit::Bit2, reg::L>),
        0x56 => Instruction::new("BIT 2, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(bit_b_r::<bit::Bit2, reg::Z>),
        0x57 => Instruction::new("BIT 2, A", &[]).overlap(bit_b_r::<bit::Bit2, reg::A>),
        0x58 => Instruction::new("BIT 3, B", &[]).overlap(bit_b_r::<bit::Bit3, reg::B>),
        0x59 => Instruction::new("BIT 3, C", &[]).overlap(bit_b_r::<bit::Bit3, reg::C>),
        0x5A => Instruction::new("BIT 3, D", &[]).overlap(bit_b_r::<bit::Bit3, reg::D>),
        0x5B => Instruction::new("BIT 3, E", &[]).overlap(bit_b_r::<bit::Bit3, reg::E>),
        0x5C => Instruction::new("BIT 3, H", &[]).overlap(bit_b_r::<bit::Bit3, reg::H>),
        0x5D => Instruction::new("BIT 3, L", &[]).overlap(bit_b_r::<bit::Bit3, reg::L>),
        0x5E => Instruction::new("BIT 3, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(bit_b_r::<bit::Bit3, reg::Z>),
        0x5F => Instruction::new("BIT 3, A", &[]).overlap(bit_b_r::<bit::Bit3, reg::A>),
        0x60 => Instruction::new("BIT 4, B", &[]).overlap(bit_b_r::<bit::Bit4, reg::B>),
        0x61 => Instruction::new("BIT 4, C", &[]).overlap(bit_b_r::<bit::Bit4, reg::C>),
        0x62 => Instruction::new("BIT 4, D", &[]).overlap(bit_b_r::<bit::Bit4, reg::D>),
        0x63 => Instruction::new("BIT 4, E", &[]).overlap(bit_b_r::<bit::Bit4, reg::E>),
        0x64 => Instruction::new("BIT 4, H", &[]).overlap(bit_b_r::<bit::Bit4, reg::H>),
        0x65 => Instruction::new("BIT 4, L", &[]).overlap(bit_b_r::<bit::Bit4, reg::L>),
        0x66 => Instruction::new("BIT 4, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(bit_b_r::<bit::Bit4, reg::Z>),
        0x67 => Instruction::new("BIT 4, A", &[]).overlap(bit_b_r::<bit::Bit4, reg::A>),
        0x68 => Instruction::new("BIT 5, B", &[]).overlap(bit_b_r::<bit::Bit5, reg::B>),
        0x69 => Instruction::new("BIT 5, C", &[]).overlap(bit_b_r::<bit::Bit5, reg::C>),
        0x6A => Instruction::new("BIT 5, D", &[]).overlap(bit_b_r::<bit::Bit5, reg::D>),
        0x6B => Instruction::new("BIT 5, E", &[]).overlap(bit_b_r::<bit::Bit5, reg::E>),
        0x6C => Instruction::new("BIT 5, H", &[]).overlap(bit_b_r::<bit::Bit5, reg::H>),
        0x6D => Instruction::new("BIT 5, L", &[]).overlap(bit_b_r::<bit::Bit5, reg::L>),
        0x6E => Instruction::new("BIT 5, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(bit_b_r::<bit::Bit5, reg::Z>),
        0x6F => Instruction::new("BIT 5, A", &[]).overlap(bit_b_r::<bit::Bit5, reg::A>),
        0x70 => Instruction::new("BIT 6, B", &[]).overlap(bit_b_r::<bit::Bit6, reg::B>),
        0x71 => Instruction::new("BIT 6, C", &[]).overlap(bit_b_r::<bit::Bit6, reg::C>),
        0x72 => Instruction::new("BIT 6, D", &[]).overlap(bit_b_r::<bit::Bit6, reg::D>),
        0x73 => Instruction::new("BIT 6, E", &[]).overlap(bit_b_r::<bit::Bit6, reg::E>),
        0x74 => Instruction::new("BIT 6, H", &[]).overlap(bit_b_r::<bit::Bit6, reg::H>),
        0x75 => Instruction::new("BIT 6, L", &[]).overlap(bit_b_r::<bit::Bit6, reg::L>),
        0x76 => Instruction::new("BIT 6, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(bit_b_r::<bit::Bit6, reg::Z>),
        0x77 => Instruction::new("BIT 6, A", &[]).overlap(bit_b_r::<bit::Bit6, reg::A>),
        0x78 => Instruction::new("BIT 7, B", &[]).overlap(bit_b_r::<bit::Bit7, reg::B>),
        0x79 => Instruction::new("BIT 7, C", &[]).overlap(bit_b_r::<bit::Bit7, reg::C>),
        0x7A => Instruction::new("BIT 7, D", &[]).overlap(bit_b_r::<bit::Bit7, reg::D>),
        0x7B => Instruction::new("BIT 7, E", &[]).overlap(bit_b_r::<bit::Bit7, reg::E>),
        0x7C => Instruction::new("BIT 7, H", &[]).overlap(bit_b_r::<bit::Bit7, reg::H>),
        0x7D => Instruction::new("BIT 7, L", &[]).overlap(bit_b_r::<bit::Bit7, reg::L>),
        0x7E => Instruction::new("BIT 7, (HL)", &[Read(ld_r_indirect::<reg::Z, ind::HL>)])
            .overlap(bit_b_r::<bit::Bit7, reg::Z>),
        0x7F => Instruction::new("BIT 7, A", &[]).overlap(bit_b_r::<bit::Bit7, reg::A>),
        0x80 => Instruction::new("RES 0, B", &[]).overlap(res_b_r::<bit::Bit0, reg::B>),
        0x81 => Instruction::new("RES 0, C", &[]).overlap(res_b_r::<bit::Bit0, reg::C>),
        0x82 => Instruction::new("RES 0, D", &[]).overlap(res_b_r::<bit::Bit0, reg::D>),
        0x83 => Instruction::new("RES 0, E", &[]).overlap(res_b_r::<bit::Bit0, reg::E>),
        0x84 => Instruction::new("RES 0, H", &[]).overlap(res_b_r::<bit::Bit0, reg::H>),
        0x85 => Instruction::new("RES 0, L", &[]).overlap(res_b_r::<bit::Bit0, reg::L>),
        0x86 => Instruction::new(
            "RES 0, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    res_b_r::<bit::Bit0, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x87 => Instruction::new("RES 0, A", &[]).overlap(res_b_r::<bit::Bit0, reg::A>),
        0x88 => Instruction::new("RES 1, B", &[]).overlap(res_b_r::<bit::Bit1, reg::B>),
        0x89 => Instruction::new("RES 1, C", &[]).overlap(res_b_r::<bit::Bit1, reg::C>),
        0x8A => Instruction::new("RES 1, D", &[]).overlap(res_b_r::<bit::Bit1, reg::D>),
        0x8B => Instruction::new("RES 1, E", &[]).overlap(res_b_r::<bit::Bit1, reg::E>),
        0x8C => Instruction::new("RES 1, H", &[]).overlap(res_b_r::<bit::Bit1, reg::H>),
        0x8D => Instruction::new("RES 1, L", &[]).overlap(res_b_r::<bit::Bit1, reg::L>),
        0x8E => Instruction::new(
            "RES 1, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    res_b_r::<bit::Bit1, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x8F => Instruction::new("RES 1, A", &[]).overlap(res_b_r::<bit::Bit1, reg::A>),
        0x90 => Instruction::new("RES 2, B", &[]).overlap(res_b_r::<bit::Bit2, reg::B>),
        0x91 => Instruction::new("RES 2, C", &[]).overlap(res_b_r::<bit::Bit2, reg::C>),
        0x92 => Instruction::new("RES 2, D", &[]).overlap(res_b_r::<bit::Bit2, reg::D>),
        0x93 => Instruction::new("RES 2, E", &[]).overlap(res_b_r::<bit::Bit2, reg::E>),
        0x94 => Instruction::new("RES 2, H", &[]).overlap(res_b_r::<bit::Bit2, reg::H>),
        0x95 => Instruction::new("RES 2, L", &[]).overlap(res_b_r::<bit::Bit2, reg::L>),
        0x96 => Instruction::new(
            "RES 2, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    res_b_r::<bit::Bit2, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x97 => Instruction::new("RES 2, A", &[]).overlap(res_b_r::<bit::Bit2, reg::A>),
        0x98 => Instruction::new("RES 3, B", &[]).overlap(res_b_r::<bit::Bit3, reg::B>),
        0x99 => Instruction::new("RES 3, C", &[]).overlap(res_b_r::<bit::Bit3, reg::C>),
        0x9A => Instruction::new("RES 3, D", &[]).overlap(res_b_r::<bit::Bit3, reg::D>),
        0x9B => Instruction::new("RES 3, E", &[]).overlap(res_b_r::<bit::Bit3, reg::E>),
        0x9C => Instruction::new("RES 3, H", &[]).overlap(res_b_r::<bit::Bit3, reg::H>),
        0x9D => Instruction::new("RES 3, L", &[]).overlap(res_b_r::<bit::Bit3, reg::L>),
        0x9E => Instruction::new(
            "RES 3, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    res_b_r::<bit::Bit3, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0x9F => Instruction::new("RES 3, A", &[]).overlap(res_b_r::<bit::Bit3, reg::A>),
        0xA0 => Instruction::new("RES 4, B", &[]).overlap(res_b_r::<bit::Bit4, reg::B>),
        0xA1 => Instruction::new("RES 4, C", &[]).overlap(res_b_r::<bit::Bit4, reg::C>),
        0xA2 => Instruction::new("RES 4, D", &[]).overlap(res_b_r::<bit::Bit4, reg::D>),
        0xA3 => Instruction::new("RES 4, E", &[]).overlap(res_b_r::<bit::Bit4, reg::E>),
        0xA4 => Instruction::new("RES 4, H", &[]).overlap(res_b_r::<bit::Bit4, reg::H>),
        0xA5 => Instruction::new("RES 4, L", &[]).overlap(res_b_r::<bit::Bit4, reg::L>),
        0xA6 => Instruction::new(
            "RES 4, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    res_b_r::<bit::Bit4, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xA7 => Instruction::new("RES 4, A", &[]).overlap(res_b_r::<bit::Bit4, reg::A>),
        0xA8 => Instruction::new("RES 5, B", &[]).overlap(res_b_r::<bit::Bit5, reg::B>),
        0xA9 => Instruction::new("RES 5, C", &[]).overlap(res_b_r::<bit::Bit5, reg::C>),
        0xAA => Instruction::new("RES 5, D", &[]).overlap(res_b_r::<bit::Bit5, reg::D>),
        0xAB => Instruction::new("RES 5, E", &[]).overlap(res_b_r::<bit::Bit5, reg::E>),
        0xAC => Instruction::new("RES 5, H", &[]).overlap(res_b_r::<bit::Bit5, reg::H>),
        0xAD => Instruction::new("RES 5, L", &[]).overlap(res_b_r::<bit::Bit5, reg::L>),
        0xAE => Instruction::new(
            "RES 5, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    res_b_r::<bit::Bit5, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xAF => Instruction::new("RES 5, A", &[]).overlap(res_b_r::<bit::Bit5, reg::A>),
        0xB0 => Instruction::new("RES 6, B", &[]).overlap(res_b_r::<bit::Bit6, reg::B>),
        0xB1 => Instruction::new("RES 6, C", &[]).overlap(res_b_r::<bit::Bit6, reg::C>),
        0xB2 => Instruction::new("RES 6, D", &[]).overlap(res_b_r::<bit::Bit6, reg::D>),
        0xB3 => Instruction::new("RES 6, E", &[]).overlap(res_b_r::<bit::Bit6, reg::E>),
        0xB4 => Instruction::new("RES 6, H", &[]).overlap(res_b_r::<bit::Bit6, reg::H>),
        0xB5 => Instruction::new("RES 6, L", &[]).overlap(res_b_r::<bit::Bit6, reg::L>),
        0xB6 => Instruction::new(
            "RES 6, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    res_b_r::<bit::Bit6, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xB7 => Instruction::new("RES 6, A", &[]).overlap(res_b_r::<bit::Bit6, reg::A>),
        0xB8 => Instruction::new("RES 7, B", &[]).overlap(res_b_r::<bit::Bit7, reg::B>),
        0xB9 => Instruction::new("RES 7, C", &[]).overlap(res_b_r::<bit::Bit7, reg::C>),
        0xBA => Instruction::new("RES 7, D", &[]).overlap(res_b_r::<bit::Bit7, reg::D>),
        0xBB => Instruction::new("RES 7, E", &[]).overlap(res_b_r::<bit::Bit7, reg::E>),
        0xBC => Instruction::new("RES 7, H", &[]).overlap(res_b_r::<bit::Bit7, reg::H>),
        0xBD => Instruction::new("RES 7, L", &[]).overlap(res_b_r::<bit::Bit7, reg::L>),
        0xBE => Instruction::new(
            "RES 7, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    res_b_r::<bit::Bit7, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xBF => Instruction::new("RES 7, A", &[]).overlap(res_b_r::<bit::Bit7, reg::A>),
        0xC0 => Instruction::new("SET 0, B", &[]).overlap(set_b_r::<bit::Bit0, reg::B>),
        0xC1 => Instruction::new("SET 0, C", &[]).overlap(set_b_r::<bit::Bit0, reg::C>),
        0xC2 => Instruction::new("SET 0, D", &[]).overlap(set_b_r::<bit::Bit0, reg::D>),
        0xC3 => Instruction::new("SET 0, E", &[]).overlap(set_b_r::<bit::Bit0, reg::E>),
        0xC4 => Instruction::new("SET 0, H", &[]).overlap(set_b_r::<bit::Bit0, reg::H>),
        0xC5 => Instruction::new("SET 0, L", &[]).overlap(set_b_r::<bit::Bit0, reg::L>),
        0xC6 => Instruction::new(
            "SET 0, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    set_b_r::<bit::Bit0, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xC7 => Instruction::new("SET 0, A", &[]).overlap(set_b_r::<bit::Bit0, reg::A>),
        0xC8 => Instruction::new("SET 1, B", &[]).overlap(set_b_r::<bit::Bit1, reg::B>),
        0xC9 => Instruction::new("SET 1, C", &[]).overlap(set_b_r::<bit::Bit1, reg::C>),
        0xCA => Instruction::new("SET 1, D", &[]).overlap(set_b_r::<bit::Bit1, reg::D>),
        0xCB => Instruction::new("SET 1, E", &[]).overlap(set_b_r::<bit::Bit1, reg::E>),
        0xCC => Instruction::new("SET 1, H", &[]).overlap(set_b_r::<bit::Bit1, reg::H>),
        0xCD => Instruction::new("SET 1, L", &[]).overlap(set_b_r::<bit::Bit1, reg::L>),
        0xCE => Instruction::new(
            "SET 1, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    set_b_r::<bit::Bit1, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xCF => Instruction::new("SET 1, A", &[]).overlap(set_b_r::<bit::Bit1, reg::A>),
        0xD0 => Instruction::new("SET 2, B", &[]).overlap(set_b_r::<bit::Bit2, reg::B>),
        0xD1 => Instruction::new("SET 2, C", &[]).overlap(set_b_r::<bit::Bit2, reg::C>),
        0xD2 => Instruction::new("SET 2, D", &[]).overlap(set_b_r::<bit::Bit2, reg::D>),
        0xD3 => Instruction::new("SET 2, E", &[]).overlap(set_b_r::<bit::Bit2, reg::E>),
        0xD4 => Instruction::new("SET 2, H", &[]).overlap(set_b_r::<bit::Bit2, reg::H>),
        0xD5 => Instruction::new("SET 2, L", &[]).overlap(set_b_r::<bit::Bit2, reg::L>),
        0xD6 => Instruction::new(
            "SET 2, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    set_b_r::<bit::Bit2, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xD7 => Instruction::new("SET 2, A", &[]).overlap(set_b_r::<bit::Bit2, reg::A>),
        0xD8 => Instruction::new("SET 3, B", &[]).overlap(set_b_r::<bit::Bit3, reg::B>),
        0xD9 => Instruction::new("SET 3, C", &[]).overlap(set_b_r::<bit::Bit3, reg::C>),
        0xDA => Instruction::new("SET 3, D", &[]).overlap(set_b_r::<bit::Bit3, reg::D>),
        0xDB => Instruction::new("SET 3, E", &[]).overlap(set_b_r::<bit::Bit3, reg::E>),
        0xDC => Instruction::new("SET 3, H", &[]).overlap(set_b_r::<bit::Bit3, reg::H>),
        0xDD => Instruction::new("SET 3, L", &[]).overlap(set_b_r::<bit::Bit3, reg::L>),
        0xDE => Instruction::new(
            "SET 3, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    set_b_r::<bit::Bit3, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xDF => Instruction::new("SET 3, A", &[]).overlap(set_b_r::<bit::Bit3, reg::A>),
        0xE0 => Instruction::new("SET 4, B", &[]).overlap(set_b_r::<bit::Bit4, reg::B>),
        0xE1 => Instruction::new("SET 4, C", &[]).overlap(set_b_r::<bit::Bit4, reg::C>),
        0xE2 => Instruction::new("SET 4, D", &[]).overlap(set_b_r::<bit::Bit4, reg::D>),
        0xE3 => Instruction::new("SET 4, E", &[]).overlap(set_b_r::<bit::Bit4, reg::E>),
        0xE4 => Instruction::new("SET 4, H", &[]).overlap(set_b_r::<bit::Bit4, reg::H>),
        0xE5 => Instruction::new("SET 4, L", &[]).overlap(set_b_r::<bit::Bit4, reg::L>),
        0xE6 => Instruction::new(
            "SET 4, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    set_b_r::<bit::Bit4, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xE7 => Instruction::new("SET 4, A", &[]).overlap(set_b_r::<bit::Bit4, reg::A>),
        0xE8 => Instruction::new("SET 5, B", &[]).overlap(set_b_r::<bit::Bit5, reg::B>),
        0xE9 => Instruction::new("SET 5, C", &[]).overlap(set_b_r::<bit::Bit5, reg::C>),
        0xEA => Instruction::new("SET 5, D", &[]).overlap(set_b_r::<bit::Bit5, reg::D>),
        0xEB => Instruction::new("SET 5, E", &[]).overlap(set_b_r::<bit::Bit5, reg::E>),
        0xEC => Instruction::new("SET 5, H", &[]).overlap(set_b_r::<bit::Bit5, reg::H>),
        0xED => Instruction::new("SET 5, L", &[]).overlap(set_b_r::<bit::Bit5, reg::L>),
        0xEE => Instruction::new(
            "SET 5, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    set_b_r::<bit::Bit5, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xEF => Instruction::new("SET 5, A", &[]).overlap(set_b_r::<bit::Bit5, reg::A>),
        0xF0 => Instruction::new("SET 6, B", &[]).overlap(set_b_r::<bit::Bit6, reg::B>),
        0xF1 => Instruction::new("SET 6, C", &[]).overlap(set_b_r::<bit::Bit6, reg::C>),
        0xF2 => Instruction::new("SET 6, D", &[]).overlap(set_b_r::<bit::Bit6, reg::D>),
        0xF3 => Instruction::new("SET 6, E", &[]).overlap(set_b_r::<bit::Bit6, reg::E>),
        0xF4 => Instruction::new("SET 6, H", &[]).overlap(set_b_r::<bit::Bit6, reg::H>),
        0xF5 => Instruction::new("SET 6, L", &[]).overlap(set_b_r::<bit::Bit6, reg::L>),
        0xF6 => Instruction::new(
            "SET 6, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    set_b_r::<bit::Bit6, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xF7 => Instruction::new("SET 6, A", &[]).overlap(set_b_r::<bit::Bit6, reg::A>),
        0xF8 => Instruction::new("SET 7, B", &[]).overlap(set_b_r::<bit::Bit7, reg::B>),
        0xF9 => Instruction::new("SET 7, C", &[]).overlap(set_b_r::<bit::Bit7, reg::C>),
        0xFA => Instruction::new("SET 7, D", &[]).overlap(set_b_r::<bit::Bit7, reg::D>),
        0xFB => Instruction::new("SET 7, E", &[]).overlap(set_b_r::<bit::Bit7, reg::E>),
        0xFC => Instruction::new("SET 7, H", &[]).overlap(set_b_r::<bit::Bit7, reg::H>),
        0xFD => Instruction::new("SET 7, L", &[]).overlap(set_b_r::<bit::Bit7, reg::L>),
        0xFE => Instruction::new(
            "SET 7, (HL)",
            &[
                Read(ld_r_indirect::<reg::Z, ind::HL>),
                Write(|cpu, mmu| {
                    set_b_r::<bit::Bit7, reg::Z>(cpu);
                    ld_indirect_r::<ind::HL, reg::Z>(cpu, mmu);
                }),
            ],
        ),
        0xFF => Instruction::new("SET 7, A", &[]).overlap(set_b_r::<bit::Bit7, reg::A>),
    };

    Some(instruction)
}
