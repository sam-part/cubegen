use crate::Penalty;

use serde::Deserialize;
use std::time::{Duration, Instant};

/// Gives +2 instead of DNF
const INSPECTION_GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum InputMode {
    /// Press to start
    Tap,
    /// Hold for the given duration, then release to start
    Hold {
        #[serde(default = "default_solve_hold", with = "humantime_serde")]
        solve: Duration,
        #[serde(default, with = "humantime_serde")]
        inspection: Duration,
    },
}

const fn default_solve_hold() -> Duration {
    Duration::from_millis(300)
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TimerConfig {
    pub input_mode: InputMode,
    /// `None` disables inspection, written as `"0s"` in the config file.
    #[serde(with = "humantime_serde")]
    pub inspection: Option<Duration>,
    #[serde(with = "humantime_serde")]
    pub cooldown: Duration,
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self {
            input_mode: InputMode::Tap,
            inspection: None,
            cooldown: Duration::ZERO,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Idle,
    Inspecting {
        start: Instant,
    },
    Holding {
        start: Instant,
        inspection_start: Option<Instant>,
    },
    Running {
        start: Instant,
        penalty: Option<Penalty>,
    },
    Stopped {
        at: Instant,
    },
}

pub enum TimerPhase {
    Idle,
    Inspection {
        elapsed: Duration,
        limit: Duration,
        penalty: Option<Penalty>,
    },
    Running {
        elapsed: Duration,
    },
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

/// Whether the current hold has lasted long enough.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldStatus {
    NotReady,
    Ready,
}

pub struct Timer {
    config: TimerConfig,
    state: State,
}

impl Timer {
    pub fn new(mut config: TimerConfig) -> Self {
        config.inspection = config.inspection.filter(|limit| !limit.is_zero());

        Self {
            config,
            state: State::Idle,
        }
    }

    pub fn press(&mut self, at: Instant) -> Option<TimerEvent> {
        let c = &self.config;

        match self.state {
            // In hold mode, release decides whether this starts inspection or the solve
            State::Idle => match (c.input_mode, c.inspection) {
                (InputMode::Hold { .. }, _) => self.hold(at, None),
                (InputMode::Tap, Some(_)) => self.inspect(at),
                (InputMode::Tap, None) => self.start_solve(at, None),
            },
            State::Inspecting { start } => match c.input_mode {
                InputMode::Hold { .. } => self.hold(at, Some(start)),
                InputMode::Tap => self.start_solve(at, Some(start)),
            },
            State::Running { start, penalty } => self.finish(at, at - start, penalty),
            State::Holding { .. } | State::Stopped { .. } => None,
        }
    }

    pub fn release(&mut self, at: Instant) -> Option<TimerEvent> {
        let State::Holding {
            inspection_start: inspection,
            ..
        } = self.state
        else {
            return None;
        };

        // Released too early: go back to where the hold started with its original inspection start
        if self.hold_status(at) == Some(HoldStatus::NotReady) {
            self.state = inspection.map_or(State::Idle, |start| State::Inspecting { start });
            return None;
        }

        // With inspection enabled, a hold that didn't come from inspection is a hold to start it
        let for_inspection = inspection.is_none() && self.config.inspection.is_some();
        if for_inspection {
            self.inspect(at)
        } else {
            self.start_solve(at, inspection)
        }
    }

    pub fn tick(&mut self, at: Instant) -> Option<TimerEvent> {
        match self.state {
            State::Stopped { at: stopped } if at >= stopped + self.config.cooldown => {
                self.state = State::Idle;
                None
            }
            // TODO: inspecting/holding past the limit should go into a failed state here
            _ => None,
        }
    }

    #[must_use]
    pub fn is_running(&self) -> bool {
        matches!(self.state, State::Running { .. })
    }

    #[must_use]
    pub fn is_inspecting(&self) -> bool {
        matches!(
            self.state,
            State::Inspecting { .. }
                | State::Holding {
                    inspection_start: Some(_),
                    ..
                }
        )
    }

    pub fn phase(&self, now: Instant) -> TimerPhase {
        match self.state {
            State::Idle
            | State::Stopped { .. }
            | State::Holding {
                inspection_start: None,
                ..
            } => TimerPhase::Idle,

            State::Inspecting { start }
            | State::Holding {
                inspection_start: Some(start),
                ..
            } => TimerPhase::Inspection {
                elapsed: now.duration_since(start),
                limit: self
                    .config
                    .inspection
                    .expect("inspecting requires config.inspection to be set"),
                penalty: self.inspection_penalty(start, now),
            },
            State::Running { start, .. } => TimerPhase::Running {
                elapsed: now.duration_since(start),
            },
        }
    }

    pub fn cooldown_end(&self) -> Option<Instant> {
        match self.state {
            State::Stopped { at } => Some(at + self.config.cooldown),
            _ => None,
        }
    }

    fn hold(&mut self, at: Instant, inspection: Option<Instant>) -> Option<TimerEvent> {
        self.state = State::Holding {
            start: at,
            inspection_start: inspection,
        };
        None
    }

    #[must_use]
    pub fn hold_ready_at(&self) -> Option<Instant> {
        let State::Holding {
            start,
            inspection_start,
        } = self.state
        else {
            return None;
        };

        let for_inspection = inspection_start.is_none() && self.config.inspection.is_some();
        let threshold = match self.config.input_mode {
            InputMode::Hold { inspection, .. } if for_inspection => inspection,
            InputMode::Hold { solve, .. } => solve,
            InputMode::Tap => Duration::ZERO,
        };

        Some(start + threshold)
    }

    /// `None` if nothing is being held
    #[must_use]
    pub fn hold_status(&self, at: Instant) -> Option<HoldStatus> {
        self.hold_ready_at().map(|ready_at| {
            if at >= ready_at {
                HoldStatus::Ready
            } else {
                HoldStatus::NotReady
            }
        })
    }

    fn inspect(&mut self, at: Instant) -> Option<TimerEvent> {
        self.state = State::Inspecting { start: at };
        Some(TimerEvent::InspectionStarted)
    }

    fn start_solve(&mut self, at: Instant, inspection: Option<Instant>) -> Option<TimerEvent> {
        let penalty = inspection.and_then(|start| self.inspection_penalty(start, at));

        if penalty == Some(Penalty::Dnf) {
            return self.finish(at, Duration::ZERO, penalty);
        }

        self.state = State::Running { start: at, penalty };
        Some(TimerEvent::Started)
    }

    fn finish(
        &mut self,
        at: Instant,
        time: Duration,
        penalty: Option<Penalty>,
    ) -> Option<TimerEvent> {
        self.state = State::Stopped { at };
        Some(TimerEvent::Finished { time, penalty })
    }

    fn inspection_penalty(&self, start: Instant, at: Instant) -> Option<Penalty> {
        let limit = self.config.inspection?;
        let elapsed = at - start;

        if elapsed <= limit {
            None
        } else if elapsed <= limit + INSPECTION_GRACE {
            Some(Penalty::Plus2)
        } else {
            Some(Penalty::Dnf)
        }
    }
}
