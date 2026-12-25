use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn init_and_new(directory: &std::path::Path) {
    let mut init = Command::cargo_bin("ap").expect("binary");
    init.current_dir(directory).args(["init", "--yes"]);
    init.assert().success();

    let mut new = Command::cargo_bin("ap").expect("binary");
    new.current_dir(directory).args(["new", "logo.png"]);
    new.assert().success();
}

#[test]
fn dry_run_does_not_import_or_write_manifest() {
    let project = tempdir().expect("project tempdir");
    let source = tempdir().expect("source tempdir");
    init_and_new(project.path());
    fs::write(source.path().join("logo.png"), b"png fixture").expect("source file");

    let mut collect = Command::cargo_bin("ap").expect("binary");
    collect
        .current_dir(project.path())
        .args(["collect", "-p"])
        .arg(source.path())
        .arg("--dry-run");
    collect
        .assert()
        .success()
        .stdout(predicate::str::contains("matched: 1"));
    assert!(!project.path().join("assets/png/logo/logo.png").exists());
    assert!(!project.path().join(".ap/manifest.yaml").exists());
}

#[test]
fn collect_copies_and_records_checksum() {
    let project = tempdir().expect("project tempdir");
    let source = tempdir().expect("source tempdir");
    init_and_new(project.path());
    fs::write(source.path().join("logo.png"), b"png fixture").expect("source file");

    let mut collect = Command::cargo_bin("ap").expect("binary");
    collect
        .current_dir(project.path())
        .args(["collect", "-p"])
        .arg(source.path())
        .arg("--yes");
    collect.assert().success();
    assert!(project.path().join("assets/png/logo/logo.png").is_file());
    assert!(source.path().join("logo.png").is_file());
    let manifest = fs::read_to_string(project.path().join(".ap/manifest.yaml")).expect("manifest");
    assert!(manifest.contains("validation_result: valid"));
    assert!(manifest.contains("sha256:"));
}

#[test]
fn move_removes_source_only_after_import() {
    let project = tempdir().expect("project tempdir");
    let source = tempdir().expect("source tempdir");
    init_and_new(project.path());
    fs::write(source.path().join("logo.png"), b"png fixture").expect("source file");

    let mut collect = Command::cargo_bin("ap").expect("binary");
    collect
        .current_dir(project.path())
        .args(["collect", "-p"])
        .arg(source.path())
        .args(["--move", "--yes"]);
    collect.assert().success();
    assert!(project.path().join("assets/png/logo/logo.png").is_file());
    assert!(!source.path().join("logo.png").exists());
}

#[test]
fn existing_destination_is_rejected_without_overwrite() {
    let project = tempdir().expect("project tempdir");
    let source = tempdir().expect("source tempdir");
    init_and_new(project.path());
    let destination = project.path().join("assets/png/logo/logo.png");
    fs::create_dir_all(destination.parent().expect("destination parent")).expect("destination dir");
    fs::write(&destination, b"old").expect("existing output");
    fs::write(source.path().join("logo.png"), b"new").expect("source file");

    let mut collect = Command::cargo_bin("ap").expect("binary");
    collect
        .current_dir(project.path())
        .args(["collect", "-p"])
        .arg(source.path());
    collect
        .assert()
        .failure()
        .stderr(predicate::str::contains("collection has conflicts"));
    assert_eq!(fs::read(&destination).expect("destination"), b"old");
}
