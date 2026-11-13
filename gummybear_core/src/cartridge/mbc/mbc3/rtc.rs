mod counter;
mod rtc_registers;

use counter::Counter;
use rtc_registers::RtcRegisters;

pub const RTC_LATCH_ADDR_START: usize = 0x6000;
pub const RTC_LATCH_ADDR_END: usize = 0x7FFF;
pub const RTC_LATCH_TRIGGER: u8 = 0x01;

#[derive(Default)]
pub struct Rtc {
    counter: Counter,
    latched: RtcRegisters,
}

impl Rtc {
    pub fn read_byte(&self, register: u8) -> u8 {
        self.latched.read_byte(register)
    }

    pub fn write_byte(&mut self, register: u8, value: u8) {
        self.latched.write_byte(register, value);

        let mut current_registers = self.current_registers();
        current_registers.write_byte(register, value);
        self.counter.set_seconds(current_registers.to_seconds());
    }

    pub fn step(&mut self, cpu_cycles: u16) {
        if self.latched.is_halted() {
            return;
        }

        self.counter.step(cpu_cycles);
    }

    pub fn latch(&mut self) {
        self.latched = self.current_registers();
    }

    fn current_registers(&self) -> RtcRegisters {
        let mut registers = RtcRegisters::from_seconds(self.counter.seconds());

        if self.latched.is_halted() {
            registers.halt();
        }

        registers
    }
}
