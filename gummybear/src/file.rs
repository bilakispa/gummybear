use std::{
    env::current_exe,
    fs::{self, File},
    io::{Error, Read},
    path::{Path, PathBuf},
};

pub fn load_file<P: AsRef<Path>>(path: P) -> Result<Vec<u8>, Error> {
    let mut f = File::open(&path)?;
    let metadata = fs::metadata(&path)?;
    let mut buffer: Vec<u8> = vec![0; metadata.len() as usize];
    f.read_exact(&mut buffer)?;

    Ok(buffer)
}

pub fn save_file<P: AsRef<Path>>(path: P, data: &[u8]) -> Result<(), Error> {
    fs::write(path, data)
}

pub fn executable_directory() -> PathBuf {
    current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}
