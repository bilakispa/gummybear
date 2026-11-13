mod days_high_register;

use crate::UNUSED_BYTE;
use days_high_register::DaysHighRegister;

const SECONDS_PER_MINUTE: u8 = 60;
const SECONDS_PER_MINUTE_U64: u64 = SECONDS_PER_MINUTE as u64;
const MINUTES_PER_HOUR: u8 = 60;
const MINUTES_PER_HOUR_U64: u64 = MINUTES_PER_HOUR as u64;
const HOURS_PER_DAY: u8 = 24;
const HOURS_PER_DAY_U64: u64 = HOURS_PER_DAY as u64;

const SECONDS_PER_DAY: u64 = SECONDS_PER_MINUTE_U64 * MINUTES_PER_HOUR_U64 * HOURS_PER_DAY_U64;

const SECONDS_MASK: u8 = 0x3F;
const MINUTES_MASK: u8 = 0x3F;
const HOURS_MASK: u8 = 0x1F;
const DAYS_LOW_MASK: u8 = 0xFF;

const RTC_S: u8 = 0;
const RTC_M: u8 = 1;
const RTC_H: u8 = 2;
const RTC_DL: u8 = 3;
const RTC_DH: u8 = 4;

#[derive(Default)]
pub struct RtcRegisters {
    seconds: u8,
    minutes: u8,
    hours: u8,
    days_low: u8,
    days_high: DaysHighRegister,
}

impl RtcRegisters {
    pub fn read_byte(&self, register: u8) -> u8 {
        match register {
            RTC_S => self.seconds,
            RTC_M => self.minutes,
            RTC_H => self.hours,
            RTC_DL => self.days_low,
            RTC_DH => self.days_high.into(),
            _ => UNUSED_BYTE,
        }
    }

    pub fn write_byte(&mut self, register: u8, value: u8) {
        match register {
            RTC_S => self.seconds = (value & SECONDS_MASK) % SECONDS_PER_MINUTE,
            RTC_M => self.minutes = (value & MINUTES_MASK) % MINUTES_PER_HOUR,
            RTC_H => self.hours = (value & HOURS_MASK) % HOURS_PER_DAY,
            RTC_DL => self.days_low = value & DAYS_LOW_MASK,
            RTC_DH => self.days_high = value.into(),
            _ => {}
        }
    }

    pub fn from_seconds(total_seconds: u64) -> Self {
        let seconds = (total_seconds % SECONDS_PER_MINUTE_U64) as u8;
        let minutes = ((total_seconds / SECONDS_PER_MINUTE_U64) % MINUTES_PER_HOUR_U64) as u8;
        let hours = ((total_seconds / (SECONDS_PER_MINUTE_U64 * MINUTES_PER_HOUR_U64))
            % HOURS_PER_DAY_U64) as u8;

        let days = total_seconds / SECONDS_PER_DAY;
        let days_low = (days & DAYS_LOW_MASK as u64) as u8;
        let days_high = DaysHighRegister::from_days(days);

        Self {
            seconds,
            minutes,
            hours,
            days_low,
            days_high,
        }
    }

    pub fn to_seconds(&self) -> u64 {
        let days_low = self.days_low as u64;
        let days_high = self.days_high.day_counter_high();
        let days = days_low | days_high;

        let seconds = self.seconds as u64;
        let minute_seconds = self.minutes as u64 * SECONDS_PER_MINUTE_U64;
        let hour_seconds = self.hours as u64 * SECONDS_PER_MINUTE_U64 * MINUTES_PER_HOUR_U64;
        let day_seconds = days * SECONDS_PER_DAY;

        seconds + minute_seconds + hour_seconds + day_seconds
    }

    pub fn is_halted(&self) -> bool {
        self.days_high.halt
    }

    pub fn halt(&mut self) {
        self.days_high.halt = true;
    }
}
