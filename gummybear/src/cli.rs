use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "gummybear",
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS"),
    about = "A Game Boy emulator written in Rust"
)]
pub struct Args {
    #[arg(short, long, value_name = "FILE")]
    pub rom: PathBuf,

    #[arg(short, long, value_name = "FILE")]
    pub bios: PathBuf,
}

impl Args {
    pub fn parse() -> Self {
        Parser::parse()
    }
}
