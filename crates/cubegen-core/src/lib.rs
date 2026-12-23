//! Puzzle model, scrambles, timer, and statistics for cubegen.

mod stats;
mod timer;

pub use stats::Penalty;
pub use timer::{InputMode, Timer, TimerConfig, TimerEvent, TimerPhase};
