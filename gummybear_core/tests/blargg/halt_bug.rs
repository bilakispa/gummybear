use super::common::assert_rom_passes;

#[test]
fn halt_bug_passes() {
    assert_rom_passes("halt_bug.gb");
}
