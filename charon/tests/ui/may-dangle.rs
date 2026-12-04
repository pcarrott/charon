//@ aux-crate=may-dangle-aux.rs
//@ charon-args=--include=may_dangle_aux
//! Tests that `#[may_dangle]` is recorded on the generic parameters of `Drop` impls, both of this
//! crate and of another one, whose generic parameters have no attributes in crate metadata.
#![feature(dropck_eyepatch)]
extern crate may_dangle_aux;

pub struct Local<'a, T, U>(&'a T, U);

unsafe impl<'a, T, #[may_dangle] U> Drop for Local<'a, T, U> {
    fn drop(&mut self) {}
}

pub fn drop_both(_: Local<'_, u8, u16>, _: may_dangle_aux::Pair<'_, u8, u16>) {}
