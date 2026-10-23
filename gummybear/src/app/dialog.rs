use rfd::FileDialog;
use std::{env::current_exe, path::PathBuf};

pub fn pick_rom() -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Game Boy ROM", &["gb", "gbc"])
        .set_directory(exe_directory())
        .pick_file()
}

pub fn pick_bios(args_bios_path: &Option<PathBuf>) -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Boot ROM", &["bin"])
        .set_directory(bios_directory(args_bios_path))
        .pick_file()
}

fn exe_directory() -> PathBuf {
    current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn bios_directory(args_bios_path: &Option<PathBuf>) -> PathBuf {
    if let Some(path) = args_bios_path {
        if let Some(parent) = path.parent() {
            if parent.is_dir() {
                return parent.to_path_buf();
            }
        }
    }

    let exe_dir = exe_directory();

    let bios_dir = exe_dir.join("bios");
    if bios_dir.is_dir() {
        return bios_dir;
    }

    exe_dir
}
