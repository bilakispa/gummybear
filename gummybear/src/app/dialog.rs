use rfd::FileDialog;
use std::{env::current_exe, path::PathBuf};

pub fn pick_rom() -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Game Boy ROM", &["gb", "gbc"])
        .set_directory(exe_directory())
        .pick_file()
}

fn exe_directory() -> PathBuf {
    current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}
