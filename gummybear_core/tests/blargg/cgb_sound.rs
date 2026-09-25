use super::common::assert_rom_passes;

// Multirom
#[test]
#[ignore = "CGB-only"]
fn cgb_sound_passes() {
    assert_rom_passes("cgb_sound/cgb_sound.gb");
}

// Singles
#[test]
#[ignore = "CGB-only"]
fn cgb_sound_01_registers_passes() {
    assert_rom_passes("cgb_sound/rom_singles/01-registers.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_02_len_ctr_passes() {
    assert_rom_passes("cgb_sound/rom_singles/02-len ctr.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_03_trigger_passes() {
    assert_rom_passes("cgb_sound/rom_singles/03-trigger.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_04_sweep_passes() {
    assert_rom_passes("cgb_sound/rom_singles/04-sweep.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_05_sweep_details_passes() {
    assert_rom_passes("cgb_sound/rom_singles/05-sweep details.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_06_overflow_on_trigger_passes() {
    assert_rom_passes("cgb_sound/rom_singles/06-overflow on trigger.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_07_len_sweep_period_sync_passes() {
    assert_rom_passes("cgb_sound/rom_singles/07-len sweep period sync.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_08_len_ctr_during_power_passes() {
    assert_rom_passes("cgb_sound/rom_singles/08-len ctr during power.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_09_wave_read_while_on_passes() {
    assert_rom_passes("cgb_sound/rom_singles/09-wave read while on.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_10_wave_trigger_while_on_passes() {
    assert_rom_passes("cgb_sound/rom_singles/10-wave trigger while on.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_11_regs_after_power_passes() {
    assert_rom_passes("cgb_sound/rom_singles/11-regs after power.gb");
}

#[test]
#[ignore = "CGB-only"]
fn cgb_sound_12_wave_passes() {
    assert_rom_passes("cgb_sound/rom_singles/12-wave.gb");
}
