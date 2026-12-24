extern crate intrinsics;
use intrinsics::*;

// In generic code, an assignment through a pointer first drops the old value. A `Drop` of a type
// without drop glue does nothing, so the pointer only needs to be valid for the assignment.

fn write<T>(ptr: *mut T, val: T) {
    unsafe { *ptr = val };
}

fn main() {
    // Zero-sized writes are allowed through any pointer, including null.
    write::<()>(std::ptr::null_mut(), ());
    write::<()>(std::ptr::without_provenance_mut(1), ());
    print(1);
}
