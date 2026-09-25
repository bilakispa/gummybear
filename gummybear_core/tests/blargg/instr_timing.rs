use super::common::assert_rom_passes;

#[test]
fn instr_timing_passes() {
    assert_rom_passes("instr_timing/instr_timing.gb");
}
