//! Time control (lot P1.4): pause, compression levels and real-time regulation.
//!
//! This is the only place that relates simulated time to wall time, and it never reads
//! the wall clock itself: the caller (application or CLI) passes the elapsed wall time.
//! The simulation proper only ever sees integer ticks.

use crate::time::TICK_S;

/// Compression levels validated by P (17/11/2026): ×1, ×2, ×5, ×15, ×30, ×60, then maximum.
pub const LEVELS: [Level; 7] = [Level::X(1), Level::X(2), Level::X(5), Level::X(15), Level::X(30), Level::X(60), Level::Max];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level { X(u32), Max }

/// Pause, level and regulation state.
#[derive(Clone, Debug)]
pub struct TimeControl {
    pub paused: bool,
    level: usize,
    /// Simulated seconds owed but not yet computed (fractional ticks carried over).
    owed: f64,
    /// Consecutive frames where the machine could not keep up.
    lagging: u32,
    /// Set when the level was lowered automatically; cleared by the caller after display.
    pub downgraded: bool,
}

impl Default for TimeControl {
    fn default() -> Self { TimeControl { paused: false, level: 0, owed: 0.0, lagging: 0, downgraded: false } }
}

impl TimeControl {
    pub fn level(&self) -> Level { LEVELS[self.level] }
    pub fn faster(&mut self) { if self.level + 1 < LEVELS.len() { self.level += 1; self.owed = 0.0; } }
    pub fn slower(&mut self) { if self.level > 0 { self.level -= 1; self.owed = 0.0; } }
    pub fn set_level(&mut self, i: usize) { self.level = i.min(LEVELS.len() - 1); self.owed = 0.0; }

    /// Ticks to compute for a frame of `wall_dt` seconds; `max_ticks` caps the work per frame
    /// (for `Max`, the caller simply runs as many ticks as its frame budget allows).
    pub fn ticks_for_frame(&mut self, wall_dt: f64, max_ticks: u64) -> u64 {
        if self.paused || wall_dt <= 0.0 { return 0; }
        let x = match self.level() { Level::X(x) => x as f64, Level::Max => return max_ticks };
        self.owed += wall_dt * x;
        let due = (self.owed / TICK_S) as u64;
        let n = due.min(max_ticks);
        self.owed -= n as f64 * TICK_S;
        n
    }

    /// Report how the last frame went. If the machine falls behind for `patience` frames in a
    /// row, the level is lowered one step and `downgraded` is set (E6 §2: reduce compression
    /// rather than slowing down irregularly).
    pub fn report_frame(&mut self, behind: bool, patience: u32) {
        if behind { self.lagging += 1 } else { self.lagging = 0 }
        if self.lagging >= patience && self.level > 0 {
            self.level -= 1;
            self.owed = 0.0;
            self.lagging = 0;
            self.downgraded = true;
        }
        // Debt from a lagging period is not carried over: time jumps are worse than a slower pace.
        if behind { self.owed = self.owed.min(TICK_S * 100.0); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x60_gives_six_seconds_per_tenth() {
        let mut t = TimeControl::default();
        t.set_level(5);
        assert_eq!(t.level(), Level::X(60));
        assert_eq!(t.ticks_for_frame(0.1, u64::MAX), 600);
    }

    #[test]
    fn fractions_are_carried_over_and_pause_stops() {
        let mut t = TimeControl::default(); // ×1
        let n: u64 = (0..10).map(|_| t.ticks_for_frame(0.0016, u64::MAX)).sum();
        assert_eq!(n, 1); // 16 ms of wall time at ×1 = one 10 ms tick, remainder carried
        t.paused = true;
        assert_eq!(t.ticks_for_frame(1.0, u64::MAX), 0);
    }

    #[test]
    fn lagging_lowers_the_level() {
        let mut t = TimeControl::default();
        t.set_level(6);
        for _ in 0..3 { t.report_frame(true, 3); }
        assert_eq!(t.level(), Level::X(60));
        assert!(t.downgraded);
    }
}
