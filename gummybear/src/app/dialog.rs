use rfd::FileDialog;
use std::path::PathBuf;

pub fn pick_rom() -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Game Boy ROM", &["gb", "gbc"])
        .pick_file()
}
