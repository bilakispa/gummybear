use std::{
    fs::{self, File},
    io::{Error, Read},
    path::Path,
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
