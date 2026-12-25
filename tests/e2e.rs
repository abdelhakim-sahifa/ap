use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::Path;
use tempfile::tempdir;

fn ap(directory: &Path) -> Command {
    let mut command = Command::cargo_bin("ap").expect("binary");
    command.current_dir(directory);
    command
}

fn init_and_register(directory: &Path, filenames: &[&str]) {
    ap(directory)
        .args(["init", "--yes", "--name", "e2e"])
        .assert()
        .success();
    for filename in filenames {
        ap(directory).args(["new", filename]).assert().success();
    }
}

fn write_png(path: &Path, size: u32) {
    let image = image::RgbaImage::from_pixel(size, size, image::Rgba([12, 34, 56, 255]));
    image.save(path).expect("save png fixture");
}

#[test]
fn full_cli_workflow_collect_validate_detect_change_and_recover() {
    let project = tempdir().expect("project tempdir");
    let root = project.path();
    init_and_register(root, &["logo.png", "mark.svg", "data.json"]);

    let source = root.join("downloads");
    fs::create_dir_all(&source).expect("create source directory");
    ap(root)
        .args(["source", "set", "downloads"])
        .assert()
        .success();
    ap(root)
        .arg("source")
        .assert()
        .success()
        .stdout(predicate::str::contains("downloads"));

    write_png(&source.join("logo.png"), 2);
    fs::write(
        source.join("mark.svg"),
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2"><rect width="2" height="2"/></svg>"#,
    )
    .expect("write svg fixture");
    fs::write(source.join("data.json"), br#"{"ready":true}"#).expect("write json fixture");
    fs::write(source.join("logo.png.part"), b"incomplete download").expect("write partial fixture");

    let logo_destination = root.join("assets/png/logo/logo.png");
    let svg_destination = root.join("assets/svg/mark/mark.svg");
    let json_destination = root.join("assets/json/data/data.json");
    let manifest = root.join(".ap/manifest.yaml");

    ap(root)
        .args(["collect", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("matched: 3"));
    assert!(!logo_destination.exists());
    assert!(!svg_destination.exists());
    assert!(!json_destination.exists());
    assert!(!manifest.exists());

    ap(root).args(["collect", "--yes"]).assert().success();
    assert!(logo_destination.is_file());
    assert!(svg_destination.is_file());
    assert!(json_destination.is_file());
    assert!(
        source.join("logo.png").is_file(),
        "copy mode must preserve sources"
    );
    assert!(source.join("mark.svg").is_file());
    assert!(source.join("data.json").is_file());
    let manifest_text = fs::read_to_string(&manifest).expect("manifest exists");
    assert!(manifest_text.contains("validation_result: valid"));
    assert!(manifest_text.contains("sha256:"));

    ap(root)
        .arg("check")
        .assert()
        .success()
        .stdout(predicate::str::contains("check passed: 3 asset(s)"));

    ap(root)
        .arg("status")
        .assert()
        .success()
        .stdout(predicate::str::contains("collected: 3"))
        .stdout(predicate::str::contains("changed: 0"))
        .stdout(predicate::str::contains("invalid: 0"))
        .stdout(predicate::str::contains("pending: 0"));

    let list_output = ap(root)
        .args(["list", "--json"])
        .output()
        .expect("list json");
    assert!(list_output.status.success());
    let items: serde_json::Value =
        serde_json::from_slice(&list_output.stdout).expect("parse list json");
    let items = items.as_array().expect("list json array");
    assert_eq!(items.len(), 3);
    for item in items {
        assert_eq!(
            item.get("status").and_then(|value| value.as_str()),
            Some("collected")
        );
    }

    // A modified but still valid destination is reported as changed while check
    // continues to validate the file contents.
    write_png(&logo_destination, 3);
    ap(root)
        .arg("status")
        .assert()
        .success()
        .stdout(predicate::str::contains("changed: 1"))
        .stdout(predicate::str::contains("collected: 2"));
    ap(root)
        .arg("check")
        .assert()
        .success()
        .stdout(predicate::str::contains("check passed: 3 asset(s)"));

    // Corrupting a destination is detected by check and reports a clear error.
    fs::write(&logo_destination, b"not a png").expect("corrupt destination");
    ap(root)
        .arg("check")
        .assert()
        .failure()
        .stderr(predicate::str::contains("image could not be decoded"));

    // Explicit overwrite recovers the destination from the preserved source.
    ap(root)
        .args(["collect", "--overwrite", "true", "--yes"])
        .assert()
        .success();
    ap(root)
        .arg("check")
        .assert()
        .success()
        .stdout(predicate::str::contains("check passed: 3 asset(s)"));
    ap(root)
        .arg("status")
        .assert()
        .success()
        .stdout(predicate::str::contains("collected: 3"))
        .stdout(predicate::str::contains("changed: 0"));
}

#[test]
fn ambiguous_recursive_match_fails_without_touching_destinations() {
    let project = tempdir().expect("project tempdir");
    let root = project.path();
    init_and_register(root, &["logo.png"]);

    let source = root.join("downloads");
    let first = source.join("batch-a");
    let second = source.join("batch-b");
    fs::create_dir_all(&first).expect("create first batch");
    fs::create_dir_all(&second).expect("create second batch");
    write_png(&first.join("logo.png"), 2);
    write_png(&second.join("logo.png"), 2);

    ap(root)
        .args(["collect", "-p"])
        .arg(&source)
        .arg("--yes")
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "ambiguous match for logo.png: 2 candidates",
        ));

    let destination = root.join("assets/png/logo/logo.png");
    assert!(!destination.exists());
    assert!(first.join("logo.png").is_file());
    assert!(second.join("logo.png").is_file());
    assert!(!root.join(".ap/manifest.yaml").exists());
}
