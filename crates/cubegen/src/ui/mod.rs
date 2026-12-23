mod timer;

use std::time::Instant;

use ratatui::Frame;

use crate::app::App;
use timer::TimerDisplayConfig;

#[derive(Default)]
pub struct DisplayConfig {
    pub timer: TimerDisplayConfig,
}

pub fn draw(frame: &mut Frame, app: &App, now: Instant) {
    timer::draw(frame, app.display_time(now), &app.display().timer);
}
