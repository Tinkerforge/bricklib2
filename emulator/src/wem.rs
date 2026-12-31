//! SD card and real-time clock of the WARP Energy Managers. The Bricklet needs c/wem.c.

use crate::pcf85263::{DateTime, Rtc};
use esp_part::prelude::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::slice;

const SECTOR_SIZE: usize = 512;

pub struct Wem {
    pub rtc: Rtc,
    has_sd_card: bool,
    sectors: BTreeMap<u32, [u8; SECTOR_SIZE]>,
}

thread_local! {
    pub static WEM: RefCell<Wem> = RefCell::new(Wem {
        rtc: Rtc::default(),
        has_sd_card: true,
        sectors: BTreeMap::new(),
    });
}

impl Wem {
    pub fn input(&mut self, name: &str, value: f64) {
        if name == "sd-card" {
            self.has_sd_card = value != 0.0;
        }
    }

    pub fn state(&self, state: State) -> State {
        state
            .set("sd-card", self.has_sd_card as u8)
            .set("sd-card-used-bytes", self.sectors.len() * SECTOR_SIZE)
            .set("rtc", self.rtc.time_string())
    }
}

#[repr(C)]
struct SimDateTime {
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    weekday: u32,
}

#[no_mangle]
extern "C" fn sim_rtc_get(time: &mut SimDateTime) {
    WEM.with_borrow(|wem| {
        let now = wem.rtc.date_time();

        *time = SimDateTime {
            year: now.year as u32 + 2000,
            month: now.month as u32,
            day: now.day as u32,
            hour: now.hour as u32,
            minute: now.minute as u32,
            second: now.second as u32,
            weekday: wem.rtc.weekday() as u32,
        }
    });
}

#[no_mangle]
extern "C" fn sim_rtc_set(time: &SimDateTime) {
    WEM.with_borrow_mut(|wem| {
        wem.rtc.set(
            DateTime {
                year: time.year.saturating_sub(2000) as u64,
                month: time.month.clamp(1, 12) as u64,
                day: time.day.max(1) as u64,
                hour: time.hour as u64,
                minute: time.minute as u64,
                second: time.second as u64,
            },
            time.weekday as u64,
        )
    });
}

#[no_mangle]
extern "C" fn sim_sd_card_is_inserted() -> bool {
    WEM.with_borrow(|wem| wem.has_sd_card)
}

#[no_mangle]
extern "C" fn sim_sd_card_is_empty() -> bool {
    WEM.with_borrow(|wem| wem.sectors.is_empty())
}

#[no_mangle]
extern "C" fn sim_sd_card_read(sector: u32, data: *mut u8) {
    let data = unsafe { slice::from_raw_parts_mut(data, SECTOR_SIZE) };

    WEM.with_borrow(|wem| match wem.sectors.get(&sector) {
        Some(content) => data.copy_from_slice(content),
        None => data.fill(0),
    });
}

#[no_mangle]
extern "C" fn sim_sd_card_write(sector: u32, data: *const u8) {
    let data = unsafe { slice::from_raw_parts(data, SECTOR_SIZE) };

    WEM.with_borrow_mut(|wem| {
        wem.sectors.insert(sector, data.try_into().unwrap());
    });
}
