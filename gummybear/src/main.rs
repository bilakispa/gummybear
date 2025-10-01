mod cli;
mod display;
mod file;
mod input;

use cli::Args;
use log::error;

use gummybear_core::Core;

use display::Display;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let args = Args::parse();

    let boot_rom = file::load_file(&args.bios).map_err(|e| {
        error!("Failed to load BIOS '{}': {}", args.bios.display(), e);
        e
    })?;

    let cartridge_rom = file::load_file(&args.rom).map_err(|e| {
        error!("Failed to load ROM '{}': {}", args.rom.display(), e);
        e
    })?;

    let mut core = Core::new();

    core.load_boot_rom(boot_rom);
    core.load_cartridge(cartridge_rom);

    let mut display = Display::new(args.scale)?;
    display.run(&mut core)?;

    Ok(())
}
