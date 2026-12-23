use std::time::Duration;

use cubegen_core::{HoldStatus, Penalty, TimerPhase};
use ratatui::{
    Frame,
    layout::Constraint,
    style::{Color, Style},
};
use serde::Deserialize;
use tui_big_text::{BigText, PixelSize};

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
    pub finished: u8,
}

impl Default for Decimals {
    fn default() -> Self {
        Self {
            inspection: 0,
            running: 1,
            finished: 2,
        }
    }
}

pub fn draw(
    frame: &mut Frame,
    phase: TimerPhase,
    hold: Option<HoldStatus>,
    last_time: Option<Duration>,
    config: &TimerDisplayConfig,
) {
    let style = timer_style(&phase, hold);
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
        TimerPhase::Idle => format_time(last_time.unwrap_or_default(), decimals.finished),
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

fn format_time(time: Duration, decimals: u8) -> String {
    format!("{:.*}", usize::from(decimals), time.as_secs_f64())
}

fn timer_style(phase: &TimerPhase, hold: Option<HoldStatus>) -> Style {
    let color = match hold {
        Some(HoldStatus::NotReady) => Color::Red,
        Some(HoldStatus::Ready) => Color::Green,
        None => match phase {
            TimerPhase::Idle | TimerPhase::Running { .. } => Color::Reset,
            TimerPhase::Inspection { penalty, .. } => match penalty {
                None => Color::Yellow,
                Some(Penalty::Plus2) => Color::LightRed,
                Some(Penalty::Dnf) => Color::Red,
            },
        },
    };
    Style::default().fg(color)
}
