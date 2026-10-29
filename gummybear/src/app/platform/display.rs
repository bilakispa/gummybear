mod screen_palette;

use sdl2::{
    pixels::{Color, PixelFormatEnum},
    rect::Rect,
    render::{Canvas, TextureCreator},
    video::{Window, WindowContext},
};

use gummybear_core::{SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::{
    app::platform::layout::Layout,
    args::{DisplayArgs, PaletteType},
};

pub use screen_palette::ScreenPalette;

const BYTES_PER_PIXEL: usize = 3;

pub struct Display {
    texture_creator: TextureCreator<WindowContext>,
    screen_palette: ScreenPalette,
    game_rect: Rect,
    pub canvas: Canvas<Window>,
}

impl Display {
    pub fn new(
        window: Window,
        display_args: &DisplayArgs,
        game_rect: Rect,
    ) -> Result<Self, String> {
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
            game_rect,
        })
    }

    pub fn draw(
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
        self.canvas.copy(&texture, None, Some(self.game_rect))?;

        Ok(())
    }

    pub fn present(&mut self) {
        self.canvas.present();
    }

    pub fn resize(&mut self, layout: Layout) -> Result<(), String> {
        let (width, height) = layout.window_size;

        self.canvas
            .window_mut()
            .set_size(width, height)
            .map_err(|e| e.to_string())?;

        self.game_rect = layout.game_rect;

        Ok(())
    }

    pub fn set_palette(&mut self, palette: PaletteType) {
        self.screen_palette = palette.into();
    }
}
