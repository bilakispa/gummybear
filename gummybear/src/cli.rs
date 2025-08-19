use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "gummybear",
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS"),
    about = "A GameBoy emulator written in Rust"
)]
pub struct Args {
    #[arg(short, long, value_name = "FILE")]
    pub rom: PathBuf,

    #[arg(short, long, value_name = "FILE")]
    pub bios: PathBuf,

    #[arg(short, long, default_value = "4", value_name = "SCALE")]
    pub scale: u32,
}

impl Args {
    pub fn parse() -> Self {
        Parser::parse()
    }
}
