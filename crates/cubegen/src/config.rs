use crate::ui::DisplayConfig;
use cubegen_core::TimerConfig;

#[derive(Default)]
pub struct Config {
    pub timer: TimerConfig,
    pub display: DisplayConfig,
}
