use ratatui::style::Color;
use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Theme {
    pub timer: TimerTheme,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TimerTheme {
    pub idle: Color,
    pub running: Color,
    pub inspection: Color,
    pub not_ready: Color,
    pub ready: Color,
    pub plus2: Color,
    pub dnf: Color,
}

impl Default for TimerTheme {
    fn default() -> Self {
        Self {
            idle: Color::Reset,
            running: Color::Reset,
            inspection: Color::Yellow,
            not_ready: Color::Red,
            ready: Color::Green,
            plus2: Color::LightRed,
            dnf: Color::Red,
        }
    }
}
