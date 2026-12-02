// Regression test: If a ZST is declared after a non-zero-sized
// field,  but reordered in front of it by layouting, such that
// both fields have the same offset, then MiniRust used to reject
// that program. See PR #304.
struct S {
    x: u32,
    y: [u64; 0],
}

fn main() {
    let s = S { x: 42, y: [] };
    assert!(s.x == 42);
    let _ = s.y;
}
