//! Discrete Math Lab: relations, Notes §3.1-3.3.
//!
//! * `engine`: pure Rust, no UI dependencies, exhaustively tested.
//! * `content`: lessons, puzzles and practice generators as dm-kit data.
//! * `ui`: lab views (Leptos), behind the `ui` feature.

pub mod checker;
pub mod content;
pub mod engine;
pub mod explorer;
#[cfg(feature = "ui")]
pub mod ui;

pub use content::sections;
#[cfg(feature = "ui")]
pub use ui::lab_view;
