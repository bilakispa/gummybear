use std::any::Any;

pub trait SerialDevice {
    fn as_any(&mut self) -> &mut dyn Any;
    fn send_byte(&mut self, byte: u8);
}

#[derive(Default)]
pub struct NullDevice;

impl SerialDevice for NullDevice {
    fn as_any(&mut self) -> &mut dyn Any {
        self
    }

    fn send_byte(&mut self, _byte: u8) {
        // Do nothing
    }
}

#[derive(Default)]
pub struct StringDevice {
    buffer: String,
}

impl SerialDevice for StringDevice {
    fn as_any(&mut self) -> &mut dyn Any {
        self
    }

    fn send_byte(&mut self, byte: u8) {
        self.buffer.push(byte as char);
    }
}

impl StringDevice {
    pub fn take(&mut self) -> String {
        std::mem::take(&mut self.buffer)
    }
}
