//! `cook recipe` translates its headings: `--lang`, then the locale
//! environment (`LC_ALL`, `LC_MESSAGES`, `LANG`), then en-US.

#[path = "common/mod.rs"]
mod common;

use std::process::Command;

/// `cook recipe read [args] simple.cook` with exactly the locale variables
/// given, as text.
fn read(env: &[(&str, &str)], args: &[&str]) -> String {
    let dir = common::setup_test_recipes().unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cook"));
    common::with_isolated_config(&mut cmd, dir.path());
    cmd.current_dir(dir.path())
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANG")
        .envs(env.iter().copied())
        .args(["recipe", "read"])
        .args(args)
        .arg("simple.cook");
    let output = cmd.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn lang_from_the_environment() {
    let out = read(&[("LANG", "de_DE.UTF-8")], &[]);
    assert!(out.contains("Zutaten:"), "{out}");
    assert!(out.contains("Schritte:"), "{out}");
    assert!(!out.contains("Ingredients:"), "{out}");
}

#[test]
fn lc_all_wins_over_lang() {
    let out = read(&[("LANG", "de_DE.UTF-8"), ("LC_ALL", "fr_FR.UTF-8")], &[]);
    assert!(out.contains("Ingrédients:"), "{out}");
}

#[test]
fn the_option_wins_over_the_environment() {
    let out = read(
        &[("LANG", "de_DE.UTF-8"), ("LC_ALL", "de_DE.UTF-8")],
        &["--lang", "nl"],
    );
    assert!(out.contains("Ingrediënten:"), "{out}");
}

#[test]
fn an_unsupported_locale_falls_back_to_english() {
    let out = read(&[("LC_ALL", "C"), ("LANG", "C")], &[]);
    assert!(out.contains("Ingredients:"), "{out}");
    assert!(out.contains("Steps:"), "{out}");
}

#[test]
fn markdown_headings_are_translated() {
    let out = read(&[], &["--lang", "es-ES", "-f", "markdown"]);
    assert!(out.contains("## Ingredientes"), "{out}");
    assert!(out.contains("## Pasos"), "{out}");
}

#[test]
fn structured_output_is_not_translated() {
    let english = read(&[], &["--lang", "en-US", "-f", "json"]);
    let german = read(&[], &["--lang", "de-DE", "-f", "json"]);
    assert_eq!(english, german);
}

#[test]
fn an_unsupported_option_is_refused() {
    let dir = common::setup_test_recipes().unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cook"));
    common::with_isolated_config(&mut cmd, dir.path());
    let output = cmd
        .current_dir(dir.path())
        .args(["recipe", "read", "--lang", "xx", "simple.cook"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unsupported language 'xx'"), "{stderr}");
}
