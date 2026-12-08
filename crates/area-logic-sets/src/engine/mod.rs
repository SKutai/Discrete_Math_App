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
//! - `family::compare(&Expr, &Expr) -> Result<Comparison {vars, rows: [CompareRow {assignment, left, right}]}, CompareError>`:
//!   both formulas in every row (≤ 5 variables); `Comparison::{same, differing}`.
//! - `family::family_table(&Expr) -> Result<FamilyTable, FamilyError>`: the five columns of an implication (`Role::ALL` order)
//!   with `classes` (columns with equal values share a class, so a colour) and `FamilyTable::{expr, equal}`.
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
//! - `defeat::{challenge(Frac) -> Challenge {candidate, challenger}, halving_chain, pretend_product(a, b, r, s) -> Pretend {numer: r·b, denom: a·s, solved, near_miss, ..}}` (§1.6 P1; `DefeatError` says why).
//! - `rational::{isqrt(u64), is_square(u64), square_split(u32) -> (k, s), squarefree_part(u32)}`; `m = k²·s`, `s` squarefree.
//! - `rational::Surd {rational, coef, m}` = `rational + coef·√m`, normalised by `Surd::new(rational, coef, m)`;
//!   `Surd::{rational, add, mul, is_irrational, to_tex}`; different radicals give `DifferentRadicals`.
//! - `random::random_formula(&mut Rng, vars: &[char], depth) -> Expr` (Logic mode), `random::random_set_expr(&mut Rng, sets, depth)`
//!   (Set mode), `random::wrong_law(&mut Rng, &Expr) -> Expr` (plausible but never equivalent to its input),
//!   `random::valid_law(&mut Rng, &Expr) -> Expr` (always equivalent). `Rng` is `dm_kit::rng::Rng`; deterministic per seed.
//!
//! # API summary (§2.1 / §2.2 engine)
//!
//! - `sets::SetEnv {universe, sets}` (`SetEnv::new(iter).with('A', iter)`); `sets::eval_set(&Expr, &SetEnv) -> Result<BTreeSet<i64>, SetError>`:
//!   Set-mode value (∩ ∪ − Δ, complement in U; complement of a set not inside U is `NotSubsetOfUniverse {set, witness}`).
//! - `sets::venn_regions(&Expr, n: 1..=3) -> Vec<bool>`: shading by region mask (bit 0 = A, bit 1 = B, bit 2 = C; mask 0 = outside all).
//! - `sets::region_label(&[char], mask) -> String`: "in A; not in B".
//! - `sets::membership_table(&[Expr]) -> Result<MembershipTable, SetError>`: ∈/∉ rows in truth-table order, `differing_rows()`, `targets`.
//! - `sets::check_relation(&Expr, Rel, &Expr) -> Verdict {Holds{regions}, Fails{region, mask, names, witness_env, in_lhs, in_rhs}, TooManyVars}`:
//!   identity / inclusion over all sets (≤ 5 names); `witness_env` has U = {1} and 1 exactly in the sets of the failing region.
//! - `roster::SetVal {Int, Sym, Pair, Set}` (canonical `Ord`, repeats collapse); `roster::parse_roster(&str) -> Result<SetVal, ParseError>`
//!   (`{a, {a}, ∅, (1, b)}`, depth ≤ 6, length ≤ 300); `SetVal::{set, empty, card, contains, is_subset, elements, to_text, to_tex}`.
//! - `roster::power_set(&SetVal)` and `roster::power_set_list(&SetVal) -> Vec<(in/out flags, subset)>` (≤ 10 elements);
//!   `roster::product(&SetVal, &SetVal)` (≤ 400 pairs); both `Result<_, RosterError {NotASet, TooLarge}>`.
//! - `builder::Window {Z{lo,hi}, N{hi}}` (`values()`, ≤ 2001 values, bounds ≤ 10^9); `builder::Atom {Divides(k), Even, Odd, Prime,
//!   Cmp(op, c), SqCmp(op, c)}` with `holds`, `to_text`, `to_tex`, `Atom::parse("4 | x")`; `builder::CmpOp {Lt, Le, Eq, Ge, Gt}`.
//! - `builder::Pred::{new, atom, from_text("A & ~B", atoms), check, holds}`: logic expression over letters bound to atoms.
//! - `builder::list(&Window, &Pred) -> Result<Vec<i64>, BuilderError>`; `builder::subset_witness(&Window, &Pred, &Pred) -> Result<Option<i64>, _>`
//!   (smallest element of A not in B on the window; `None` = A ⊆ B on the window only); `builder::same_on_window`.
//! # API summary (§2.2 P1 engine)
//!
//! - `cartesian::{cells, overlay, swap, reason}`: `A × B` as `BTreeSet<(i64, i64)>`; `Overlay` of `A × (B ∩ C)` and
//!   `(A × B) ∩ (A × C)` (`place(cell) -> Place`, `differing()`); `Swap` of `A × B` and `B × A` with a `DifferingPair`.
//! - `indexed::{analyze, window, contains, indices}`: families `M_k = kℕ` (indices 1..=N) and residues mod N (indices 0..N);
//!   `Analysis::{union_witness, intersection_witness}`; `Kind`, `IndexedError`.
//! # API summary (§2.1 P1 engine)
//!
//! - `powertree::{build, read}`: `PowerTree {set, elements, leaves}` of a roster with at most `MAX_TREE_BASE` = 5 distinct
//!   elements (`TreeError::TooManyElements` otherwise); `Leaf::{code, in_out}`; `PowerTree::{n, count, node_count, power_set, path}`.

//! # API summary (§2.2 P2 engine)
//!
//! - `refuter::{parse_claim, refute}`: claim "if H then K" (⇒, =>, ->, or if/then) over A, B, C; searches all 512 triples of subsets of {1, 2, 3};
//!   `Report {counterexample: Option<Counterexample {triple, hyp, concl: Evaluated, index}>, hyp_true, counterexamples}`, `Report::vacuous()`.
//!
//! # API summary (§1.5 P2 engine)
//!
//! - `intpred::IntPred` (menu `ALL`, `key`/`from_key`, `to_text`, `to_tex`, `holds`); `intpred::scan(p, q) -> Contrast`
//!   over [−50, 50] and `counterexamples(p, q, lo, hi)`: `Contrast {implication, contrapositive, p_count, q_count, scanned}`,
//!   `vacuous()`, `implication_holds()`. The two lists are computed separately and are always equal.

pub mod builder;
pub mod cartesian;
pub mod defeat;
pub mod error;
pub mod eval;
pub mod expr;
pub mod family;
pub mod indexed;
pub mod intpred;
pub mod lexer;
pub mod logic;
pub mod parser;
pub mod powertree;
pub mod print;
pub mod random;
pub mod rational;
pub mod refuter;
pub mod roster;
pub mod sets;
pub mod table;
