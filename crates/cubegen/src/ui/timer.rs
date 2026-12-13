use std::time::Duration;

use ratatui::{Frame, layout::Constraint};
use tui_big_text::{BigText, PixelSize};

pub fn draw(frame: &mut Frame, time: Duration) {
    let text = format!("{:.2}", time.as_secs_f64());
    let text = BigText::builder()
        .pixel_size(PixelSize::Full)
        .centered()
        .lines(vec![text.into()])
        .build();

    let area = frame.area().centered_vertically(Constraint::Length(8));
    frame.render_widget(text, area);
}
