use std::mem::MaybeUninit;

/// Mixing different pointers with the same provenance still does not produce a valid pointer.
fn main() {
    let a = [1u8, 2];
    let p = &raw const a as *const u8; // &a[0]
    let q = p.wrapping_add(1); // &a[1], same provenance (alloc + tag)
    let mut buf = p;
    unsafe {
        // overwrite the highest 2 bytes of `buf` with the highest 2 bytes of `q`
        let offset = std::mem::size_of::<*const ()>() - 2;
        let src = (&raw const q as *const u8).add(offset).cast::<MaybeUninit<i16>>();
        let dst = (&raw mut buf as *mut u8).add(offset).cast::<MaybeUninit<i16>>();
        dst.write(src.read());
        // Now try to use that pointer.
        // Technically this could fail if `p` is exactly at 0xFFFF0000_00000000...
        assert!(buf.addr() == p.addr()); // the highest 2 bytes are equal
        let _val = *buf;
    }
}
