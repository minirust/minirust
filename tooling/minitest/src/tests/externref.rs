use crate::*;

/// A program whose start function makes all its locals live, asks the host for
/// a new externref in local 0, and then runs `stmts` before exiting.
fn with_externref(locals: &[Type], stmts: &[Statement]) -> Program {
    let live: Vec<Statement> = (0..locals.len()).map(|i| storage_live(i as u32)).collect();
    let b0 = block(&live, externref_new(local(0), 1), BbKind::Regular);
    let b1 = block(stmts, exit(), BbKind::Regular);
    program(&[function(Ret::No, 0, locals, &[b0, b1])])
}

/// Like `call`, but with the Rust calling convention.
fn rust_call(f: u32, args: &[ArgumentExpr], ret: PlaceExpr, next: u32) -> Terminator {
    let Terminator::Call { callee, arguments, ret, next_block, unwind_block, .. } =
        call(f, args, ret, Some(next))
    else {
        unreachable!()
    };
    let calling_convention = CallingConvention::Rust;
    Terminator::Call { callee, calling_convention, arguments, ret, next_block, unwind_block }
}

// `extern "C" fn id(x: externref) -> externref { x }`
fn id_fn() -> Function {
    let locals = [externref_ty(), externref_ty()];
    let b0 = block!(externref_set(0, externref_get(1)), return_());
    function(Ret::Yes, 1, &locals, &[b0])
}

//
// Pass tests
//

/// The host creates distinct references, and each one is equal to itself.
#[test]
fn new_and_eq() {
    let locals = [externref_ty(), externref_ty(), <bool>::get_type()];
    let b0 = block!(storage_live(0), storage_live(1), storage_live(2), externref_new(local(0), 1));
    let b1 = block!(externref_new(local(1), 2));
    let b2 = block!(externref_eq(local(2), externref_get(0), externref_get(0), 3));
    let b3 = block!(if_(load(local(2)), 4, 7));
    let b4 = block!(externref_eq(local(2), externref_get(0), externref_get(1), 5));
    let b5 = block!(if_(load(local(2)), 7, 6));
    let b6 = block!(exit());
    let b7 = block!(abort());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2, b3, b4, b5, b6, b7]);
    let p = program(&[f]);
    assert_stop::<WasmBasicMem>(p);
    assert_stop::<WasmTreeBorrowMem>(p);
}

/// Copying an externref between locals yields the same reference.
#[test]
fn copy_local() {
    let locals = [externref_ty(), externref_ty(), <bool>::get_type()];
    let b0 = block!(storage_live(0), storage_live(1), storage_live(2), externref_new(local(0), 1));
    let b1 = block!(
        externref_set(1, externref_get(0)),
        externref_eq(local(2), externref_get(0), externref_get(1), 2)
    );
    let b2 = block!(if_(load(local(2)), 3, 4));
    let b3 = block!(exit());
    let b4 = block!(abort());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2, b3, b4]);
    let p = program(&[f]);
    assert_stop::<WasmBasicMem>(p);
}

/// Assigning to an initialized externref local replaces the reference it holds.
#[test]
fn reassign_local() {
    let locals = [externref_ty(), externref_ty(), <bool>::get_type()];
    let b0 = block!(storage_live(0), storage_live(1), storage_live(2), externref_new(local(0), 1));
    let b1 = block!(externref_new(local(1), 2));
    let b2 = block!(
        externref_set(0, externref_get(1)),
        externref_eq(local(2), externref_get(0), externref_get(1), 3)
    );
    let b3 = block!(if_(load(local(2)), 4, 5));
    let b4 = block!(exit());
    let b5 = block!(abort());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2, b3, b4, b5]);
    let p = program(&[f]);
    assert_stop::<WasmBasicMem>(p);
}

/// Externref can be passed as a by-value argument and returned from a function,
/// and the same reference comes back.
#[test]
fn arg_and_return() {
    let locals = [externref_ty(), externref_ty(), <bool>::get_type()];
    let b0 = block!(storage_live(0), storage_live(1), storage_live(2), externref_new(local(0), 1));
    let b1 = block!(call(1, &[by_value(externref_get(0))], local(1), Some(2)));
    let b2 = block!(externref_eq(local(2), externref_get(0), externref_get(1), 3));
    let b3 = block!(if_(load(local(2)), 4, 5));
    let b4 = block!(exit());
    let b5 = block!(abort());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2, b3, b4, b5]);
    let p = program(&[f, id_fn()]);
    assert_stop::<WasmBasicMem>(p);
    assert_stop::<WasmTreeBorrowMem>(p);
}

/// StorageDead/StorageLive cycles work for externref locals.
#[test]
fn storage_cycles() {
    let locals = [externref_ty(), externref_ty()];
    let stmts = [
        externref_set(1, externref_get(0)),
        storage_dead(1),
        storage_live(1),
        externref_set(1, externref_get(0)),
        storage_dead(1),
    ];
    let p = with_externref(&locals, &stmts);
    assert_stop::<WasmBasicMem>(p);
}

//
// UB tests
//

/// Reading an externref local before it was initialized is UB.
#[test]
fn read_uninit_local() {
    let locals = [externref_ty(), externref_ty()];
    let stmts = [storage_live(0), storage_live(1), externref_set(1, externref_get(0))];
    let p = small_program(&locals, &stmts);
    assert_ub::<WasmBasicMem>(p, "read of an uninitialized externref local");
}

/// `StorageLive` on a live externref local resets it to uninitialized.
#[test]
fn read_after_storage_live() {
    let locals = [externref_ty(), externref_ty()];
    let stmts = [storage_live(0), externref_set(1, externref_get(0))];
    let p = with_externref(&locals, &stmts);
    assert_ub::<WasmBasicMem>(p, "read of an uninitialized externref local");
}

/// The local a call returns into is de-initialized before the arguments are evaluated.
#[test]
fn arg_reads_return_local() {
    let locals = [externref_ty()];
    let b0 = block!(storage_live(0), externref_new(local(0), 1));
    let b1 = block!(call(1, &[by_value(externref_get(0))], local(0), Some(2)));
    let b2 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2]);
    let p = program(&[f, id_fn()]);
    assert_ub::<WasmBasicMem>(p, "read of an uninitialized externref local");
}

/// Accessing an externref local that is not live is UB.
#[test]
fn use_dead_local() {
    let locals = [externref_ty(), externref_ty()];
    let b0 = block!(storage_live(0), externref_new(local(0), 1));
    let b1 = block!(externref_set(1, externref_get(0)), exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1]);
    let p = program(&[f]);
    assert_ub::<WasmBasicMem>(p, "access to a dead local");
}

/// The host cannot return into an externref local that is not live.
#[test]
fn new_into_dead_local() {
    let locals = [externref_ty()];
    let b0 = block!(externref_new(local(0), 1));
    let b1 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1]);
    let p = program(&[f]);
    assert_ub::<WasmBasicMem>(p, "access to a dead local");
}

/// A call cannot return into an externref local that is not live.
#[test]
fn call_into_dead_local() {
    let locals = [externref_ty(), externref_ty()];
    let b0 = block!(storage_live(0), externref_new(local(0), 1));
    let b1 = block!(call(1, &[by_value(externref_get(0))], local(1), Some(2)));
    let b2 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2]);
    let p = program(&[f, id_fn()]);
    assert_ub::<WasmBasicMem>(p, "access to a dead local");
}

/// Returning an externref that was never initialized is UB.
#[test]
fn return_uninit() {
    let uninit_locals = [externref_ty()];
    let uninit_b0 = block!(return_());
    let uninit_fn = function(Ret::Yes, 0, &uninit_locals, &[uninit_b0]);

    let locals = [externref_ty()];
    let b0 = block!(storage_live(0), call(1, &[], local(0), Some(1)));
    let b1 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1]);
    let p = program(&[f, uninit_fn]);
    assert_ub::<WasmBasicMem>(p, "read of an uninitialized externref local");
}

/// The host only creates externrefs.
#[test]
fn new_at_wrong_type() {
    let locals = [<bool>::get_type()];
    let b0 = block!(storage_live(0), externref_new(local(0), 1));
    let b1 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1]);
    let p = program(&[f]);
    assert_ub::<WasmBasicMem>(p, "invalid return type for `ExternrefNew` intrinsic");
}

/// The host only compares externrefs.
#[test]
fn eq_at_wrong_type() {
    let locals = [externref_ty(), <bool>::get_type()];
    let b0 = block!(storage_live(0), storage_live(1), externref_new(local(0), 1));
    let b1 = block!(externref_eq(local(1), externref_get(0), const_bool(true), 2));
    let b2 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2]);
    let p = program(&[f]);
    assert_ub::<WasmBasicMem>(
        p,
        "invalid second argument for `ExternrefEq` intrinsic: not an externref",
    );
}

/// Atomic stores of externref values are UB: externref has no byte representation.
#[test]
fn atomic_store_externref() {
    let locals = [externref_ty(), <u64>::get_type()];
    let b0 = block!(storage_live(0), storage_live(1), externref_new(local(0), 1));
    let b1 = block!(atomic_store(addr_of(local(1), raw_void_ptr_ty()), externref_get(0), 2));
    let b2 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2]);
    let p = program(&[f]);
    assert_ub::<WasmBasicMem>(
        p,
        "invalid second argument to `AtomicStore` intrinsic: unsized type",
    );
}

//
// Ill-formed tests
//

/// Externref only exists on a WebAssembly embedding.
#[test]
fn ill_formed_without_wasm() {
    let locals = [externref_ty()];
    let p = small_program(&locals, &[]);
    assert_ill_formed::<BasicMem>(p, "Type::Externref: externref requires a WebAssembly embedding");
    assert_stop::<WasmBasicMem>(p);
}

/// The host intrinsics only exist on a WebAssembly embedding.
#[test]
fn ill_formed_intrinsic_without_wasm() {
    let locals = [<bool>::get_type()];
    let b0 = block!(storage_live(0), externref_new(local(0), 1));
    let b1 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1]);
    let p = program(&[f]);
    assert_ill_formed::<BasicMem>(
        p,
        "IntrinsicOp: externref host intrinsic requires a WebAssembly embedding",
    );
}

/// Only `extern "C"` functions can take or return an externref.
#[test]
fn ill_formed_rust_abi() {
    let rust_id = Function { calling_convention: CallingConvention::Rust, ..id_fn() };
    let b0 = block!(exit());
    let f = function(Ret::No, 0, &[], &[b0]);
    let p = program(&[f, rust_id]);
    assert_ill_formed::<WasmBasicMem>(
        p,
        "Function: externref in the signature of a function that is not `extern \"C\"`",
    );
}

/// A call that is not `extern "C"` cannot return into an externref local,
#[test]
fn ill_formed_rust_call_ret() {
    let locals = [externref_ty()];
    let b0 = block!(storage_live(0), rust_call(1, &[], local(0), 1));
    let b1 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1]);
    let p = program(&[f, id_fn()]);
    assert_ill_formed::<WasmBasicMem>(p, "PlaceExpr::Local: externref local");
}

/// nor pass an externref argument.
#[test]
fn ill_formed_rust_call_arg() {
    let locals = [externref_ty(), <bool>::get_type()];
    let b0 = block!(storage_live(0), storage_live(1), externref_new(local(0), 1));
    let b1 = block!(rust_call(1, &[by_value(externref_get(0))], local(1), 2));
    let b2 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2]);
    let p = program(&[f, id_fn()]);
    assert_ill_formed::<WasmBasicMem>(
        p,
        "Terminator::Call: externref argument in a call that is not `extern \"C\"`",
    );
}

/// Only `ExternrefNew` can return into an externref local.
#[test]
fn ill_formed_intrinsic_ret() {
    let locals = [externref_ty(), <u64>::get_type()];
    let b0 = block!(storage_live(0), storage_live(1), externref_new(local(0), 1));
    let b1 = block!(atomic_load(local(0), addr_of(local(1), raw_void_ptr_ty()), 2));
    let b2 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2]);
    let p = program(&[f]);
    assert_ill_formed::<WasmBasicMem>(p, "PlaceExpr::Local: externref local");
}

/// There are no safe pointers to externref.
#[test]
fn ill_formed_ref() {
    let locals = [ref_mut_ty_default_markers_for(externref_ty())];
    let p = small_program(&locals, &[]);
    assert_ill_formed::<WasmBasicMem>(p, "PointeeInfo: externref pointee");
    assert_ill_formed::<WasmTreeBorrowMem>(p, "PointeeInfo: externref pointee");
}

/// An externref local is not a place.
#[test]
fn ill_formed_place() {
    let locals = [externref_ty()];
    let stmts = [place_mention(local(0))];
    let p = with_externref(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(p, "PlaceExpr::Local: externref local");
}

/// So it has no address,
#[test]
fn ill_formed_addr_of() {
    let locals = [externref_ty(), raw_void_ptr_ty()];
    let stmts = [assign(local(1), addr_of(local(0), raw_void_ptr_ty()))];
    let p = with_externref(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(p, "PlaceExpr::Local: externref local");
}

/// and cannot be passed in-place.
#[test]
fn ill_formed_in_place() {
    let locals = [externref_ty(), externref_ty()];
    let b0 = block!(storage_live(0), storage_live(1), externref_new(local(0), 1));
    let b1 = block!(call(1, &[in_place(local(0))], local(1), Some(2)));
    let b2 = block!(exit());
    let f = function(Ret::No, 0, &locals, &[b0, b1, b2]);
    let p = program(&[f, id_fn()]);
    assert_ill_formed::<WasmBasicMem>(p, "PlaceExpr::Local: externref local");
}

/// Only externref locals can be read with `ExternrefGet`.
#[test]
fn ill_formed_get() {
    let locals = [externref_ty(), <bool>::get_type()];
    let stmts = [externref_set(0, externref_get(1))];
    let p = with_externref(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(p, "ValueExpr::ExternrefGet: not an externref local");
}

/// Only externref locals can be written with `ExternrefSet`,
#[test]
fn ill_formed_set_local() {
    let locals = [externref_ty(), <bool>::get_type()];
    let stmts = [externref_set(1, externref_get(0))];
    let p = with_externref(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(p, "Statement::ExternrefSet: not an externref local");
}

/// and only with externref values.
#[test]
fn ill_formed_set_value() {
    let locals = [externref_ty()];
    let stmts = [externref_set(0, const_bool(true))];
    let p = with_externref(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(p, "Statement::ExternrefSet: value is not an externref");
}

/// No pointer can be dereferenced at externref type.
#[test]
fn ill_formed_deref() {
    let locals = [externref_ty(), raw_void_ptr_ty()];
    let stmts = [
        assign(local(1), addr_of(local(1), raw_void_ptr_ty())),
        externref_set(0, load(deref(load(local(1)), externref_ty()))),
    ];
    let p = with_externref(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(p, "PlaceExpr::Deref: externref type");
}

/// Externref cannot be a tuple field (it has no byte representation).
#[test]
fn ill_formed_tuple_field() {
    let locals = [tuple_ty(&[(size(0), externref_ty())], size(8), align(8))];
    let p = small_program(&locals, &[]);
    assert_ill_formed::<WasmBasicMem>(p, "Type::Tuple: externref field type");
}

/// Externref cannot be the unsized tail of a tuple either (it counts as sized).
#[test]
fn ill_formed_tuple_tail() {
    let locals = [unsized_tuple_ty(&[], externref_ty(), size(0), align(1), None)];
    let p = small_program(&locals, &[]);
    assert_ill_formed::<WasmBasicMem>(p, "Type::Tuple: sized unsized field type");
}

/// Externref cannot be a union field.
#[test]
fn ill_formed_union_field() {
    let locals = [union_ty(&[(size(0), externref_ty())], size(8), align(8))];
    let p = small_program(&locals, &[]);
    assert_ill_formed::<WasmBasicMem>(p, "Type::Union: externref field type");
}

/// Externref cannot be an enum variant type.
#[test]
fn ill_formed_enum_variant() {
    let locals = [enum_ty::<u8>(
        &[(0, enum_variant(externref_ty(), &[]))],
        discriminator_known(0),
        size(8),
        align(8),
    )];
    let p = small_program(&locals, &[]);
    assert_ill_formed::<WasmBasicMem>(p, "Type::Enum: externref variant type");
}

/// Externref cannot be an array element.
#[test]
fn ill_formed_array_elem() {
    let locals = [array_ty(externref_ty(), 2)];
    let p = small_program(&locals, &[]);
    assert_ill_formed::<WasmBasicMem>(p, "Type::Array: externref element type");
}

/// Externref cannot be a slice element.
#[test]
fn ill_formed_slice_elem() {
    let locals = [array_ty(slice_ty(externref_ty()), 1)];
    let p = small_program(&locals, &[]);
    assert_ill_formed::<WasmBasicMem>(p, "Type::Slice: externref element type");
}

/// Externref cannot be transmuted away: it has no bytes to reinterpret.
#[test]
fn ill_formed_transmute_from() {
    let locals = [externref_ty(), <usize>::get_type()];
    let stmts = [assign(local(1), transmute(externref_get(0), <usize>::get_type()))];
    let p = with_externref(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(p, "Cast::Transmute: externref source type");
}

/// Nothing can be transmuted into an externref.
#[test]
fn ill_formed_transmute_into() {
    let locals = [externref_ty()];
    let stmts =
        [storage_live(0), externref_set(0, transmute(const_int::<usize>(0), externref_ty()))];
    let p = small_program(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(p, "Cast::Transmute: externref target type");
}

/// Externref has no byte size to compute.
#[test]
fn ill_formed_compute_size() {
    let locals = [<usize>::get_type()];
    let stmts = [storage_live(0), assign(local(0), compute_size(externref_ty(), unit()))];
    let p = small_program(&locals, &stmts);
    assert_ill_formed::<WasmBasicMem>(
        p,
        "UnOp::ComputeSize|ComputeAlign: externref has no size or alignment",
    );
}
