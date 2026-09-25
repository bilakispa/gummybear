use super::common::assert_rom_passes;

// Multirom
#[test]
fn oam_bug_passes() {
    assert_rom_passes("oam_bug/oam_bug.gb");
}

// Singles
#[test]
fn oam_bug_1_lcd_sync_passes() {
    assert_rom_passes("oam_bug/rom_singles/1-lcd_sync.gb");
}

#[test]
fn oam_bug_2_causes_passes() {
    assert_rom_passes("oam_bug/rom_singles/2-causes.gb");
}

#[test]
fn oam_bug_3_non_causes_passes() {
    assert_rom_passes("oam_bug/rom_singles/3-non_causes.gb");
}

#[test]
fn oam_bug_4_scanline_timing_passes() {
    assert_rom_passes("oam_bug/rom_singles/4-scanline_timing.gb");
}

#[test]
fn oam_bug_5_timing_bug_passes() {
    assert_rom_passes("oam_bug/rom_singles/5-timing_bug.gb");
}

#[test]
fn oam_bug_6_timing_no_bug_passes() {
    assert_rom_passes("oam_bug/rom_singles/6-timing_no_bug.gb");
}

#[test]
fn oam_bug_7_timing_effect_passes() {
    assert_rom_passes("oam_bug/rom_singles/7-timing_effect.gb");
}

#[test]
fn oam_bug_8_instr_effect_passes() {
    assert_rom_passes("oam_bug/rom_singles/8-instr_effect.gb");
}
