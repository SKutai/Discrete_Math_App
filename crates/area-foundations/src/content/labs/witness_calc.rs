//! Lab `witness-calc` (§1.2): descriptor and visibility switch.
//!
//! The view is `ui/witness_calc.rs` (entry point `pub fn view() -> AnyView`), the
//! browser test is `e2e/tests/foundations/witness-calc.spec.mjs`.

use dm_kit::LabInfo;

pub const ID: &str = "witness-calc";
pub const SECTION: &str = "1.2";
/// `false`: the lab is not listed on the Labs tab and not embedded in the lesson.
pub const READY: bool = false;

pub fn info() -> LabInfo {
    LabInfo {
        id: ID,
        title: "Witness calculator",
        description: r"Run a proof from Section 1.2 on your own numbers and see the witness it constructs.",
    }
}
