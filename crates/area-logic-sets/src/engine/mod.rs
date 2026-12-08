//! Pure computations for this area (no UI dependencies). Use these; do not re-implement.
//!
//! # API summary (§1.5 engine)
//!
//! Types (`expr`): `Mode {Logic, Set}`; `BinOp {And, Or, Implies, Iff, Diff, SymDiff}` (And = ∧ or ∩,
//! Or = ∨ or ∪); `Expr {Const(bool), Var(char), Not, Bin(BinOp, ..)}` (Set mode: Const(true) = U,
//! Const(false) = ∅, Not = complement); `Rel {Subset, Equal}`.
//! - `Expr::{var, not, bin, and, or, implies, iff, diff}`: constructors; `is_atomic()`, `size()`.
//! - `expr::vars(&Expr) -> Vec<char>`: distinct variables, sorted.
//! - `expr::subformulas(&Expr) -> Vec<Expr>`: non-atomic subformulas, post-order, deduplicated, whole formula last.
//! - `parser::parse(&str, Mode) -> Result<Expr, ParseError>`: accepts Unicode and ASCII forms; never panics.
//! - `parser::parse_set_relation(&str) -> Result<(Expr, Rel, Expr), ParseError>`: `lhs ⊆ rhs` / `lhs = rhs`.
//! - `error::ParseError {kind, span (char range), message}`; limits `MAX_LEN` 300, `MAX_DEPTH` 64, `MAX_VARS` 10.
//! - `print::to_tex(&Expr, Mode) -> String`, `print::to_text(&Expr, Mode) -> String`: fully bracketed, re-parsable.
//! - `eval::eval(&Expr, &[(char, bool)]) -> bool`: unknown variables are false; `eval::Assignment = Vec<(char, bool)>`.
//! - `eval::eval_trace(&Expr, &[(char, bool)]) -> Vec<(Expr, bool)>`: value of each non-atomic subformula.
//! - `table::rows(n, RowOrder) -> Vec<Vec<bool>>`: assignments (`Standard` or the notes' 3-variable `Notes` order).
//! - `table::truth_table(&Expr, RowOrder) -> Result<TruthTable, TableError>`: inputs | subformula columns | target
//!   (last column); at most 5 variables; `TruthTable::{target, row_index}`.
//! - `logic::equivalent(&Expr, &Expr) -> Equivalence {Same, Differ{assignment, left, right}, TooManyVars}`.
//! - `logic::classify(&Expr) -> Class {Tautology, Contradiction, Neither{true_at, false_at}, TooManyVars}`.
//! - `logic::implication_family(&Expr) -> Result<Family, NotAnImplication>`: converse, contrapositive,
//!   the notes' "negation" `∼X ⇒ ∼Y` (not `∼(X ⇒ Y)`), and the true negation `X ∧ ∼Y`.
//!
//! # API summary (§1.6 engine)
//!
//! - `logic::negation_steps(&Expr) -> Vec<Step {expr, rule: NegRule}>`: push `∼e` inward one law per step
//!   (De Morgan, double negation, `∼(X ⇒ Y) ≡ X ∧ ∼Y`, ...); `∼e` itself is not listed; empty if `e` has > 400 nodes.
//! - `rational::gcd(i64, i64) -> u64`; `Frac {num, den > 0}` always reduced; `Frac::new(n, d) -> Result<Frac, RationalError>`
//!   (inputs within 10^9 in absolute value, `d ≠ 0`); `Frac::{int, add, sub, mul, div, neg, is_zero, to_tex, to_text}`
//!   (checked, `Result`), `Ord`; `halve(Frac) -> Result<Frac, _>`.
//! - `rational::near_miss(a, b) -> Result<NearMiss {reduced, a2_minus_2b2, parity_a, parity_b}, _>`: `p² − 2q²` of `a/b` reduced.
//! - `rational::descent(a, b) -> Vec<(i64, i64)>`: halving chain while both entries are even (≤ 64 pairs).
//! - `rational::{isqrt(u64), is_square(u64), square_split(u32) -> (k, s), squarefree_part(u32)}`; `m = k²·s`, `s` squarefree.
//! - `rational::Surd {rational, coef, m}` = `rational + coef·√m`, normalised by `Surd::new(rational, coef, m)`;
//!   `Surd::{rational, add, mul, is_irrational, to_tex}`; different radicals give `DifferentRadicals`.
//! - `random::random_formula(&mut Rng, vars: &[char], depth) -> Expr` (Logic mode), `random::random_set_expr(&mut Rng, sets, depth)`
//!   (Set mode), `random::wrong_law(&mut Rng, &Expr) -> Expr` (plausible but never equivalent to its input),
//!   `random::valid_law(&mut Rng, &Expr) -> Expr` (always equivalent). `Rng` is `dm_kit::rng::Rng`; deterministic per seed.

pub mod builder;
pub mod error;
pub mod eval;
pub mod expr;
pub mod lexer;
pub mod logic;
pub mod parser;
pub mod print;
pub mod random;
pub mod rational;
pub mod sets;
pub mod table;
