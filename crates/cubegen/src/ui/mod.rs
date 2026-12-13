mod timer;

use std::time::Instant;

use ratatui::Frame;

use crate::app::App;

pub fn draw(frame: &mut Frame, app: &App, now: Instant) {
    timer::draw(frame, app.display_time(now));
}
