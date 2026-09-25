mod serial_device;
mod transfer_control;

use crate::{
    interrupts::{InterruptQueue, InterruptSource},
    UNUSED_BYTE,
};
use serial_device::NullDevice;
use transfer_control::TransferControl;

pub use serial_device::{SerialDevice, StringDevice};

const SB_ADDRESS: usize = 0xFF01;
const SC_ADDRESS: usize = 0xFF02;

pub const SERIAL_ADDR_START: usize = SB_ADDRESS;
pub const SERIAL_ADDR_END: usize = SC_ADDRESS;

const SERIAL_CYCLES_PER_BIT: u16 = 512;
const BITS_PER_TRANSFER: u16 = 8;
const TRANSFER_CYCLES: u16 = SERIAL_CYCLES_PER_BIT * BITS_PER_TRANSFER;

pub struct Serial {
    pub interrupt_queue: InterruptQueue,
    clock: u16,
    transfer_data: u8,
    transfer_control: TransferControl,
    device: Box<dyn SerialDevice>,
}

impl Default for Serial {
    fn default() -> Self {
        Self {
            interrupt_queue: InterruptQueue::default(),
            clock: 0,
            transfer_data: 0,
            transfer_control: TransferControl::default(),
            device: Box::new(NullDevice),
        }
    }
}

impl Serial {
    pub fn read_byte(&self, address: usize) -> u8 {
        match address {
            SB_ADDRESS => self.transfer_data,
            SC_ADDRESS => self.transfer_control.into(),
            _ => UNUSED_BYTE,
        }
    }

    pub fn write_byte(&mut self, address: usize, value: u8) {
        match address {
            SB_ADDRESS => self.transfer_data = value,
            SC_ADDRESS => {
                let prev_tranfer_requested = self.transfer_control.requested;
                self.transfer_control = value.into();

                if !prev_tranfer_requested && self.transfer_control.requested {
                    self.device.send_byte(self.transfer_data);
                }
            }
            _ => {}
        }
    }

    pub fn step(&mut self, cycles: u16) {
        if !self.transfer_control.requested || !self.transfer_control.internal_clock {
            return;
        }

        self.clock += cycles;

        if self.clock >= TRANSFER_CYCLES {
            self.clock -= TRANSFER_CYCLES;

            self.transfer_control.requested = false;
            self.transfer_data = UNUSED_BYTE;

            self.interrupt_queue.raise(InterruptSource::Serial);
        }
    }

    pub fn skip_boot_sequence(&mut self) {
        self.transfer_data = 0x00;
        self.transfer_control = 0x7E.into();
    }

    pub fn attach_device(&mut self, device: Box<dyn SerialDevice>) {
        self.device = device;
    }

    pub fn take_string_output(&mut self) -> Option<String> {
        self.device
            .as_any()
            .downcast_mut::<StringDevice>()
            .map(|device| device.take())
    }
}
