//! Pure model of the congruence explorer lab (Notes §3.2, Example 3.2.0.2, p. 68; Definitions
//! 3.2.0.4 and 3.2.0.5, pp. 70–71). No UI types, no panics on any input.

use crate::engine::{canonical_rep, class_in_window, congruence_quotient};

/// Largest modulus the lab accepts.
pub const MAX_MODULUS: i64 = 30;
/// Largest number of integers in the window.
pub const MAX_WINDOW: i128 = 61;

pub const ERR_MODULUS: &str = "n must be a positive integer";

/// Parses the modulus field: an integer from 1 to 30.
pub fn parse_modulus(text: &str) -> Result<i64, String> {
    let t = text.trim().replace('\u{2212}', "-");
    let t = t.strip_prefix('+').unwrap_or(&t);
    match t.parse::<i128>() {
        Ok(v) if v >= 1 && v <= MAX_MODULUS as i128 => Ok(v as i64),
        Ok(v) if v > MAX_MODULUS as i128 => {
            Err(format!("n can be at most {MAX_MODULUS} in this lab"))
        }
        _ => Err(ERR_MODULUS.to_string()),
    }
}

fn parse_end(text: &str) -> Option<i64> {
    let t = text.trim().replace('\u{2212}', "-");
    let t = t.strip_prefix('+').unwrap_or(&t);
    t.parse::<i64>().ok()
}

/// Parses the window ends: both integers, `lo ≤ hi`, at most 61 integers inside.
pub fn parse_window(lo: &str, hi: &str) -> Result<(i64, i64), String> {
    let (Some(lo), Some(hi)) = (parse_end(lo), parse_end(hi)) else {
        return Err("The window ends must be integers".to_string());
    };
    if lo > hi {
        return Err("The first window end must not exceed the second".to_string());
    }
    if hi as i128 - lo as i128 + 1 > MAX_WINDOW {
        return Err(format!("The window may hold at most {MAX_WINDOW} integers"));
    }
    Ok((lo, hi))
}

/// Result of comparing two integers modulo `n`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Comparison {
    /// `a − b = c·n`
    Congruent { c: i128 },
    /// `a − b` leaves this remainder (`0 < r < n`) on division by `n`.
    NotCongruent { r: i64 },
}

/// Compares `a` and `b` modulo `n` (`n > 0`); `None` if `n ≤ 0`.
pub fn compare(a: i64, b: i64, n: i64) -> Option<Comparison> {
    match congruence_quotient(a, b, n).ok()? {
        Some(c) => Some(Comparison::Congruent { c }),
        None => {
            let d = a as i128 - b as i128;
            Some(Comparison::NotCongruent {
                r: d.rem_euclid(n as i128) as i64,
            })
        }
    }
}

/// The class `[r]_n` restricted to the window, for `r` in `0..n`.
pub fn members(r: i64, n: i64, lo: i64, hi: i64) -> Vec<i64> {
    class_in_window(r, n, lo, hi).unwrap_or_default()
}

/// Canonical representative of `[a]_n`; `None` if `n ≤ 0`.
pub fn rep(a: i64, n: i64) -> Option<i64> {
    canonical_rep(a, n).ok()
}

/// Display of an integer with a real minus sign.
pub fn show(a: i128) -> String {
    if a < 0 {
        format!("\u{2212}{}", -a)
    } else {
        a.to_string()
    }
}

/// The sentence for a comparison, e.g. `−4 ≡ 2 mod 3 since −4 − 2 = −2·3`.
pub fn sentence(a: i64, b: i64, n: i64, cmp: &Comparison) -> String {
    match cmp {
        Comparison::Congruent { c } => format!(
            "{a} ≡ {b} mod {n} since {a} − {bb} = {c}·{n}",
            a = show(a as i128),
            b = show(b as i128),
            bb = paren(b),
            c = show(*c),
        ),
        Comparison::NotCongruent { r } => format!(
            "not congruent: remainder {r} ({a} − {bb} leaves remainder {r} on division by {n})",
            a = show(a as i128),
            bb = paren(b),
        ),
    }
}

fn paren(b: i64) -> String {
    if b < 0 {
        format!("({})", show(b as i128))
    } else {
        b.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modulus_parsing() {
        assert_eq!(parse_modulus("3"), Ok(3));
        assert_eq!(parse_modulus(" 30 "), Ok(30));
        assert_eq!(parse_modulus("1"), Ok(1));
        for bad in [
            "0",
            "-2",
            "",
            "  ",
            "abc",
            "1.5",
            "3x",
            "💥",
            "-0",
            "\u{2212}4",
            "99999999999999999999999999999999999999999",
        ] {
            let e = parse_modulus(bad);
            assert!(e.is_err(), "{bad}");
        }
        for bad in ["0", "-2", "", "abc", "\u{2212}4"] {
            assert_eq!(parse_modulus(bad), Err(ERR_MODULUS.to_string()), "{bad}");
        }
        assert!(parse_modulus("31").unwrap_err().contains("at most 30"));
    }

    #[test]
    fn window_parsing() {
        assert_eq!(parse_window("-10", "10"), Ok((-10, 10)));
        assert_eq!(parse_window("0", "60"), Ok((0, 60)));
        assert!(parse_window("0", "61").is_err());
        assert!(parse_window("5", "4").is_err());
        assert!(parse_window("", "4").is_err());
        assert!(parse_window("x", "4").is_err());
        assert!(parse_window(&i64::MIN.to_string(), &i64::MAX.to_string()).is_err());
        assert_eq!(
            parse_window(&(i64::MAX - 60).to_string(), &i64::MAX.to_string()),
            Ok((i64::MAX - 60, i64::MAX))
        );
    }

    #[test]
    fn comparisons() {
        assert_eq!(compare(-4, 2, 3), Some(Comparison::Congruent { c: -2 }));
        assert_eq!(compare(7, 5, 3), Some(Comparison::NotCongruent { r: 2 }));
        assert_eq!(compare(5, 7, 3), Some(Comparison::NotCongruent { r: 1 }));
        assert_eq!(compare(5, 7, 1), Some(Comparison::Congruent { c: -2 }));
        assert_eq!(compare(1, 2, 0), None);
        assert_eq!(compare(1, 2, -3), None);
        assert!(compare(i64::MIN, i64::MAX, 30).is_some());
        assert_eq!(rep(-4, 3), Some(2));
        assert_eq!(rep(1, 0), None);
        assert_eq!(members(2, 3, -5, 5), vec![-4, -1, 2, 5]);
    }

    #[test]
    fn sentences() {
        let c = compare(-4, 2, 3).unwrap();
        assert_eq!(
            sentence(-4, 2, 3, &c),
            "\u{2212}4 ≡ 2 mod 3 since \u{2212}4 − 2 = \u{2212}2·3"
        );
        let c = compare(7, 5, 3).unwrap();
        assert!(sentence(7, 5, 3, &c).starts_with("not congruent: remainder 2"));
        let c = compare(1, -3, 2).unwrap();
        assert_eq!(
            sentence(1, -3, 2, &c),
            "1 ≡ \u{2212}3 mod 2 since 1 − (\u{2212}3) = 2·2"
        );
    }
}
