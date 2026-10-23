use std::path::PathBuf;

use crate::app::settings::Settings;

pub enum AppAction {
    Quit,
    LoadRom(PathBuf),
    Pause,
    Resume,
    Reset,
    Stop,
    OpenSettingsModal,
    CloseSettingsModal,
    SaveSettings(Settings),
}
