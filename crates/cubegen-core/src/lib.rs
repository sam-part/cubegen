//! Puzzle model, scrambles, timer, and statistics for cubegen.

mod stats;
mod timer;

pub use stats::{Penalty, truncate_result};
pub use timer::{HoldStatus, InputMode, Timer, TimerConfig, TimerEvent, TimerPhase};
