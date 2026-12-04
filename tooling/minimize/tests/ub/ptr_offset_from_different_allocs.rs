fn main() {
    let a = 0u8;
    let b = 0u8;
    unsafe {
        // The pointers are derived from different allocations: UB.
        (&raw const a).offset_from(&raw const b);
    }
}
