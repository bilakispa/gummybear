pub struct Core {}

impl Core {
    pub fn new() -> Self {
        Self {}
    }

    pub fn load_boot_rom(&mut self, _data: Vec<u8>) {
        todo!("Boot ROM loading logic");
    }

    pub fn load_cartridge(&mut self, _data: Vec<u8>) {
        todo!("Cartridge ROM loading logic");
    }

    pub fn step(&mut self) {
        todo!("Core step logic");
    }
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}
