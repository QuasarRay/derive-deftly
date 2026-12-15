//! Tests for Xmeta etc. edge cases

#![allow(dead_code, unused_variables)]

use derive_deftly::{derive_deftly_adhoc, Deftly};

#[derive(Deftly)]
#[derive_deftly_adhoc]
#[deftly(block_expr = { let val = 42; val })]
#[deftly(xatt = deftly(Copy), xatt = deftly(Clone))]
#[deftly(xatt = { deftly(Eq, PartialEq), deftly(Hash) })]
#[deftly(xatt = { #[deftly(Ord)] #[deftly(PartialOrd)] })]
#[deftly(xatt =
         /// doc comment bare 1
         /// doc comment bare 2
)]
#[deftly(xatt = {
    /// doc comment braced 1
    /// doc comment braced 2
} )]
struct IgnoredThings {
    #[deftly(prefix = "pfx")]
    #[deftly(multi(hi, there(wombat), path::suffix = "sfx"))]
    #[deftly(mixed(inner = "yes"), mixed = "no")]
    f: String,
}

derive_deftly_adhoc! {
    IgnoredThings beta_deftly, meta_quoted strip:

  $(
    // normal fmeta parsing
    fn $<just_  ${fmeta(prefix)} _prefix>() {}

    // we can pick out "hi" even though the list contains other stuff
    ${if fmeta(multi(hi)) {
      fn $<multi_hi_ ${fmeta(prefix)}>() {}
    }}

    // we can pick out "path::suffix" too
    fn $<just_suffix_ ${fmeta(multi(path::suffix))}>() {}

    // Ignores the mixed(inner) = "yes" and finds the "no"
    fn $<mixed_ ${fmeta(mixed)}>() {}
    // Ignores the mixed = "no" and finds the inner
    fn $<mixed_ ${fmeta(mixed(inner))}>() {}

    ${if fmeta(multi(hi)) {
        fn ${fmeta(multi(hi))
             as ident,
             default { defaulted_hi }}() {}
    }}
  )

    fn ${tmeta(absent) as ident, default { defaulted }}() {}

    const BLOCK_EXPR: i32 = ${tmeta(block_expr) as expr};

    #[derive(Deftly)]
    #[derive_deftly_adhoc]
    ${tmeta(xatt) as attrs}
    struct X;
}

fn main() {}
