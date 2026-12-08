//! `dm-catalog routes` prints every hash route, one per line.
//! `dm-catalog tex` prints one JSON object per TeX fragment, one per line.
//! `dm-catalog check` prints registry problems and exits 1 if there are any.

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let sections = dm_catalog::all_sections();
    let lines = match std::env::args().nth(1).as_deref() {
        Some("routes") => dm_catalog::routes(&sections),
        Some("tex") => dm_catalog::tex_lines(&sections),
        Some("check") => {
            let problems = dm_kit::registry::registry_problems(&sections);
            for p in &problems {
                println!("{p}");
            }
            return if problems.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            };
        }
        _ => {
            eprintln!("usage: dm-catalog routes|tex|check");
            return ExitCode::from(2);
        }
    };
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in lines {
        // A closed pipe (e.g. `| head`) is not an error worth a panic.
        if writeln!(out, "{line}").is_err() {
            break;
        }
    }
    ExitCode::SUCCESS
}
