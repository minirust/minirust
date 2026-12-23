#![feature(never_type)]
#![feature(decl_macro)]
#![feature(try_blocks)]
#![feature(freeze)]

extern crate minirust_rs;

pub use minirust_rs::libspecr::hidden::*;
pub use minirust_rs::libspecr::prelude::*;
pub use minirust_rs::libspecr::*;

pub use minirust_rs::lang::*;
pub use minirust_rs::mem::*;
pub use minirust_rs::prelude::NdResult;
pub use minirust_rs::prelude::*;

pub use std::format;
pub use std::marker::Freeze;
pub use std::result::Result;
pub use std::string::String;

pub mod build;
pub mod cli;
pub mod json;
pub mod mock_write;
pub mod pretty;
pub mod run;

pub type DefaultTarget = x86_64;
pub type BasicMem = BasicMemory<DefaultTarget>;
pub type TreeBorrowMem = TreeBorrowsMemory<DefaultTarget>;
pub type WasmBasicMem = BasicMemory<wasm64>;
pub type WasmTreeBorrowMem = TreeBorrowsMemory<wasm64>;
