//! Interface to the Bricklet firmware and the C part of the simulation in the c directory.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ptr::addr_of_mut;
use std::slice;

const EEPROM_PAGE_WORDS: usize = 64;
pub const RESPONSE_SIZE: usize = 80;

#[repr(C)]
pub struct Sim {
    pub time_ms: u32,
    pub uid: u32,
    pub send_possible: bool,
    pub reset_requested: bool,
}

extern "C" {
    static mut sim: Sim;
    static mut sim_eeprom: [[u32; EEPROM_PAGE_WORDS]; 4];
    static sim_fw_version: [u8; 3];
    static sim_device_identifier: u16;

    static mut sim_data_begin: u8;
    static mut sim_data_end: u8;
    static mut sim_bss_begin: u8;
    static mut sim_bss_end: u8;

    fn sim_init();
    fn sim_tick();
    fn sim_handle_message(message: *const u8, response: *mut u8) -> u8;
}

thread_local! {
    static TX_QUEUE: RefCell<VecDeque<Vec<u8>>> = Default::default();
}

#[no_mangle]
extern "C" fn sim_send_message(data: *const u8, length: usize) {
    let message = unsafe { slice::from_raw_parts(data, length) }.to_vec();
    TX_QUEUE.with_borrow_mut(|queue| queue.push_back(message));
}

pub fn is_message_queued() -> bool {
    TX_QUEUE.with_borrow(|queue| !queue.is_empty())
}

pub fn take_message() -> Option<Vec<u8>> {
    TX_QUEUE.with_borrow_mut(|queue| queue.pop_front())
}

// A part is single-threaded and has exactly one Bricklet.
pub fn sim_state() -> &'static mut Sim {
    unsafe { &mut *addr_of_mut!(sim) }
}

pub fn fw_version() -> [u8; 3] {
    unsafe { sim_fw_version }
}

pub fn device_identifier() -> u16 {
    unsafe { sim_device_identifier }
}

pub fn erase_eeprom() {
    unsafe { *addr_of_mut!(sim_eeprom) = [[u32::MAX; EEPROM_PAGE_WORDS]; 4] }
}

pub fn tick() {
    unsafe { sim_tick() }
}

pub fn handle_message(message: &[u8], response: &mut [u8; RESPONSE_SIZE]) -> u8 {
    let mut padded = [0; RESPONSE_SIZE];
    padded[..message.len()].copy_from_slice(message);

    unsafe { sim_handle_message(padded.as_ptr(), response.as_mut_ptr()) }
}

fn section(begin: *mut u8, end: *mut u8) -> &'static mut [u8] {
    let length = (end as usize)
        .checked_sub(begin as usize)
        .expect("Unexpected memory layout");

    unsafe { slice::from_raw_parts_mut(begin, length) }
}

/// Starts the firmware with the memory content it has after power-up.
pub fn start(initial_data: &mut Option<Vec<u8>>) {
    let data = section(addr_of_mut!(sim_data_begin), addr_of_mut!(sim_data_end));
    let bss = section(addr_of_mut!(sim_bss_begin), addr_of_mut!(sim_bss_end));

    data.copy_from_slice(initial_data.get_or_insert_with(|| data.to_vec()));
    bss.fill(0);

    let state = sim_state();
    state.time_ms = 0;
    state.reset_requested = false;

    TX_QUEUE.take();

    unsafe { sim_init() }
}
