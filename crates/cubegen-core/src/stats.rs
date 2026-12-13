use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Penalty {
    Plus2,
    Dnf,
}

pub enum SolveResult {
    Time(Duration),
    Dnf,
}
