mod file;
mod sdl;

use std::env;

use gummybear_core::Core;

fn main() {
    env_logger::init();

    let args = env::args().collect::<Vec<String>>();

    if args.len() != 3 {
        eprintln!("Usage: {} <boot_rom_path> <cartridge_rom_path>", args[0]);
        std::process::exit(1);
    }

    let boot_rom = file::load_file(&args[1]);
    let cartridge_rom = file::load_file(&args[2]);

    let mut core = Core::new();

    core.load_boot_rom(boot_rom);
    core.load_cartridge(cartridge_rom);

    sdl::render(&mut core);
}
