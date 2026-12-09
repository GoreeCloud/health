use std::process::Command;

#[test]
fn demo_reports_partial_synthetic_result() {
    let output = Command::new(env!("CARGO_BIN_EXE_gc-health"))
        .arg("demo")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("SYNTHETIC DATA ONLY"));
    assert!(stdout.contains("Unambiguous steps: 140"));
    assert!(stdout.contains("Excluded overlapping records: 2"));
    assert!(stdout.contains("not a daily step count"));
}
#[test]
fn unsupported_commands_fail_closed() {
    let output = Command::new(env!("CARGO_BIN_EXE_gc-health"))
        .args(["import", "private.xml"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("private.xml"));
    assert!(output.stdout.is_empty());
}
#[test]
fn help_and_version_disclose_preview() {
    let output = Command::new(env!("CARGO_BIN_EXE_gc-health"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("synthetic development preview"));
    let output = Command::new(env!("CARGO_BIN_EXE_gc-health"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains("No real-data ingestion"));
}
