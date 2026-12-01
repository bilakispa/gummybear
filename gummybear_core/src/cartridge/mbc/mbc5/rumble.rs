const RUMBLE_MASK: u8 = 0x08;

#[derive(Default)]
pub struct Rumble {
    active: bool,
}

impl Rumble {
    pub fn write(&mut self, value: u8) {
        self.active = value & RUMBLE_MASK != 0;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}
