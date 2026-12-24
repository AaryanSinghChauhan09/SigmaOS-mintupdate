//! Integration tests for the `sigmaos_mintupdate` CLI.
//!
//! Exercises the binary end-to-end with JSON fixtures: policy show, check
//! over the file backend, JSON output mode, hold lists, and the failure
//! paths (missing file, malformed JSON, bad flags).

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn cargo_bin() -> PathBuf {
    // CARGO_BIN_EXE_* is set by cargo when running integration tests.
    std::env::var_os("CARGO_BIN_EXE_sigmaos_mintupdate")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/debug/sigmaos_mintupdate")
        })
}

fn run(args: &[&str]) -> Output {
    Command::new(cargo_bin()).args(args).output().unwrap()
}

fn stdout_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn write_updates(dir: &std::path::Path, body: &str) -> PathBuf {
    let path = dir.join("updates.json");
    fs::write(&path, body).unwrap();
    path
}

#[test]
fn policy_show_defaults_to_stable_channel() {
    // Arrange / Act
    let out = run(&["policy", "show"]);

    // Assert
    assert!(out.status.success());
    let stdout = stdout_of(&out);
    assert!(stdout.contains("channel:        stable"));
    assert!(stdout.contains("auto-security:  true"));
    assert!(stdout.contains("auto-minor:     false"));
}

#[test]
fn policy_show_json_is_parseable() {
    // Arrange / Act
    let out = run(&["policy", "show", "--json"]);

    // Assert
    assert!(out.status.success());
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout_of(&out)).expect("policy JSON should parse");
    assert_eq!(parsed["channel"], "stable");
    assert_eq!(parsed["auto_security"], true);
    assert!(parsed["held"].is_array());
}

#[test]
fn check_applies_default_stable_policy() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let file = write_updates(
        dir.path(),
        r#"[
            {"name":"linux-image","from_version":"6.1","to_version":"6.2","class":"major"},
            {"name":"openssl","from_version":"3.0.1","to_version":"3.0.2","class":"security"},
            {"name":"curl","from_version":"8.0","to_version":"8.1","class":"bugfix"}
        ]"#,
    );

    // Act
    let out = run(&["check", "--updates-file", file.to_str().unwrap()]);

    // Assert
    assert!(out.status.success());
    let stdout = stdout_of(&out);
    assert!(stdout.contains("notify\tlinux-image"));
    assert!(stdout.contains("apply\topenssl"));
    assert!(stdout.contains("notify\tcurl"));
    assert!(stdout.contains("apply=1 notify=2 hold=0"));
}

#[test]
fn check_holds_pinned_packages() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let file = write_updates(
        dir.path(),
        r#"[{"name":"pinned-pkg","from_version":"1.0","to_version":"2.0","class":"security"}]"#,
    );

    // Act
    let out = run(&[
        "check",
        "--updates-file",
        file.to_str().unwrap(),
        "--hold",
        "pinned-pkg",
    ]);

    // Assert
    assert!(out.status.success());
    let stdout = stdout_of(&out);
    assert!(stdout.contains("hold\tpinned-pkg"));
    assert!(stdout.contains("apply=0 notify=0 hold=1"));
}

#[test]
fn check_json_mode_emits_report() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let file = write_updates(
        dir.path(),
        r#"[{"name":"a","from_version":"1","to_version":"2","class":"feature"}]"#,
    );

    // Act
    let out = run(&["check", "--updates-file", file.to_str().unwrap(), "--json"]);

    // Assert
    assert!(out.status.success());
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout_of(&out)).expect("report JSON should parse");
    assert_eq!(parsed["backend"], "file");
    assert_eq!(parsed["items"][0]["decision"], "notify");
}

#[test]
fn check_missing_file_fails() {
    // Arrange / Act
    let out = run(&["check", "--updates-file", "/nonexistent/updates.json"]);

    // Assert
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("sigmaos_mintupdate"));
}

#[test]
fn check_malformed_json_fails() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let file = write_updates(dir.path(), "{not json");

    // Act
    let out = run(&["check", "--updates-file", file.to_str().unwrap()]);

    // Assert
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("malformed data"));
}

#[test]
fn check_invalid_item_fails() {
    // Arrange — whitespace-only package name is rejected at the boundary.
    let dir = tempfile::tempdir().unwrap();
    let file = write_updates(
        dir.path(),
        r#"[{"name":"  ","from_version":"1","to_version":"2"}]"#,
    );

    // Act
    let out = run(&["check", "--updates-file", file.to_str().unwrap()]);

    // Assert
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("invalid update item"));
}

#[test]
fn unknown_flag_fails() {
    // Arrange / Act
    let out = run(&["check", "--bogus"]);

    // Assert
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("unknown flag"));
}

#[test]
fn help_lists_commands() {
    // Arrange / Act
    let out = run(&["--help"]);

    // Assert
    assert!(out.status.success());
    let stdout = stdout_of(&out);
    assert!(stdout.contains("check"));
    assert!(stdout.contains("policy show"));
}
