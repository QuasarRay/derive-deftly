//! Examples / test cases for identifier pasting.
//!
//! Refer to `idpaste.expanded.rs` to see what this generates.
#![allow(dead_code, unused_variables)]
use derive_deftly::{define_derive_deftly, derive_deftly_adhoc, Deftly};
#[derive_deftly_adhoc]
struct DataType {
    field: String,
}
const FIELD_NAMES: &[&str] = &["field"];
#[derive_deftly(ExpandsToMacroInvocation[expect expr])]
struct MisplacedOptionExpr;
fn from_mac() {}
fn main() {}
