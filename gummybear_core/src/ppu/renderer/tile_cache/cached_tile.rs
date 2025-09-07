pub const TILE_SIZE: usize = 8;

pub type Tile = [[u8; TILE_SIZE]; TILE_SIZE];

#[derive(Clone, Copy, Default)]
pub struct CachedTile {
    pub data: Tile,
    pub valid: bool,
}
