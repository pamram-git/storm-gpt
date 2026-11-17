//! Simulated time: integer ticks of 10 ms, never accumulated floating-point seconds.

pub const TICK_MS: u64 = 10;
pub const TICK_S: f64 = TICK_MS as f64 / 1000.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Tick(pub u64);

impl Tick {
    pub fn seconds(self) -> f64 { self.0 as f64 * TICK_S }
    /// True every `period_ticks` ticks (multi-rate schedules).
    pub fn every(self, period_ticks: u64) -> bool { self.0.is_multiple_of(period_ticks) }
}
