use std::time::Duration;

use cubegen_core::{HoldStatus, Penalty, TimerPhase, truncate_result};
use ratatui::{Frame, layout::Constraint, style::Style};
use serde::Deserialize;
use tui_big_text::{BigText, PixelSize};

use super::theme::TimerTheme;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct TimerDisplayConfig {
    pub inspection_direction: InspectionDirection,
    pub decimals: Decimals,
}

/// Whether the inspection timer counts up or down
#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InspectionDirection {
    Up,
    #[default]
    Down,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Decimals {
    pub inspection: u8,
    pub running: u8,
}

impl Default for Decimals {
    fn default() -> Self {
        Self {
            inspection: 0,
            running: 1,
        }
    }
}

pub fn draw(
    frame: &mut Frame,
    phase: TimerPhase,
    hold: Option<HoldStatus>,
    last_time: Option<Duration>,
    config: &TimerDisplayConfig,
    theme: &TimerTheme,
) {
    let style = timer_style(&phase, hold, theme);
    let text = timer_text(phase, last_time, config);
    let text = BigText::builder()
        .pixel_size(PixelSize::Full)
        .style(style)
        .centered()
        .lines(vec![text.into()])
        .build();

    let area = frame.area().centered_vertically(Constraint::Length(8));
    frame.render_widget(text, area);
}

fn timer_text(
    phase: TimerPhase,
    last_time: Option<Duration>,
    config: &TimerDisplayConfig,
) -> String {
    let decimals = &config.decimals;

    match phase {
        TimerPhase::Idle => format_result(last_time.unwrap_or_default()),
        TimerPhase::Inspection {
            elapsed,
            limit,
            penalty,
        } => match penalty {
            Some(Penalty::Plus2) => "+2".to_string(),
            Some(Penalty::Dnf) => "DNF".to_string(),
            None => {
                let time = match config.inspection_direction {
                    InspectionDirection::Up => elapsed,
                    InspectionDirection::Down => limit.saturating_sub(elapsed),
                };
                format_time(time, decimals.inspection)
            }
        },
        TimerPhase::Running { elapsed } => format_time(elapsed, decimals.running),
    }
}

fn format_result(time: Duration) -> String {
    let time = truncate_result(time);
    let decimals = if time.as_secs() < 600 { 2 } else { 0 };
    format_time(time, decimals)
}

fn format_time(time: Duration, decimals: u8) -> String {
    let total = time.as_secs();
    let (hours, minutes, seconds) = (total / 3600, total / 60 % 60, total % 60);
    let mut text = if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else if minutes > 0 {
        format!("{minutes}:{seconds:02}")
    } else {
        seconds.to_string()
    };

    // integer division truncates
    let decimals = decimals.min(9);
    if decimals > 0 {
        let fraction = time.subsec_nanos() / 10u32.pow(9 - u32::from(decimals));
        text += &format!(".{fraction:0width$}", width = usize::from(decimals));
    }
    text
}

fn timer_style(phase: &TimerPhase, hold: Option<HoldStatus>, theme: &TimerTheme) -> Style {
    let color = match hold {
        Some(HoldStatus::NotReady) => theme.not_ready,
        Some(HoldStatus::Ready) => theme.ready,
        None => match phase {
            TimerPhase::Idle => theme.idle,
            TimerPhase::Running { .. } => theme.running,
            TimerPhase::Inspection { penalty, .. } => match penalty {
                None => theme.inspection,
                Some(Penalty::Plus2) => theme.plus2,
                Some(Penalty::Dnf) => theme.dnf,
            },
        },
    };
    Style::default().fg(color)
}
