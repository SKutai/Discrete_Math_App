//! Pure models of the partition checker and the ℤ_n tables labs (Notes §3.3, Definition 3.3.0.2,
//! p. 76; Definition 3.2.0.5, pp. 70-71; Proposition 3.3.0.6, pp. 77-78). No UI types, and no
//! function here panics on any input.

use crate::engine::{
    check_partition, zero_divisor_pairs, zn_add, zn_mul, Partition, PartitionViolation,
};

/// Largest set `S` in the partition checker (letters `a` to `g`).
pub const CHECKER_MAX_N: usize = 7;
/// Largest modulus in the ℤ_n tables.
pub const ZN_MAX_N: i64 = 12;
/// Elements typed in the checker are the letters `a` to `z`; letters beyond `S` are outside `S`.
const LETTERS: usize = 26;
/// Largest number of blocks and of elements per block accepted from the text field.
const MAX_BLOCKS: usize = 40;
const MAX_ELEMS: usize = 80;

/// The letter of element `x` (`0 → 'a'`); `'?'` beyond `z`.
pub fn letter(x: usize) -> char {
    if x < LETTERS {
        (b'a' + x as u8) as char
    } else {
        '?'
    }
}

/// `{a, b, c, d}` for `S` with `n` elements.
pub fn set_text(n: usize) -> String {
    let inner: Vec<String> = (0..n).map(|x| letter(x).to_string()).collect();
    format!("{{{}}}", inner.join(", "))
}

const BAD_BLOCKS: &str =
    "Write the blocks in braces with letters inside, for example {a, b}, {c}, {d}.";

/// Parses a collection of blocks written like `{a, c}, {b}, {}` (one more pair of outer braces is
/// allowed). Elements are single letters `a` to `z` (upper case counts as lower case), separated
/// by commas or spaces. A blank text is the collection with no blocks. Everything else is an `Err`
/// with a sentence for the user.
pub fn parse_blocks_text(text: &str) -> Result<Vec<Vec<usize>>, String> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(Vec::new());
    }
    // Split into depth-1 groups, keeping the text of the whole as well to detect an outer wrapper.
    let mut groups: Vec<(bool, String)> = Vec::new(); // (contains a nested brace, inner text)
    let mut depth = 0usize;
    let mut cur = String::new();
    let mut nested = false;
    let mut top_level_other = false;
    for c in t.chars() {
        match c {
            '{' => {
                depth += 1;
                if depth == 2 {
                    nested = true;
                }
                if depth > 1 {
                    cur.push(c);
                }
            }
            '}' => {
                if depth == 0 {
                    return Err(BAD_BLOCKS.to_string());
                }
                depth -= 1;
                if depth == 0 {
                    groups.push((nested, std::mem::take(&mut cur)));
                    nested = false;
                } else {
                    cur.push(c);
                }
            }
            _ if depth == 0 => {
                if !(c == ',' || c.is_whitespace()) {
                    top_level_other = true;
                }
            }
            _ => cur.push(c),
        }
    }
    if depth != 0 || top_level_other || groups.len() > MAX_BLOCKS {
        return Err(BAD_BLOCKS.to_string());
    }
    // One group that holds braces is the outer wrapper around the blocks: unwrap it.
    if groups.len() == 1 && groups[0].0 {
        let inner = groups[0].1.clone();
        let mut out = Vec::new();
        let mut d = 0usize;
        let mut buf = String::new();
        for c in inner.chars() {
            match c {
                '{' if d == 0 => d = 1,
                '{' => return Err(BAD_BLOCKS.to_string()),
                '}' if d == 1 => {
                    d = 0;
                    out.push(parse_elems(&std::mem::take(&mut buf))?);
                }
                '}' => return Err(BAD_BLOCKS.to_string()),
                _ if d == 1 => buf.push(c),
                _ if c == ',' || c.is_whitespace() => {}
                _ => return Err(BAD_BLOCKS.to_string()),
            }
        }
        if d != 0 || out.len() > MAX_BLOCKS {
            return Err(BAD_BLOCKS.to_string());
        }
        return Ok(out);
    }
    if groups.iter().any(|g| g.0) {
        return Err(BAD_BLOCKS.to_string());
    }
    groups.iter().map(|g| parse_elems(&g.1)).collect()
}

fn parse_elems(s: &str) -> Result<Vec<usize>, String> {
    let mut out = Vec::new();
    for tok in s.split(|c: char| c == ',' || c.is_whitespace()) {
        if tok.is_empty() {
            continue;
        }
        let mut cs = tok.chars();
        match (cs.next(), cs.next()) {
            (Some(c), None) if c.is_ascii_alphabetic() => {
                out.push((c.to_ascii_lowercase() as u8 - b'a') as usize);
            }
            _ => return Err(BAD_BLOCKS.to_string()),
        }
        if out.len() > MAX_ELEMS {
            return Err(BAD_BLOCKS.to_string());
        }
    }
    Ok(out)
}

/// The kind of a violation as a lower-case slug (`empty`, `not-subset`, `overlap`, `missing`).
pub fn violation_kind(v: &PartitionViolation) -> &'static str {
    match v {
        PartitionViolation::EmptyBlock { .. } => "empty",
        PartitionViolation::NotSubset { .. } => "not-subset",
        PartitionViolation::Overlap { .. } => "overlap",
        PartitionViolation::Missing { .. } => "missing",
    }
}

/// A sentence naming the violation. Blocks are numbered from 1 in the order typed.
pub fn violation_sentence(v: &PartitionViolation) -> String {
    match *v {
        PartitionViolation::EmptyBlock { block } => format!(
            "Block {} is empty. Blocks of a partition are taken to be nonempty (the notes do not say; this is the usual convention).",
            block + 1
        ),
        PartitionViolation::NotSubset { block, elem } => format!(
            "Block {} is not a subset of S: {} lies in it but is not an element of S.",
            block + 1,
            letter(elem)
        ),
        PartitionViolation::Overlap { b1, b2, elem } => format!(
            "Blocks {} and {} overlap: {} lies in both, so the blocks are not pairwise disjoint.",
            b1 + 1,
            b2 + 1,
            letter(elem)
        ),
        PartitionViolation::Missing { elem } => format!(
            "{} is an element of S that lies in no block, so the union of the blocks is not S.",
            letter(elem)
        ),
    }
}

/// Block numbers (1-based) and element of a violation for data attributes: `(block, block2, elem)`,
/// empty strings where not applicable. Elements are letters.
pub fn violation_attrs(v: &PartitionViolation) -> (String, String, String) {
    match *v {
        PartitionViolation::EmptyBlock { block } => {
            ((block + 1).to_string(), String::new(), String::new())
        }
        PartitionViolation::NotSubset { block, elem } => (
            (block + 1).to_string(),
            String::new(),
            letter(elem).to_string(),
        ),
        PartitionViolation::Overlap { b1, b2, elem } => (
            (b1 + 1).to_string(),
            (b2 + 1).to_string(),
            letter(elem).to_string(),
        ),
        PartitionViolation::Missing { elem } => {
            (String::new(), String::new(), letter(elem).to_string())
        }
    }
}

/// Result of checking the typed blocks against `S` with `n` elements.
#[derive(Clone, Debug, PartialEq)]
pub enum CheckOutcome {
    /// The text could not be read; the message says how to write it.
    Unreadable(String),
    /// A partition of `S`.
    Valid(Partition),
    /// Not a partition: every violation, in the engine's order.
    Invalid(Vec<PartitionViolation>),
}

/// Reads `text` and checks it with [`check_partition`] on `S = {a, …}` of size `n` (`n ≤ 7`).
pub fn check_text(n: usize, text: &str) -> CheckOutcome {
    if n > CHECKER_MAX_N {
        return CheckOutcome::Unreadable(format!(
            "S can have at most {CHECKER_MAX_N} elements here."
        ));
    }
    match parse_blocks_text(text) {
        Err(m) => CheckOutcome::Unreadable(m),
        Ok(blocks) => match check_partition(n, &blocks) {
            Ok(p) => CheckOutcome::Valid(p),
            Err(vs) => CheckOutcome::Invalid(vs),
        },
    }
}

// ---------------------------------------------------------------- ℤ_n tables

pub const ERR_ZN: &str = "n must be a whole number from 1 to 12";

/// Parses the modulus field of the tables lab: an integer from 1 to 12.
pub fn parse_zn_modulus(text: &str) -> Result<i64, String> {
    let t = text.trim().replace('\u{2212}', "-");
    let t = t.strip_prefix('+').unwrap_or(&t);
    match t.parse::<i128>() {
        Ok(v) if (1..=ZN_MAX_N as i128).contains(&v) => Ok(v as i64),
        Ok(v) if v > ZN_MAX_N as i128 => Err(format!("n can be at most {ZN_MAX_N} in this lab")),
        _ => Err(ERR_ZN.to_string()),
    }
}

/// The operation of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZnOp {
    Add,
    Mul,
}

impl ZnOp {
    pub fn symbol(self) -> char {
        match self {
            ZnOp::Add => '+',
            ZnOp::Mul => '·',
        }
    }
    pub fn slug(self) -> &'static str {
        match self {
            ZnOp::Add => "add",
            ZnOp::Mul => "mul",
        }
    }
}

/// `[a] op [b]` in ℤ_n as the representative in `0..n−1`; `None` unless `1 ≤ n`.
pub fn zn_value(op: ZnOp, a: i64, b: i64, n: i64) -> Option<i64> {
    match op {
        ZnOp::Add => zn_add(a, b, n).ok(),
        ZnOp::Mul => zn_mul(a, b, n).ok(),
    }
}

/// The whole table, row `a`, column `b` (`0 ≤ a, b < n`); empty if `n` is not in `1..=12`.
pub fn zn_table(op: ZnOp, n: i64) -> Vec<Vec<i64>> {
    if !(1..=ZN_MAX_N).contains(&n) {
        return Vec::new();
    }
    (0..n)
        .map(|a| (0..n).map(|b| zn_value(op, a, b, n).unwrap_or(0)).collect())
        .collect()
}

/// The zero divisors of ℤ_n (extra, not in the notes): the `a` in `1..n−1` with `[a]·[b] = [0]`
/// for some `b` in `1..n−1`, ascending. Empty when `n` is out of range.
pub fn zero_divisors(n: i64) -> Vec<i64> {
    let mut v: Vec<i64> = zero_divisor_pairs(n)
        .unwrap_or_default()
        .into_iter()
        .map(|(a, _)| a)
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Whether the multiplication cell `(a, b)` is a pair of zero divisors: `a, b ≠ 0` and
/// `[a]·[b] = [0]`.
pub fn is_zero_divisor_cell(a: i64, b: i64, n: i64) -> bool {
    a != 0 && b != 0 && (1..=ZN_MAX_N).contains(&n) && zn_mul(a, b, n) == Ok(0)
}

/// The sentence for one cell, e.g. `[3] · [4] = [12] = [0] in ℤ_6`.
pub fn cell_sentence(op: ZnOp, a: i64, b: i64, n: i64) -> String {
    match zn_value(op, a, b, n) {
        None => "Choose n from 1 to 12 first.".to_string(),
        Some(r) => {
            let raw = match op {
                ZnOp::Add => a + b,
                ZnOp::Mul => a * b,
            };
            let step = if raw == r {
                format!("[{}]", r)
            } else {
                format!("[{raw}] = [{r}]")
            };
            format!(
                "[{a}] {} [{b}] = {step} in ℤ_{n}, since {a} {} {b} = {raw} and {raw} = {} · {n} + {r}.",
                op.symbol(),
                op.symbol(),
                raw / n
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_blocks_accepts_and_rejects() {
        assert_eq!(
            parse_blocks_text("{a, b}, {c}"),
            Ok(vec![vec![0, 1], vec![2]])
        );
        assert_eq!(
            parse_blocks_text("{{a,b},{c}}"),
            Ok(vec![vec![0, 1], vec![2]])
        );
        assert_eq!(
            parse_blocks_text(" { A  B } {c} "),
            Ok(vec![vec![0, 1], vec![2]])
        );
        assert_eq!(parse_blocks_text("{}"), Ok(vec![vec![]]));
        assert_eq!(parse_blocks_text("{{}}"), Ok(vec![vec![]]));
        assert_eq!(parse_blocks_text("{a}, {}"), Ok(vec![vec![0], vec![]]));
        assert_eq!(parse_blocks_text(""), Ok(vec![]));
        assert_eq!(parse_blocks_text("   "), Ok(vec![]));
        for bad in [
            "a, b", "{a", "a}", "{{a}, b}", "{ab}", "{1}", "{a}{{b}}", "}{", "{{{a}}}", "{a} x",
            "{é}", "{a,,b}x",
        ] {
            assert!(parse_blocks_text(bad).is_err(), "{bad}");
        }
        let long = format!("{{{}}}", "a, ".repeat(10_000));
        assert!(parse_blocks_text(&long).is_err());
        let many = "{a}".repeat(10_000);
        assert!(parse_blocks_text(&many).is_err());
        assert!(parse_blocks_text(&"{".repeat(10_000)).is_err());
    }

    #[test]
    fn every_violation_is_named() {
        // S = {a,b,c,d}: block 1 empty, block 2 has e (outside S), blocks 2 and 3 share b, d missing.
        let out = check_text(4, "{}, {a, b, e}, {b, c}");
        let CheckOutcome::Invalid(vs) = out else {
            panic!("{out:?}")
        };
        let kinds: Vec<&str> = vs.iter().map(violation_kind).collect();
        assert_eq!(kinds, ["empty", "not-subset", "overlap", "missing"]);
        let s: Vec<String> = vs.iter().map(violation_sentence).collect();
        assert!(s[0].contains("Block 1 is empty"));
        assert!(s[1].contains("Block 2") && s[1].contains("e lies in it"));
        assert!(s[2].contains("Blocks 2 and 3") && s[2].contains("b lies in both"));
        assert!(s[3].contains("d is an element of S"));
        assert_eq!(
            violation_attrs(&vs[2]),
            ("2".into(), "3".into(), "b".into())
        );
        assert_eq!(
            violation_attrs(&vs[3]),
            (String::new(), String::new(), "d".into())
        );
    }

    #[test]
    fn valid_blank_duplicates_and_limits() {
        assert!(matches!(check_text(3, "{a,b},{c}"), CheckOutcome::Valid(_)));
        // a block listed twice counts once (C16)
        assert!(matches!(
            check_text(3, "{a,b},{c},{b,a}"),
            CheckOutcome::Valid(_)
        ));
        // no blocks: everything missing
        let CheckOutcome::Invalid(vs) = check_text(3, "") else {
            panic!()
        };
        assert_eq!(vs.len(), 3);
        assert!(vs.iter().all(|v| violation_kind(v) == "missing"));
        assert!(matches!(check_text(0, ""), CheckOutcome::Valid(_)));
        assert!(matches!(check_text(99, "{a}"), CheckOutcome::Unreadable(_)));
        assert!(matches!(check_text(3, "junk"), CheckOutcome::Unreadable(_)));
        // letters up to z are outside S, never a panic
        let CheckOutcome::Invalid(vs) = check_text(2, "{a, b, z}") else {
            panic!()
        };
        assert_eq!(vs.len(), 1);
        assert_eq!(letter(26), '?');
    }

    #[test]
    fn checker_matches_the_literal_conditions() {
        // every collection of up to 3 sets of {a,b,c,d} (d is outside S), n = 3
        let subsets: Vec<Vec<usize>> = (0..16u32)
            .map(|m| (0..4).filter(|i| m >> i & 1 == 1).collect())
            .collect();
        let text = |bs: &[&Vec<usize>]| {
            bs.iter()
                .map(|b| {
                    format!(
                        "{{{}}}",
                        b.iter()
                            .map(|&x| letter(x).to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut cases: Vec<Vec<&Vec<usize>>> = vec![vec![]];
        for a in &subsets {
            cases.push(vec![a]);
            for b in &subsets {
                cases.push(vec![a, b]);
                for c in &subsets {
                    cases.push(vec![a, b, c]);
                }
            }
        }
        for case in cases {
            let mut distinct: Vec<&Vec<usize>> = Vec::new();
            for b in &case {
                if !distinct.contains(b) {
                    distinct.push(b);
                }
            }
            let nonempty = distinct.iter().all(|b| !b.is_empty());
            let inside = distinct.iter().all(|b| b.iter().all(|&x| x < 3));
            let disjoint = distinct.iter().enumerate().all(|(i, a)| {
                distinct[i + 1..]
                    .iter()
                    .all(|b| a.iter().all(|x| !b.contains(x)))
            });
            let covers = (0..3).all(|x| distinct.iter().any(|b| b.contains(&x)));
            let expect = nonempty && inside && disjoint && covers;
            let got = matches!(check_text(3, &text(&case)), CheckOutcome::Valid(_));
            assert_eq!(got, expect, "{}", text(&case));
        }
    }

    #[test]
    fn zn_moduli_and_tables() {
        assert_eq!(parse_zn_modulus("6"), Ok(6));
        assert_eq!(parse_zn_modulus(" +12 "), Ok(12));
        assert_eq!(parse_zn_modulus("1"), Ok(1));
        for bad in [
            "",
            "0",
            "-3",
            "\u{2212}3",
            "abc",
            "1e1",
            "2.5",
            "99999999999999999999999999",
        ] {
            assert!(parse_zn_modulus(bad).is_err(), "{bad}");
        }
        assert!(parse_zn_modulus("13").unwrap_err().contains("at most 12"));
        assert_eq!(zn_table(ZnOp::Add, 1), vec![vec![0]]);
        assert_eq!(
            zn_table(ZnOp::Mul, 3),
            vec![vec![0, 0, 0], vec![0, 1, 2], vec![0, 2, 1]]
        );
        assert_eq!(zn_table(ZnOp::Add, 3)[2], vec![2, 0, 1]);
        assert!(zn_table(ZnOp::Add, 0).is_empty());
        assert!(zn_table(ZnOp::Add, 13).is_empty());
        for n in 1..=12 {
            for op in [ZnOp::Add, ZnOp::Mul] {
                let t = zn_table(op, n);
                for a in 0..n {
                    for b in 0..n {
                        let raw = if op == ZnOp::Add { a + b } else { a * b };
                        assert_eq!(t[a as usize][b as usize], raw % n);
                    }
                }
            }
        }
    }

    #[test]
    fn zero_divisors_are_right() {
        assert_eq!(zero_divisors(6), vec![2, 3, 4]);
        assert_eq!(zero_divisors(12), vec![2, 3, 4, 6, 8, 9, 10]);
        for p in [1, 2, 3, 5, 7, 11] {
            assert!(zero_divisors(p).is_empty(), "{p}");
        }
        assert_eq!(zero_divisors(9), vec![3, 6]);
        assert_eq!(zero_divisors(0), Vec::<i64>::new());
        assert!(is_zero_divisor_cell(2, 3, 6));
        assert!(!is_zero_divisor_cell(0, 3, 6));
        assert!(!is_zero_divisor_cell(2, 2, 6));
        assert!(!is_zero_divisor_cell(1, 1, 99));
        // zero divisors are exactly the non-units that are nonzero: gcd(a, n) > 1
        for n in 1..=12i64 {
            let expect: Vec<i64> = (1..n)
                .filter(|&a| (2..=n).any(|d| n % d == 0 && a % d == 0))
                .collect();
            assert_eq!(zero_divisors(n), expect, "{n}");
        }
    }

    #[test]
    fn cell_sentences() {
        assert_eq!(
            cell_sentence(ZnOp::Mul, 3, 4, 6),
            "[3] · [4] = [12] = [0] in ℤ_6, since 3 · 4 = 12 and 12 = 2 · 6 + 0."
        );
        assert!(cell_sentence(ZnOp::Add, 1, 2, 7).contains("= [3] in ℤ_7"));
        assert_eq!(
            cell_sentence(ZnOp::Add, 1, 2, 0),
            "Choose n from 1 to 12 first."
        );
    }
}
