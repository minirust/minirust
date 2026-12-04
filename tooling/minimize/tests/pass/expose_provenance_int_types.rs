fn main() {
    let x = 0u8;
    let p = &raw const x;
    // Pointer-to-integer casts can target any integer type, not just `usize`.
    let addr = p as usize;
    assert!(p as isize == addr as isize);
    assert!(p as u8 == addr as u8);
    assert!(p as u128 == addr as u128);
}
