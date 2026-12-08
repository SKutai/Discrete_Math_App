//! Discrete Math Lab: logic and sets, Notes §1.5-1.6 and §2.1-2.2.
//!
//! * `engine`: pure Rust, no UI dependencies, exhaustively tested.
//! * `content`: lessons, puzzles and practice generators as dm-kit data.
//! * `ui`: lab views (Leptos), behind the `ui` feature.

pub mod content;
pub mod engine;
#[cfg(feature = "ui")]
pub mod ui;

pub use content::sections;
#[cfg(feature = "ui")]
pub use ui::lab_view;
