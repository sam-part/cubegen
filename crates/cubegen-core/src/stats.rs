use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Penalty {
    None,
    Plus2,
    Dnf,
}

pub enum SolveResult {
    Time(Duration),
    Dnf,
}
