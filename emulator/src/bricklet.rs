//! The part of the Bricklet that is implemented by the bootloader, see tfp_common.c in brickletboot_xmc.

use crate::firmware::{self, RESPONSE_SIZE};
use crate::spitfp::Spitfp;
use crate::Hardware;
use esp_part::prelude::*;

const HEADER_LENGTH: usize = 8;
const WAIT_BEFORE_RESET_MS: u64 = 250;
const FIRMWARE_CHUNK_SIZE: usize = 64;

const FID_GET_SPITFP_ERROR_COUNT: u8 = 234;
const FID_SET_BOOTLOADER_MODE: u8 = 235;
const FID_GET_BOOTLOADER_MODE: u8 = 236;
const FID_SET_WRITE_FIRMWARE_POINTER: u8 = 237;
const FID_WRITE_FIRMWARE: u8 = 238;
const FID_SET_STATUS_LED_CONFIG: u8 = 239;
const FID_GET_STATUS_LED_CONFIG: u8 = 240;
const FID_GET_CHIP_TEMPERATURE: u8 = 242;
const FID_RESET: u8 = 243;
const FID_WRITE_UID: u8 = 248;
const FID_READ_UID: u8 = 249;
const FID_CO_MCU_ENUMERATE: u8 = 252;
const FID_ENUMERATE_CALLBACK: u8 = 253;
const FID_ENUMERATE: u8 = 254;
const FID_GET_IDENTITY: u8 = 255;

const MODE_BOOTLOADER: u8 = 0;
const MODE_FIRMWARE: u8 = 1;
const MODE_BOOTLOADER_WAIT_FOR_REBOOT: u8 = 2;
const MODE_FIRMWARE_WAIT_FOR_REBOOT: u8 = 3;
const MODE_FIRMWARE_WAIT_FOR_ERASE_AND_REBOOT: u8 = 4;

const SET_MODE_OK: u8 = 0;
const SET_MODE_INVALID: u8 = 1;
const SET_MODE_NO_CHANGE: u8 = 2;

enum Response {
    Message(Vec<u8>),
    Empty,
    NotSupported,
    InvalidParameter,
    None,
}

pub struct Bricklet<H> {
    pub hardware: H,
    spitfp: Spitfp,
    now_ms: u64,
    started_at_ms: u64,
    initial_data: Option<Vec<u8>>,
    mode: u8,
    reset_at_ms: u64,
    fw_version: [u8; 3],
    status_led_config: u8,
    write_firmware_pointer: usize,
    last_written: (usize, Vec<u8>),
}

impl<H: Hardware> Default for Bricklet<H> {
    fn default() -> Self {
        Self {
            hardware: H::default(),
            spitfp: Spitfp::default(),
            now_ms: 0,
            started_at_ms: 0,
            initial_data: None,
            mode: MODE_FIRMWARE,
            reset_at_ms: 0,
            fw_version: firmware::fw_version(),
            status_led_config: 3,
            write_firmware_pointer: 0,
            last_written: Default::default(),
        }
    }
}

impl<H: Hardware> Bricklet<H> {
    fn start(&mut self, mode: u8) {
        self.spitfp = Spitfp::default();
        self.mode = mode;
        self.started_at_ms = self.now_ms;
        self.status_led_config = 3;
        self.hardware.reset();

        firmware::start(&mut self.initial_data);
    }

    pub fn run_until(&mut self, end_ms: u64) {
        if self.initial_data.is_none() {
            firmware::sim_state().uid = H::UID;
            firmware::erase_eeprom();
            self.hardware.power_on();

            self.now_ms = end_ms;
            self.start(MODE_FIRMWARE);
        }

        while self.now_ms < end_ms {
            self.now_ms += 1;
            self.tick();
        }
    }

    fn tick(&mut self) {
        match self.mode {
            MODE_BOOTLOADER_WAIT_FOR_REBOOT | MODE_FIRMWARE_WAIT_FOR_REBOOT
                if self.now_ms >= self.reset_at_ms =>
            {
                self.start(MODE_FIRMWARE)
            }
            MODE_FIRMWARE_WAIT_FOR_ERASE_AND_REBOOT if self.now_ms >= self.reset_at_ms => {
                self.start(MODE_BOOTLOADER)
            }
            _ => {}
        }

        self.spitfp.tick(self.now_ms);
        self.hardware.update(self.now_ms);

        if self.mode == MODE_BOOTLOADER || self.mode == MODE_BOOTLOADER_WAIT_FOR_REBOOT {
            return;
        }

        self.send_queued_message();

        let sim = firmware::sim_state();
        let uptime_ms = (self.now_ms - self.started_at_ms) as u32;

        // The firmware can be ahead because it sleeps in some places.
        if sim.time_ms > uptime_ms {
            return;
        }

        sim.time_ms = uptime_ms;

        for _ in 0..H::TICKS_PER_MS {
            self.hardware.before_tick(self.now_ms);
            sim.send_possible = !firmware::is_message_queued() && self.spitfp.is_send_possible();

            firmware::tick();

            if sim.reset_requested {
                self.start(MODE_FIRMWARE);
                return;
            }

            self.send_queued_message();
            self.hardware.after_tick(self.now_ms);
        }
    }

    fn send_queued_message(&mut self) {
        if self.spitfp.is_send_possible() {
            if let Some(message) = firmware::take_message() {
                self.spitfp.send_message(&message, self.now_ms);
            }
        }
    }

    pub fn transfer(&mut self, mosi: &[u8], miso: &mut [u8]) {
        self.spitfp.transfer(mosi, miso);

        while let Some(message) = self.spitfp.receive() {
            self.handle_message(&message);
        }
    }

    fn handle_message(&mut self, message: &[u8]) {
        let (header, payload) = message.split_at(HEADER_LENGTH);

        let error = match self.get_response(header[5], message, payload) {
            Response::Message(response) => return self.spitfp.send_message(&response, self.now_ms),
            Response::None => return self.spitfp.send_ack(),
            Response::Empty => 0,
            Response::InvalidParameter => 1,
            Response::NotSupported => 2,
        };

        let response_expected = header[6] & (1 << 3) != 0;
        if !response_expected {
            return self.spitfp.send_ack();
        }

        let mut response = header.to_vec();
        response[4] = HEADER_LENGTH as u8;
        response[7] = error << 6;
        self.spitfp.send_message(&response, self.now_ms);
    }

    fn get_response(&mut self, fid: u8, message: &[u8], payload: &[u8]) -> Response {
        let reply = |data: &[u8]| {
            let mut response = message[..HEADER_LENGTH].to_vec();
            response.extend(data);
            response[4] = response.len() as u8;
            Response::Message(response)
        };

        match fid {
            FID_GET_SPITFP_ERROR_COUNT => {
                let count = &self.spitfp.error_count;
                let counts = [count.ack_checksum, count.message_checksum, count.frame, 0];
                reply(&counts.map(u32::to_le_bytes).concat())
            }
            FID_SET_BOOTLOADER_MODE => reply(&[self.set_mode(payload[0])]),
            FID_GET_BOOTLOADER_MODE => reply(&[self.mode]),
            FID_SET_WRITE_FIRMWARE_POINTER | FID_WRITE_FIRMWARE if self.mode != MODE_BOOTLOADER => {
                Response::NotSupported
            }
            FID_SET_WRITE_FIRMWARE_POINTER => {
                self.write_firmware_pointer =
                    u32::from_le_bytes(payload[..4].try_into().unwrap()) as usize;
                Response::Empty
            }
            FID_WRITE_FIRMWARE => {
                if self.write_firmware_pointer >= self.last_written.0 {
                    self.last_written = (
                        self.write_firmware_pointer,
                        payload[..FIRMWARE_CHUNK_SIZE].to_vec(),
                    );
                }

                reply(&[0])
            }
            FID_SET_STATUS_LED_CONFIG if payload[0] > 3 => Response::InvalidParameter,
            FID_SET_STATUS_LED_CONFIG => {
                self.status_led_config = payload[0];
                Response::Empty
            }
            FID_GET_STATUS_LED_CONFIG => reply(&[self.status_led_config]),
            FID_GET_CHIP_TEMPERATURE => reply(&25i16.to_le_bytes()),
            FID_RESET => {
                match self.mode {
                    MODE_BOOTLOADER => self.reset_later(MODE_BOOTLOADER_WAIT_FOR_REBOOT),
                    MODE_FIRMWARE => self.reset_later(MODE_FIRMWARE_WAIT_FOR_REBOOT),
                    _ => {}
                }

                Response::Empty
            }
            FID_WRITE_UID => Response::NotSupported,
            FID_READ_UID => reply(&H::UID.to_le_bytes()),
            FID_GET_IDENTITY => {
                let mut response = self.get_identity(message[..HEADER_LENGTH].to_vec());
                response[4] = response.len() as u8;
                Response::Message(response)
            }
            FID_ENUMERATE | FID_CO_MCU_ENUMERATE => {
                let mut response =
                    self.get_identity(vec![0, 0, 0, 0, 0, FID_ENUMERATE_CALLBACK, 1 << 3, 0]);
                response.push((fid == FID_CO_MCU_ENUMERATE) as u8);
                response[4] = response.len() as u8;
                Response::Message(response)
            }
            _ if self.mode != MODE_FIRMWARE => Response::NotSupported,
            _ => {
                let mut response = [0; RESPONSE_SIZE];
                response[..HEADER_LENGTH].copy_from_slice(&message[..HEADER_LENGTH]);

                match firmware::handle_message(message, &mut response) {
                    0 => Response::Message(response[..response[4] as usize].to_vec()),
                    1 => Response::Empty,
                    2 => Response::NotSupported,
                    3 => Response::InvalidParameter,
                    _ => Response::None,
                }
            }
        }
    }

    fn get_identity(&self, mut message: Vec<u8>) -> Vec<u8> {
        message[..4].copy_from_slice(&H::UID.to_le_bytes());
        message.extend(base58(H::UID));
        message.extend([0; 8]); // Connected UID
        message.push(0); // Position
        message.extend(self.hardware.hardware_version());
        message.extend(self.fw_version);
        message.extend(firmware::device_identifier().to_le_bytes());
        message
    }

    fn reset_later(&mut self, mode: u8) {
        self.mode = mode;
        self.reset_at_ms = self.now_ms + WAIT_BEFORE_RESET_MS;
    }

    fn set_mode(&mut self, mode: u8) -> u8 {
        if mode > MODE_FIRMWARE {
            return SET_MODE_INVALID;
        }

        if mode == self.mode {
            return SET_MODE_NO_CHANGE;
        }

        if mode == MODE_BOOTLOADER {
            self.last_written = Default::default();
            self.reset_later(MODE_FIRMWARE_WAIT_FOR_ERASE_AND_REBOOT);
        } else {
            // The firmware ends with its version, device identifier and CRC. The code in this part can't be replaced,
            // but it has to report the new version. Otherwise the ESP would flash it again after every start.
            if let Some(&[revision, minor, major, _]) = self
                .last_written
                .1
                .get(FIRMWARE_CHUNK_SIZE - 12..FIRMWARE_CHUNK_SIZE - 8)
            {
                self.fw_version = [major, minor, revision];
            }

            self.reset_later(MODE_BOOTLOADER_WAIT_FOR_REBOOT);
        }

        SET_MODE_OK
    }

    pub fn state(&self) -> State {
        let errors = &self.spitfp.error_count;

        let state = State::new()
            .set(
                "firmware-version",
                self.fw_version.map(|x| x.to_string()).join("."),
            )
            .set("uptime-ms", self.now_ms - self.started_at_ms)
            .set(
                "protocol-errors",
                errors.ack_checksum + errors.message_checksum + errors.frame,
            );

        self.hardware.state(state)
    }
}

fn base58(mut value: u32) -> [u8; 8] {
    const ALPHABET: &[u8; 58] = b"123456789abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ";

    let mut digits = Vec::new();
    while value > 0 {
        digits.insert(0, ALPHABET[(value % 58) as usize]);
        value /= 58;
    }

    let mut result = [0; 8];
    result[..digits.len()].copy_from_slice(&digits);
    result
}
