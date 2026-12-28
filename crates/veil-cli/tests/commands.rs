use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_veil"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn rejects_unimplemented_commands_and_extra_arguments_before_collection() {
    for args in [&[][..], &["profile"], &["inventory", "--raw"]] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
    }
    assert!(run(&["--help"]).status.success());
}

#[test]
fn reports_are_scoped_to_command_and_platform() {
    for command in ["inventory", "environment", "doctor"] {
        let output = run(&[command]);
        if cfg!(all(windows, target_arch = "x86_64")) {
            assert!(matches!(output.status.code(), Some(0 | 4)));
            let text = String::from_utf8(output.stdout).unwrap();
            assert!(text.contains("windows.build = "));
            assert_eq!(
                text.contains("network.interface = "),
                command != "environment"
            );
            assert_eq!(text.contains("pnp.diskdrive = "), command != "environment");
            for field in [
                "sleep.s3",
                "hypervisor.present",
                "updates.reboot_required",
                "security.vbs",
                "feature.wsl",
            ] {
                assert_eq!(
                    text.contains(&format!("{field} = ")),
                    command != "inventory"
                );
            }
            assert_eq!(
                text.contains("cpu.logical_active = "),
                command != "environment"
            );
            assert_eq!(text.contains("Fresh results:"), command == "doctor");
            if command != "environment" {
                assert!(
                    text.lines()
                        .any(|line| line.starts_with("cpu.logical_active = ")
                            && !line.contains("Unknown"))
                );
            }
        } else {
            assert_eq!(output.status.code(), Some(3));
            assert!(output.stdout.is_empty());
            assert!(String::from_utf8_lossy(&output.stderr).contains("Unsupported"));
        }
    }
}

#[test]
fn invalid_scopes_and_raw_exports_are_rejected_without_store_access() {
    for args in [
        &["profile", "create", "--scope", "../unsafe"][..],
        &["profile", "create", "--scope", "Tenant"],
        &["profile", "create", "--scope", ""],
        &["profile", "show", "invalid"],
        &["validate", "bad"],
        &["profile", "rotate", "bad", "--revision", "1"],
        &[
            "profile",
            "rotate",
            "0123456789abcdef0123456789abcdef",
            "--revision",
            "0",
        ],
        &["report", "export"],
        &["report", "export", "--raw"],
    ] {
        let result = run(args);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&result.stderr).contains("unsafe"));
    }
}

#[test]
fn redacted_export_uses_the_read_only_report_path() {
    let output = run(&["report", "export", "--redacted"]);
    if cfg!(all(windows, target_arch = "x86_64")) {
        assert!(matches!(output.status.code(), Some(0 | 4)));
        assert!(String::from_utf8_lossy(&output.stdout).contains("Fresh results:"));
    } else {
        assert_eq!(output.status.code(), Some(3));
    }
}

#[cfg(all(windows, target_arch = "x86_64"))]
#[test]
#[ignore = "writes two test drafts on a disposable Windows CI runner"]
fn draft_persistence_across_processes() {
    let create = |scope: &str| {
        let output = run(&["profile", "create", "--scope", scope]);
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(!text.contains(scope));
        assert!(text.ends_with(" Draft revision=1\n"));
        text
    };
    let first = create("ci.first");
    assert!(first == create("ci.first"));
    assert!(first != create("ci.second"));
    let id = first.split_whitespace().next().unwrap();
    let show = run(&["profile", "show", id]);
    assert!(show.status.success() && show.stdout == first.as_bytes());
    let list = run(&["profile", "list"]);
    assert!(list.status.success() && String::from_utf8_lossy(&list.stdout).contains(id));
    let rotate = || run(&["profile", "rotate", id, "--revision", "1"]);
    let rotated = rotate();
    assert!(rotated.status.success());
    assert!(String::from_utf8_lossy(&rotated.stdout).ends_with("revision=2\n"));
    assert!(!rotate().status.success());
    assert!(run(&["profile", "show", id]).stdout == rotated.stdout);
    let output = run(&["profile", "list", "--json"]);
    let summary: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(summary["drafts"][0]["aliases"], 4);
    assert!(summary["drafts"][0].get("pseudonym").is_none());
    let verify = run(&["validate", id]);
    assert_eq!(verify.status.code(), Some(4));
    assert!(verify.stdout.starts_with(b"Unknown"));
}
