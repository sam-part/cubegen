mod theme;
mod timer;

use std::time::Instant;

use ratatui::Frame;
use serde::Deserialize;

use crate::app::App;
pub use theme::Theme;
use timer::TimerDisplayConfig;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DisplayConfig {
    pub timer: TimerDisplayConfig,
}

pub fn draw(frame: &mut Frame, app: &App, now: Instant) {
    timer::draw(
        frame,
        app.timer_phase(now),
        app.hold_status(now),
        app.last_time(),
        &app.display().timer,
        &app.theme().timer,
    );
}
