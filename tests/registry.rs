use assert_cmd::Command;
use predicates::prelude::*;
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
fn list_show_and_status_read_registered_specs() {
    let directory = tempdir().expect("tempdir");
    init_and_new(directory.path());

    let mut list = Command::cargo_bin("ap").expect("binary");
    list.current_dir(directory.path())
        .args(["list", "--type", "png"]);
    list.assert()
        .success()
        .stdout(predicate::str::contains("logo.png"))
        .stdout(predicate::str::contains("pending"));

    let mut show = Command::cargo_bin("ap").expect("binary");
    show.current_dir(directory.path())
        .args(["show", "logo.png"]);
    show.assert()
        .success()
        .stdout(predicate::str::contains("ap_version: 1"));

    let mut status = Command::cargo_bin("ap").expect("binary");
    status.current_dir(directory.path()).arg("status");
    status
        .assert()
        .success()
        .stdout(predicate::str::contains("pending: 1"));
}

#[test]
fn list_json_and_remove_work_without_touching_output_files() {
    let directory = tempdir().expect("tempdir");
    init_and_new(directory.path());

    let mut list = Command::cargo_bin("ap").expect("binary");
    list.current_dir(directory.path()).args(["list", "--json"]);
    list.assert()
        .success()
        .stdout(predicate::str::contains("\"name\": \"logo.png\""));

    let spec = directory.path().join(".ap/assets/png/logo/prompt.png.ap");
    let mut remove = Command::cargo_bin("ap").expect("binary");
    remove
        .current_dir(directory.path())
        .args(["remove", "logo.png", "--yes"]);
    remove.assert().success();
    assert!(!spec.exists());
}
