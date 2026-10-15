use std::path::PathBuf;

pub enum AppAction {
    Quit,
    LoadRom(PathBuf),
    Pause,
    Resume,
    Reset,
    Stop,
}
