mod mbc_type;
mod ram_size;
mod rom_size;

use ram_size::RamSize;
use rom_size::RomSize;

pub use mbc_type::MbcType;

const TITLE_ADDR_START: usize = 0x0134;
const TITLE_ADDR_END: usize = 0x0143;
const MBC_TYPE_ADDR: usize = 0x0147;
const ROM_SIZE_ADDR: usize = 0x0148;
const RAM_SIZE_ADDR: usize = 0x0149;

#[derive(Debug)]
pub struct Header {
    pub _title: String,
    pub mbc_type: MbcType,
    pub _rom_size: RomSize,
    pub ram_size: RamSize,
}

impl Header {
    pub fn new(data: &[u8]) -> Result<Self, String> {
        if data.len() < 0x0150 {
            return Err("ROM file too small for a valid header".into());
        }

        let _title = String::from_utf8_lossy(&data[TITLE_ADDR_START..=TITLE_ADDR_END])
            .trim_matches('\0')
            .to_string();

        let mbc_type = MbcType::from(data[MBC_TYPE_ADDR]);
        let _rom_size = RomSize::from(data[ROM_SIZE_ADDR]);
        let ram_size = RamSize::from(data[RAM_SIZE_ADDR]);

        Ok(Self {
            _title,
            mbc_type,
            _rom_size,
            ram_size,
        })
    }
}
