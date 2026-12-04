extern crate intrinsics;
use intrinsics::*;

// The vtable of `dyn Sub` contains the methods of all its supertraits.
trait Base {
    fn base(&self) -> i32;
}

trait Left: Base {
    fn left(&self) -> i32;
}

trait Right: Base {
    fn right(&self) -> i32;
}

trait Sub: Left + Right {
    fn sub(&self) -> i32;
    // Not callable on `dyn Sub`, so it has no vtable entry.
    #[allow(dead_code)]
    fn sized_only(&self) -> i32
    where
        Self: Sized,
    {
        0
    }
}

struct S(i32);

impl Base for S {
    fn base(&self) -> i32 {
        self.0
    }
}

impl Left for S {
    fn left(&self) -> i32 {
        self.0 + 1
    }
}

impl Right for S {
    fn right(&self) -> i32 {
        self.0 + 2
    }
}

impl Sub for S {
    fn sub(&self) -> i32 {
        self.0 + 3
    }
}

fn main() {
    let s: &dyn Sub = &S(10);
    print(s.base());
    print(s.left());
    print(s.right());
    print(s.sub());
    let l: &dyn Left = &S(20);
    print(l.base());
    print(l.left());
}
