use crate::UNUSED_BYTE;

pub const RAM_BANK_ADDR_START: usize = 0xA000;
pub const RAM_BANK_ADDR_END: usize = 0xBFFF;
const RAM_BANK_SIZE: usize = RAM_BANK_ADDR_END - RAM_BANK_ADDR_START + 1;

pub struct Ram {
    data: Vec<u8>,
    enabled: bool,
    bank_mask: usize,
}

impl Ram {
    pub fn new(size: usize) -> Self {
        let bank_count = (size / RAM_BANK_SIZE).next_power_of_two();
        let bank_mask = bank_count.saturating_sub(1);

        Self {
            data: vec![0; size],
            enabled: false,
            bank_mask,
        }
    }

    pub fn read_bank(&self, address: usize, bank_index: usize) -> u8 {
        if !self.enabled || self.data.is_empty() {
            return UNUSED_BYTE;
        }

        let offset = self.normalize(address);
        let ram_addr = self.ram_address(offset, bank_index);
        self.data.get(ram_addr).copied().unwrap_or(UNUSED_BYTE)
    }

    pub fn write_bank(&mut self, address: usize, value: u8, bank_index: usize) {
        if !self.enabled || self.data.is_empty() {
            return;
        }

        let offset = self.normalize(address);
        let ram_addr = self.ram_address(offset, bank_index);
        if let Some(slot) = self.data.get_mut(ram_addr) {
            *slot = value;
        }
    }

    pub fn set_enabled(&mut self, value: bool) {
        self.enabled = value;
    }

    #[inline]
    fn normalize(&self, address: usize) -> usize {
        address - RAM_BANK_ADDR_START
    }

    #[inline]
    fn ram_address(&self, offset: usize, bank_index: usize) -> usize {
        let masked_bank = bank_index & self.bank_mask;
        (masked_bank * RAM_BANK_SIZE) + offset
    }
}
