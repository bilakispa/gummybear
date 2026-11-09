use crate::UNUSED_BYTE;

pub const ROM_BANK0_ADDR_START: usize = 0x0000;
pub const ROM_BANK0_ADDR_END: usize = 0x3FFF;
const ROM_BANK_SIZE: usize = ROM_BANK0_ADDR_END - ROM_BANK0_ADDR_START + 1;

pub const ROM_BANKN_ADDR_START: usize = 0x4000;
pub const ROM_BANKN_ADDR_END: usize = 0x7FFF;

pub const ROM_BANK_SELECT_ADDR_START: usize = 0x2000;
pub const ROM_BANK_SELECT_ADDR_END: usize = 0x3FFF;

pub struct Rom {
    data: Vec<u8>,
    bank_mask: usize,
}

impl Rom {
    pub fn new(data: &[u8]) -> Self {
        let bank_count = (data.len() / ROM_BANK_SIZE).next_power_of_two();
        let bank_mask = bank_count.saturating_sub(1);

        Self {
            data: data.to_vec(),
            bank_mask,
        }
    }

    pub fn read_bank0(&self, address: usize, bank_index: usize) -> u8 {
        let offset = self.normalize_bank0(address);
        let rom_addr = self.rom_address(offset, bank_index);

        self.data.get(rom_addr).copied().unwrap_or(UNUSED_BYTE)
    }

    pub fn read_bankn(&self, address: usize, bank_index: usize) -> u8 {
        let offset = self.normalize_bankn(address);
        let rom_addr = self.rom_address(offset, bank_index);

        self.data.get(rom_addr).copied().unwrap_or(UNUSED_BYTE)
    }

    #[inline]
    fn normalize_bank0(&self, address: usize) -> usize {
        address - ROM_BANK0_ADDR_START
    }

    #[inline]
    fn normalize_bankn(&self, address: usize) -> usize {
        address - ROM_BANKN_ADDR_START
    }

    #[inline]
    fn rom_address(&self, offset: usize, bank_index: usize) -> usize {
        let masked_bank = bank_index & self.bank_mask;
        (masked_bank * ROM_BANK_SIZE) + offset
    }
}
