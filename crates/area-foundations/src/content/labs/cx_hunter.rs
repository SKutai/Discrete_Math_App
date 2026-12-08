//! Lab `cx-hunter` (§1.4): descriptor and visibility switch.
//!
//! The view is `ui/cx_hunter.rs` (entry point `pub fn view() -> AnyView`), the
//! browser test is `e2e/tests/foundations/cx-hunter.spec.mjs`.

use dm_kit::LabInfo;

pub const ID: &str = "cx-hunter";
pub const SECTION: &str = "1.4";
/// `false`: the lab is not listed on the Labs tab and not embedded in the lesson.
pub const READY: bool = false;

pub fn info() -> LabInfo {
    LabInfo {
        id: ID,
        title: "Counterexample hunter",
        description: r"Pick a claim, test values of its variables, and see whether a value is a counterexample: the hypothesis must hold and the conclusion must fail.",
    }
}
