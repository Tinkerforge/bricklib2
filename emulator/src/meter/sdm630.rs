//! Eastron SDM630 with the registers that are used by meter_eastron.c.

use super::{
    Measurements, Registers, EC_ILLEGAL_DATA_ADDRESS, EC_ILLEGAL_DATA_VALUE,
    FC_READ_HOLDING_REGISTERS, FC_READ_INPUT_REGISTERS,
};

const METER_CODE: u16 = 0x0070;

const HOLDING_REGISTER_SYSTEM_TYPE: u16 = 11;
const HOLDING_REGISTER_PASSWORD: u16 = 25;
const HOLDING_REGISTER_METER_CODE: u16 = 64515;

const LAST_INPUT_REGISTER: u16 = 381;

const SYSTEM_TYPE_3P4W: f32 = 3.0;

pub struct Sdm630 {
    system_type: f32,
}

impl Default for Sdm630 {
    fn default() -> Self {
        Self {
            system_type: SYSTEM_TYPE_3P4W,
        }
    }
}

impl Registers for Sdm630 {
    fn slave_address(&self) -> u8 {
        1
    }

    fn baudrate(&self) -> usize {
        9600
    }

    fn read(
        &self,
        measurements: &Measurements,
        function_code: u8,
        address: u16,
        count: u16,
    ) -> Result<Vec<u8>, u8> {
        let register = address.wrapping_add(1);

        if function_code == FC_READ_HOLDING_REGISTERS && register == HOLDING_REGISTER_METER_CODE {
            if count != 1 {
                return Err(EC_ILLEGAL_DATA_ADDRESS);
            }

            return Ok(METER_CODE.to_be_bytes().to_vec());
        }

        // Every value has two registers, beginning with an odd register.
        if register % 2 == 0 || count % 2 != 0 {
            return Err(EC_ILLEGAL_DATA_ADDRESS);
        }

        let mut result = Vec::new();

        for i in 0..count / 2 {
            let register = register.checked_add(i * 2).ok_or(EC_ILLEGAL_DATA_ADDRESS)?;

            let value = if function_code == FC_READ_INPUT_REGISTERS {
                input_register(measurements, register)
            } else if register == HOLDING_REGISTER_SYSTEM_TYPE {
                Some(self.system_type)
            } else {
                None
            };

            result.extend(value.ok_or(EC_ILLEGAL_DATA_ADDRESS)?.to_be_bytes());
        }

        Ok(result)
    }

    fn write(&mut self, _now_ms: u64, address: u16, data: &[u8]) -> Result<(), u8> {
        let data: [u8; 4] = data.try_into().map_err(|_| EC_ILLEGAL_DATA_VALUE)?;

        match address.wrapping_add(1) {
            HOLDING_REGISTER_SYSTEM_TYPE => self.system_type = f32::from_be_bytes(data),
            HOLDING_REGISTER_PASSWORD => {}
            _ => return Err(EC_ILLEGAL_DATA_ADDRESS),
        }

        Ok(())
    }
}

fn input_register(measurements: &Measurements, register: u16) -> Option<f32> {
    let Measurements {
        voltages, currents, ..
    } = *measurements;
    let powers = measurements.powers();
    let imports = measurements.energies_kwh.map(|x| x as f32);
    let exports = measurements.exported_energies_kwh.map(|x| x as f32);
    let import: f32 = imports.iter().sum();
    let export: f32 = exports.iter().sum();

    let phase = |first_register: u16| ((register - first_register) / 2) as usize;

    Some(match register {
        1..=5 => voltages[phase(1)],
        7..=11 => currents[phase(7)],
        13..=17 => powers[phase(13)],
        19..=23 => powers[phase(19)], // Apparent power
        31..=35 => 1.0,               // Power factor
        43 => measurements.average(voltages),
        47 => measurements.average(currents),
        49 => currents.iter().sum(),
        53 => measurements.power(),
        57 => measurements.power(), // Apparent power
        63 => 1.0,                  // Power factor
        71 => measurements.frequency(),
        73 => import,
        75 => export,
        81 => import + export, // Apparent energy
        83 => (import + export) * 1000.0 / 230.0,
        201..=205 => measurements.line_to_line_voltages()[phase(201)],
        207 => measurements.line_to_line_voltages().iter().sum::<f32>() / 3.0,
        225 => currents[0] - currents[2], // Only one or three phases are used
        343 => import + export,
        347..=351 => imports[phase(347)],
        353..=357 => exports[phase(353)],
        359..=363 => imports[phase(359)] + exports[phase(359)],
        ..=LAST_INPUT_REGISTER => 0.0, // Reactive power, harmonic distortion or unused
        _ => return None,
    })
}
