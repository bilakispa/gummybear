use log::info;

pub const BOOT_ROM_ADDR_START: usize = 0x0000;
pub const BOOT_ROM_ADDR_END: usize = 0x00FF;
pub const BOOT_ROM_SIZE: usize = BOOT_ROM_ADDR_END - BOOT_ROM_ADDR_START + 1;

pub const BOOT_ROM_DISABLE_ADDR: usize = 0xFF50;

pub struct BootRom {
    data: [u8; BOOT_ROM_SIZE],
    enabled: bool,
}

impl Default for BootRom {
    fn default() -> Self {
        Self {
            data: [0; BOOT_ROM_SIZE],
            enabled: true,
        }
    }
}

impl BootRom {
    pub fn read_byte(&self, address: usize) -> u8 {
        self.data[self.normalize(address)]
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn disable(&mut self) {
        info!("Boot ROM disabled. Entry point reached.");
        self.enabled = false;
    }

    pub fn load(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() > BOOT_ROM_SIZE {
            return Err("Boot ROM size exceeds maximum size".into());
        }

        self.data[..data.len()].copy_from_slice(data);

        Ok(())
    }

    pub fn skip_boot_sequence(&mut self) {
        self.enabled = false;
    }

    #[inline]
    fn normalize(&self, address: usize) -> usize {
        address - BOOT_ROM_ADDR_START
    }
}
