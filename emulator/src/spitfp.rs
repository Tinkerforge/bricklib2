//! Slave side of the protocol between Brick and Bricklet, see bootloader_spitfp.c in brickletboot_xmc.

use std::collections::VecDeque;

const OVERHEAD: usize = 3;
const MIN_MESSAGE_LENGTH: usize = 8 + OVERHEAD;
const MAX_MESSAGE_LENGTH: usize = 80 + OVERHEAD;
const TIMEOUT_MS: u64 = 5;

const PEARSON_PERMUTATION: [u8; 256] = [
    1, 87, 49, 12, 176, 178, 102, 166, 121, 193, 6, 84, 249, 230, 44, 163, 14, 197, 213, 181, 161,
    85, 218, 80, 64, 239, 24, 226, 236, 142, 38, 200, 110, 177, 104, 103, 141, 253, 255, 50, 77,
    101, 81, 18, 45, 96, 31, 222, 25, 107, 190, 70, 86, 237, 240, 34, 72, 242, 20, 214, 244, 227,
    149, 235, 97, 234, 57, 22, 60, 250, 82, 175, 208, 5, 127, 199, 111, 62, 135, 248, 174, 169,
    211, 58, 66, 154, 106, 195, 245, 171, 17, 187, 182, 179, 0, 243, 132, 56, 148, 75, 128, 133,
    158, 100, 130, 126, 91, 13, 153, 246, 216, 219, 119, 68, 223, 78, 83, 88, 201, 99, 122, 11, 92,
    32, 136, 114, 52, 10, 138, 30, 48, 183, 156, 35, 61, 26, 143, 74, 251, 94, 129, 162, 63, 152,
    170, 7, 115, 167, 241, 206, 3, 150, 55, 59, 151, 220, 90, 53, 23, 131, 125, 173, 15, 238, 79,
    95, 89, 16, 105, 137, 225, 224, 217, 160, 37, 123, 118, 73, 2, 157, 46, 116, 9, 145, 134, 228,
    207, 212, 202, 215, 69, 229, 27, 188, 67, 124, 168, 252, 42, 4, 29, 108, 21, 247, 19, 205, 39,
    203, 233, 40, 186, 147, 198, 192, 155, 33, 164, 191, 98, 204, 165, 180, 117, 76, 140, 36, 210,
    172, 41, 54, 159, 8, 185, 232, 113, 196, 231, 47, 146, 120, 51, 65, 28, 144, 254, 221, 93, 189,
    194, 139, 112, 43, 71, 109, 184, 209,
];

fn checksum(data: &[u8]) -> u8 {
    data.iter().fold(0, |checksum, byte| {
        PEARSON_PERMUTATION[(checksum ^ byte) as usize]
    })
}

#[derive(Default)]
pub struct ErrorCount {
    pub ack_checksum: u32,
    pub message_checksum: u32,
    pub frame: u32,
}

#[derive(Default)]
pub struct Spitfp {
    rx: Vec<u8>,
    tx: VecDeque<u8>,
    sequence_number: u8,
    last_sequence_number_seen: u8,
    unacknowledged: Option<Vec<u8>>,
    last_send_ms: u64,
    pub error_count: ErrorCount,
}

impl Spitfp {
    pub fn is_send_possible(&self) -> bool {
        self.unacknowledged.is_none() && self.tx.is_empty()
    }

    fn send_frame(&mut self, sequence_number: u8, message: &[u8]) {
        let mut frame = vec![
            (message.len() + OVERHEAD) as u8,
            sequence_number | (self.last_sequence_number_seen << 4),
        ];
        frame.extend(message);
        frame.push(checksum(&frame));
        self.tx.extend(frame);
    }

    pub fn send_ack(&mut self) {
        self.send_frame(0, &[]);
    }

    pub fn send_message(&mut self, message: &[u8], now_ms: u64) {
        self.sequence_number = if self.sequence_number >= 15 {
            2
        } else {
            self.sequence_number + 1
        };
        self.send_frame(self.sequence_number, message);
        self.unacknowledged = Some(message.to_vec());
        self.last_send_ms = now_ms;
    }

    pub fn tick(&mut self, now_ms: u64) {
        if !self.tx.is_empty() || now_ms < self.last_send_ms + TIMEOUT_MS {
            return;
        }

        if let Some(message) = self.unacknowledged.take() {
            self.send_frame(self.sequence_number, &message);
            self.unacknowledged = Some(message);
            self.last_send_ms = now_ms;
        }
    }

    pub fn transfer(&mut self, mosi: &[u8], miso: &mut [u8]) {
        for byte in miso {
            *byte = self.tx.pop_front().unwrap_or(0);
        }

        self.rx.extend(mosi);
    }

    /// Returns the next message that has to be handled.
    pub fn receive(&mut self) -> Option<Vec<u8>> {
        loop {
            let start = self
                .rx
                .iter()
                .position(|byte| *byte != 0)
                .unwrap_or(self.rx.len());
            self.rx.drain(..start);

            let length = *self.rx.first()? as usize;

            if length != OVERHEAD && !(MIN_MESSAGE_LENGTH..=MAX_MESSAGE_LENGTH).contains(&length) {
                self.error_count.frame += 1;
                self.rx.clear();
                return None;
            }

            if self.rx.len() < length {
                return None;
            }

            let frame: Vec<u8> = self.rx.drain(..length).collect();

            if checksum(&frame[..length - 1]) != frame[length - 1] {
                if length == OVERHEAD {
                    self.error_count.ack_checksum += 1;
                } else {
                    self.error_count.message_checksum += 1;
                }

                self.rx.clear();
                return None;
            }

            if frame[1] >> 4 == self.sequence_number && self.tx.is_empty() {
                self.unacknowledged = None;
            }

            if length == OVERHEAD {
                continue;
            }

            // The master sends the message again if it can't be handled now.
            if !self.is_send_possible() {
                continue;
            }

            // Sequence number 1 is only used for the first message after a reset of the master.
            let sequence_number = frame[1] & 0x0F;
            if sequence_number == self.last_sequence_number_seen && sequence_number != 1 {
                self.send_ack();
                continue;
            }

            self.last_sequence_number_seen = sequence_number;
            return Some(frame[2..length - 1].to_vec());
        }
    }
}
