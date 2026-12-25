use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn init_and_new(directory: &std::path::Path, filename: &str) {
    let mut init = Command::cargo_bin("ap").expect("binary");
    init.current_dir(directory).args(["init", "--yes"]);
    init.assert().success();

    let mut new = Command::cargo_bin("ap").expect("binary");
    new.current_dir(directory).args(["new", filename]);
    new.assert().success();
}

#[test]
fn check_accepts_valid_json_output() {
    let project = tempdir().expect("project tempdir");
    init_and_new(project.path(), "data.json");
    fs::create_dir_all(project.path().join("assets/json")).expect("JSON directory");
    fs::write(
        project.path().join("assets/json/data.json"),
        br#"{"ready":true}"#,
    )
    .expect("JSON output");

    let mut check = Command::cargo_bin("ap").expect("binary");
    check.current_dir(project.path()).arg("check");
    check
        .assert()
        .success()
        .stdout(predicate::str::contains("check passed: 1 asset(s)"));
}

#[test]
fn check_rejects_invalid_json_output() {
    let project = tempdir().expect("project tempdir");
    init_and_new(project.path(), "data.json");
    fs::create_dir_all(project.path().join("assets/json")).expect("JSON directory");
    fs::write(project.path().join("assets/json/data.json"), b"not json").expect("JSON output");

    let mut check = Command::cargo_bin("ap").expect("binary");
    check.current_dir(project.path()).arg("check");
    check
        .assert()
        .failure()
        .stderr(predicate::str::contains("JSON is invalid"));
}

#[test]
fn check_accepts_well_formed_svg() {
    let project = tempdir().expect("project tempdir");
    init_and_new(project.path(), "mark.svg");
    fs::create_dir_all(project.path().join("assets/svg")).expect("SVG directory");
    fs::write(
        project.path().join("assets/svg/mark.svg"),
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"></svg>"#,
    )
    .expect("SVG output");

    let mut check = Command::cargo_bin("ap").expect("binary");
    check.current_dir(project.path()).arg("check");
    check.assert().success();
}
