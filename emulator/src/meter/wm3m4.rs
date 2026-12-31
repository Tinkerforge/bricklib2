//! Iskra WM3M4 with the registers that are used by meter_iskra.c, iskra_display.c and eichrecht.c.
//! The WM3M4 has no digital signature, this is only supported by the WM3M4C.

use super::{
    Measurements, Registers, EC_ILLEGAL_DATA_ADDRESS, EC_ILLEGAL_DATA_VALUE,
    FC_READ_INPUT_REGISTERS,
};
use esp_part::prelude::*;

const MODEL_NUMBER: &[u8; 16] = b"WM3M4           ";
const TEXT_LENGTH: usize = 8;
const LABEL_LENGTH: usize = 4;
const CHANGE_PASSWORD: u16 = 12345;
const CHANGE_TIMEOUT_MS: u64 = 60_000;

const ADDRESS_OPERATOR_COMMAND: u16 = 12;
const ADDRESS_MEASUREMENT_STATUS: u16 = 7000;
const ADDRESS_SIGNATURE_STATUS: u16 = 7052;
const ADDRESS_BACKLIGHT: u16 = 7061;
const ADDRESS_LCD_PARAMETERS: u16 = 7062;
const ADDRESS_CUSTOM_TEXT: u16 = 7063;
const ADDRESS_CUSTOM_TEXT_END: u16 = 7068;
const ADDRESS_CHANGE_LOCK: u16 = 7097;
const ADDRESS_CHANGE_SETTING: u16 = 7098;
const ADDRESS_PUBLIC_KEY: u16 = 8124;
const ADDRESS_PUBLIC_KEY_END: u16 = 8187;

pub struct Wm3m4 {
    backlight: u16,
    lcd_parameters: u16,
    custom_text: [u8; TEXT_LENGTH + LABEL_LENGTH],
    is_locked: bool,
    change_allowed_until_ms: u64,
}

impl Default for Wm3m4 {
    fn default() -> Self {
        Self {
            backlight: 0,
            lcd_parameters: 0,
            custom_text: [b' '; TEXT_LENGTH + LABEL_LENGTH],
            is_locked: false,
            change_allowed_until_ms: 0,
        }
    }
}

impl Registers for Wm3m4 {
    fn slave_address(&self) -> u8 {
        0x21
    }

    fn baudrate(&self) -> usize {
        115_200
    }

    fn read(
        &self,
        measurements: &Measurements,
        function_code: u8,
        address: u16,
        count: u16,
    ) -> Result<Vec<u8>, u8> {
        let mut result = Vec::new();

        for i in 0..count {
            let address = address.checked_add(i).ok_or(EC_ILLEGAL_DATA_ADDRESS)?;

            let value = if function_code == FC_READ_INPUT_REGISTERS {
                input_register(measurements, address)
            } else {
                self.holding_register(measurements.time_ms, address)
            };

            result.extend(value.ok_or(EC_ILLEGAL_DATA_ADDRESS)?.to_be_bytes());
        }

        Ok(result)
    }

    fn write(&mut self, now_ms: u64, address: u16, data: &[u8]) -> Result<(), u8> {
        for (address, bytes) in (address..).zip(data.chunks_exact(2)) {
            self.write_register(now_ms, address, u16::from_be_bytes([bytes[0], bytes[1]]))?;
        }

        Ok(())
    }
}

impl Wm3m4 {
    fn holding_register(&self, now_ms: u64, address: u16) -> Option<u16> {
        Some(match address {
            ADDRESS_MEASUREMENT_STATUS | ADDRESS_SIGNATURE_STATUS => 0,
            ADDRESS_BACKLIGHT => self.backlight,
            ADDRESS_LCD_PARAMETERS => self.lcd_parameters,
            ADDRESS_CUSTOM_TEXT..=ADDRESS_CUSTOM_TEXT_END => {
                let i = (address - ADDRESS_CUSTOM_TEXT) as usize * 2;
                u16::from_be_bytes([self.custom_text[i], self.custom_text[i + 1]])
            }
            ADDRESS_CHANGE_LOCK => self.is_locked as u16,
            ADDRESS_CHANGE_SETTING => self
                .change_allowed_until_ms
                .saturating_sub(now_ms)
                .div_ceil(1000) as u16,
            ADDRESS_PUBLIC_KEY..=ADDRESS_PUBLIC_KEY_END => 0,
            _ => return None,
        })
    }

    fn write_register(&mut self, now_ms: u64, address: u16, value: u16) -> Result<(), u8> {
        match address {
            ADDRESS_OPERATOR_COMMAND => {}
            ADDRESS_BACKLIGHT => self.backlight = value,
            ADDRESS_LCD_PARAMETERS if self.is_locked && value != self.lcd_parameters => {
                return Err(EC_ILLEGAL_DATA_VALUE)
            }
            ADDRESS_LCD_PARAMETERS => self.lcd_parameters = value,
            ADDRESS_CUSTOM_TEXT..=ADDRESS_CUSTOM_TEXT_END => {
                let i = (address - ADDRESS_CUSTOM_TEXT) as usize * 2;
                self.custom_text[i..i + 2].copy_from_slice(&value.to_be_bytes());
            }
            ADDRESS_CHANGE_LOCK if value == self.is_locked as u16 => {}
            ADDRESS_CHANGE_LOCK
                if self.is_locked || value != 1 || now_ms >= self.change_allowed_until_ms =>
            {
                return Err(EC_ILLEGAL_DATA_VALUE)
            }
            ADDRESS_CHANGE_LOCK => self.is_locked = true,
            ADDRESS_CHANGE_SETTING if value == CHANGE_PASSWORD => {
                self.change_allowed_until_ms = now_ms + CHANGE_TIMEOUT_MS
            }
            ADDRESS_CHANGE_SETTING => return Err(EC_ILLEGAL_DATA_VALUE),
            _ => return Err(EC_ILLEGAL_DATA_ADDRESS),
        }

        Ok(())
    }

    pub fn state(&self, state: State) -> State {
        // The values of the state are separated by spaces.
        let text = |bytes: &[u8]| {
            bytes
                .iter()
                .map(|&x| if x.is_ascii_graphic() { x as char } else { '_' })
                .collect::<String>()
        };

        state
            .set("meter-backlight", self.backlight)
            .set("meter-text", text(&self.custom_text[..TEXT_LENGTH]))
            .set("meter-label", text(&self.custom_text[TEXT_LENGTH..]))
            .set("meter-lcd-parameters", self.lcd_parameters)
            .set("meter-locked", self.is_locked as u8)
    }
}

fn input_register(measurements: &Measurements, address: u16) -> Option<u16> {
    let Measurements {
        voltages, currents, ..
    } = *measurements;
    let powers = measurements.powers();
    let power = measurements.power();
    let line_to_line = measurements.line_to_line_voltages();

    // Values with two registers
    let long = |first_address: u16, values: &[u32]| {
        let offset = (address - first_address) as usize;
        let value = values[offset / 2];
        (if offset % 2 == 0 { value >> 16 } else { value }) as u16
    };

    Some(match address {
        1..=8 => {
            let i = (address - 1) as usize * 2;
            u16::from_be_bytes([MODEL_NUMBER[i], MODEL_NUMBER[i + 1]])
        }
        105..=106 => long(105, &[t5(measurements.frequency())]),
        107..=112 => long(107, &voltages.map(t5)),
        113..=114 => long(113, &[t5(measurements.average(voltages))]),
        118..=123 => long(118, &line_to_line.map(t5)),
        124..=125 => long(124, &[t5(line_to_line.iter().sum::<f32>() / 3.0)]),
        126..=131 => long(126, &currents.map(t5)),
        136..=137 => long(136, &[t5(measurements.average(currents))]),
        138..=139 => long(138, &[t5(currents.iter().sum())]),
        140..=141 => long(140, &[t6(power)]),
        142..=147 => long(142, &powers.map(t6)),
        148..=155 => 0, // Reactive power
        156..=157 => long(156, &[t5(power)]),
        158..=163 => long(158, &powers.map(t5)),
        164..=171 => long(164, &[t7(1.0); 4]), // Power factor
        172..=175 => 0,                        // Power angle
        182..=184 | 188..=190 => 0,            // Harmonic distortion
        414..=415 => 0,                        // Energy counter exponents
        418..=421 => long(418, &[(measurements.energy_kwh() * 1000.0) as u32, 0]),
        434..=437 => long(434, &[measurements.energy_kwh() as u32, 0]),
        4999..=5000 => long(4999, &[(measurements.time_ms / 1000) as u32]),
        5581 => 2500, // 25 degree C
        _ => return None,
    })
}

/// Decade exponent (8 bit) and value with up to `bits` bits.
fn decimal(value: f32, bits: u32) -> u32 {
    let mut exponent = -4;
    let mut mantissa = value as f64 * 10_000.0;

    while mantissa.abs() >= (1 << bits) as f64 {
        exponent += 1;
        mantissa /= 10.0;
    }

    (exponent as u32) << 24 | (mantissa.round() as i32 as u32 & 0x00FF_FFFF)
}

/// Unsigned measurement
fn t5(value: f32) -> u32 {
    // One bit less, so that rounding can't overflow.
    decimal(value, 23)
}

/// Signed measurement
fn t6(value: f32) -> u32 {
    decimal(value, 22)
}

/// Power factor
fn t7(value: f32) -> u32 {
    (value * 10_000.0).round() as u32
}
