//! Lab `abs-triangle` (§1.2): descriptor and visibility switch.
//!
//! The view is `ui/abs_triangle.rs` (entry point `pub fn view() -> AnyView`), the
//! browser test is `e2e/tests/foundations/abs-triangle.spec.mjs`.

use dm_kit::LabInfo;

pub const ID: &str = "abs-triangle";
pub const SECTION: &str = "1.2";
/// `false`: the lab is not listed on the Labs tab and not embedded in the lesson.
pub const READY: bool = false;

pub fn info() -> LabInfo {
    LabInfo {
        id: ID,
        title: "Absolute value and the triangle inequality",
        description: r"Enter two numbers $x$ and $y$ and compare $|x + y|$ with $|x| + |y|$, with the sign case that applies.",
    }
}
