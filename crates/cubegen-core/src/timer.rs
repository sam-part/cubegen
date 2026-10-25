use crate::Penalty;

use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMode {
    /// Press to start, for terminals without key release events.
    Tap,
    /// Hold for the given duration, then release to start the solve or inspection.
    Hold {
        solve: Duration,
        inspection: Duration,
    },
}

pub struct TimerConfig {
    pub input: InputMode,
    pub inspection: Option<Duration>,
    pub cooldown: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimerEvent {
    InspectionStarted,
    Started,
    Finished {
        time: Duration,
        penalty: Option<Penalty>,
    },
}

pub struct Timer {
    config: TimerConfig,
}

impl Timer {
    pub fn new(config: TimerConfig) -> Self {
        Self { config }
    }
}
