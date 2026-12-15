//! Miscellaneous tests for recent compilers only
use derive_deftly::{derive_deftly_adhoc, Deftly};
#[derive_deftly_adhoc]
#[deftly(xatt = ::std::derive(Deftly), xatt = derive_deftly_adhoc)]
struct Driver;
#[derive_deftly_adhoc]
struct Derived;
fn main() {}
