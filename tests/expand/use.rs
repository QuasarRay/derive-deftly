//! Test `use` of template to allow use before definition

#![allow(dead_code)]

use derive_deftly::{define_derive_deftly, derive_deftly_adhoc, Deftly};

derive_deftly_adhoc! {
    Struct expect items:
}

#[derive(Deftly)]
#[derive_deftly(Macro, Struct)]
#[derive_deftly_adhoc]
struct Struct {}
use derive_deftly_driver_Struct;

define_derive_deftly! {
    Macro expect items:
}
use derive_deftly_template_Macro;

define_derive_deftly! {
    Struct beta_deftly, emit_use_stmt:

    $impl {
        fn from_struct() {}
    }
}

fn main() {}
