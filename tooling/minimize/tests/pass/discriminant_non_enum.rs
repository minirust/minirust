#![feature(core_intrinsics)]
#![allow(internal_features, enum_intrinsics_non_enums)]
use std::intrinsics::discriminant_value;
use std::mem::discriminant;

fn main() {
    // Types other than enums have discriminant 0.
    assert!(discriminant_value(&5i32) == 0);
    assert!(discriminant_value(&(1u8, 2u16)) == 0);
    assert!(discriminant(&1) == discriminant(&2));
}
