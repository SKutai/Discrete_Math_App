//! Side-by-side comparison of two formulas and the five-column family of one implication.
//!
//! Both views are plain data for the lab: every row is listed, equal columns are grouped.

use super::eval::{eval, Assignment};
use super::expr::{vars, Expr};
use super::logic::{implication_family, Family, MAX_LOGIC_VARS};
use super::table::{rows, RowOrder, MAX_TABLE_VARS};

/// One row of a comparison: the assignment and the value of each formula in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareRow {
    pub assignment: Assignment,
    pub left: bool,
    pub right: bool,
}

impl CompareRow {
    pub fn differs(&self) -> bool {
        self.left != self.right
    }
}

/// The two formulas over the union of their variables (standard row order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    pub vars: Vec<char>,
    pub rows: Vec<CompareRow>,
}

impl Comparison {
    /// Rows where the two values differ.
    pub fn differing(&self) -> Vec<&CompareRow> {
        self.rows.iter().filter(|r| r.differs()).collect()
    }
    /// The same table in every row.
    pub fn same(&self) -> bool {
        self.rows.iter().all(|r| !r.differs())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompareError {
    /// More variables than a table of at most `max` variables may show.
    TooManyVars { found: usize, max: usize },
}

/// Every row of both formulas. At most `MAX_TABLE_VARS` variables (use `logic::equivalent` for more).
pub fn compare(a: &Expr, b: &Expr) -> Result<Comparison, CompareError> {
    let mut vs = vars(a);
    vs.extend(vars(b));
    vs.sort_unstable();
    vs.dedup();
    if vs.len() > MAX_TABLE_VARS {
        return Err(CompareError::TooManyVars {
            found: vs.len(),
            max: MAX_TABLE_VARS,
        });
    }
    let rows = rows(vs.len(), RowOrder::Standard)
        .into_iter()
        .map(|bits| {
            let assignment: Assignment = vs.iter().copied().zip(bits).collect();
            CompareRow {
                left: eval(a, &assignment),
                right: eval(b, &assignment),
                assignment,
            }
        })
        .collect();
    Ok(Comparison { vars: vs, rows })
}

/// The five relatives of an implication, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Original,
    Converse,
    Contrapositive,
    /// The notes' "negation" `∼X ⇒ ∼Y`.
    NotesNegation,
    /// `X ∧ ∼Y`, equivalent to `∼(X ⇒ Y)`.
    TrueNegation,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Role::Original,
        Role::Converse,
        Role::Contrapositive,
        Role::NotesNegation,
        Role::TrueNegation,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Role::Original => "original",
            Role::Converse => "converse",
            Role::Contrapositive => "contrapositive",
            Role::NotesNegation => "notes' “negation”",
            Role::TrueNegation => "true negation",
        }
    }

    /// Short word for test ids.
    pub fn key(self) -> &'static str {
        match self {
            Role::Original => "original",
            Role::Converse => "converse",
            Role::Contrapositive => "contrapositive",
            Role::NotesNegation => "notes-negation",
            Role::TrueNegation => "true-negation",
        }
    }
}

/// One row of the family view: the assignment and the five values (in `Role::ALL` order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyRow {
    pub assignment: Assignment,
    pub values: [bool; 5],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyTable {
    pub vars: Vec<char>,
    pub family: Family,
    pub rows: Vec<FamilyRow>,
    /// `classes[j]` = index of the first column whose values equal column `j` in every row.
    /// Columns with the same class share a colour.
    pub classes: [usize; 5],
}

impl FamilyTable {
    /// The formula of column `j` (`Role::ALL` order).
    pub fn expr(&self, j: usize) -> &Expr {
        match j {
            0 => &self.family.original,
            1 => &self.family.converse,
            2 => &self.family.contrapositive,
            3 => &self.family.notes_negation,
            _ => &self.family.true_negation,
        }
    }
    /// Do columns `i` and `j` agree in every row?
    pub fn equal(&self, i: usize, j: usize) -> bool {
        self.classes.get(i).is_some() && self.classes.get(i) == self.classes.get(j)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FamilyError {
    /// The main connective is not ⇒.
    NotAnImplication,
    TooManyVars {
        found: usize,
        max: usize,
    },
}

/// The five columns of the implication `e` over its variables (standard row order).
pub fn family_table(e: &Expr) -> Result<FamilyTable, FamilyError> {
    let family = implication_family(e).map_err(|_| FamilyError::NotAnImplication)?;
    let vs = vars(e);
    if vs.len() > MAX_TABLE_VARS.min(MAX_LOGIC_VARS) {
        return Err(FamilyError::TooManyVars {
            found: vs.len(),
            max: MAX_TABLE_VARS,
        });
    }
    let rows: Vec<FamilyRow> = rows(vs.len(), RowOrder::Standard)
        .into_iter()
        .map(|bits| {
            let assignment: Assignment = vs.iter().copied().zip(bits).collect();
            let values = [
                eval(&family.original, &assignment),
                eval(&family.converse, &assignment),
                eval(&family.contrapositive, &assignment),
                eval(&family.notes_negation, &assignment),
                eval(&family.true_negation, &assignment),
            ];
            FamilyRow { assignment, values }
        })
        .collect();
    let mut classes = [0usize; 5];
    for j in 0..5 {
        classes[j] = (0..=j)
            .find(|&i| rows.iter().all(|r| r.values[i] == r.values[j]))
            .unwrap_or(j);
    }
    Ok(FamilyTable {
        vars: vs,
        family,
        rows,
        classes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::expr::Mode;
    use crate::engine::logic::{equivalent, Equivalence};
    use crate::engine::parser::parse;
    use dm_kit::rng::Rng;

    fn p(s: &str) -> Expr {
        parse(s, Mode::Logic).unwrap()
    }

    #[test]
    fn converse_differs_first_at_tf() {
        let c = compare(&p("X => Y"), &p("Y => X")).unwrap();
        assert_eq!(c.vars, vec!['X', 'Y']);
        assert!(!c.same());
        let d = c.differing();
        assert_eq!(d.len(), 2);
        // standard order TT, TF, FT, FF: first difference is X = T, Y = F with F vs T
        assert_eq!(d[0].assignment, vec![('X', true), ('Y', false)]);
        assert!(!d[0].left && d[0].right);
    }

    #[test]
    fn contrapositive_same() {
        let c = compare(&p("X => Y"), &p("~Y => ~X")).unwrap();
        assert!(c.same());
        assert_eq!(c.rows.len(), 4);
    }

    #[test]
    fn constants_and_one_sided_variables() {
        let c = compare(&p("T"), &p("P | ~P")).unwrap();
        assert_eq!(c.vars, vec!['P']);
        assert!(c.same());
        let c = compare(&p("T"), &p("F")).unwrap();
        assert_eq!(c.rows.len(), 1);
        assert!(c.vars.is_empty());
        assert!(!c.same());
        // a variable that occurs on one side only
        let c = compare(&p("P"), &p("P & (Q | ~Q)")).unwrap();
        assert_eq!(c.vars, vec!['P', 'Q']);
        assert!(c.same());
    }

    #[test]
    fn too_many_variables() {
        let e = p("A & B & C & D & E & G");
        assert_eq!(
            compare(&e, &e),
            Err(CompareError::TooManyVars { found: 6, max: 5 })
        );
        assert!(matches!(
            family_table(&p("(A & B & C) => (D & E & G)")),
            Err(FamilyError::TooManyVars { found: 6, .. })
        ));
    }

    #[test]
    fn agrees_with_equivalent_on_random_pairs() {
        let mut rng = Rng::new(7);
        let vs = ['P', 'Q', 'R'];
        for _ in 0..300 {
            let a = crate::engine::random::random_formula(&mut rng, &vs, 3);
            let b = crate::engine::random::random_formula(&mut rng, &vs, 3);
            let c = compare(&a, &b).unwrap();
            match equivalent(&a, &b) {
                Equivalence::Same => assert!(c.same()),
                Equivalence::Differ {
                    assignment,
                    left,
                    right,
                } => {
                    // the engine's first differing row is the first highlighted row
                    let first = c.rows.iter().find(|r| r.differs()).unwrap();
                    assert_eq!(first.assignment.len(), c.vars.len());
                    assert_eq!((first.left, first.right), (left, right));
                    assert!(first
                        .assignment
                        .iter()
                        .all(|(v, b)| assignment.iter().any(|(w, c)| v == w && b == c)
                            || !assignment.iter().any(|(w, _)| v == w)));
                }
                Equivalence::TooManyVars { .. } => panic!("3 variables"),
            }
        }
    }

    #[test]
    fn family_of_x_implies_y() {
        let t = family_table(&p("X => Y")).unwrap();
        // contrapositive coloured like the original, notes' negation like the converse
        assert_eq!(t.classes, [0, 1, 0, 1, 4]);
        assert!(t.equal(0, 2) && t.equal(1, 3));
        assert!(!t.equal(0, 1) && !t.equal(0, 4) && !t.equal(1, 4));
        // rows TT, TF, FT, FF
        let col = |j: usize| -> String {
            t.rows
                .iter()
                .map(|r| if r.values[j] { 'T' } else { 'F' })
                .collect()
        };
        assert_eq!(col(0), "TFTT");
        assert_eq!(col(1), "TTFT");
        assert_eq!(col(2), "TFTT");
        assert_eq!(col(3), "TTFT");
        assert_eq!(col(4), "FTFF");
    }

    #[test]
    fn family_rejects_non_implications_and_handles_degenerate_ones() {
        assert_eq!(
            family_table(&p("X & Y")),
            Err(FamilyError::NotAnImplication)
        );
        assert_eq!(family_table(&p("X")), Err(FamilyError::NotAnImplication));
        // X => X: original, converse, contrapositive, notes' negation are all T
        let t = family_table(&p("X => X")).unwrap();
        assert_eq!(t.classes, [0, 0, 0, 0, 4]);
        // F => Q: converse is ∼Q-ish: columns still computed without panic
        assert!(family_table(&p("F => Q")).is_ok());
        assert!(family_table(&p("T => T")).is_ok());
    }

    #[test]
    fn family_classes_match_equivalence_for_random_implications() {
        let mut rng = Rng::new(11);
        let vs = ['P', 'Q', 'R'];
        for _ in 0..300 {
            let x = crate::engine::random::random_formula(&mut rng, &vs, 2);
            let y = crate::engine::random::random_formula(&mut rng, &vs, 2);
            let e = Expr::implies(x, y);
            let t = family_table(&e).unwrap();
            // the contrapositive always shares the original's colour; the notes' "negation"
            // always shares the converse's; the true negation never shares the original's
            assert!(t.equal(0, 2));
            assert!(t.equal(1, 3));
            assert!(!t.equal(0, 4));
            for i in 0..5 {
                for j in 0..5 {
                    let same = matches!(equivalent(t.expr(i), t.expr(j)), Equivalence::Same);
                    assert_eq!(t.equal(i, j), same, "{i} {j}");
                }
            }
        }
    }
}
