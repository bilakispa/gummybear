use sdl2::{
    pixels::{Color, PixelFormatEnum},
    render::{Canvas, TextureCreator},
    video::{Window, WindowContext},
    Sdl,
};

use gummybear_core::{SCREEN_HEIGHT, SCREEN_WIDTH};

const GRAYSCALE_RGB: [(u8, u8, u8); 4] = [
    (255, 255, 255), // White
    (192, 192, 192), // Light gray
    (96, 96, 96),    // Dark gray
    (0, 0, 0),       // Black
];
const BYTES_PER_PIXEL: usize = 3;

pub struct Display {
    scaled_width: u32,
    scaled_height: u32,
    canvas: Canvas<Window>,
    texture_creator: TextureCreator<WindowContext>,
}

impl Display {
    pub fn new(sdl_context: &Sdl, scale: u32) -> Result<Self, String> {
        let scaled_width = SCREEN_WIDTH as u32 * scale;
        let scaled_height = SCREEN_HEIGHT as u32 * scale;

        let video_subsystem = sdl_context.video()?;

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

        canvas.set_draw_color(Color::RGB(0, 0, 0));

        let texture_creator = canvas.texture_creator();

        Ok(Display {
            scaled_width,
            scaled_height,
            canvas,
            texture_creator,
        })
    }

    pub fn render_frame(
        &mut self,
        framebuffer: &[[u8; SCREEN_WIDTH]; SCREEN_HEIGHT],
    ) -> Result<(), String> {
        let mut texture = self
            .texture_creator
            .create_texture_streaming(
                PixelFormatEnum::RGB24,
                SCREEN_WIDTH as u32,
                SCREEN_HEIGHT as u32,
            )
            .map_err(|e| e.to_string())?;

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
        self.canvas.copy(&texture, None, None)?;
        self.canvas.present();

        Ok(())
    }
}
