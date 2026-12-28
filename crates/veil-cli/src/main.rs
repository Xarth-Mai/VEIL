#![forbid(unsafe_code)]

use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};
use veil_core::{Freshness, Semantic, Snapshot, ValueState};
use veil_platform::{Report, collect};
const USAGE: &str = "Usage: veil inventory | environment | doctor | report export --redacted";
fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).take(5).collect();
    let Some(args) = args.iter().map(|s| s.to_str()).collect::<Option<Vec<_>>>() else {
        return usage();
    };
    let report = match args.as_slice() {
        ["inventory"] => Report::Inventory,
        ["environment"] => Report::Environment,
        ["doctor"] | ["report", "export", "--redacted"] => Report::Doctor,
        ["--help" | "-h"] => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => return usage(),
    };
    let Some(snapshot) = collect(report) else {
        eprintln!("Unsupported: Windows x64 required");
        return ExitCode::from(3);
    };
    match render(&snapshot, report, io::stdout().lock()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(4),
        Err(_) => ExitCode::FAILURE,
    }
}

fn render(snapshot: &Snapshot, report: Report, mut out: impl Write) -> io::Result<bool> {
    let mut available = 0;
    for item in &snapshot.observations {
        write!(out, "{} = ", item.field)?;
        match &item.value_state {
            ValueState::Present(_) if item.freshness != Freshness::Fresh => write!(out, "Unknown")?,
            ValueState::Present(value) => {
                available += 1;
                match item.semantic {
                    Semantic::Topology | Semantic::Capability | Semantic::RuntimeState => {
                        write!(out, "{value}")?
                    }
                    _ => write!(out, "<redacted>")?,
                }
            }
            state => write!(out, "Unknown ({state:?})")?,
        }
        writeln!(out, " [{}; {:?}]", item.source, item.freshness)?;
    }
    let total = snapshot.observations.len();
    if report == Report::Doctor {
        writeln!(
            out,
            "Fresh results: {available}/{total} | Platform qualification: Unknown"
        )?;
    }
    Ok(total > 0 && available == total)
}

#[cfg(test)]
#[path = "../../../tests/fixtures/inventory.rs"]
mod inventory;

#[test]
fn partial_report_preserves_errors_and_redacts_fresh_and_cached_identifiers() {
    let mut snapshot = inventory::partial_snapshot();
    for freshness in [Freshness::Cached, Freshness::Fresh] {
        snapshot.observations[0].freshness = freshness;
        let mut output = Vec::new();
        assert!(!render(&snapshot, Report::Doctor, &mut output).unwrap());
        let text = String::from_utf8(output).unwrap();
        assert!(!text.contains("synthetic-serial"));
        assert!(text.contains("Unknown (AccessDenied)"));
        assert!(text.contains("Unknown (Missing)"));
        if snapshot.observations[0].freshness == Freshness::Fresh {
            assert!(text.contains("<redacted>"));
            assert!(text.contains("1/3"));
        } else {
            assert!(text.contains("0/3"));
        }
    }
}
