//! Real-time clock PCF85263. Alarms, timestamps and the stopwatch are not implemented, their registers only keep their value.

const MS_PER_DAY: u64 = 24 * 60 * 60 * 1000;
const WEEKDAY_2000_01_01: u64 = 6; // Saturday

const REGISTER_TIME: u8 = 0x00;
const REGISTER_STOP_ENABLE: u8 = 0x2E;

const REGISTER_COUNT: usize = 0x30;

const TIME_LENGTH: usize = 8;
const OSCILLATOR_STOPPED: u8 = 1 << 7;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DateTime {
    pub year: u64, // Since 2000
    pub month: u64,
    pub day: u64,
    pub hour: u64,
    pub minute: u64,
    pub second: u64,
}

/// The clock starts at 2000-01-01 like a real one that was never set.
pub struct Rtc {
    registers: [u8; REGISTER_COUNT],
    now_ms: u64,
    time_ms: u64, // Since 2000-01-01
    weekday_offset: u64,
    is_stopped: bool,
    is_set: bool,
}

impl Default for Rtc {
    fn default() -> Self {
        Self {
            registers: [0; REGISTER_COUNT],
            now_ms: 0,
            time_ms: 0,
            weekday_offset: 0,
            is_stopped: false,
            is_set: false,
        }
    }
}

impl Rtc {
    pub fn update(&mut self, now_ms: u64) {
        if !self.is_stopped {
            self.time_ms += now_ms - self.now_ms;
        }

        self.now_ms = now_ms;
    }

    pub fn date_time(&self) -> DateTime {
        let mut day = self.time_ms / MS_PER_DAY;
        let mut year = 0;
        while day >= days_in_year(year) {
            day -= days_in_year(year);
            year += 1;
        }

        let mut month = 1;
        while day >= days_in_month(year, month) {
            day -= days_in_month(year, month);
            month += 1;
        }

        let second = self.time_ms % MS_PER_DAY / 1000;

        DateTime {
            year: year % 100,
            month,
            day: day + 1,
            hour: second / 3600,
            minute: second / 60 % 60,
            second: second % 60,
        }
    }

    pub fn weekday(&self) -> u64 {
        (self.time_ms / MS_PER_DAY + WEEKDAY_2000_01_01 + self.weekday_offset) % 7
    }

    pub fn time_string(&self) -> String {
        let time = self.date_time();

        format!(
            "20{:02}-{:02}-{:02}T{:02}:{:02}:{:02}",
            time.year, time.month, time.day, time.hour, time.minute, time.second
        )
    }

    pub fn read(&self, register: u8, data: &mut [u8]) {
        if register != REGISTER_TIME || data.len() != TIME_LENGTH {
            for (value, register) in data.iter_mut().zip(register as usize..) {
                *value = self.registers.get(register).copied().unwrap_or(0);
            }

            return;
        }

        let time = self.date_time();
        data.copy_from_slice(&[
            0, // 100th seconds are disabled
            to_bcd(time.second) | if self.is_set { 0 } else { OSCILLATOR_STOPPED },
            to_bcd(time.minute),
            to_bcd(time.hour),
            to_bcd(time.day),
            self.weekday() as u8,
            to_bcd(time.month),
            to_bcd(time.year),
        ]);
    }

    pub fn write(&mut self, register: u8, data: &[u8]) {
        for (value, register) in data.iter().zip(register as usize..) {
            if let Some(stored) = self.registers.get_mut(register) {
                *stored = *value;
            }
        }

        match (register, data) {
            (REGISTER_STOP_ENABLE, &[stop, ..]) => self.is_stopped = stop & 1 != 0,
            (REGISTER_TIME, &[_, second, minute, hour, day, weekday, month, year]) => {
                self.set(
                    DateTime {
                        year: from_bcd(year),
                        month: from_bcd(month).clamp(1, 12),
                        day: from_bcd(day).max(1),
                        hour: from_bcd(hour),
                        minute: from_bcd(minute),
                        second: from_bcd(second & !OSCILLATOR_STOPPED),
                    },
                    weekday as u64,
                );
            }
            _ => {}
        }
    }

    pub fn set(&mut self, time: DateTime, weekday: u64) {
        let days = (0..time.year).map(days_in_year).sum::<u64>()
            + (1..time.month)
                .map(|month| days_in_month(time.year, month))
                .sum::<u64>()
            + time.day
            - 1;

        self.time_ms =
            days * MS_PER_DAY + ((time.hour * 60 + time.minute) * 60 + time.second) * 1000;
        self.is_set = true;

        self.weekday_offset = 0;
        self.weekday_offset = (weekday + 7 - self.weekday()) % 7;
    }
}

fn days_in_year(year: u64) -> u64 {
    if year % 4 == 0 {
        366
    } else {
        365
    }
}

fn days_in_month(year: u64, month: u64) -> u64 {
    match month {
        2 if year % 4 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn to_bcd(value: u64) -> u8 {
    (value / 10 * 16 + value % 10) as u8
}

fn from_bcd(value: u8) -> u64 {
    (value / 16 * 10 + value % 16) as u64
}
