#[derive(Debug, PartialEq, Eq)]
pub enum AppState {
    Idle,
    Running,
    Paused,
}

impl AppState {
    pub fn label(&self) -> &'static str {
        match self {
            AppState::Idle => "Idle",
            AppState::Running => "Running",
            AppState::Paused => "Paused",
        }
    }
}
