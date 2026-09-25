use super::common::assert_rom_passes;

// Multirom
#[test]
fn cpu_instrs_passes() {
    assert_rom_passes("cpu_instrs/cpu_instrs.gb");
}

// Singles
#[test]
fn cpu_instrs_01_special_passes() {
    assert_rom_passes("cpu_instrs/individual/01-special.gb");
}

#[test]
fn cpu_instrs_02_interrupts_passes() {
    assert_rom_passes("cpu_instrs/individual/02-interrupts.gb");
}

#[test]
fn cpu_instrs_03_op_sp_hl_passes() {
    assert_rom_passes("cpu_instrs/individual/03-op sp,hl.gb");
}

#[test]
fn cpu_instrs_04_op_r_imm_passes() {
    assert_rom_passes("cpu_instrs/individual/04-op r,imm.gb");
}

#[test]
fn cpu_instrs_05_op_rp_passes() {
    assert_rom_passes("cpu_instrs/individual/05-op rp.gb");
}

#[test]
fn cpu_instrs_06_ld_r_r_passes() {
    assert_rom_passes("cpu_instrs/individual/06-ld r,r.gb");
}

#[test]
fn cpu_instrs_07_jr_jp_call_ret_rst_passes() {
    assert_rom_passes("cpu_instrs/individual/07-jr,jp,call,ret,rst.gb");
}

#[test]
fn cpu_instrs_08_misc_instrs_passes() {
    assert_rom_passes("cpu_instrs/individual/08-misc instrs.gb");
}

#[test]
fn cpu_instrs_09_op_r_r_passes() {
    assert_rom_passes("cpu_instrs/individual/09-op r,r.gb");
}

#[test]
fn cpu_instrs_10_bit_ops_passes() {
    assert_rom_passes("cpu_instrs/individual/10-bit ops.gb");
}

#[test]
fn cpu_instrs_11_op_a_hl_passes() {
    assert_rom_passes("cpu_instrs/individual/11-op a,(hl).gb");
}
