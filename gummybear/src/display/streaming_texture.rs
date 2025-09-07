use sdl2::{
    pixels::PixelFormatEnum,
    render::{Canvas, Texture, TextureCreator},
    video::{Window, WindowContext},
};

use gummybear_core::{SCREEN_HEIGHT, SCREEN_WIDTH};

pub struct SteamingTexture<'a> {
    pub texture: Texture<'a>,
}

impl<'a> SteamingTexture<'a> {
    pub fn new(canvas: &'a mut Canvas<Window>) -> Result<Self, String> {
        let texture_creator = canvas.texture_creator();
        let texture = texture_creator
            .create_texture_streaming(
                PixelFormatEnum::RGB24,
                SCREEN_WIDTH as u32,
                SCREEN_HEIGHT as u32,
            )
            .map_err(|e| e.to_string())?;

        Ok(SteamingTexture { texture })
    }
}
