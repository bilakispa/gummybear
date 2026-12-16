const CB_PREFIX: u8 = 0xCB;

#[derive(Clone, Copy, Default)]
pub struct InstructionRegister {
    opcode: u8,
}

impl InstructionRegister {
    pub fn is_cb_prefix(&self) -> bool {
        self.opcode == CB_PREFIX
    }
}

impl From<u8> for InstructionRegister {
    fn from(opcode: u8) -> Self {
        Self { opcode }
    }
}

impl From<InstructionRegister> for u8 {
    fn from(ir: InstructionRegister) -> Self {
        ir.opcode
    }
}
