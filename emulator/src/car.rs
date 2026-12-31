//! The car as load for the energy meter.

use esp_part::prelude::*;

pub const DISCONNECTED: u32 = u32::MAX;

pub struct Car {
    pub phases: u8,
    pub current_ma: u32,
}

impl Default for Car {
    fn default() -> Self {
        Self {
            phases: 3,
            current_ma: 32_000,
        }
    }
}

impl Car {
    /// `phases` are the phases that are connected by the contactor, `duty_cycle` is in 0.1 %.
    pub fn currents(&self, phases: u8, duty_cycle: u16) -> [f32; 3] {
        let current = allowed_current(duty_cycle).min(self.current_ma as f32 / 1000.0);

        std::array::from_fn(|i| {
            if i < phases.min(self.phases) as usize {
                current
            } else {
                0.0
            }
        })
    }

    pub fn input(&mut self, name: &str, value: f64) {
        match name {
            "car-phases" => self.phases = value.clamp(1.0, 3.0) as u8,
            "car-current" => self.current_ma = value as u32,
            _ => {}
        }
    }

    pub fn state(&self, state: State) -> State {
        state
            .set("car-phases", self.phases)
            .set("car-current", self.current_ma)
    }
}

/// Current in A for a duty cycle in 0.1 %, see IEC 61851-1 table A.8.
fn allowed_current(duty_cycle: u16) -> f32 {
    match duty_cycle {
        80..=99 => 6.0,
        100..=850 => duty_cycle as f32 * 0.06,
        851..=960 => (duty_cycle as f32 - 640.0) * 0.25,
        961..=970 => 80.0,
        _ => 0.0,
    }
}
