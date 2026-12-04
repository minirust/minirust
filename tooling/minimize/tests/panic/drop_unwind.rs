extern crate intrinsics;
use intrinsics::*;

struct Noisy(i32);

impl Drop for Noisy {
    fn drop(&mut self) {
        print(self.0);
    }
}

struct Bomb;

impl Drop for Bomb {
    fn drop(&mut self) {
        assert!(false);
    }
}

fn main() {
    let _a = Noisy(1);
    let _b = Bomb;
    // `_b` is dropped first and panics. Unwinding must still drop `_a`,
    // then the panic leaves `main`, which aborts.
}
