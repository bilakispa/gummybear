use sdl2::{
    event::Event,
    keyboard::Keycode,
    pixels::{Color, PixelFormatEnum},
    rect::Rect,
    render::{Canvas, Texture},
    video::Window,
    EventPump,
};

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

pub struct Display {
    scale: u32,
    canvas: Canvas<Window>,
    event_pump: EventPump,
}

impl Display {
    pub fn new(scale: u32) -> Result<Self, String> {
        let sdl_context = sdl2::init().map_err(|e| e.to_string())?;
        let video_subsystem = sdl_context.video().map_err(|e| e.to_string())?;

        let window = video_subsystem
            .window(
                "GummyBear",
                SCREEN_WIDTH as u32 * scale,
                SCREEN_HEIGHT as u32 * scale,
            )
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
            scale,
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
            if let Some(action) = self.handle_events() {
                match action {
                    AppAction::Quit => break 'running,
                }
            }

            let framebuffer = core.run_frame();
            self.render_frame(&mut texture, &framebuffer)?;

            // Enforce ~59.7 FPS (16.74 ms per frame)
            std::thread::sleep(std::time::Duration::from_micros(16_741));
        }

        Ok(())
    }

    fn handle_events(&mut self) -> Option<AppAction> {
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

        let rect = Rect::new(
            0,
            0,
            SCREEN_WIDTH as u32 * self.scale,
            SCREEN_HEIGHT as u32 * self.scale,
        );

        self.canvas.copy(texture, None, Some(rect))?;
        self.canvas.present();

        Ok(())
    }
}
