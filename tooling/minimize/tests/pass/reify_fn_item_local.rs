extern crate intrinsics;
use intrinsics::*;

// The fn item that is reified to a fn pointer is not always a constant.

fn foo() -> i32 {
    1
}

fn bar() -> i32 {
    2
}

fn call(f: fn() -> i32) -> i32 {
    f()
}

fn main() {
    let f = if false { foo } else { bar };
    print(f());

    let g = match true {
        true => foo,
        false => bar,
    };
    print(call(g));

    let arr = [foo, bar];
    print(arr[0]() + arr[1]());
}
