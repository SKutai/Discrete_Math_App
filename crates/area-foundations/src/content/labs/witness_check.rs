//! Lab `witness-check` (§1.4): descriptor and visibility switch.
//!
//! The view is `ui/witness_check.rs` (entry point `pub fn view() -> AnyView`), the
//! browser test is `e2e/tests/foundations/witness-check.spec.mjs`.

use dm_kit::LabInfo;

pub const ID: &str = "witness-check";
pub const SECTION: &str = "1.4";
/// `false`: the lab is not listed on the Labs tab and not embedded in the lesson.
pub const READY: bool = false;

pub fn info() -> LabInfo {
    LabInfo {
        id: ID,
        title: "Witness checker",
        description: r"Propose a witness for an existence claim and see the checks it has to pass.",
    }
}
