#![no_std]
#![allow(clippy::fallible_impl_from, clippy::missing_panics_doc)]
extern crate alloc;
extern crate std;

pub mod md5;
mod num_parse;
mod part;

pub use crate::{
    num_parse::{FromSigned, FromUnsigned},
    part::PartAnswer,
};
