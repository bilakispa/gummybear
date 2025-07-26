use sdl2::{event::Event, keyboard::Keycode};

use gummybear_core::Core;

const SCREEN_SCALE: u32 = 4;
const SCREEN_WIDTH: u32 = 160 * SCREEN_SCALE;
const SCREEN_HEIGHT: u32 = 144 * SCREEN_SCALE;

pub fn render(core: &mut Core) {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("GummyBear", SCREEN_WIDTH, SCREEN_HEIGHT)
        .position_centered()
        .build()
        .expect("Could not initialize window");

    let mut _canvas = window
        .into_canvas()
        .build()
        .expect("Could not make a canvas");

    let mut event_pump = sdl_context.event_pump().unwrap();

    'running: loop {
        // Handle events
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }

        core.run_frame();

        // Enforce ~59.7 FPS (16.74 ms per frame)
        std::thread::sleep(std::time::Duration::from_micros(16_741));
    }
}
