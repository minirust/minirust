use crate::*;

#[test]
fn neg_count_array() {
    let ty = array_ty(<()>::get_type(), -1);
    let locals = &[ty];

    let stmts = &[storage_live(0)];

    let p = small_program(locals, stmts);
    dump_program(p);
    assert_ill_formed::<BasicMem>(p, "Type::Array: negative amount of elements");
}

#[test]
fn no_main() {
    let p = program(&[]);
    assert_ill_formed::<BasicMem>(p, "Program: start function does not exist");
}

#[test]
fn too_large_local() {
    let ty = <[u8; usize::MAX / 2 + 1]>::get_type();

    let locals = &[ty];
    let stmts = &[];

    let prog = small_program(locals, stmts);
    assert_ill_formed::<BasicMem>(prog, "LayoutStrategy: size not valid");
}

#[test]
fn type_mismatch() {
    let locals = &[<i32>::get_type()];
    let stmts = &[storage_live(0), assign(local(0), const_int::<u32>(0))];
    let p = small_program(locals, stmts);
    assert_ill_formed::<BasicMem>(p, "Statement::Assign: destination and source type differ");
}

#[test]
fn ill_formed_tuple_field() {
    // The inner tuple has overlapping fields.
    let inner =
        tuple_ty(&[(size(0), <u8>::get_type()), (size(0), <u8>::get_type())], size(1), align(1));
    let outer = tuple_ty(&[(size(0), inner)], size(1), align(1));

    let p = small_program(&[outer], &[]);
    assert_ill_formed::<BasicMem>(p, "Type::Tuple: overlapping fields");
}
