//! Lab `bezout` (§1.3): descriptor and visibility switch.
//!
//! The view is `ui/bezout.rs` (entry point `pub fn view() -> AnyView`), the
//! browser test is `e2e/tests/foundations/bezout.spec.mjs`.

use dm_kit::LabInfo;

pub const ID: &str = "bezout";
pub const SECTION: &str = "1.3";
/// `false`: the lab is not listed on the Labs tab and not embedded in the lesson.
pub const READY: bool = false;

pub fn info() -> LabInfo {
    LabInfo {
        id: ID,
        title: "Bézout certificate",
        description: r"Pick non-zero integers $m$ and $n$ and see $d = \gcd(m, n)$ together with integers $s, t$ such that $d = s \cdot m + t \cdot n$.",
    }
}
