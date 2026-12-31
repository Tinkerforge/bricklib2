//! Energy meter that is connected with Modbus RTU.
//! Bricklets that use bricklib2/warp/rs485.c need c/warp_rs485.c.

mod sdm630;
mod wm3m4;

use esp_part::prelude::*;
use sdm630::Sdm630;
use std::ptr::addr_of_mut;
use wm3m4::Wm3m4;

const RESPONSE_DELAY_MS: u64 = 10;
const MAX_REGISTER_COUNT: u16 = 125;

pub const FC_READ_HOLDING_REGISTERS: u8 = 3;
pub const FC_READ_INPUT_REGISTERS: u8 = 4;
const FC_WRITE_SINGLE_REGISTER: u8 = 6;
const FC_WRITE_MULTIPLE_REGISTERS: u8 = 16;

const EC_ILLEGAL_FUNCTION: u8 = 1;
pub const EC_ILLEGAL_DATA_ADDRESS: u8 = 2;
pub const EC_ILLEGAL_DATA_VALUE: u8 = 3;

const RS485_BUFFER_SIZE: usize = 256;
const UPDATE_INTERVAL_MS: u64 = 10;

#[repr(C)]
struct Rs485 {
    tx_length: u16,
    tx: [u8; RS485_BUFFER_SIZE],
    rx_length: u16,
    rx: [u8; RS485_BUFFER_SIZE],
}

extern "C" {
    static mut sim_rs485: Rs485;
}

/// The load is purely resistive.
#[derive(Default)]
pub struct Measurements {
    pub time_ms: u64,
    pub supply_phases: u8,
    pub voltages: [f32; 3],
    pub currents: [f32; 3],
    pub energies_kwh: [f64; 3], // Imported
    pub exported_energies_kwh: [f64; 3],
}

impl Measurements {
    pub fn powers(&self) -> [f32; 3] {
        std::array::from_fn(|i| self.voltages[i] * self.currents[i])
    }

    pub fn power(&self) -> f32 {
        self.powers().iter().sum()
    }

    pub fn energy_kwh(&self) -> f64 {
        self.energies_kwh.iter().sum()
    }

    pub fn frequency(&self) -> f32 {
        50.0
    }

    pub fn average(&self, values: [f32; 3]) -> f32 {
        values.iter().sum::<f32>() / self.supply_phases as f32
    }

    pub fn line_to_line_voltages(&self) -> [f32; 3] {
        std::array::from_fn(|i| {
            let (a, b) = (self.voltages[i], self.voltages[(i + 1) % 3]);
            (a * a + b * b + a * b).sqrt()
        })
    }
}

/// The registers of one type of energy meter. Addresses start at 0.
pub trait Registers {
    fn slave_address(&self) -> u8;

    fn baudrate(&self) -> usize;

    fn read(
        &self,
        measurements: &Measurements,
        function_code: u8,
        address: u16,
        count: u16,
    ) -> Result<Vec<u8>, u8>;

    fn write(&mut self, now_ms: u64, address: u16, data: &[u8]) -> Result<(), u8>;
}

#[derive(Clone, Copy, PartialEq)]
pub enum Model {
    None = 0,
    Wm3m4 = 1,
    Sdm630 = 2,
}

pub struct Meter {
    pub model: Model,
    pub supply_phases: u8,
    measurements: Measurements,
    wm3m4: Wm3m4,
    sdm630: Sdm630,
    response: Option<(u64, Vec<u8>)>,
}

impl Default for Meter {
    fn default() -> Self {
        Self {
            model: Model::Wm3m4,
            supply_phases: 3,
            measurements: Default::default(),
            wm3m4: Default::default(),
            sdm630: Default::default(),
            response: None,
        }
    }
}

impl Meter {
    pub fn new(model: Model) -> Self {
        Self {
            model,
            ..Default::default()
        }
    }

    /// `currents` can be negative for a grid connection that exports energy.
    pub fn update(&mut self, now_ms: u64, currents: [f32; 3]) {
        if now_ms % UPDATE_INTERVAL_MS != 0 {
            return;
        }

        let powers = self.measurements.powers();
        let measurements = &mut self.measurements;

        let hours = (now_ms - measurements.time_ms) as f64 / 3_600_000.0;
        for (i, power) in powers.into_iter().enumerate() {
            let energy = power.abs() as f64 / 1000.0 * hours;

            if power > 0.0 {
                measurements.energies_kwh[i] += energy;
            } else {
                measurements.exported_energies_kwh[i] += energy;
            }
        }

        measurements.time_ms = now_ms;
        measurements.supply_phases = self.supply_phases;

        // The voltages have to change, otherwise the ESP assumes that the meter is stuck.
        measurements.voltages = std::array::from_fn(|i| {
            if i < self.supply_phases as usize {
                229.8 + ((now_ms / 1000 + i as u64 * 2) % 5) as f32 * 0.1
            } else {
                0.0
            }
        });

        measurements.currents = std::array::from_fn(|i| {
            if i < self.supply_phases as usize {
                currents[i]
            } else {
                0.0
            }
        });
    }

    pub fn request(&mut self, now_ms: u64, request: &[u8]) {
        let registers: &mut dyn Registers = match self.model {
            Model::None => return,
            Model::Wm3m4 => &mut self.wm3m4,
            Model::Sdm630 => &mut self.sdm630,
        };

        if let Some(response) = get_response(registers, &self.measurements, request) {
            // 10 bits per byte
            let transfer_ms = (request.len() + response.len()) * 10_000 / registers.baudrate() + 1;
            self.response = Some((now_ms + transfer_ms as u64 + RESPONSE_DELAY_MS, response));
        }
    }

    pub fn take_response(&mut self, now_ms: u64) -> Option<Vec<u8>> {
        self.response
            .take_if(|(ready_at_ms, _)| now_ms >= *ready_at_ms)
            .map(|(_, response)| response)
    }

    pub fn cancel_response(&mut self) {
        self.response = None;
    }

    /// Has to be called before the firmware runs.
    pub fn send_to_firmware(&mut self, now_ms: u64) {
        if let Some(response) = self.take_response(now_ms) {
            let rs485 = unsafe { &mut *addr_of_mut!(sim_rs485) };
            rs485.rx[..response.len()].copy_from_slice(&response);
            rs485.rx_length = response.len() as u16;
        }
    }

    /// Has to be called after the firmware did run.
    pub fn receive_from_firmware(&mut self, now_ms: u64) {
        let rs485 = unsafe { &mut *addr_of_mut!(sim_rs485) };

        if rs485.tx_length > 0 {
            self.request(now_ms, &rs485.tx[..rs485.tx_length as usize]);
            rs485.tx_length = 0;
        }
    }

    pub fn input(&mut self, name: &str, value: f64) {
        match name {
            "meter" => {
                self.model = match value as u8 {
                    0 => Model::None,
                    1 => Model::Wm3m4,
                    _ => Model::Sdm630,
                }
            }
            "supply-phases" => self.supply_phases = value.clamp(1.0, 3.0) as u8,
            "energy" => self.measurements.energies_kwh = [value.max(0.0) / 3.0; 3],
            _ => {}
        }
    }

    pub fn state(&self, state: State) -> State {
        let state = state
            .set("meter", self.model as u8)
            .set("supply-phases", self.supply_phases)
            .set("power", format!("{:.0}", self.measurements.power()))
            .set("energy", format!("{:.4}", self.measurements.energy_kwh()));

        if self.model == Model::Wm3m4 {
            self.wm3m4.state(state)
        } else {
            state
        }
    }
}

fn get_response(
    registers: &mut dyn Registers,
    measurements: &Measurements,
    request: &[u8],
) -> Option<Vec<u8>> {
    let (request, checksum) = request.split_last_chunk::<2>()?;
    if request.len() < 6
        || request[0] != registers.slave_address()
        || crc16(request) != u16::from_le_bytes(*checksum)
    {
        return None;
    }

    let function_code = request[1];
    let address = u16::from_be_bytes([request[2], request[3]]);
    let count = u16::from_be_bytes([request[4], request[5]]);

    let result = match function_code {
        FC_READ_HOLDING_REGISTERS | FC_READ_INPUT_REGISTERS => {
            if (1..=MAX_REGISTER_COUNT).contains(&count) {
                registers
                    .read(measurements, function_code, address, count)
                    .map(|data| [vec![data.len() as u8], data].concat())
            } else {
                Err(EC_ILLEGAL_DATA_VALUE)
            }
        }
        FC_WRITE_SINGLE_REGISTER => registers
            .write(measurements.time_ms, address, &request[4..])
            .map(|_| request[2..6].to_vec()),
        FC_WRITE_MULTIPLE_REGISTERS => {
            if request.len() == 7 + count as usize * 2 && request[6] as u16 == count * 2 {
                registers
                    .write(measurements.time_ms, address, &request[7..])
                    .map(|_| request[2..6].to_vec())
            } else {
                Err(EC_ILLEGAL_DATA_VALUE)
            }
        }
        _ => Err(EC_ILLEGAL_FUNCTION),
    };

    let mut response = match result {
        Ok(data) => [vec![request[0], function_code], data].concat(),
        Err(exception) => vec![request[0], function_code | 0x80, exception],
    };

    response.extend(crc16(&response).to_le_bytes());

    Some(response)
}

fn crc16(data: &[u8]) -> u16 {
    data.iter().fold(0xFFFF, |crc, byte| {
        (0..8).fold(crc ^ *byte as u16, |crc, _| {
            (crc >> 1) ^ if crc & 1 != 0 { 0xA001 } else { 0 }
        })
    })
}
