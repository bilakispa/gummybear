use crate::mmu::Mmu;
use crate::ppu::OAM_START;

const DMA_TRANSFER_CYCLES: u8 = 160;

pub const DMA_ADDRESS: usize = 0xFF46;

#[derive(Default)]
pub struct Dma {
    pub active: bool,
    pub transfer_value: u8,
    source_address: u16,
    index: u8,
}

impl Dma {
    pub fn start_transfer(&mut self, value: u8) {
        self.active = true;
        self.transfer_value = value;
        self.source_address = (value as u16) << 8;
        self.index = 0;
    }

    pub fn step(&mut self, mmu: &mut Mmu) {
        if self.index >= DMA_TRANSFER_CYCLES {
            self.active = false;
            return;
        }

        let source = self.source_address + self.index as u16;
        let destination = OAM_START as u16 + self.index as u16;

        let value = mmu.read_byte(source);
        mmu.write_byte(destination, value);

        self.index += 1;
    }
}
