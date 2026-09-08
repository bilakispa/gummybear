mod palette_type;
mod screen_palette;

use sdl2::{
    pixels::{Color, PixelFormatEnum},
    render::{Canvas, TextureCreator},
    video::{Window, WindowContext},
    Sdl,
};

use gummybear_core::{SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::args::DisplayArgs;
use screen_palette::ScreenPalette;

pub use palette_type::PaletteType;

const BYTES_PER_PIXEL: usize = 3;

pub struct Display {
    canvas: Canvas<Window>,
    texture_creator: TextureCreator<WindowContext>,
    screen_palette: ScreenPalette,
}

impl Display {
    pub fn new(sdl_context: &Sdl, display_args: DisplayArgs) -> Result<Self, String> {
        let scaled_width = SCREEN_WIDTH as u32 * display_args.scale;
        let scaled_height = SCREEN_HEIGHT as u32 * display_args.scale;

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
            canvas,
            texture_creator,
            screen_palette: display_args.palette.into(),
        })
    }

    pub fn render_frame(
        &mut self,
        framebuffer: &[[u8; SCREEN_WIDTH]; SCREEN_HEIGHT],
        lcd_enabled: bool,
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
            if lcd_enabled {
                for (y, row) in framebuffer.iter().enumerate() {
                    let row_offset = y * pitch;
                    for (x, &color_index) in row.iter().enumerate() {
                        let rgb = self.screen_palette.rgb(color_index);
                        let offset = row_offset + x * BYTES_PER_PIXEL;

                        buffer[offset..offset + BYTES_PER_PIXEL].copy_from_slice(&rgb);
                    }
                }
            } else {
                let off_color = self.screen_palette.off_color;
                for y in 0..SCREEN_HEIGHT {
                    let row_offset = y * pitch;
                    for x in 0..SCREEN_WIDTH {
                        let offset = row_offset + x * BYTES_PER_PIXEL;
                        buffer[offset..offset + BYTES_PER_PIXEL].copy_from_slice(&off_color);
                    }
                }
            }
        })?;

        self.canvas.clear();
        self.canvas.copy(&texture, None, None)?;
        self.canvas.present();

        Ok(())
    }
}
