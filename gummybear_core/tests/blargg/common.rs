use std::path::PathBuf;

use gummybear_core::{Core, SCREEN_HEIGHT, SCREEN_WIDTH, TILE_MAP_WIDTH, TILE_SIZE};

const MAX_FRAMES: usize = 60 * 60 * 5; // 5 min
const BLARGG_TESTS_DIR: &str = "tests/fixtures/blargg";

pub fn assert_rom_passes(rom_name: &str) {
    let output = run_rom(rom_name);

    assert!(
        has_pass_marker(&output),
        "'{}' did not pass.\n\nScreen output:\n{}",
        rom_name,
        output
    );
}

pub fn run_rom(rom_name: &str) -> String {
    let path = fixture_path(rom_name);
    let rom = std::fs::read(&path).unwrap_or_else(|_| {
        panic!(
            "ROM '{}' not found. See {}/README.md",
            path.display(),
            BLARGG_TESTS_DIR
        )
    });

    let mut core = Core::default();
    core.load_cartridge(rom, None);
    core.skip_boot_rom();

    let mut text = String::new();
    for _ in 0..MAX_FRAMES {
        core.run_frame();
        text = decode_screen(&core);

        if is_test_done(&text) {
            break;
        }
    }

    text
}

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(BLARGG_TESTS_DIR)
        .join(name)
}

const VISIBLE_COLS: usize = SCREEN_WIDTH / TILE_SIZE;
const VISIBLE_ROWS: usize = SCREEN_HEIGHT / TILE_SIZE;

fn decode_screen(core: &Core) -> String {
    let tile_map = core.background_tile_map();
    let (scy, scx) = core.background_scroll();

    let start_row = (scy as usize) / TILE_SIZE;
    let start_col = (scx as usize) / TILE_SIZE;

    let mut text = String::with_capacity(VISIBLE_ROWS * (VISIBLE_COLS + 1));

    for screen_row in 0..VISIBLE_ROWS {
        let row = (start_row + screen_row) % TILE_MAP_WIDTH;
        let mut line = String::with_capacity(VISIBLE_COLS);

        for screen_col in 0..VISIBLE_COLS {
            let col = (start_col + screen_col) % TILE_MAP_WIDTH;
            let index = row * TILE_MAP_WIDTH + col;
            line.push(tile_to_char(tile_map[index]));
        }

        text.push_str(line.trim_end());
        text.push('\n');
    }

    text.trim_start_matches('\n')
        .trim_end_matches('\n')
        .to_string()
}

fn tile_to_char(byte: u8) -> char {
    match byte {
        0x20..=0x7E => byte as char,
        0x80..=0xFE => (byte & 0x7F) as char,
        _ => '?',
    }
}

fn has_pass_marker(output: &str) -> bool {
    output
        .lines()
        .any(|line| line.trim().to_lowercase().starts_with("passed"))
}

fn has_fail_marker(output: &str) -> bool {
    output
        .lines()
        .any(|line| line.trim().to_lowercase().starts_with("failed"))
}

fn is_test_done(output: &str) -> bool {
    has_pass_marker(output) || has_fail_marker(output)
}
