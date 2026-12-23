use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Penalty {
    Plus2,
    Dnf,
}

/// matches WCA regulation 9f
pub fn truncate_result(time: Duration) -> Duration {
    if time < Duration::from_secs(600) {
        Duration::new(
            time.as_secs(),
            time.subsec_nanos() / 10_000_000 * 10_000_000,
        )
    } else {
        Duration::from_secs(time.as_secs())
    }
}

pub enum SolveResult {
    Time(Duration),
    Dnf,
}
