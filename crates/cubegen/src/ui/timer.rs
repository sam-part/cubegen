use std::time::Duration;

use ratatui::{Frame, layout::Constraint};
use tui_big_text::{BigText, PixelSize};

pub struct TimerDisplayConfig {
    pub decimals: u8,
}

impl Default for TimerDisplayConfig {
    fn default() -> Self {
        Self { decimals: 2 }
    }
}

pub fn draw(frame: &mut Frame, time: Duration, config: &TimerDisplayConfig) {
    let text = format!("{:.*}", usize::from(config.decimals), time.as_secs_f64());
    let text = BigText::builder()
        .pixel_size(PixelSize::Full)
        .centered()
        .lines(vec![text.into()])
        .build();

    let area = frame.area().centered_vertically(Constraint::Length(8));
    frame.render_widget(text, area);
}
