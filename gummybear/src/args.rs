mod audio_args;
mod display_args;

use clap::Parser;
use std::path::PathBuf;

pub use audio_args::AudioArgs;
pub use display_args::{DisplayArgs, PaletteType};

#[derive(Parser, Debug)]
#[command(
    name = "gummybear",
    version = env!("CARGO_PKG_VERSION"),
    author = env!("CARGO_PKG_AUTHORS"),
    about = "A sweet GameBoy emulator"
)]
pub struct Args {
    #[arg(short, long, value_name = "FILE")]
    pub bios: Option<PathBuf>,

    #[arg(short, long, value_name = "FILE")]
    pub rom: Option<PathBuf>,

    #[command(flatten)]
    pub audio: AudioArgs,

    #[command(flatten)]
    pub display: DisplayArgs,

    #[arg(long, default_value = "false", requires = "rom")]
    pub no_ui: bool,
}

impl Args {
    pub fn parse() -> Self {
        Parser::parse()
    }
}
