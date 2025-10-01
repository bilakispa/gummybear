use sdl2::{
    event::Event,
    keyboard::Keycode,
    pixels::{Color, PixelFormatEnum},
    rect::Rect,
    render::{Canvas, Texture},
    video::Window,
    EventPump,
};
use std::time::{Duration, Instant};

use crate::input::keycode_to_joypad_button;

use gummybear_core::{Core, SCREEN_HEIGHT, SCREEN_WIDTH};

enum AppAction {
    Quit,
}

const GRAYSCALE_RGB: [(u8, u8, u8); 4] = [
    (255, 255, 255), // White
    (192, 192, 192), // Light gray
    (96, 96, 96),    // Dark gray
    (0, 0, 0),       // Black
];
const BYTES_PER_PIXEL: usize = 3;
const TARGET_FRAME_DURATION: Duration = Duration::from_nanos(16_750_419);

pub struct Display {
    scaled_width: u32,
    scaled_height: u32,
    canvas: Canvas<Window>,
    event_pump: EventPump,
}

impl Display {
    pub fn new(scale: u32) -> Result<Self, String> {
        let scaled_width = SCREEN_WIDTH as u32 * scale;
        let scaled_height = SCREEN_HEIGHT as u32 * scale;

        let sdl_context = sdl2::init().map_err(|e| e.to_string())?;
        let video_subsystem = sdl_context.video().map_err(|e| e.to_string())?;

        let window = video_subsystem
            .window("GummyBear", scaled_width, scaled_height)
            .position_centered()
            .build()
            .map_err(|e| e.to_string())?;

        let mut canvas = window
            .into_canvas()
            .present_vsync()
            .build()
            .map_err(|e| e.to_string())?;

        let event_pump = sdl_context.event_pump().map_err(|e| e.to_string())?;

        canvas.set_draw_color(Color::RGB(0, 0, 0));

        Ok(Display {
            scaled_width,
            scaled_height,
            canvas,
            event_pump,
        })
    }

    pub fn run(&mut self, core: &mut Core) -> Result<(), String> {
        let texture_creator = self.canvas.texture_creator();
        let mut texture = texture_creator
            .create_texture_streaming(
                PixelFormatEnum::RGB24,
                SCREEN_WIDTH as u32,
                SCREEN_HEIGHT as u32,
            )
            .map_err(|e| e.to_string())?;

        'running: loop {
            let start_time = Instant::now();

            if let Some(action) = self.handle_events(core) {
                match action {
                    AppAction::Quit => break 'running,
                }
            }

            let framebuffer = core.run_frame();
            self.render_frame(&mut texture, &framebuffer)?;

            let elapsed_time = start_time.elapsed();
            if elapsed_time < TARGET_FRAME_DURATION {
                std::thread::sleep(TARGET_FRAME_DURATION - elapsed_time);
            }
        }

        Ok(())
    }

    fn handle_events(&mut self, core: &mut Core) -> Option<AppAction> {
        for event in self.event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => return Some(AppAction::Quit),
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => {
                    if keycode == Keycode::Escape {
                        return Some(AppAction::Quit);
                    }

                    if let Some(button) = keycode_to_joypad_button(keycode) {
                        core.press_joypad_button(button);
                    }
                }
                Event::KeyUp {
                    keycode: Some(keycode),
                    ..
                } => {
                    if let Some(button) = keycode_to_joypad_button(keycode) {
                        core.release_joypad_button(button);
                    }
                }
                _ => {}
            }
        }

        None
    }

    fn render_frame(
        &mut self,
        texture: &mut Texture,
        framebuffer: &[[u8; SCREEN_WIDTH]; SCREEN_HEIGHT],
    ) -> Result<(), String> {
        texture.with_lock(None, |buffer, pitch| {
            for (y, row) in framebuffer.iter().enumerate() {
                let row_offset = y * pitch;

                for (x, &pixel_value) in row.iter().enumerate() {
                    let rbg = GRAYSCALE_RGB[pixel_value as usize % GRAYSCALE_RGB.len()];

                    let offset = row_offset + x * BYTES_PER_PIXEL;
                    buffer[offset] = rbg.0;
                    buffer[offset + 1] = rbg.1;
                    buffer[offset + 2] = rbg.2;
                }
            }
        })?;

        self.canvas.clear();

        let rect = Rect::new(0, 0, self.scaled_width, self.scaled_height);

        self.canvas.copy(texture, None, Some(rect))?;
        self.canvas.present();

        Ok(())
    }
}
