use crate::{cpu::Cpu, mmu::Mmu};

#[derive(Clone, Copy)]
pub enum MCycle {
    Read(fn(&mut Cpu, &Mmu)),
    Write(fn(&mut Cpu, &mut Mmu)),
    Internal(fn(&mut Cpu)),
}

impl MCycle {
    pub fn run(self, cpu: &mut Cpu, mmu: &mut Mmu) {
        match self {
            MCycle::Read(step) => step(cpu, mmu),
            MCycle::Write(step) => step(cpu, mmu),
            MCycle::Internal(step) => step(cpu),
        }
    }
}
