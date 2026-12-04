fn main() {
    let data = [0u8; 1];
    let ptr = data.as_ptr();
    unsafe {
        // The range between the pointers is not in bounds of `data`: UB.
        ptr.wrapping_add(4).offset_from(ptr);
    }
}
