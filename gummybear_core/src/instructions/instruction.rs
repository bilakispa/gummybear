use super::MCycle;
use crate::cpu::Cpu;

pub type Condition = fn(&Cpu) -> bool;

#[derive(Clone, Copy)]
pub struct Instruction {
    pub name: &'static str,
    pub cycles: &'static [MCycle],
    // Extra cycles that run after `cycles`, if the condition is true
    pub branch: Option<(Condition, &'static [MCycle])>,
    // Runs at the end, together with the next opcode fetch, so it costs no M-cycle
    pub overlap: Option<fn(&mut Cpu)>,
}

impl Instruction {
    pub fn new(name: &'static str, cycles: &'static [MCycle]) -> Self {
        Self {
            name,
            cycles,
            branch: None,
            overlap: None,
        }
    }

    pub fn branch(mut self, condition: Condition, cycles: &'static [MCycle]) -> Self {
        self.branch = Some((condition, cycles));
        self
    }

    pub fn overlap(mut self, step: fn(&mut Cpu)) -> Self {
        self.overlap = Some(step);
        self
    }
}
