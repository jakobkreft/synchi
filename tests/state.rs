use assert_cmd::assert::Assert;
use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;
use std::fs;
use std::path::Path;

fn setup() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("root_a")).unwrap();
    fs::create_dir(dir.path().join("root_b")).unwrap();
    fs::write(
        dir.path().join("config.toml"),
        "root_a = \"./root_a\"\nroot_b = \"./root_b\"\n",
    )
    .unwrap();
    dir
}

fn synchi(dir: &Path, args: &[&str]) -> Assert {
    let mut cmd = cargo_bin_cmd!("synchi");
    cmd.current_dir(dir)
        .arg("--config")
        .arg(dir.join("config.toml"))
        .args(args)
        .assert()
        .success()
}

#[test]
fn files_identical_before_first_sync_are_tracked() {
    let dir = setup();
    let (a, b) = (dir.path().join("root_a"), dir.path().join("root_b"));
    for root in [&a, &b] {
        fs::write(root.join("edit_me.txt"), "same").unwrap();
        fs::write(root.join("delete_me.txt"), "same").unwrap();
    }
    synchi(dir.path(), &["sync", "--yes"]);

    fs::write(a.join("edit_me.txt"), "changed on A").unwrap();
    fs::remove_file(a.join("delete_me.txt")).unwrap();
    synchi(dir.path(), &["sync", "--dry-run"])
        .stdout(contains("Conflicts: 0"))
        .stdout(contains("Copy A → B edit_me.txt"))
        .stdout(contains("Delete in B delete_me.txt"));
}

#[test]
fn files_changed_the_same_way_on_both_roots_are_tracked() {
    let dir = setup();
    let (a, b) = (dir.path().join("root_a"), dir.path().join("root_b"));
    fs::write(a.join("file.txt"), "first").unwrap();
    synchi(dir.path(), &["sync", "--yes"]);

    fs::write(a.join("file.txt"), "second version").unwrap();
    fs::write(b.join("file.txt"), "second version").unwrap();
    synchi(dir.path(), &["sync", "--yes"]);

    fs::write(a.join("file.txt"), "third version on A").unwrap();
    synchi(dir.path(), &["sync", "--dry-run"])
        .stdout(contains("Conflicts: 0"))
        .stdout(contains("Copy A → B file.txt"));
}

#[test]
fn path_deleted_on_both_roots_is_forgotten() {
    let dir = setup();
    let (a, b) = (dir.path().join("root_a"), dir.path().join("root_b"));
    fs::write(a.join("file.txt"), "data").unwrap();
    synchi(dir.path(), &["sync", "--yes"]);

    fs::remove_file(a.join("file.txt")).unwrap();
    fs::remove_file(b.join("file.txt")).unwrap();
    synchi(dir.path(), &["sync", "--yes"]);

    fs::write(a.join("file.txt"), "data").unwrap();
    synchi(dir.path(), &["sync", "--dry-run"])
        .stdout(contains("Delete in A: 0"))
        .stdout(contains("Copy A → B file.txt"));
}
