use std::time::Duration;

use cubegen_core::{InputMode, Timer, TimerConfig};

pub struct App {
    timer: Timer,
}

impl App {
    pub fn new() -> App {
        App {
            timer: Timer::new(TimerConfig {
                input: InputMode::Tap,
                inspection: None,
                cooldown: Duration::ZERO,
            }),
        }
    }
}
