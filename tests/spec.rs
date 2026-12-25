use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn init(directory: &std::path::Path) {
    let mut command = Command::cargo_bin("ap").expect("binary");
    command.current_dir(directory).args(["init", "--yes"]);
    command.assert().success();
}

#[test]
fn new_uses_configured_destination_and_persists_it() {
    let directory = tempdir().expect("tempdir");
    init(directory.path());

    let mut command = Command::cargo_bin("ap").expect("binary");
    command
        .current_dir(directory.path())
        .args(["new", "logo.png"]);
    command.assert().success();

    let spec = directory.path().join(".ap/assets/png/logo/prompt.png.ap");
    assert!(spec.is_file());
    let contents = fs::read_to_string(spec).expect("spec");
    assert!(contents.contains("filename: logo.png"));
    assert!(contents.contains("directory:"));
}

#[test]
fn add_rejects_absolute_path_through_in() {
    let directory = tempdir().expect("tempdir");
    init(directory.path());

    let mut command = Command::cargo_bin("ap").expect("binary");
    command
        .current_dir(directory.path())
        .args(["add", "logo.svg", "--in", ".."]);
    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("escapes the project root"));
}

#[test]
fn instructions_can_include_context() {
    let directory = tempdir().expect("tempdir");
    init(directory.path());

    let mut command = Command::cargo_bin("ap").expect("binary");
    command
        .current_dir(directory.path())
        .args(["instructions", "--with-context"]);
    command
        .assert()
        .success()
        .stdout(predicate::str::contains("AssetPrompt Instructions"))
        .stdout(predicate::str::contains("Project Context"));
}
