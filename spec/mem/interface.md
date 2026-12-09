# MiniRust Memory Interface

The purpose of this document is to describe the interface between a MiniRust program and memory.

The interface shown below already makes several key decisions.
It is not intended to be able to support *any imaginable* memory model, but rather start the process of reducing the design space of what we consider a "reasonable" memory model for Rust.
For example, it explicitly acknowledges that pointers are not just integers and that [uninitialized memory is special][uninit] (both are true for C and C++ as well but you have to read the standard very careful, and consult [defect report responses](http://www.open-std.org/jtc1/sc22/wg14/www/docs/dr_260.htm), to see this).
Another key property of the interface presented below is that it is *untyped*.
This implies that in MiniRust, *operations are typed, but memory is not* - a key difference to C and C++ with their type-based strict aliasing rules.

[uninit]: https://www.ralfj.de/blog/2019/07/14/uninit.html

## Abstract Bytes

The unit of communication between the memory model and the rest of the program is a *byte*.
To distinguish our MiniRust bytes from `u8`, we will call them "abstract bytes".
Abstract bytes differ from `u8` to support representing uninitialized Memory and to support maintaining pointer provenance when pointers are stored in memory.
We define the `AbstractByte` type as follows, where `Provenance` will later be instantiated with the `Memory::Provenance` associated type.

```rust
pub enum AbstractByte<Provenance> {
    /// An uninitialized byte.
    Uninit,
    /// A regular initialized data byte.
    Data(u8),
    /// A byte that is part of a pointer.
    PointerFrag {
        /// The pointer this byte is a part of.
        ptr: ThinPointer<Provenance>,
        /// The position of this byte in the pointer. Always in the range `0..PTR_SIZE`.
        pos: Int,
    }
}

impl<Provenance> AbstractByte<Provenance> {
    pub fn data<T: Target>(self) -> Option<u8> {
        match self {
            AbstractByte::Uninit => None,
            AbstractByte::Data(data) => Some(data),
            AbstractByte::PointerFrag { ptr, pos } => {
                let bytes_data = T::ENDIANNESS.encode(Signedness::Unsigned, T::PTR_SIZE, ptr.addr).unwrap();
                Some(bytes_data[pos])
            }
        }
    }

    pub fn pointer_frag(self) -> Option<(ThinPointer<Provenance>, Int)> {
        match self {
            AbstractByte::PointerFrag { ptr, pos } => Some((ptr, pos)),
            _ => None,
        }
    }
}
```

## Memory interface

The MiniRust memory interface is described by the following (not-yet-complete) trait definition.
A memory model can be configured through parameters that toggle specific or experimental behavior, such as enabling implicit writes in the Tree Borrows memory model.
These parameters are bundled into the `Params` associated type and passed to the `new` function at construction time:

```rust
/// The "kind" of an allocation is used to distinguish, for instance, stack from heap memory.
pub enum AllocationKind {
    /// Memory for a stack variable.
    Stack,
    /// Memory allocated with the AM heap intrinsics.
    Heap,
    /// Memory for a global variable.
    Global,
    /// Memory for a function.
    Function,
    /// Memory for a vtable.
    VTable,
}

/// *Note*: All memory operations can be non-deterministic, which means that
/// executing the same operation on the same memory can have different results.
/// We also let read operations potentially mutate memory (they actually can
/// change the current state in concurrent memory models and in Stacked Borrows).
pub trait Memory {
    /// The target information.
    /// This doesn't really belong to the memory, but avoids having to quantify over both
    /// memory and target everywhere.
    type T: Target;

    /// The type of pointer provenance.
    type Provenance;

    /// Extra information for each stack frame.
    type FrameExtra;

    /// Parameters controlling memory model behavior, passed at construction time.
    type Params: Default;

    /// Create a new instance of the memory model with the given parameters.
    fn new(params: Self::Params) -> Self;

    /// Create a new allocation.
    /// The initial contents of the allocation are `AbstractByte::Uninit`.
    ///
    /// This is the only non-deterministic operation in the memory interface.
    fn allocate(&mut self, kind: AllocationKind, size: Size, align: Align) -> NdResult<ThinPointer<Self::Provenance>>;

    /// Remove an allocation.
    fn deallocate(&mut self, ptr: ThinPointer<Self::Provenance>, kind: AllocationKind, size: Size, align: Align) -> Result;

    /// Write some bytes to memory.
    fn store(&mut self, ptr: ThinPointer<Self::Provenance>, bytes: List<AbstractByte<Self::Provenance>>, align: Align) -> Result;

    /// Read some bytes from memory.
    ///
    /// Needs `&mut self` because in the aliasing model, reading changes the machine state.
    fn load(&mut self, ptr: ThinPointer<Self::Provenance>, len: Size, align: Align) -> Result<List<AbstractByte<Self::Provenance>>>;

    /// Test whether the given pointer is dereferenceable for the given size.
    fn dereferenceable(&self, ptr: ThinPointer<Self::Provenance>, len: Size) -> Result;

    /// A derived form of `dereferenceable` that works with a signed notion of "length".
    fn signed_dereferenceable(&self, ptr: ThinPointer<Self::Provenance>, len: Int) -> Result {
        if len > 0 {
            self.dereferenceable(ptr, Size::from_bytes(len).unwrap())
        } else {
            // Compute a pointer to the beginning of the range, and check `dereferenceable` from there.
            let begin_ptr = ThinPointer { addr: ptr.addr + len, ..ptr };
            // `ptr.addr + len` might be negative, but then `dereferenceable` will surely fail.
            self.dereferenceable(begin_ptr, Size::from_bytes(-len).unwrap())
        }
    }

    /// Retag the given pointer, which has the given type.
    /// `fn_entry` indicates whether this is one of the special retags that happen
    /// right at the top of each function.
    ///
    /// This can assume the pointer satisfies the language invariant,
    /// in particular, it must be `dereferenceable` for its size.
    /// Violating this or breaking this for the return value is a spec bug.
    ///
    /// The `vtable_lookup` is given, since computing the size and UnsafeCell positions
    /// requires information about vtables.
    ///
    /// Return the retagged pointer.
    fn retag_ptr(
        &mut self,
        _frame_extra: &mut Self::FrameExtra,
        ptr: Pointer<Self::Provenance>,
        _ptr_type: PtrType,
        _fn_entry: bool,
        _fn_implicit_writes: bool,
        _vtable_lookup: impl Fn(ThinPointer<Self::Provenance>) -> crate::lang::VTable + Copy,
    ) -> Result<Pointer<Self::Provenance>> {
        ret(ptr)
    }

    /// Create the extra information for a stack frame.
    fn new_call() -> Self::FrameExtra;

    /// Memory model hook invoked at the end of each function call.
    fn end_call(&mut self, _extra: Self::FrameExtra) -> Result { ret(()) }

    /// Check if there are any memory leaks.
    fn leak_check(&self) -> Result;
}
```

This is a very basic memory interface that is incomplete in at least the following ways:

* To represent concurrency, many operations need to take a "thread ID" and `load` and `store` need to take an [`Option<Ordering>`] (with `None` indicating non-atomic accesses).
* Maybe we want operations that can compare pointers without casting them to integers. Or else we decide only the address can matter for comparison.

[`Ordering`]: https://doc.rust-lang.org/nightly/core/sync/atomic/enum.Ordering.html
