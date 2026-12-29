//! `cook build web` and links: the site is written where the user said, not
//! where a link left in the collection or in the output directory leads.

#![cfg(unix)]

#[path = "common/mod.rs"]
mod common;

use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

/// `<tmp>/project/recipes/Soup.cook`, and `<tmp>/elsewhere/` with one file.
fn fixture() -> TempDir {
    let dir = TempDir::new().unwrap();
    let recipes = dir.path().join("project/recipes");
    std::fs::create_dir_all(&recipes).unwrap();
    std::fs::write(recipes.join("Soup.cook"), "Boil @water{1%l}.\n").unwrap();
    std::fs::create_dir_all(dir.path().join("elsewhere")).unwrap();
    std::fs::write(dir.path().join("elsewhere/index.html"), "kept").unwrap();
    dir
}

fn build(dir: &TempDir, cwd: &str, args: &[&str]) -> Output {
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("cook"));
    common::with_isolated_config(&mut cmd, dir.path())
        .current_dir(dir.path().join(cwd))
        .args(["build", "web"])
        .args(args)
        .output()
        .unwrap()
}

fn assert_refused(dir: &TempDir, output: Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains("is a link"), "{stderr}");
    let elsewhere = dir.path().join("elsewhere");
    assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 1);
    assert_eq!(
        std::fs::read_to_string(elsewhere.join("index.html")).unwrap(),
        "kept"
    );
}

fn assert_built(output: Output, site: &Path) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    let index = std::fs::read_to_string(site.join("index.html")).unwrap();
    assert!(index.contains("Soup"), "{index}");
}

#[test]
fn a_linked_default_directory_is_refused() {
    for (cwd, args) in [
        ("project/recipes", &[][..]),
        ("project", &["--base-path", "recipes"][..]),
    ] {
        let dir = fixture();
        symlink(
            dir.path().join("elsewhere"),
            dir.path().join(cwd).join("_site"),
        )
        .unwrap();
        assert_refused(&dir, build(&dir, cwd, args));
    }
}

#[test]
fn a_named_directory_behind_a_link_in_the_collection_is_refused() {
    let dir = fixture();
    symlink(
        dir.path().join("elsewhere"),
        dir.path().join("project/recipes/out"),
    )
    .unwrap();
    assert_refused(&dir, build(&dir, "project/recipes", &["out"]));
    assert_refused(&dir, build(&dir, "project/recipes", &["out/site"]));
    assert_refused(
        &dir,
        build(&dir, "project", &["recipes/out", "--base-path", "recipes"]),
    );
}

#[test]
fn a_link_inside_the_output_directory_is_refused() {
    let dir = fixture();
    let site = dir.path().join("project/recipes/_site");
    std::fs::create_dir_all(&site).unwrap();
    symlink(
        dir.path().join("elsewhere/index.html"),
        site.join("index.html"),
    )
    .unwrap();
    assert_refused(&dir, build(&dir, "project/recipes", &[]));
}

#[test]
fn a_link_the_user_names_outside_the_collection_is_used() {
    let dir = fixture();
    let target = dir.path().join("www");
    std::fs::create_dir_all(&target).unwrap();
    symlink(&target, dir.path().join("site-link")).unwrap();
    let link = dir.path().join("site-link");
    assert_built(
        build(&dir, "project/recipes", &[link.to_str().unwrap()]),
        &target,
    );
    assert_built(
        build(&dir, "project/recipes", &["../../site-link"]),
        &target,
    );
}

/// A second build replaces what the first one wrote.
#[test]
fn building_twice_works() {
    let dir = fixture();
    let site = dir.path().join("project/recipes/_site");
    assert_built(build(&dir, "project/recipes", &[]), &site);
    assert_built(build(&dir, "project/recipes", &["--compress"]), &site);
}
