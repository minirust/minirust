struct Bomb;

impl Drop for Bomb {
    fn drop(&mut self) {
        assert!(false);
    }
}

fn main() {
    let _a = Bomb;
    // Panicking while `_a` is dropped during unwinding aborts.
    assert!(false);
}
