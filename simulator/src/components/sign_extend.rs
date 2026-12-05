pub fn sign_extend(imm: u16) -> u32 {
    if imm & 0x8000 != 0 {
        0xFFFF0000 | imm as u32
    } else {
        imm as u32
    }
}
