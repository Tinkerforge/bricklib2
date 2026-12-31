//! Runs the firmware of a Bricklet as virtual part of <https://github.com/espressif/esp-emulator>.

mod bricklet;
pub mod car;
mod firmware;
pub mod i2c;
pub mod meter;
pub mod pcf85263;
mod spitfp;
pub mod wem;

use bricklet::Bricklet;
pub use esp_part;
use esp_part::prelude::*;

/// Everything that is connected to the microcontroller of the Bricklet.
pub trait Hardware: Default {
    const NAME: &'static str;
    const UID: u32;
    const TICKS_PER_MS: usize = 1;

    /// The variant is `addr` in the board file, for Bricklets with different hardware versions. 0 is the default.
    fn set_variant(&mut self, _variant: u32) {}

    fn hardware_version(&self) -> [u8; 3] {
        [1, 0, 0]
    }

    fn power_on(&mut self) {}

    /// Called before the firmware starts, also after a reset of the Bricklet.
    fn reset(&mut self) {}

    /// Called every ms, even if the firmware does not run.
    fn update(&mut self, _now_ms: u64) {}

    fn before_tick(&mut self, _now_ms: u64) {}

    fn after_tick(&mut self, _now_ms: u64) {}

    fn input(&mut self, input: &str);

    fn state(&self, state: State) -> State;
}

#[derive(Default)]
struct Pins {
    clk: u32,
    mosi: u32,
    miso: u32,
    chip_select: u32,
    chip_select_active_high: bool,
    low: u64,
    high: u64,
}

/// The chip selects of the Bricklets come from a demultiplexer. A Bricklet is selected if all inputs of the
/// demultiplexer that are wired to LOW pins are low and all that are wired to HIGH pins are high.
///
/// The emulator needs one chip select pin per part, that is not at its active level if another part is selected.
/// This is the one that is wired to CS_LOW or CS_HIGH.
#[derive(Default)]
pub struct VirtualBricklet<H: Hardware> {
    pins: Pins,
    levels: u64,
    last_poll_ns: u64,
    elapsed_ns: u64,
    bricklet: Bricklet<H>,
}

impl<H: Hardware> VirtualBricklet<H> {
    fn is_selected(&self) -> bool {
        self.levels & (self.pins.low | self.pins.high) == self.pins.high
    }
}

impl<H: Hardware> Device for VirtualBricklet<H> {
    const NAME: &'static str = H::NAME;
    const ON_BUS: bool = true;

    fn configure(&mut self, config: &PartConfig) {
        self.bricklet.hardware.set_variant(config.addr);

        for (name, &pin) in &config.pins {
            match name.as_str() {
                "CLK" => self.pins.clk = pin,
                "MOSI" => self.pins.mosi = pin,
                "MISO" => self.pins.miso = pin,
                "CS_LOW" | "CS_HIGH" => {
                    self.pins.chip_select = pin;
                    self.pins.chip_select_active_high = name == "CS_HIGH";
                }
                _ => {}
            }

            if name == "CS_LOW" || name.starts_with("LOW") {
                self.pins.low |= 1 << pin;
            } else if name == "CS_HIGH" || name.starts_with("HIGH") {
                self.pins.high |= 1 << pin;
            }
        }
    }

    fn claims(&self) -> Vec<Claim> {
        vec![
            Claim {
                what: Some(claim::What::Spi(SpiClaim {
                    cs_pin: Some(self.pins.chip_select),
                    cs_active_high: Some(self.pins.chip_select_active_high),
                    clk_pin: Some(self.pins.clk),
                    mosi_pin: Some(self.pins.mosi),
                    miso_pin: Some(self.pins.miso),
                    ..Default::default()
                })),
            },
            watches(self.pins.low | self.pins.high),
        ]
    }

    fn on_pins(&mut self, levels: u64, _now_ns: u64) {
        self.levels = levels;
    }

    fn poll(&mut self, now_ns: u64) -> Option<EmulatorMessage> {
        // The time starts at 0 again if the ESP resets, but the Bricklet continues to run.
        self.elapsed_ns += now_ns.checked_sub(self.last_poll_ns).unwrap_or(now_ns);
        self.last_poll_ns = now_ns;
        self.bricklet.run_until(self.elapsed_ns / 1_000_000);

        None
    }

    fn on_bus(&mut self, request: &BusRequest) -> Option<BusReply> {
        let Some(bus_request::Op::Spi(transfer)) = &request.op else {
            return None;
        };

        let mut data = vec![0; transfer.rx_len as usize];

        if self.is_selected() {
            self.bricklet.transfer(&transfer.tx, &mut data);
        }

        if data.is_empty() {
            return None;
        }

        Some(BusReply {
            correlation_id: request.correlation_id,
            ack: true,
            op: BusOp::Spi as i32,
            data: data.into(),
            ..Default::default()
        })
    }

    fn on_input(&mut self, name: &str) {
        self.bricklet.hardware.input(name);
    }

    fn state(&self) -> Option<State> {
        Some(self.bricklet.state())
    }
}

/// Exports the part of a Bricklet with the given `Hardware`.
#[macro_export]
macro_rules! export_bricklet {
    ($hardware:ty) => {
        type Part = $crate::VirtualBricklet<$hardware>;
        $crate::esp_part::export_part!(Part, buffer = 2048);
    };
}
