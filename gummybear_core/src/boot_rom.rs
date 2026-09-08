pub const BOOT_ROM_ADDR_START: usize = 0x0000;
pub const BOOT_ROM_ADDR_END: usize = 0x00FF;
pub const BOOT_ROM_SIZE: usize = BOOT_ROM_ADDR_END - BOOT_ROM_ADDR_START + 1;

pub struct BootRom {
    pub data: [u8; BOOT_ROM_SIZE],
}

impl BootRom {
    pub fn load(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() > BOOT_ROM_SIZE {
            return Err("Boot ROM size exceeds maximum size".into());
        }

        self.data[..data.len()].copy_from_slice(data);

        Ok(())
    }
}

impl Default for BootRom {
    fn default() -> Self {
        Self {
            data: [0; BOOT_ROM_SIZE],
        }
    }
}
