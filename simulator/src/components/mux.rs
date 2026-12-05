pub fn mux2(sel: bool, a: u32, b: u32) -> u32 {
    if sel {
        b
    } else {
        a
    }
}