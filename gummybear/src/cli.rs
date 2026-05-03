use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "gummybear",
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS"),
    about = "A sweet GameBoy emulator"
)]
pub struct Args {
    #[arg(short, long, value_name = "FILE")]
    pub rom: PathBuf,

    #[arg(short, long, value_name = "FILE")]
    pub bios: PathBuf,

    #[arg(short, long, default_value = "4", value_name = "SCALE")]
    pub scale: u32,

    #[arg(short, long, default_value = "false")]
    pub mute: bool,
}

impl Args {
    pub fn parse() -> Self {
        Parser::parse()
    }
}
