//! Small private widgets shared by the labs of this area.
//!
//! These are minimal stand-ins for the platform's `FormulaInput` and friends;
//! switch to the shared versions once they exist on `main`.

mod formula_input;

pub use formula_input::{FormulaError, FormulaInput, SymbolKey};

/// Inline style for the small buttons of the labs (the shared stylesheet has none yet).
pub const BTN_STYLE: &str = "cursor:pointer;padding:4px 10px;border:1px solid var(--line);border-radius:8px;background:var(--panel);color:var(--ink);";
/// Same, for a toggled-on button.
pub const BTN_ON_STYLE: &str = "cursor:pointer;padding:4px 10px;border:1px solid var(--accent);border-radius:8px;background:var(--accent-soft);color:var(--accent);font-weight:600;";
