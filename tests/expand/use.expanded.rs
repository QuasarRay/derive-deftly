//! Test `use` of template to allow use before definition
#![allow(dead_code)]
use derive_deftly::{define_derive_deftly, derive_deftly_adhoc, Deftly};
#[derive_deftly(Macro, Struct)]
#[derive_deftly_adhoc]
struct Struct {}
impl Struct {
    fn from_struct() {}
}
use derive_deftly_driver_Struct;
use derive_deftly_template_Macro;
use derive_deftly_template_Struct;
fn main() {}
