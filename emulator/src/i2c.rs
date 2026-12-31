//! Devices on the I2C bus of the Bricklet. The Bricklet needs c/i2c_fifo.c.

use crate::pcf85263::Rtc;
use std::cell::RefCell;
use std::slice;

const PCF85263_ADDRESS: u8 = 0x51;
const TMP1075N_ADDRESS: u8 = 0x49;

pub struct I2cDevices {
    pub rtc: Rtc,
    pub temperature: f64, // degree C
}

thread_local! {
    pub static I2C_DEVICES: RefCell<I2cDevices> = RefCell::new(I2cDevices {
        rtc: Rtc::default(),
        temperature: 25.0,
    });
}

#[no_mangle]
unsafe extern "C" fn sim_i2c_write(
    address: u8,
    register: u8,
    data: *const u8,
    length: usize,
) -> bool {
    let data = slice::from_raw_parts(data, length);

    I2C_DEVICES.with_borrow_mut(|devices| match address {
        PCF85263_ADDRESS => {
            devices.rtc.write(register, data);
            true
        }
        TMP1075N_ADDRESS => true,
        _ => false,
    })
}

#[no_mangle]
unsafe extern "C" fn sim_i2c_read(address: u8, register: u8, data: *mut u8, length: usize) -> bool {
    let data = slice::from_raw_parts_mut(data, length);

    I2C_DEVICES.with_borrow(|devices| match address {
        PCF85263_ADDRESS => {
            devices.rtc.read(register, data);
            true
        }
        TMP1075N_ADDRESS => {
            // 12 bit, left-aligned, 1/16 degree C
            let value = ((devices.temperature * 16.0) as i16) << 4;
            data.fill(0);
            data[..2].copy_from_slice(&value.to_be_bytes());
            true
        }
        _ => false,
    })
}
