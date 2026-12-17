#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod args;
mod file;

use args::Args;
use clap::{CommandFactory, FromArgMatches};
use std::error::Error;

use app::App;

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    env_logger::init();

    // Windows-only fix. Prevents the OS swallowing the first click after opening something from the native file dialog.
    sdl2::hint::set("SDL_MOUSE_FOCUS_CLICKTHROUGH", "1");

    // Linux-only fix. Shows the app name in the volume mixer instead of "SDL Application".
    sdl2::hint::set("SDL_APP_NAME", "GummyBear");

    let sdl_context = sdl2::init().map_err(|e| e.to_string())?;

    let matches = Args::command().get_matches();
    let args = Args::from_arg_matches(&matches)?;

    let mut app = App::new(&args, &matches, &sdl_context)?;

    if let Some(rom) = &args.rom {
        app.load_game(rom, args.bios.as_deref())?;
    }

    app.run()?;

    Ok(())
}
