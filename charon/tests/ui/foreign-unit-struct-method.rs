//@ aux-crate=unit_struct.rs
//@ charon-args=--start-from=unit_struct::Unit::method
//! Tests that we can start from a method of a unit struct from another crate. The struct shares
//! its name with its constructor, which must not be searched for children.
extern crate unit_struct;
