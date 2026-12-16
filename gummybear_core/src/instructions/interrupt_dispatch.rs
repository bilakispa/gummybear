use super::{
    helpers::{dec_rr, idle, ind, ld_indirect_r, reg, word_reg},
    run_cycles,
    MCycle::{self, Internal, Write},
};
use crate::{
    cpu::{Cpu, T_CYCLES_PER_M_CYCLE},
    mmu::Mmu,
};

const INTERRUPT_DISPATCH_CYCLES: &[MCycle] = &[
    Internal(idle),
    Internal(dec_rr::<word_reg::SP>),
    Write(ld_indirect_r::<ind::SPMinus, reg::PCHigh>),
    Write(|cpu, mmu| {
        ld_indirect_r::<ind::SP, reg::PCLow>(cpu, mmu);
        mmu.interrupts.dispatch(cpu);
    }),
    Internal(idle),
];

pub fn dispatch_interrupt(cpu: &mut Cpu, mmu: &mut Mmu) -> u16 {
    cpu.ime.disable();

    let m_cycles = run_cycles(cpu, mmu, INTERRUPT_DISPATCH_CYCLES);

    m_cycles * T_CYCLES_PER_M_CYCLE
}
