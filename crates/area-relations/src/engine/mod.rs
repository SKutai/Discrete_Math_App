//! Relations engine (Notes §3.1–3.3): finite relations as bit matrices, the four properties of
//! Definition 3.1.0.5 (p. 65) with exact witnesses, closures, partitions and integer rules.
//!
//! Pure `std`, no `unsafe`, and no function panics on any input.

pub mod integers;
pub mod partition;
pub mod partition_lab;
pub mod properties;
pub mod relation;
pub mod report;

pub use integers::*;
pub use partition::*;
pub use properties::*;
pub use relation::*;
