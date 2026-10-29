use rfd::FileDialog;
use std::path::PathBuf;

use crate::file::executable_directory;

pub fn pick_rom() -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Game Boy ROM", &["gb", "gbc"])
        .set_directory(executable_directory())
        .pick_file()
}

pub fn pick_bios(args_bios_path: &Option<PathBuf>) -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Boot ROM", &["bin"])
        .set_directory(bios_directory(args_bios_path))
        .pick_file()
}

fn bios_directory(args_bios_path: &Option<PathBuf>) -> PathBuf {
    if let Some(path) = args_bios_path {
        if let Some(parent) = path.parent() {
            if parent.is_dir() {
                return parent.to_path_buf();
            }
        }
    }

    let exe_dir = executable_directory();

    let bios_dir = exe_dir.join("bios");
    if bios_dir.is_dir() {
        return bios_dir;
    }

    exe_dir
}
