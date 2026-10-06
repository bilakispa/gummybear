use sdl2::rect::Rect;

use gummybear_core::{SCREEN_HEIGHT, SCREEN_WIDTH};

pub const MENU_BAR_HEIGHT: u32 = 24;
pub const STATUS_BAR_HEIGHT: u32 = 20;

pub struct Layout {
    pub window_size: (u32, u32),
    pub game_rect: Rect,
}

impl Layout {
    pub fn without_ui(scale: u32) -> Self {
        let (game_width, game_height) = Layout::game_size(scale);

        Self {
            window_size: (game_width, game_height),
            game_rect: Rect::new(0, 0, game_width, game_height),
        }
    }

    pub fn with_ui(scale: u32) -> Self {
        let (game_width, game_height) = Layout::game_size(scale);

        Self {
            window_size: (
                game_width,
                game_height + MENU_BAR_HEIGHT + STATUS_BAR_HEIGHT,
            ),
            game_rect: Rect::new(0, MENU_BAR_HEIGHT as i32, game_width, game_height),
        }
    }

    fn game_size(scale: u32) -> (u32, u32) {
        let game_width = SCREEN_WIDTH as u32 * scale;
        let game_height = SCREEN_HEIGHT as u32 * scale;

        (game_width, game_height)
    }
}
