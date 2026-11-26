//! Test `use` of template to allow use before definition
#![allow(dead_code)]
use derive_deftly::{define_derive_deftly, derive_deftly_adhoc, Deftly};
#[derive_deftly(Macro, Struct, m::InMod)]
#[derive_deftly_adhoc]
struct Struct {}
impl Struct {
    fn from_struct() {}
}
impl Struct {
    fn from_m() {}
}
use derive_deftly_driver_Struct;
use derive_deftly_template_Macro;
use derive_deftly_template_Struct;
mod m {
    use derive_deftly::define_derive_deftly;
    pub(crate) use derive_deftly_template_InMod;
}
fn main() {}
