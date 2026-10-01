mod app;
mod args;
mod file;

use args::Args;
use std::error::Error;

use app::App;

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    env_logger::init();

    let sdl_context = sdl2::init().map_err(|e| e.to_string())?;
    let args = Args::parse();

    let mut app = App::new(&args, &sdl_context)?;
    app.load_game(&args.rom, args.bios.as_deref())?;
    app.run()?;

    Ok(())
}
