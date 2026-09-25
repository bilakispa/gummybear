use super::common::assert_rom_passes;

// Multirom
#[test]
fn mem_timing_passes() {
    assert_rom_passes("mem_timing/mem_timing.gb");
}

// Singles
#[test]
fn mem_timing_01_read_timing_passes() {
    assert_rom_passes("mem_timing/individual/01-read_timing.gb");
}

#[test]
fn mem_timing_02_write_timing_passes() {
    assert_rom_passes("mem_timing/individual/02-write_timing.gb");
}

#[test]
fn mem_timing_03_modify_timing_passes() {
    assert_rom_passes("mem_timing/individual/03-modify_timing.gb");
}
