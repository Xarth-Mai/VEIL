#![forbid(unsafe_code)]

use std::{
    env,
    io::{self, Write},
    process::ExitCode,
};
use veil_core::{Freshness, Observation, Semantic, Snapshot, ValueState};
use veil_platform::{
    Report, collect,
    profiles::{self, Error, Request},
};

const USAGE: &str =
    "Usage: veil inventory | environment | doctor | report export --redacted [--json]
       veil profile list [--json] | profile create --scope <scope> | profile show <id> | validate <id>
       veil profile rotate <id> --revision <number>";

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

enum Output {
    Text,
    Json,
    Validation,
}
fn profile(request: Request<'_>, mode: Output) -> ExitCode {
    let records = match profiles::execute(request) {
        Ok(rows) => rows,
        Err(Error::InvalidInput) => return usage(),
        Err(error) => {
            eprintln!("Profile: {error:?}");
            return if error == Error::Unsupported {
                ExitCode::from(3)
            } else {
                ExitCode::FAILURE
            };
        }
    };
    let mut out = io::stdout().lock();
    if matches!(mode, Output::Json) {
        let profiles: Vec<_> = records.iter().map(|s|serde_json::json!({"id":s.id,"scope":s.scope,"revision":s.revision,"aliases":s.aliases})).collect();
        let body = serde_json::json!({"schema_version":1,"drafts":profiles});
        return if serde_json::to_writer(&mut out, &body).is_ok() && out.flush().is_ok() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    if matches!(mode, Output::Validation) {
        return match writeln!(out, "Unknown (draft; no authorized application evidence)") {
            Ok(()) => ExitCode::from(4),
            Err(_) => ExitCode::FAILURE,
        };
    }
    for item in records {
        if writeln!(out, "{} Draft revision={}", item.id, item.revision).is_err() {
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).take(5).collect();
    let Some(args) = args.iter().map(|s| s.to_str()).collect::<Option<Vec<_>>>() else {
        return usage();
    };
    let report = match args.as_slice() {
        ["inventory"] => Report::Inventory,
        ["environment"] => Report::Environment,
        ["doctor"]
        | ["report", "export", "--redacted"]
        | ["report", "export", "--redacted", "--json"] => Report::Doctor,
        ["profile", "list", "--json"] => return profile(Request::List, Output::Json),
        ["profile", "rotate", id, "--revision", revision] => {
            let Ok(number) = revision.parse::<u64>() else {
                return usage();
            };
            return profile(Request::Rotate(id, number), Output::Text);
        }
        ["profile", "list"] => return profile(Request::List, Output::Text),
        ["profile", "create", "--scope", scope] => {
            return profile(Request::Create(scope), Output::Text);
        }
        ["profile", "show", id] => return profile(Request::Show(id), Output::Text),
        ["validate", id] => return profile(Request::Show(id), Output::Validation),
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
    let output = io::stdout().lock();
    let result = if args.last() == Some(&"--json") {
        export(&snapshot, output)
    } else {
        render(&snapshot, report, output)
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(4),
        Err(_) => ExitCode::FAILURE,
    }
}

fn reading(item: &Observation) -> (&'static str, Option<&str>) {
    match &item.value_state {
        ValueState::Present(_) if item.freshness != Freshness::Fresh => ("Unknown", None),
        ValueState::Present(value) => match item.semantic {
            Semantic::Topology | Semantic::Capability | Semantic::RuntimeState => {
                ("Present", Some(value))
            }
            _ => ("Redacted", None),
        },
        ValueState::Missing => ("Missing", None),
        ValueState::Invalid => ("Invalid", None),
        ValueState::Failed => ("Failed", None),
        ValueState::AccessDenied => ("AccessDenied", None),
        ValueState::Unsupported => ("Unsupported", None),
    }
}

fn export(snapshot: &Snapshot, mut out: impl Write) -> io::Result<bool> {
    use serde_json::json;
    let mut complete = !snapshot.observations.is_empty();
    let observations: Vec<_> = snapshot
        .observations
        .iter()
        .map(|item| {
            let (status, value) = reading(item);
            complete &= matches!(status, "Present" | "Redacted");
            json!({"field":item.field, "source":item.source, "status":status,
            "value":value, "freshness":format!("{:?}",item.freshness)})
        })
        .collect();
    let captured = snapshot
        .captured_at
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?;
    let report = json!({"schema_version":1,"captured_at_unix":captured.as_secs(),"observations":observations});
    serde_json::to_writer(&mut out, &report)?;
    out.flush()?;
    Ok(complete)
}

fn render(snapshot: &Snapshot, report: Report, mut out: impl Write) -> io::Result<bool> {
    let mut available = 0;
    for item in &snapshot.observations {
        write!(out, "{} = ", item.field)?;
        let (status, value) = reading(item);
        match (status, value) {
            (_, Some(value)) => {
                available += 1;
                write!(out, "{value}")?;
            }
            ("Redacted", _) => {
                available += 1;
                write!(out, "<redacted>")?;
            }
            ("Unknown", _) => write!(out, "Unknown")?,
            _ => write!(out, "Unknown ({status})")?,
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

#[test]
fn json_excludes_identity_and_correlation_data() {
    let mut snapshot = inventory::partial_snapshot();
    snapshot.observations[0].freshness = Freshness::Fresh;
    snapshot.observations[0].device_ref = Some("private-reference".into());
    snapshot.observations[1].semantic = Semantic::ApplicationPseudonym;
    snapshot.observations[1].value_state = ValueState::Present("private-alias".into());
    let mut bytes = Vec::new();
    assert!(!export(&snapshot, &mut bytes).unwrap());
    let text = String::from_utf8(bytes).unwrap();
    for secret in [
        "synthetic-serial",
        "private-reference",
        "private-alias",
        "capture_id",
        "device_ref",
        "scope",
    ] {
        assert!(!text.contains(secret));
    }
    let report: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(report["schema_version"], 1);
    for index in 0..2 {
        assert_eq!(report["observations"][index]["status"], "Redacted");
        assert!(report["observations"][index]["value"].is_null());
    }
    assert_eq!(report["observations"][2]["status"], "AccessDenied");
}

#[test]
fn output_matches_the_desktop_fixture() {
    let mut snapshot = inventory::partial_snapshot();
    snapshot.observations.rotate_left(1);
    let memory = &mut snapshot.observations[0];
    memory.semantic = Semantic::Capability;
    memory.field = "memory.installed_kib".into();
    memory.value_state = ValueState::Present("16777216".into());
    snapshot.observations[1].field = "sleep.s3".into();
    snapshot.observations[1].semantic = Semantic::Capability;
    snapshot.observations[2].freshness = Freshness::Fresh;
    let mut data = Vec::new();
    assert!(!export(&snapshot, &mut data).unwrap());
    let expected = include_str!("../../../tests/fixtures/report.json");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&data).unwrap(),
        serde_json::from_str::<serde_json::Value>(expected).unwrap()
    );
}
