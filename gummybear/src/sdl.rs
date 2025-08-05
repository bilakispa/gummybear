use sdl2::{
    event::Event, keyboard::Keycode, pixels::Color, rect::Rect, render::Canvas, video::Window,
};

use gummybear_core::{Core, SCREEN_HEIGHT, SCREEN_WIDTH};

const SCREEN_SCALE: usize = 4;
const SCALED_WIDTH: usize = SCREEN_WIDTH * SCREEN_SCALE;
const SCALED_HEIGHT: usize = SCREEN_HEIGHT * SCREEN_SCALE;

// Grayscale colors for DMG
const GRAYSCALE_COLORS: [Color; 4] = [
    Color::RGB(255, 255, 255), // White
    Color::RGB(192, 192, 192), // Light gray
    Color::RGB(96, 96, 96),    // Dark gray
    Color::RGB(0, 0, 0),       // Black
];

pub fn render(core: &mut Core) {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("GummyBear", SCALED_WIDTH as u32, SCALED_HEIGHT as u32)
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

        let framebuffer = core.run_frame();
        render_framebuffer(&framebuffer, &mut _canvas).expect("Failed to render framebuffer");

        // Enforce ~59.7 FPS (16.74 ms per frame)
        std::thread::sleep(std::time::Duration::from_micros(16_741));
    }
}

fn render_framebuffer(
    framebuffer: &[[u8; SCREEN_WIDTH]; SCREEN_HEIGHT],
    canvas: &mut Canvas<Window>,
) -> Result<(), String> {
    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();

    for (y, row) in framebuffer.iter().enumerate() {
        for (x, &pixel_value) in row.iter().enumerate() {
            let grayscale_index = pixel_value as usize % GRAYSCALE_COLORS.len();

            canvas.set_draw_color(GRAYSCALE_COLORS[grayscale_index]);

            let x_pos = x as i32 * SCREEN_SCALE as i32;
            let y_pos = y as i32 * SCREEN_SCALE as i32;

            canvas.fill_rect(Rect::new(
                x_pos,
                y_pos,
                SCREEN_SCALE as u32,
                SCREEN_SCALE as u32,
            ))?;
        }
    }

    canvas.present();

    Ok(())
}
