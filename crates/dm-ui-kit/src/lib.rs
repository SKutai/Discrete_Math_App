//! dm-ui-kit: the shared Leptos UI of Discrete Math Lab.
//!
//! * [`Math`], [`RichText`], [`rich_text`]: KaTeX typesetting of `$...$` text.
//! * [`LessonView`]: renders a section's lesson blocks.
//! * [`PuzzleWidget`], [`PracticeWidget`]: interactive puzzle and practice.
//! * [`LabFrame`] (optional `id`, `testid`), [`VerdictLine`], [`WhyPanel`]: the frame every lab uses.
//! * [`FormulaInput`] (symbol palette, error underline, [`insert_at`]) and [`TruthGrid`] ([`GridColumn`], [`GridLabels`], [`next_value`], [`move_focus`]).
//! * [`gallery`]: the developer-only `kit` section that shows the widgets.
//! * [`ArrowDiagram`] ([`ArrowNode`], [`Arrow`], pure helpers [`node_center`], [`arrow_endpoints`]) and [`RelationDigraph`] ([`circle_layout`], [`clean_edges`]): SVG diagrams of functions and relations.
//! * [`VennSvg`] (two or three sets; region = membership bitmask; pure helpers [`region_masks`], [`region_name`], [`region_label_pos`], [`mask_of`]).
//! * [`svg::NumberLine`]: an SVG number line.
//! * [`Progress`]: progress in localStorage, provided through context.

mod arrow_diagram;
mod digraph;
mod formula;
pub mod gallery;
mod katex;
mod lab;
mod lesson;
mod math;
mod practice;
mod progress;
mod puzzle;
pub mod svg;
mod truth_grid;
mod venn;

pub use arrow_diagram::{
    arrow_endpoints, node_center, valid_arrows, Arrow, ArrowDiagram, ArrowNode,
};
pub use digraph::{circle_layout, clean_edges, DigraphNode, RelationDigraph};
pub use formula::{insert_at, split_span, symbol_name, FormulaInput, DEFAULT_SYMBOLS};
pub use lab::{lab_testid, LabFrame, VerdictLine, WhyPanel};
pub use lesson::{LabResolver, LessonView};
pub use math::{rich_text, Math, RichText};
pub use practice::PracticeWidget;
pub use progress::Progress;
pub use puzzle::PuzzleWidget;
pub use truth_grid::{key_value, move_focus, next_value, GridColumn, GridLabels, TruthGrid};
pub use venn::{
    mask_of, move_mask, normalize_labels, point_mask, region_label_pos, region_masks, region_name,
    shade_class, venn_circles, VennSvg,
};

/// Parses a typed integer for labs: trims, accepts `+` and the Unicode minus.
pub fn parse_lab_int(text: &str) -> Option<i64> {
    dm_kit::practice::parse_int(text).ok()
}
