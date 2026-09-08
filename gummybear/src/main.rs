mod args;
mod audio;
mod display;
mod file;
mod input;

use args::Args;
use log::{debug, error};
use std::time::Duration;

use audio::Audio;
use display::Display;
use gummybear_core::Core;
use input::Input;

pub enum AppAction {
    Quit,
}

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

    let mut core = Core::default();

    core.load_boot_rom(boot_rom);
    core.load_cartridge(cartridge_rom);

    let sdl_context = sdl2::init().map_err(|e| e.to_string())?;

    let mut input = Input::new(&sdl_context)?;
    let mut display = Display::new(&sdl_context, args.display)?;
    let mut audio = Audio::new(&sdl_context, args.audio)?;

    run(&mut core, &mut input, &mut display, &mut audio)?;

    Ok(())
}

fn run(
    core: &mut Core,
    input: &mut Input,
    display: &mut Display,
    audio: &mut Audio,
) -> Result<(), String> {
    let mut current_frame: u64 = 0;

    'running: loop {
        if current_frame % 60 == 0 {
            debug!("Running frame: {}", current_frame);
        }

        if let Some(action) = input.poll(core) {
            match action {
                AppAction::Quit => break 'running,
            }
        }

        let (framebuffer, audio_samples) = core.run_frame();

        display.render_frame(&framebuffer, core.is_lcd_enabled())?;
        audio.play_samples(audio_samples)?;

        while audio.should_wait() {
            std::thread::sleep(Duration::from_millis(1));
        }

        current_frame += 1;
    }

    Ok(())
}
