const UNUSED_BITS: u8 = 0x7E;

#[derive(Clone, Copy, Default)]
pub struct TransferControl {
    pub internal_clock: bool,
    pub requested: bool,
}

impl From<u8> for TransferControl {
    fn from(value: u8) -> Self {
        Self {
            internal_clock: (value & 0x01) != 0,
            requested: (value & 0x80) != 0,
        }
    }
}

impl From<TransferControl> for u8 {
    fn from(value: TransferControl) -> Self {
        let internal_clock = value.internal_clock as u8;
        let requested = (value.requested as u8) << 7;

        internal_clock | requested | UNUSED_BITS
    }
}
