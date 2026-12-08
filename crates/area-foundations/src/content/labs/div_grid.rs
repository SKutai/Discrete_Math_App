//! Lab `div-grid` (§1.1): descriptor and visibility switch.
//!
//! The view is `ui/div_grid.rs` (entry point `pub fn view() -> AnyView`), the
//! browser test is `e2e/tests/foundations/div-grid.spec.mjs`.

use dm_kit::LabInfo;

pub const ID: &str = "div-grid";
pub const SECTION: &str = "1.1";
/// `false`: the lab is not listed on the Labs tab and not embedded in the lesson.
pub const READY: bool = false;

pub fn info() -> LabInfo {
    LabInfo {
        id: ID,
        title: "Divisibility grid",
        description: r"A grid of divisors $b$ and integers $a$: move over the cells to see whether $b \mid a$ and why.",
    }
}
