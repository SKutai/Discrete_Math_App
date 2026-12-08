//! Parse errors. Spans are character (not byte) ranges into the input.

use super::expr::BinOp;
use std::fmt;
use std::ops::Range;

/// Longest accepted input, in characters.
pub const MAX_LEN: usize = 300;
/// Deepest accepted nesting (brackets plus stacked prefix negations).
pub const MAX_DEPTH: usize = 64;
/// Most distinct variables in one parsed expression.
pub const MAX_VARS: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    UnexpectedChar,
    UnexpectedEnd,
    UnexpectedToken,
    UnbalancedBracket,
    /// Two different operators of the middle level without brackets; `b` is the second one.
    AmbiguousMix {
        a: BinOp,
        b: BinOp,
    },
    NonAssociativeChain,
    /// A symbol of the other mode (hint says what to use instead).
    WrongMode,
    /// Reserved for UIs that let people name things; the parser itself never reports it.
    ReservedName,
    TooLong,
    TooDeep,
    TooManyVars,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub kind: ErrorKind,
    /// Character range to underline (may be empty, positioned at the end of input).
    pub span: Range<usize>,
    /// Explanation including how to fix it.
    pub message: String,
}

impl ParseError {
    pub fn new(kind: ErrorKind, span: Range<usize>, message: impl Into<String>) -> Self {
        ParseError {
            kind,
            span,
            message: message.into(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ParseError {}
