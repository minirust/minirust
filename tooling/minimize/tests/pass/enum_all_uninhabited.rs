extern crate intrinsics;
use intrinsics::*;

enum Void {}

// All variants are uninhabited (and have only zero-sized fields).
#[allow(dead_code)]
enum AllUninhabited {
    A(Void),
    B((), Void),
}

#[allow(unreachable_patterns)]
fn f(x: Option<AllUninhabited>) -> i32 {
    match x {
        None => 1,
        Some(_) => 2,
    }
}

#[allow(unreachable_patterns)]
fn g(x: Result<i32, AllUninhabited>) -> i32 {
    match x {
        Ok(v) => v,
        Err(_) => 0,
    }
}

fn main() {
    print(f(None));
    print(g(Ok(3)));
}
