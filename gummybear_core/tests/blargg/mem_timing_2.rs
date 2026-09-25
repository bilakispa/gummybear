use super::common::assert_rom_passes;

// Multirom
#[test]
fn mem_timing_2_passes() {
    assert_rom_passes("mem_timing-2/mem_timing.gb");
}

// Singles
#[test]
fn mem_timing_2_01_read_timing_passes() {
    assert_rom_passes("mem_timing-2/rom_singles/01-read_timing.gb");
}

#[test]
fn mem_timing_2_02_write_timing_passes() {
    assert_rom_passes("mem_timing-2/rom_singles/02-write_timing.gb");
}

#[test]
fn mem_timing_2_03_modify_timing_passes() {
    assert_rom_passes("mem_timing-2/rom_singles/03-modify_timing.gb");
}
