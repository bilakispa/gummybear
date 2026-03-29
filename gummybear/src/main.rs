mod audio;
mod cli;
mod display;
mod file;
mod input;

use cli::Args;
use log::error;
use std::time::{Duration, Instant};

use audio::Audio;
use display::Display;
use gummybear_core::Core;
use input::Input;

const TARGET_FRAME_DURATION: Duration = Duration::from_nanos(16_750_419);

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

    let mut core = Core::new();

    core.load_boot_rom(boot_rom);
    core.load_cartridge(cartridge_rom);

    let sdl_context = sdl2::init().map_err(|e| e.to_string())?;

    let mut input = Input::new(&sdl_context)?;
    let mut display = Display::new(&sdl_context, args.scale)?;
    let mut audio = Audio::new(&sdl_context)?;

    run(&mut core, &mut input, &mut display, &mut audio)?;

    Ok(())
}

fn run(
    core: &mut Core,
    input: &mut Input,
    display: &mut Display,
    audio: &mut Audio,
) -> Result<(), String> {
    'running: loop {
        let start_time = Instant::now();

        if let Some(action) = input.poll(core) {
            match action {
                AppAction::Quit => break 'running,
            }
        }

        let (framebuffer, audio_samples) = core.run_frame();

        display.render_frame(&framebuffer)?;
        audio.play_samples(audio_samples)?;

        while audio.should_wait() {
            std::thread::sleep(Duration::from_millis(1));
        }

        let elapsed_time = start_time.elapsed();
        if elapsed_time < TARGET_FRAME_DURATION {
            std::thread::sleep(TARGET_FRAME_DURATION - elapsed_time);
        }
    }

    Ok(())
}
