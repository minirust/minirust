use std::ptr;

fn main() {
    let p1 = ptr::without_provenance::<u8>(10);
    let p2 = ptr::without_provenance::<u8>(11);
    unsafe {
        // Pointers with the same address are fine, even without provenance.
        p1.offset_from(p1);
        // Different addresses without provenance: UB.
        p1.offset_from(p2);
    }
}
