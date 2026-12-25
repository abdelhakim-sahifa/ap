use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::tempdir;

#[test]
fn init_creates_project_files() {
    let directory = tempdir().expect("tempdir");
    let mut command = Command::cargo_bin("ap").expect("binary");
    command
        .current_dir(directory.path())
        .args(["init", "--yes", "--name", "demo"]);

    command
        .assert()
        .success()
        .stdout(predicate::str::contains("initialized"));
    assert!(directory.path().join(".ap/config.yaml").is_file());
    assert!(directory.path().join(".ap/context.md").is_file());
    assert!(directory.path().join(".ap/AGENT_INSTRUCTIONS.md").is_file());
    assert!(directory.path().join(".ap/assets").is_dir());
    assert!(directory.path().join(".ap/cache").is_dir());
}

#[test]
fn init_refuses_existing_project_without_force() {
    let directory = tempdir().expect("tempdir");
    let mut command = Command::cargo_bin("ap").expect("binary");
    command.current_dir(directory.path()).arg("init");
    command.assert().success();

    let mut second = Command::cargo_bin("ap").expect("binary");
    second.current_dir(directory.path()).arg("init");
    second
        .assert()
        .failure()
        .stderr(predicate::str::contains("--force"));
}
