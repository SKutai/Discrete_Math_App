//! Truth tables.

use super::eval::{eval, Assignment};
use super::expr::{subformulas, vars, Expr, Mode};
use super::print::to_tex;
use std::fmt;

/// Most variables a displayed table may have (32 rows).
pub const MAX_TABLE_VARS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowOrder {
    /// TT, TF, FT, FF; for three variables TTT, TTF, TFT, TFF, FTT, FTF, FFT, FFF.
    Standard,
    /// The notes' order. Only three variables differ from `Standard`:
    /// TTT, TTF, TFT, FTT, TFF, FFT, FTF, FFF (Notes §1.5, p. 39).
    Notes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableError {
    TooManyVars { found: usize, max: usize },
}

impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableError::TooManyVars { found, max } => write!(
                f,
                "A truth table with {found} variables would be too large; at most {max} are shown."
            ),
        }
    }
}

impl std::error::Error for TableError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub expr: Expr,
    /// KaTeX source of the column header.
    pub tex: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub assignment: Assignment,
    /// One value per column, same order as `TruthTable::columns`.
    pub values: Vec<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TruthTable {
    /// Input variables, alphabetical.
    pub vars: Vec<char>,
    /// Intermediate subformulas (post-order, no repeats) and, last, the target.
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
}

impl TruthTable {
    /// Values of the target (last column).
    pub fn target(&self) -> Vec<bool> {
        self.rows
            .iter()
            .map(|r| r.values.last().copied().unwrap_or(false))
            .collect()
    }

    /// Index of the row with exactly this assignment (rows are keyed by assignment, not position).
    pub fn row_index(&self, a: &[(char, bool)]) -> Option<usize> {
        self.rows.iter().position(|r| {
            self.vars
                .iter()
                .all(|v| lookup(&r.assignment, *v) == lookup(a, *v))
        })
    }
}

fn lookup(a: &[(char, bool)], v: char) -> Option<bool> {
    a.iter().find(|(c, _)| *c == v).map(|(_, b)| *b)
}

/// All assignments of `n` variables as bool rows (true = T). Empty for `n > 16`.
pub fn rows(n: usize, order: RowOrder) -> Vec<Vec<bool>> {
    if n > 16 {
        return Vec::new();
    }
    if order == RowOrder::Notes && n == 3 {
        const NOTES: [[bool; 3]; 8] = [
            [true, true, true],
            [true, true, false],
            [true, false, true],
            [false, true, true],
            [true, false, false],
            [false, false, true],
            [false, true, false],
            [false, false, false],
        ];
        return NOTES.iter().map(|r| r.to_vec()).collect();
    }
    (0..1usize << n)
        .map(|i| (0..n).map(|j| (i >> (n - 1 - j)) & 1 == 0).collect())
        .collect()
}

/// Truth table of `e` over its own variables.
pub fn truth_table(e: &Expr, order: RowOrder) -> Result<TruthTable, TableError> {
    let vs = vars(e);
    if vs.len() > MAX_TABLE_VARS {
        return Err(TableError::TooManyVars {
            found: vs.len(),
            max: MAX_TABLE_VARS,
        });
    }
    let mut exprs = subformulas(e);
    if exprs.is_empty() {
        exprs.push(e.clone());
    }
    let columns: Vec<Column> = exprs
        .into_iter()
        .map(|x| Column {
            tex: to_tex(&x, Mode::Logic),
            expr: x,
        })
        .collect();
    let rows = rows(vs.len(), order)
        .into_iter()
        .map(|bits| {
            let assignment: Assignment = vs.iter().copied().zip(bits).collect();
            let values = columns.iter().map(|c| eval(&c.expr, &assignment)).collect();
            Row { assignment, values }
        })
        .collect();
    Ok(TruthTable {
        vars: vs,
        columns,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::parser::parse;

    fn tt(s: &str, o: RowOrder) -> TruthTable {
        truth_table(&parse(s, Mode::Logic).unwrap(), o).unwrap()
    }
    fn col(t: &TruthTable, i: usize) -> String {
        t.rows
            .iter()
            .map(|r| if r.values[i] { 'T' } else { 'F' })
            .collect()
    }
    fn row_labels(t: &TruthTable) -> Vec<String> {
        t.rows
            .iter()
            .map(|r| {
                r.assignment
                    .iter()
                    .map(|(_, b)| if *b { 'T' } else { 'F' })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn row_orders() {
        let lab = |o, n| {
            rows(n, o)
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|b| if *b { 'T' } else { 'F' })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(lab(RowOrder::Standard, 2), ["TT", "TF", "FT", "FF"]);
        assert_eq!(lab(RowOrder::Notes, 2), ["TT", "TF", "FT", "FF"]);
        assert_eq!(
            lab(RowOrder::Standard, 3),
            ["TTT", "TTF", "TFT", "TFF", "FTT", "FTF", "FFT", "FFF"]
        );
        assert_eq!(
            lab(RowOrder::Notes, 3),
            ["TTT", "TTF", "TFT", "FTT", "TFF", "FFT", "FTF", "FFF"]
        );
        assert_eq!(lab(RowOrder::Standard, 0), [""]);
        assert_eq!(lab(RowOrder::Standard, 1), ["T", "F"]);
        assert!(rows(17, RowOrder::Standard).is_empty());
    }

    #[test]
    fn notes_tables_for_connectives() {
        // Notes §1.5, pp. 35-38.
        assert_eq!(col(&tt("X | Y", RowOrder::Standard), 0), "TTTF");
        assert_eq!(col(&tt("X & Y", RowOrder::Standard), 0), "TFFF");
        assert_eq!(col(&tt("~X", RowOrder::Standard), 0), "FT");
        assert_eq!(col(&tt("X => Y", RowOrder::Standard), 0), "TFTT");
        assert_eq!(col(&tt("X <=> Y", RowOrder::Standard), 0), "TFFT");
        // p. 38: defined as (X => Y) & (Y => X), with the two implications as columns.
        let b = tt("(X => Y) & (Y => X)", RowOrder::Standard);
        assert_eq!(col(&b, 0), "TFTT");
        assert_eq!(col(&b, 1), "TTFT");
        assert_eq!(col(&b, 2), "TFFT");
    }

    #[test]
    fn converse_and_contrapositive() {
        // p. 40: converse differs from the implication, contrapositive agrees.
        let conv = tt("Y => X", RowOrder::Standard);
        assert_eq!(col(&conv, 0), "TTFT");
        let contra = tt("~Y => ~X", RowOrder::Standard);
        assert_eq!(contra.columns.len(), 3);
        assert_eq!(col(&contra, 0), "FTFT");
        assert_eq!(col(&contra, 1), "FFTT");
        assert_eq!(col(&contra, 2), "TFTT");
    }

    #[test]
    fn proposition_1_5_0_3_in_notes_order() {
        let l = tt("A | (B & C)", RowOrder::Notes);
        let r = tt("(A | B) & (A | C)", RowOrder::Notes);
        assert_eq!(
            row_labels(&l),
            ["TTT", "TTF", "TFT", "FTT", "TFF", "FFT", "FTF", "FFF"]
        );
        assert_eq!(l.target(), r.target());
        assert_eq!(col(&l, l.columns.len() - 1), "TTTTTFFF");
        assert_eq!(l.columns.len(), 2);
        assert_eq!(r.columns.len(), 3);
    }

    #[test]
    fn contradiction_hypothesis_table() {
        // p. 43: when A is true, ~A => (B & ~B) is true.
        let t = tt("~A => (B & ~B)", RowOrder::Standard);
        assert_eq!(t.vars, ['A', 'B']);
        let last = t.columns.len() - 1;
        for r in &t.rows {
            if r.assignment[0].1 {
                assert!(r.values[last]);
            }
        }
        // B & ~B column is all F.
        let i = t
            .columns
            .iter()
            .position(|c| c.tex == r"B \wedge \sim B")
            .unwrap();
        assert_eq!(col(&t, i), "FFFF");
    }

    #[test]
    fn edge_cases() {
        let t = tt("T", RowOrder::Standard);
        assert_eq!(t.rows.len(), 1);
        assert_eq!(t.target(), [true]);
        assert!(t.vars.is_empty());
        let t = tt("P", RowOrder::Standard);
        assert_eq!(t.columns.len(), 1);
        assert_eq!(col(&t, 0), "TF");
        let big = parse("A & B & C & D & E & G", Mode::Logic).unwrap();
        assert_eq!(
            truth_table(&big, RowOrder::Standard).unwrap_err(),
            TableError::TooManyVars { found: 6, max: 5 }
        );
        let five = tt("A & B & C & D & E", RowOrder::Standard);
        assert_eq!(five.rows.len(), 32);
        assert_eq!(
            five.row_index(&[
                ('A', true),
                ('B', true),
                ('C', true),
                ('D', true),
                ('E', false)
            ]),
            Some(1)
        );
    }
}
