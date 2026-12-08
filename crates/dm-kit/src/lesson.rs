//! Lesson blocks and notes citations.
//!
//! Lesson content is written as Rust data with `r"..."` strings (TeX
//! backslashes need no escaping). Build blocks with the constructors and add a
//! citation with [`Block::cite`]:
//!
//! ```
//! use dm_kit::{Block, Cite, ResultKind};
//! let b = Block::result(ResultKind::Theorem, Some("Division Algorithm"), r"Let $n > 0$ ...", None)
//!     .cite(Cite::item("1.3", "Theorem 1.3.0.1", 23));
//! assert_eq!(b.cite.unwrap().render(), "Notes §1.3, Theorem 1.3.0.1 (p. 23)");
//! ```

/// A reference into the course notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cite {
    /// Section number, e.g. `"1.3"`.
    pub section: &'static str,
    /// Numbered item, e.g. `"Theorem 1.3.0.1"`; `None` for unnumbered text.
    pub item: Option<&'static str>,
    /// Printed page (= PDF page).
    pub page: u16,
}

impl Cite {
    /// A numbered item.
    pub const fn item(section: &'static str, item: &'static str, page: u16) -> Self {
        Cite {
            section,
            item: Some(item),
            page,
        }
    }

    /// Unnumbered text of a section.
    pub const fn section(section: &'static str, page: u16) -> Self {
        Cite {
            section,
            item: None,
            page,
        }
    }

    /// `Notes §1.3, Theorem 1.3.0.1 (p. 23)` or `Notes §1.3 (p. 24)`.
    pub fn render(&self) -> String {
        match self.item {
            Some(item) => format!("Notes §{}, {} (p. {})", self.section, item, self.page),
            None => format!("Notes §{} (p. {})", self.section, self.page),
        }
    }
}

/// The flavour of a stated result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    Theorem,
    Proposition,
    Lemma,
    Corollary,
}

impl ResultKind {
    pub fn label(self) -> &'static str {
        match self {
            ResultKind::Theorem => "Theorem",
            ResultKind::Proposition => "Proposition",
            ResultKind::Lemma => "Lemma",
            ResultKind::Corollary => "Corollary",
        }
    }
}

/// What a block shows. All text fields are rich text (`$...$` math allowed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    /// A sub-heading inside the lesson.
    Heading(&'static str),
    Paragraph(&'static str),
    Definition {
        term: &'static str,
        body: &'static str,
    },
    Result {
        kind: ResultKind,
        /// Optional name, e.g. "Division Algorithm".
        name: Option<&'static str>,
        statement: &'static str,
        proof: Option<&'static str>,
    },
    Example {
        title: Option<&'static str>,
        body: &'static str,
    },
    Remark(&'static str),
    /// A common mistake and how to avoid it.
    Pitfall(&'static str),
    /// TeX source without delimiters, shown in display style.
    DisplayMath(&'static str),
    /// Embeds the lab with this id (must exist in the same section).
    Lab(&'static str),
    /// Embeds the puzzle with this id (must exist in the same section).
    Puzzle(&'static str),
    /// Embeds the practice generator with this id (must exist in the same section).
    Practice(&'static str),
}

/// One lesson block plus an optional notes citation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub cite: Option<Cite>,
    /// Marks material that is not from the notes ("(our addition)").
    pub ours: bool,
}

impl Block {
    pub const fn new(kind: BlockKind) -> Self {
        Block {
            kind,
            cite: None,
            ours: false,
        }
    }
    pub const fn heading(text: &'static str) -> Self {
        Self::new(BlockKind::Heading(text))
    }
    pub const fn paragraph(text: &'static str) -> Self {
        Self::new(BlockKind::Paragraph(text))
    }
    pub const fn definition(term: &'static str, body: &'static str) -> Self {
        Self::new(BlockKind::Definition { term, body })
    }
    pub const fn result(
        kind: ResultKind,
        name: Option<&'static str>,
        statement: &'static str,
        proof: Option<&'static str>,
    ) -> Self {
        Self::new(BlockKind::Result {
            kind,
            name,
            statement,
            proof,
        })
    }
    pub const fn example(title: Option<&'static str>, body: &'static str) -> Self {
        Self::new(BlockKind::Example { title, body })
    }
    pub const fn remark(text: &'static str) -> Self {
        Self::new(BlockKind::Remark(text))
    }
    pub const fn pitfall(text: &'static str) -> Self {
        Self::new(BlockKind::Pitfall(text))
    }
    pub const fn display_math(tex: &'static str) -> Self {
        Self::new(BlockKind::DisplayMath(tex))
    }
    pub const fn lab(id: &'static str) -> Self {
        Self::new(BlockKind::Lab(id))
    }
    pub const fn puzzle(id: &'static str) -> Self {
        Self::new(BlockKind::Puzzle(id))
    }
    pub const fn practice(id: &'static str) -> Self {
        Self::new(BlockKind::Practice(id))
    }

    /// Attaches a notes citation.
    pub const fn cite(mut self, cite: Cite) -> Self {
        self.cite = Some(cite);
        self
    }

    /// Marks the block as our own addition (not in the notes).
    pub const fn our_addition(mut self) -> Self {
        self.ours = true;
        self
    }

    /// Every rich-text string of this block (for TeX checks). A
    /// [`BlockKind::DisplayMath`] is returned wrapped in `$$...$$`.
    pub fn texts(&self) -> Vec<String> {
        match &self.kind {
            BlockKind::Heading(t)
            | BlockKind::Paragraph(t)
            | BlockKind::Remark(t)
            | BlockKind::Pitfall(t) => vec![t.to_string()],
            BlockKind::Definition { term, body } => vec![term.to_string(), body.to_string()],
            BlockKind::Result {
                name,
                statement,
                proof,
                ..
            } => name
                .iter()
                .chain(std::iter::once(statement))
                .chain(proof.iter())
                .map(|s| s.to_string())
                .collect(),
            BlockKind::Example { title, body } => title
                .iter()
                .chain(std::iter::once(body))
                .map(|s| s.to_string())
                .collect(),
            BlockKind::DisplayMath(tex) => vec![format!("$${tex}$$")],
            BlockKind::Lab(_) | BlockKind::Puzzle(_) | BlockKind::Practice(_) => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn citation_rendering() {
        assert_eq!(
            Cite::item("1.3", "Theorem 1.3.0.1", 23).render(),
            "Notes §1.3, Theorem 1.3.0.1 (p. 23)"
        );
        assert_eq!(Cite::section("1.3", 24).render(), "Notes §1.3 (p. 24)");
    }

    #[test]
    fn block_texts() {
        let b = Block::result(ResultKind::Lemma, Some("L"), "s", Some("p"))
            .cite(Cite::section("1.3", 1));
        assert_eq!(b.texts(), vec!["L", "s", "p"]);
        assert!(b.cite.is_some());
        assert_eq!(Block::display_math("x").texts(), vec!["$$x$$"]);
        assert!(Block::lab("l").texts().is_empty());
        assert_eq!(Block::example(None, "e").texts(), vec!["e"]);
        const OURS: Block = Block::remark("r").our_addition();
        assert!(OURS.ours);
        assert!(!Block::remark("r").ours);
        assert_eq!(OURS.texts(), vec!["r"]);
        assert_eq!(ResultKind::Corollary.label(), "Corollary");
    }
}
