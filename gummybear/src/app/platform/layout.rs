use sdl2::rect::Rect;

use gummybear_core::{SCREEN_HEIGHT, SCREEN_WIDTH};

use crate::app::constants::{MAX_SCALE, MIN_SCALE};

pub const TOOL_BAR_HEIGHT: u32 = 24;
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
        let scale = scale.clamp(MIN_SCALE, MAX_SCALE);
        let (game_width, game_height) = Layout::game_size(scale);

        const MIN_WINDOW_WIDTH: u32 = 480;
        const MIN_WINDOW_HEIGHT: u32 = 300;

        let bars_height = TOOL_BAR_HEIGHT + STATUS_BAR_HEIGHT;

        let window_width = game_width.max(MIN_WINDOW_WIDTH);
        let window_height = (game_height + bars_height).max(MIN_WINDOW_HEIGHT);

        let game_x = ((window_width.saturating_sub(game_width)) / 2) as i32;
        let screen_height = window_height - bars_height;
        let game_y = (TOOL_BAR_HEIGHT + ((screen_height.saturating_sub(game_height)) / 2)) as i32;

        Self {
            window_size: (window_width, window_height),
            game_rect: Rect::new(game_x, game_y, game_width, game_height),
        }
    }

    fn game_size(scale: u32) -> (u32, u32) {
        let game_width = SCREEN_WIDTH as u32 * scale;
        let game_height = SCREEN_HEIGHT as u32 * scale;

        (game_width, game_height)
    }
}
