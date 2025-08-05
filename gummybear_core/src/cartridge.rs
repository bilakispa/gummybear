pub const BANK0_START: usize = 0x0000;
pub const BANK0_END: usize = 0x3FFF;
pub const BANK0_SIZE: usize = BANK0_END - BANK0_START + 1;

pub const BANKN_START: usize = 0x4000;
pub const BANKN_END: usize = 0x7FFF;
pub const BANKN_SIZE: usize = BANKN_END - BANKN_START + 1;

pub struct Cartridge {
    pub bank0: [u8; BANK0_SIZE],
    pub bankn: [u8; BANKN_SIZE],
}

impl Cartridge {
    pub fn load(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() < self.bank0.len() {
            return Err("Wrong file size of cartridge rom".into());
        }

        self.bank0.copy_from_slice(&data[0..BANK0_SIZE]);

        if data.len() > BANK0_SIZE {
            self.bankn
                .copy_from_slice(&data[BANK0_SIZE..BANK0_SIZE + BANKN_SIZE]);
        }

        Ok(())
    }
}

impl Default for Cartridge {
    fn default() -> Self {
        Self {
            bank0: [0; BANK0_SIZE],
            bankn: [0; BANKN_SIZE],
        }
    }
}
