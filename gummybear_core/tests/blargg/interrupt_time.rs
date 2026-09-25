use super::common::assert_rom_passes;

#[test]
#[ignore = "CGB-only"]
fn interrupt_time_passes() {
    assert_rom_passes("interrupt_time/interrupt_time.gb");
}
