#![feature(dropck_eyepatch)]

pub struct Pair<'a, T, U>(pub &'a T, pub U);

unsafe impl<#[may_dangle] 'a, #[may_dangle] T, U> Drop for Pair<'a, T, U> {
    fn drop(&mut self) {}
}
