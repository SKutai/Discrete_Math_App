//! Lab `division-explorer` (§1.3): descriptor and visibility switch.
//!
//! The view is `ui/div_explorer.rs` (entry point `pub fn view() -> AnyView`), the
//! browser test is `e2e/tests/foundations/division-explorer.spec.mjs`.

use dm_kit::LabInfo;

pub const ID: &str = "division-explorer";
pub const SECTION: &str = "1.3";
/// `false`: the lab is not listed on the Labs tab and not embedded in the lesson.
pub const READY: bool = true;

pub fn info() -> LabInfo {
    LabInfo {
        id: ID,
        title: "Division explorer",
        description: r"Pick integers $m$ and $n$ and watch $m$ land between two consecutive multiples of $n$: the lower one is $n \cdot q$ and the gap is the remainder $r$.",
    }
}
