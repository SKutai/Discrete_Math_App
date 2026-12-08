//! Diagonal game (`fn-diagonal`): from any finite list of rows, build a row that is not on it.
//!
//! Notes §5.3, Thm 5.3.0.9 (p. 120): digit `n` of `y` must avoid 0, 9 and the `n`-th digit of `x_n`.
//! Our digit rule (5, or 4 if that digit is 5) is "(our choice)". Binary mode (flip each diagonal
//! bit) is "a variant of the same idea" and treats rows as 0-1 sequences, not as real numbers.
//! Rows are 1-indexed in all texts (row 1 = `x_1`). Everything is total and panic-free.

/// Largest number of rows (our choice).
pub const MAX_ROWS: usize = 12;
/// Largest number of digits in one row (our choice).
pub const MAX_LEN: usize = 40;

/// Why an input list was refused. `row` and `col` are 1-indexed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagError {
    NoRows,
    TooManyRows,
    Empty { row: usize },
    BadChar { row: usize, col: usize },
    TooLong { row: usize },
}

impl DiagError {
    /// User text for decimal mode.
    pub fn message(&self) -> String {
        match self {
            DiagError::BadChar { row, .. } => {
                format!("Line {row}: use the form 0.1234 (digits only after the point).")
            }
            _ => self.common_message(),
        }
    }

    /// User text for binary mode.
    pub fn message_binary(&self) -> String {
        match self {
            DiagError::BadChar { row, .. } => {
                format!("Line {row}: use only the characters 0 and 1.")
            }
            _ => self.common_message(),
        }
    }

    fn common_message(&self) -> String {
        match self {
            DiagError::NoRows => "Enter at least one row (one number per line).".to_string(),
            DiagError::TooManyRows => format!("Use at most {MAX_ROWS} rows."),
            DiagError::Empty { row } => {
                format!("Line {row}: this row has no digits; write at least one digit.")
            }
            DiagError::TooLong { row } => {
                format!("Line {row}: use at most {MAX_LEN} digits.")
            }
            DiagError::BadChar { row, .. } => format!("Line {row}: unexpected character."),
        }
    }

    /// The same error attributed to another (1-indexed) row.
    pub fn with_row(self, new_row: usize) -> DiagError {
        match self {
            DiagError::Empty { .. } => DiagError::Empty { row: new_row },
            DiagError::BadChar { col, .. } => DiagError::BadChar { row: new_row, col },
            DiagError::TooLong { .. } => DiagError::TooLong { row: new_row },
            other => other,
        }
    }
}

fn parse_digits(chars: &[char], start: usize, max_digit: u8) -> Result<Vec<u8>, DiagError> {
    let body = chars.get(start..).unwrap_or(&[]);
    if body.is_empty() {
        return Err(DiagError::Empty { row: 1 });
    }
    let mut out = Vec::with_capacity(body.len().min(MAX_LEN));
    for (k, c) in body.iter().enumerate() {
        match c.to_digit(10) {
            Some(d) if d <= u32::from(max_digit) && c.is_ascii_digit() => out.push(d as u8),
            _ => {
                return Err(DiagError::BadChar {
                    row: 1,
                    col: start + k + 1,
                })
            }
        }
    }
    if out.len() > MAX_LEN {
        return Err(DiagError::TooLong { row: 1 });
    }
    Ok(out)
}

/// Exactly `0.` followed by 1..=40 digits (surrounding spaces ignored; the number 1 is entered
/// as 0.999...). Errors carry `row: 1`; use [`DiagError::with_row`] or [`parse_rows`].
pub fn parse_decimal_row(s: &str) -> Result<Vec<u8>, DiagError> {
    let chars: Vec<char> = s.trim().chars().collect();
    if chars.is_empty() {
        return Err(DiagError::Empty { row: 1 });
    }
    match (chars.first(), chars.get(1)) {
        (Some('0'), Some('.')) => parse_digits(&chars, 2, 9),
        (Some('0'), None) => Err(DiagError::BadChar { row: 1, col: 2 }),
        (Some('0'), Some(_)) => Err(DiagError::BadChar { row: 1, col: 2 }),
        _ => Err(DiagError::BadChar { row: 1, col: 1 }),
    }
}

/// 1..=40 characters, each `0` or `1`. Errors carry `row: 1`.
pub fn parse_binary_row(s: &str) -> Result<Vec<u8>, DiagError> {
    let chars: Vec<char> = s.trim().chars().collect();
    parse_digits(&chars, 0, 1)
}

/// Like [`parse_decimal_row`], and also: a trailing `…` or `...` means "repeat the last digit
/// forever" (so `0.999…` is a legal way to write 1, as in Notes §5.3, Thm 5.3.0.9), and the
/// number `1` (or `1.0`) is read as `0.999…`. Returns the digits written and whether they repeat.
pub fn parse_decimal_row_repeat(s: &str) -> Result<(Vec<u8>, bool), DiagError> {
    let t = s.trim();
    if t == "1" || t == "1.0" {
        return Ok((vec![9], true));
    }
    let (body, rep) = if let Some(b) = t.strip_suffix('…') {
        (b, true)
    } else if let Some(b) = t.strip_suffix("...") {
        (b, true)
    } else {
        (t, false)
    };
    parse_decimal_row(body).map(|d| (d, rep))
}

/// Parse a whole text box (one row per line) in decimal or binary mode. Blank lines are errors
/// (`Empty`), except that completely empty text gives `NoRows`.
pub fn parse_rows(text: &str, binary: bool) -> Result<Vec<Vec<u8>>, DiagError> {
    if text.trim().is_empty() {
        return Err(DiagError::NoRows);
    }
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() > MAX_ROWS {
        return Err(DiagError::TooManyRows);
    }
    let mut rows = Vec::with_capacity(lines.len());
    for (k, line) in lines.iter().enumerate() {
        let r = if binary {
            parse_binary_row(line)
        } else {
            // A repeating row is written out far enough to cover every diagonal place.
            parse_decimal_row_repeat(line).map(|(mut d, rep)| {
                if rep {
                    let last = d.last().copied().unwrap_or(0);
                    while d.len() < lines.len() {
                        d.push(last);
                    }
                }
                d
            })
        };
        rows.push(r.map_err(|e| e.with_row(k + 1))?);
    }
    Ok(rows)
}

fn check_rows(rows: &[Vec<u8>], max_digit: u8) -> Result<(), DiagError> {
    if rows.is_empty() {
        return Err(DiagError::NoRows);
    }
    if rows.len() > MAX_ROWS {
        return Err(DiagError::TooManyRows);
    }
    for (k, r) in rows.iter().enumerate() {
        if r.is_empty() {
            return Err(DiagError::Empty { row: k + 1 });
        }
        if r.len() > MAX_LEN {
            return Err(DiagError::TooLong { row: k + 1 });
        }
        if let Some(c) = r.iter().position(|&d| d > max_digit) {
            return Err(DiagError::BadChar {
                row: k + 1,
                col: c + 1,
            });
        }
    }
    Ok(())
}

/// Digit `n` (0-based) of a row; short rows are read with trailing zeros.
fn digit(row: &[u8], n: usize) -> u8 {
    row.get(n).copied().unwrap_or(0)
}

/// The first `k` digits of `y` for `k` rows: `y_n = 5`, or 4 if row `n` has digit 5 at place `n`.
/// Digits are in 1..=8, so `y` avoids 0 and 9. Notes §5.3, Thm 5.3.0.9 (p. 120); rule (our choice).
pub fn diagonal_decimal(rows: &[Vec<u8>]) -> Result<Vec<u8>, DiagError> {
    check_rows(rows, 9)?;
    Ok(rows
        .iter()
        .enumerate()
        .map(|(n, r)| if digit(r, n) == 5 { 4 } else { 5 })
        .collect())
}

/// Binary variant: `y_n = 1 - (row n, bit n)`; rows are 0-1 sequences (our variant).
pub fn diagonal_binary(rows: &[Vec<u8>]) -> Result<Vec<u8>, DiagError> {
    check_rows(rows, 1)?;
    Ok(rows
        .iter()
        .enumerate()
        .map(|(n, r)| 1 - digit(r, n))
        .collect())
}

/// `(n, row n digit n, y_n)` for `n = 1..=min(k, y.len())` (1-indexed); never panics.
pub fn certificate(rows: &[Vec<u8>], y: &[u8]) -> Vec<(usize, u8, u8)> {
    rows.iter()
        .zip(y.iter())
        .enumerate()
        .map(|(n, (r, &yn))| (n + 1, digit(r, n), yn))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dec(lines: &[&str]) -> Vec<Vec<u8>> {
        lines
            .iter()
            .map(|l| parse_decimal_row(l).unwrap())
            .collect()
    }

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }
    }

    #[test]
    fn one_row() {
        assert_eq!(diagonal_decimal(&dec(&["0.1"])).unwrap(), vec![5]);
        assert_eq!(diagonal_decimal(&dec(&["0.5"])).unwrap(), vec![4]);
    }

    #[test]
    fn twelve_rows() {
        let rows: Vec<Vec<u8>> = (0..12).map(|n| vec![n as u8 % 10; 12]).collect();
        let y = diagonal_decimal(&rows).unwrap();
        assert_eq!(y.len(), 12);
        assert_eq!(y[5], 4);
        assert_eq!(y[0], 5);
    }

    #[test]
    fn plan_example() {
        let rows = dec(&["0.1234", "0.5555", "0.9090", "0.0000"]);
        assert_eq!(diagonal_decimal(&rows).unwrap(), vec![5, 4, 5, 5]);
        let c = certificate(&rows, &[5, 4, 5, 5]);
        assert_eq!(c[1], (2, 5, 4));
        assert_eq!(c[0], (1, 1, 5));
        // add y's digits as a fifth row 0.5455: its 5th digit is a padded 0
        let mut r5 = rows.clone();
        r5.push(vec![5, 4, 5, 5]);
        assert_eq!(diagonal_decimal(&r5).unwrap(), vec![5, 4, 5, 5, 5]);
    }

    #[test]
    fn short_rows_padded() {
        let rows = dec(&["0.1", "0.2", "0.3"]);
        assert_eq!(diagonal_decimal(&rows).unwrap(), vec![5, 5, 5]);
        assert_eq!(
            certificate(&rows, &[5, 5, 5]),
            vec![(1, 1, 5), (2, 0, 5), (3, 0, 5)]
        );
    }

    #[test]
    fn all_fives_gives_all_fours() {
        let rows = dec(&["0.5555", "0.5555", "0.5555", "0.5555"]);
        assert_eq!(diagonal_decimal(&rows).unwrap(), vec![4; 4]);
    }

    #[test]
    fn zeros_and_nines_avoided() {
        let rows = dec(&["0.0", "0.09", "0.009", "0.9999"]);
        let y = diagonal_decimal(&rows).unwrap();
        assert!(y.iter().all(|&d| d != 0 && d != 9));
    }

    #[test]
    fn repeating_rows() {
        // 0.999... and 1 are the same row; digit n of it is 9 for every n.
        for t in ["0.999…", "0.999...", "1", "0.9…", "1.0"] {
            let rows = parse_rows(&format!("{t}\n0.1\n0.2"), false).unwrap();
            assert_eq!(rows[0], vec![9, 9, 9], "{t}");
        }
        assert_eq!(
            parse_rows("0.12…\n0.3\n0.5\n0.5", false).unwrap()[0],
            vec![1, 2, 2, 2]
        );
        let rows = parse_rows("0.999…\n0.1", false).unwrap();
        assert_eq!(diagonal_decimal(&rows).unwrap(), vec![5, 5]);
        assert!(parse_rows("0.…", false).is_err());
        assert!(parse_rows("…", false).is_err());
        assert!(parse_rows("2", false).is_err());
    }

    #[test]
    fn errors() {
        assert_eq!(parse_rows("", false), Err(DiagError::NoRows));
        assert_eq!(diagonal_decimal(&[]), Err(DiagError::NoRows));
        let thirteen = vec!["0.1"; 13].join("\n");
        assert_eq!(parse_rows(&thirteen, false), Err(DiagError::TooManyRows));
        assert_eq!(
            parse_rows("0.1\n\n0.2", false),
            Err(DiagError::Empty { row: 2 })
        );
        let e = parse_rows("0.1234\n0.12a4", false).unwrap_err();
        assert_eq!(e, DiagError::BadChar { row: 2, col: 5 });
        assert_eq!(
            e.message(),
            "Line 2: use the form 0.1234 (digits only after the point)."
        );
        assert_eq!(
            parse_decimal_row("1.5"),
            Err(DiagError::BadChar { row: 1, col: 1 })
        );
        assert_eq!(parse_decimal_row("0."), Err(DiagError::Empty { row: 1 }));
        assert_eq!(parse_decimal_row("0.5"), Ok(vec![5]));
        let long = format!("0.{}", "1".repeat(41));
        assert_eq!(parse_decimal_row(&long), Err(DiagError::TooLong { row: 1 }));
        let ok = format!("0.{}", "1".repeat(40));
        assert_eq!(parse_decimal_row(&ok).map(|v| v.len()), Ok(40));
        assert_eq!(
            parse_decimal_row("0.1٣"),
            Err(DiagError::BadChar { row: 1, col: 4 })
        );
        assert!(!DiagError::TooLong { row: 3 }.message().is_empty());
        assert!(DiagError::BadChar { row: 2, col: 1 }
            .message_binary()
            .contains("0 and 1"));
    }

    #[test]
    fn binary() {
        let rows: Vec<Vec<u8>> = ["0101", "1111", "0000", "1010"]
            .iter()
            .map(|s| parse_binary_row(s).unwrap())
            .collect();
        assert_eq!(diagonal_binary(&rows).unwrap(), vec![1, 0, 1, 1]);
        assert_eq!(
            parse_binary_row("012"),
            Err(DiagError::BadChar { row: 1, col: 3 })
        );
        assert_eq!(parse_binary_row(""), Err(DiagError::Empty { row: 1 }));
        for (n, row) in rows.iter().enumerate() {
            let y = diagonal_binary(&rows).unwrap();
            assert_ne!(y[n], row[n]);
        }
        assert!(diagonal_binary(&[vec![2]]).is_err());
    }

    #[test]
    fn certificate_never_panics() {
        assert!(certificate(&[], &[1, 2]).is_empty());
        assert!(certificate(&[vec![1]], &[]).is_empty());
        assert_eq!(certificate(&[vec![]], &[7]), vec![(1, 0, 7)]);
    }

    #[test]
    fn random_lists_differ_on_diagonal() {
        let mut g = Lcg(12345);
        for _ in 0..1000 {
            let k = 1 + (g.next() % MAX_ROWS as u64) as usize;
            let rows: Vec<Vec<u8>> = (0..k)
                .map(|_| {
                    let len = 1 + (g.next() % MAX_LEN as u64) as usize;
                    (0..len)
                        .map(|_| match g.next() % 4 {
                            0 => 5,
                            1 => 0,
                            2 => 9,
                            _ => (g.next() % 10) as u8,
                        })
                        .collect()
                })
                .collect();
            let y = diagonal_decimal(&rows).unwrap();
            assert_eq!(y.len(), k);
            assert!(y.iter().all(|&d| d != 0 && d != 9));
            for (n, r) in rows.iter().enumerate() {
                assert_ne!(y[n], digit(r, n));
            }
            for (n, a, b) in certificate(&rows, &y) {
                assert_ne!(a, b, "row {n}");
            }
        }
    }

    #[test]
    fn review_input_edges() {
        // Line endings, trailing newline, spaces around a row.
        assert_eq!(parse_rows("0.1\r\n0.2\r\n", false).map(|r| r.len()), Ok(2));
        assert_eq!(
            parse_rows("  0.1  \n\t0.25 ", false).unwrap(),
            vec![vec![1], vec![2, 5]]
        );
        // A blank line (also whitespace only) is an error naming its line.
        assert_eq!(
            parse_rows("0.1\n   \n0.2", false),
            Err(DiagError::Empty { row: 2 })
        );
        assert_eq!(
            parse_rows("0.1\n\n", false),
            Err(DiagError::Empty { row: 2 })
        );
        assert_eq!(parse_rows(" \n\t", false), Err(DiagError::NoRows));
        // Exactly 12 rows pass, 13 do not, even when every later line is junk.
        assert!(parse_rows(&vec!["0.1"; 12].join("\n"), false).is_ok());
        assert_eq!(
            parse_rows(&format!("{}\nzzz", vec!["0.1"; 12].join("\n")), false),
            Err(DiagError::TooManyRows)
        );
        // Interior spaces, signs, exponents, a comma, wrong prefixes, non-ASCII digits.
        for bad in [
            "0.1 2",
            "0.-1",
            "0.1e3",
            "0,5",
            ".5",
            "00.5",
            "0",
            "1",
            "-0.5",
            "0.٣",
            "0.１",
            "0.5\u{0301}",
        ] {
            assert!(matches!(parse_decimal_row(bad), Err(_)), "{bad:?} accepted");
        }
        for bad in ["2", "1 0", "٣", "１", "0.1", "-1", ""] {
            assert!(parse_binary_row(bad).is_err(), "{bad:?} accepted");
        }
        assert_eq!(parse_binary_row("  101  "), Ok(vec![1, 0, 1]));
        assert_eq!(
            parse_binary_row(&"1".repeat(41)),
            Err(DiagError::TooLong { row: 1 })
        );
        assert_eq!(parse_binary_row(&"1".repeat(40)).map(|v| v.len()), Ok(40));
        // A huge line is refused, not processed.
        let huge = format!("0.{}", "7".repeat(100_000));
        assert_eq!(parse_decimal_row(&huge), Err(DiagError::TooLong { row: 1 }));
        // Direct API: oversize or malformed row lists.
        assert_eq!(
            diagonal_decimal(&vec![vec![1]; 13]),
            Err(DiagError::TooManyRows)
        );
        assert_eq!(
            diagonal_decimal(&[vec![1], vec![]]),
            Err(DiagError::Empty { row: 2 })
        );
        assert_eq!(
            diagonal_decimal(&[vec![10]]),
            Err(DiagError::BadChar { row: 1, col: 1 })
        );
        assert_eq!(
            diagonal_decimal(&[vec![1; 41]]),
            Err(DiagError::TooLong { row: 1 })
        );
        assert_eq!(diagonal_binary(&[]), Err(DiagError::NoRows));
        assert_eq!(
            diagonal_binary(&[vec![1, 2]]),
            Err(DiagError::BadChar { row: 1, col: 2 })
        );
        // Every message is non-empty and names the line.
        for e in [
            DiagError::NoRows,
            DiagError::TooManyRows,
            DiagError::Empty { row: 4 },
            DiagError::TooLong { row: 4 },
            DiagError::BadChar { row: 4, col: 2 },
        ] {
            assert!(!e.message().is_empty() && !e.message_binary().is_empty());
        }
    }

    #[test]
    fn diagonal_y_is_a_different_real_number() {
        // y has only digits 1..=8, hence one expansion; it must differ from the number x_n
        // whatever expansion (ending in 0s or 9s) x_n is given: compare with both.
        let rows = dec(&["0.1000", "0.0999", "0.4999", "0.5000"]);
        let y = diagonal_decimal(&rows).unwrap();
        for (n, r) in rows.iter().enumerate() {
            assert_ne!(y[n], r[n]);
        }
        assert!(y.iter().all(|d| (1..=8).contains(d)));
        // Binary: complement of the diagonal for 1 and 12 rows.
        assert_eq!(diagonal_binary(&[vec![0]]).unwrap(), vec![1]);
        let rows: Vec<Vec<u8>> = (0..12).map(|n| vec![(n % 2) as u8; 12]).collect();
        let y = diagonal_binary(&rows).unwrap();
        assert!(y.iter().enumerate().all(|(n, &b)| b != (n % 2) as u8));
    }
}
