//! Lab `def-checker` (§1.1): descriptor and visibility switch.
//!
//! The view is `ui/def_checker.rs` (entry point `pub fn view() -> AnyView`), the
//! browser test is `e2e/tests/foundations/def-checker.spec.mjs`.

use dm_kit::LabInfo;

pub const ID: &str = "def-checker";
pub const SECTION: &str = "1.1";
/// `false`: the lab is not listed on the Labs tab and not embedded in the lesson.
pub const READY: bool = false;

pub fn info() -> LabInfo {
    LabInfo {
        id: ID,
        title: "Definition checker",
        description: r"Choose a definition from Section 1.1, enter integers, and see a certificate for why the definition does or does not apply.",
    }
}
