use rfd::FileDialog;
use std::path::{Path, PathBuf};

use crate::file::executable_directory;

pub fn pick_rom(last_rom_dir: Option<&Path>) -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Game Boy ROM", &["gb", "gbc"])
        .set_directory(rom_directory(last_rom_dir))
        .pick_file()
}

pub fn pick_bios(args_bios_path: &Option<PathBuf>) -> Option<PathBuf> {
    FileDialog::new()
        .add_filter("Boot ROM", &["bin"])
        .set_directory(bios_directory(args_bios_path))
        .pick_file()
}

fn rom_directory(last_rom_dir: Option<&Path>) -> PathBuf {
    if let Some(rom_dir) = last_rom_dir {
        if rom_dir.is_dir() {
            return rom_dir.to_path_buf();
        }
    }

    executable_directory()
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
