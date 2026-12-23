//! End-to-end tests for `cook shopping-list`.
//!
//! # Why these were all `#[ignore]`d
//!
//! Every test in this file carried a bare `#[ignore]` with no reason, and ten
//! of the eighteen failed when run, so the command had no regression coverage
//! at all (<https://github.com/cooklang/cookcli/issues/415>). Three things had
//! gone stale under them:
//!
//! - The shared fixture gained a `config/pantry.conf`, and pantry items are
//!   subtracted by default. Most of what these tests look for — `water`,
//!   `salt`, `pasta`, `flour`, `tomatoes` — is in it, so the assertions were
//!   looking for ingredients the command was right to leave out. Those tests
//!   pass `--ignore-pantry` now, except where the pantry *is* the subject.
//! - `--exclude-pantry` was renamed `--ignore-pantry`.
//! - The `Shopping List` header is no longer printed.
//!
//! These are intent-based assertions — that references are expanded, that
//! quantities combine, that a modifier is honoured — and they complement
//! `shopping_list_characterization_test`, which pins exact output. Where the
//! two overlapped exactly, the copy here was dropped rather than repaired.

#[path = "common/mod.rs"]
mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;
use std::fs;

#[test]
fn test_shopping_list_basic() {
    let temp_dir = common::setup_test_recipes().unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--ignore-pantry")
        .arg("simple.cook")
        .assert()
        .success()
        .stdout(predicate::str::contains("water"))
        .stdout(predicate::str::contains("salt"))
        .stdout(predicate::str::contains("pasta"));
}

#[test]
fn test_shopping_list_multiple_recipes() {
    let temp_dir = common::setup_test_recipes().unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("simple.cook")
        .arg("sauce.cook")
        .assert()
        .success()
        .stdout(predicate::str::contains("water"))
        .stdout(predicate::str::contains("oil"))
        .stdout(predicate::str::contains("garlic"));
}

#[test]
fn test_shopping_list_with_scaling() {
    let temp_dir = common::setup_test_recipes().unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("simple.cook:2")
        .assert()
        .success()
        .stdout(predicate::str::contains("water"))
        .stdout(predicate::str::contains("4 cups")); // Doubled from 2 cups
}

#[test]
fn test_shopping_list_plain_format() {
    let temp_dir = common::setup_test_recipes().unwrap();

    let output = Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--plain")
        .arg("simple.cook")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let stdout = String::from_utf8(output).unwrap();

    // Plain format should not have headers or sections
    assert!(!stdout.contains("Shopping List"));
    assert!(!stdout.contains("==="));

    // Should contain ingredients
    assert!(stdout.contains("water"));
    assert!(stdout.contains("pasta"));
    assert!(stdout.contains("salt"));
}

#[test]
fn test_shopping_list_json_format() {
    let temp_dir = common::setup_test_recipes().unwrap();

    let output = Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("-f")
        .arg("json")
        .arg("simple.cook")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let json: Value = serde_json::from_slice(&output).expect("Valid JSON output");

    // An array of categories, each with its items — not an object with an
    // `ingredients` or `sections` key, which is what this used to look for.
    let categories = json.as_array().expect("an array of categories");
    let first = categories.first().expect("at least one category");
    assert!(first.get("category").is_some(), "{json}");
    assert!(
        first["items"][0].get("name").is_some(),
        "every item is named: {json}"
    );
}

#[test]
fn test_shopping_list_yaml_format() {
    let temp_dir = common::setup_test_recipes().unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("-f")
        .arg("yaml")
        .arg("--ignore-pantry")
        .arg("simple.cook")
        .assert()
        .success()
        // The same shape as the JSON writer: a sequence of categories, each
        // with its items.
        .stdout(predicate::str::contains("- category:"))
        .stdout(predicate::str::contains("items:"))
        .stdout(predicate::str::contains("name: water"));
}

#[test]
fn test_shopping_list_output_to_file() {
    let temp_dir = common::setup_test_recipes().unwrap();
    let output_file = temp_dir.path().join("shopping.txt");

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("-o")
        .arg(&output_file)
        .arg("simple.cook")
        .assert()
        .success()
        .stdout(predicate::str::is_empty()); // Output goes to file, not stdout

    // Verify file was created and contains expected content
    assert!(output_file.exists());
    let content = fs::read_to_string(&output_file).unwrap();
    assert!(content.contains("water"));
    assert!(content.contains("pasta"));
}

#[test]
fn test_shopping_list_with_aisle_categorization() {
    let temp_dir = common::setup_test_recipes().unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--ignore-pantry")
        .arg("simple.cook")
        .arg("Breakfast/pancakes.cook")
        .assert()
        .success()
        .stdout(predicate::str::contains("DAIRY").or(predicate::str::contains("dairy")))
        .stdout(predicate::str::contains("PANTRY").or(predicate::str::contains("pantry")));
}

#[test]
fn test_shopping_list_with_recipe_reference() {
    let temp_dir = common::setup_test_recipes().unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--ignore-pantry")
        .arg("with_ref.cook")
        .assert()
        .success()
        // `tomatoes` is named by `with_ref` itself; `oil` and `garlic` can only
        // be here if `@./sauce{}` was expanded, which is the point.
        .stdout(predicate::str::contains("tomatoes"))
        .stdout(predicate::str::contains("oil"))
        .stdout(predicate::str::contains("garlic"));
}

#[test]
fn test_shopping_list_exclude_pantry() {
    let temp_dir = common::setup_test_recipes().unwrap();

    // `tomatoes` is the ingredient this can be shown with. The fixture's pantry
    // has 5 of them and `with_ref` asks for 3, both unitless, so the
    // subtraction actually happens — unlike `salt`, where the pantry says `1%kg`
    // and the recipe says `1%tsp`, and no conversion between them exists.
    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("with_ref.cook")
        .assert()
        .success()
        .stdout(predicate::str::contains("tomatoes").not());

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--ignore-pantry")
        .arg("with_ref.cook")
        .assert()
        .success()
        .stdout(predicate::str::contains("tomatoes"));
}

#[test]
fn test_shopping_list_menu_file() {
    let temp_dir = common::setup_test_recipes().unwrap();
    let _menu_path = common::create_test_menu(temp_dir.path()).unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--ignore-pantry")
        .arg("weekly.menu")
        .assert()
        .success()
        .stdout(predicate::str::contains("flour")) // From pancakes
        .stdout(predicate::str::contains("water")) // From simple recipe
        .stdout(predicate::str::contains("tomatoes")); // From with_ref recipe
}

#[test]
fn test_shopping_list_combine_quantities() {
    let temp_dir = common::setup_test_recipes().unwrap();

    // Create two recipes that use the same ingredient
    fs::write(
        temp_dir.path().join("recipe1.cook"),
        r#"
Add @flour{2%cups}.
Add @butter{100%g}.
"#,
    )
    .unwrap();

    fs::write(
        temp_dir.path().join("recipe2.cook"),
        r#"
Add @flour{3%cups}.
Add @butter{50%g}.
"#,
    )
    .unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--plain")
        .arg("--ignore-pantry")
        .arg("recipe1.cook")
        .arg("recipe2.cook")
        .assert()
        .success()
        .stdout(predicate::str::contains("5 cups")) // Combined flour
        .stdout(predicate::str::contains("150 g")); // Combined butter
}

#[test]
fn test_shopping_list_invalid_recipe() {
    let temp_dir = common::setup_test_recipes().unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("nonexistent.cook")
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found").or(predicate::str::contains("Error")));
}

#[test]
fn test_shopping_list_empty_recipe() {
    let temp_dir = common::setup_test_recipes().unwrap();

    // Create an empty recipe
    fs::write(
        temp_dir.path().join("empty.cook"),
        r#"---
title: Empty Recipe
---

No ingredients here, just instructions.
"#,
    )
    .unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("empty.cook")
        .assert()
        .success();
}

#[test]
fn test_shopping_list_pretty_json() {
    let temp_dir = common::setup_test_recipes().unwrap();

    let output = Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("-f")
        .arg("json")
        .arg("--pretty")
        .arg("simple.cook")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let stdout = String::from_utf8(output).unwrap();

    // Pretty JSON should have indentation
    assert!(stdout.contains("  ") || stdout.contains("\n"));

    // Should be valid JSON
    let _json: Value = serde_json::from_str(&stdout).expect("Valid JSON");
}

#[test]
fn test_shopping_list_help() {
    Command::cargo_bin("cook")
        .unwrap()
        .arg("shopping-list")
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Create shopping lists"))
        .stdout(predicate::str::contains("--plain"))
        .stdout(predicate::str::contains("--ignore-pantry"));
}

#[test]
fn test_shopping_list_base_path() {
    let temp_dir = common::setup_test_recipes().unwrap();
    let another_dir = tempfile::TempDir::new().unwrap();

    // Run from another directory with base path
    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(another_dir.path())
        .arg("shopping-list")
        .arg("-b")
        .arg(temp_dir.path())
        .arg("simple.cook")
        .assert()
        .success()
        .stdout(predicate::str::contains("water"))
        .stdout(predicate::str::contains("pasta"));
}

#[test]
fn test_shopping_list_lists_an_aliased_ingredient_under_its_name() {
    let temp_dir = common::setup_test_recipes().unwrap();

    // `/x` is Cooklang's *alias* separator, not a modifier. This test used to
    // read `@pepper{}/hidden` as a hidden-ingredient marker and assert that
    // `pepper` was left out; there is no such thing. CookCLI parses with
    // `Extensions::empty()`, so the modifier syntax that would hide an
    // ingredient is not available at all, and every ingredient named is listed.
    fs::write(
        temp_dir.path().join("modifiers.cook"),
        r#"
Add @flour{2%cups}/plain flour.
Add @salt{}/sea salt.
Add @pepper{}/black pepper.
"#,
    )
    .unwrap();

    let output = Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--plain")
        .arg("--ignore-pantry")
        .arg("modifiers.cook")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let stdout = String::from_utf8(output).unwrap();

    // Each is listed once, under the name rather than the alias.
    assert!(stdout.contains("flour"), "{stdout}");
    assert!(stdout.contains("salt"), "{stdout}");
    assert!(stdout.contains("pepper"), "{stdout}");
    assert!(
        !stdout.contains("plain flour"),
        "the alias is not what a shopping list shows: {stdout}"
    );
}

#[test]
fn test_shopping_list_directory_skips_hidden_files() {
    // macOS writes AppleDouble `._<name>` companions next to files it touches
    // on a non-HFS share. They end in `.cook` but are binary resource forks.
    // https://github.com/cooklang/cookcli/issues/555
    let temp_dir = tempfile::TempDir::new().unwrap();
    let dinner = temp_dir.path().join("dinner");
    fs::create_dir_all(&dinner).unwrap();
    fs::write(dinner.join("soup.cook"), "Boil @leeks{2}.\n").unwrap();
    fs::write(
        dinner.join("._soup.cook"),
        b"\x00\x05\x16\x07\x00\x02\x00\x00Mac OS X        @phantom{1}",
    )
    .unwrap();
    fs::write(dinner.join(".draft.cook"), "Add @ghost{1}.\n").unwrap();

    Command::cargo_bin("cook")
        .unwrap()
        .current_dir(temp_dir.path())
        .arg("shopping-list")
        .arg("--plain")
        .arg("--ignore-pantry")
        .arg("dinner")
        .assert()
        .success()
        .stdout(predicate::str::contains("leeks"))
        .stdout(predicate::str::contains("phantom").not())
        .stdout(predicate::str::contains("ghost").not());
}

#[cfg(unix)]
#[test]
fn test_shopping_list_directory_with_colon_in_name() {
    // A colon in a directory name is part of the path, not the start of a
    // scaling factor: only a trailing `:number` is. Splitting on the first
    // colon looked for a directory named `dinner` here and never expanded
    // the real one (the same mistake an absolute Windows path such as
    // `C:\\recipes` would hit).
    let temp_dir = tempfile::TempDir::new().unwrap();
    let dinner = temp_dir.path().join("dinner:week");
    fs::create_dir_all(&dinner).unwrap();
    fs::write(dinner.join("soup.cook"), "Boil @leeks{2}.\n").unwrap();

    for arg in ["dinner:week", "dinner:week:2"] {
        let output = shopping_list_in(temp_dir.path())
            .arg(arg)
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let stdout = String::from_utf8(output).unwrap();
        let expected = if arg.ends_with(":2") {
            "leeks 4"
        } else {
            "leeks 2"
        };
        assert!(stdout.contains(expected), "{arg}: {stdout}");
    }
}

#[test]
fn test_shopping_list_menu_only_directory_errors_clearly() {
    // A directory of only menus has nothing to expand to. Falling back to the
    // path itself surfaced as "recipe not found"; name what is really there.
    // https://github.com/cooklang/cookcli/issues/723
    let temp_dir = tempfile::TempDir::new().unwrap();
    let plans = temp_dir.path().join("plans");
    fs::create_dir_all(&plans).unwrap();
    fs::write(plans.join("week.menu"), "@./dish{}\n").unwrap();
    fs::write(plans.join("weekend.menu"), "@./dish{}\n").unwrap();

    shopping_list_in(temp_dir.path())
        .arg("plans")
        .assert()
        .failure()
        .stderr(predicate::str::contains("contains no .cook files"))
        .stderr(predicate::str::contains("2 .menu file(s)"));
}

// -- Some days of a menu: --from / --to -------------------------------------

/// `cook shopping-list` in `dir`, its config kept away from the developer's.
fn shopping_list_in(dir: &std::path::Path) -> Command {
    let mut cmd = std::process::Command::new(assert_cmd::cargo::cargo_bin("cook"));
    common::with_isolated_config(&mut cmd, dir);
    cmd.current_dir(dir)
        .arg("shopping-list")
        .arg("--ignore-pantry")
        .arg("--plain");
    Command::from_std(cmd)
}

fn week_dir() -> tempfile::TempDir {
    let dir = tempfile::TempDir::new().unwrap();
    fs::write(dir.path().join("stew.cook"), "Simmer @beans{200%g}.\n").unwrap();
    fs::write(
        dir.path().join("week.menu"),
        "== Monday (2026-10-05) ==\n\nDinner: \\\n- @./stew{} \\\n- @almonds{50%g}\n\n\
         == Tuesday (2026-10-06) ==\n\nDinner: \\\n- @./stew{} \\\n- @bread{1}\n",
    )
    .unwrap();
    dir
}

#[test]
fn test_shopping_list_from_to_keeps_only_those_days() {
    let dir = week_dir();

    shopping_list_in(dir.path())
        .args(["week.menu", "--from", "2026-10-06", "--to", "2026-10-06"])
        .assert()
        .success()
        .stdout(predicate::str::contains("bread"))
        .stdout(predicate::str::is_match(r"beans\s+200 g").unwrap())
        .stdout(predicate::str::contains("almonds").not());

    // Without a range, both days.
    shopping_list_in(dir.path())
        .arg("week.menu")
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"beans\s+400 g").unwrap())
        .stdout(predicate::str::contains("almonds"));
}

#[test]
fn test_shopping_list_to_alone_is_open_ended() {
    let dir = week_dir();

    shopping_list_in(dir.path())
        .args(["week.menu", "--to", "2026-10-05"])
        .assert()
        .success()
        .stdout(predicate::str::contains("almonds"))
        .stdout(predicate::str::contains("bread").not());
}

#[test]
fn test_shopping_list_warns_when_no_day_is_in_range() {
    let dir = week_dir();

    shopping_list_in(dir.path())
        .args(["week.menu", "--from", "2027-01-01"])
        .assert()
        .success()
        .stderr(predicate::str::contains("None of this menu's days"))
        .stdout(predicate::str::contains("beans").not());
}

#[test]
fn test_shopping_list_rejects_a_bad_or_reversed_range() {
    let dir = week_dir();

    shopping_list_in(dir.path())
        .args(["week.menu", "--from", "next week"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("expected a date as YYYY-MM-DD"));

    shopping_list_in(dir.path())
        .args(["week.menu", "--from", "2026-10-07", "--to", "2026-10-01"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("comes after --to"));
}

#[test]
fn test_shopping_list_from_today_is_accepted() {
    let dir = week_dir();

    // Whatever today is, the 2026 days are behind or ahead of it; the flag
    // itself must parse.
    shopping_list_in(dir.path())
        .args(["week.menu", "--from", "today"])
        .assert()
        .success();
}

// -- --extra ----------------------------------------------------------------

/// An extra item's name is taken as written, so `#1 flour` is no tag and
/// `~ramen` no timer; one leading `@` is dropped.
#[test]
fn test_shopping_list_extra_keeps_names_that_look_like_markup() {
    let dir = week_dir();

    shopping_list_in(dir.path())
        .args([
            "stew.cook",
            "--extra",
            "#1 flour{2}",
            "--extra",
            "~ramen",
            "--extra",
            "@milk{1%l}",
        ])
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"(?m)^#1 flour\s+2$").unwrap())
        .stdout(predicate::str::is_match(r"(?m)^~ramen\s*$").unwrap())
        .stdout(predicate::str::is_match(r"(?m)^milk\s+1 l$").unwrap());
}

/// An extra item with no name is refused, naming what was given.
#[test]
fn test_shopping_list_extra_without_a_name_fails() {
    let dir = week_dir();

    shopping_list_in(dir.path())
        .args(["stew.cook", "--extra", "{2}"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("{2}"));
}

// -- `-o` extension picks the writer ----------------------------------------

/// `cook shopping-list` writing `name` in `dir`, keeping the default
/// (categorised) shape: these tests are about the writer the extension
/// selects, not about `--plain`.
fn shopping_list_written_to(dir: &std::path::Path, name: &str) -> Command {
    let mut cmd = std::process::Command::new(assert_cmd::cargo::cargo_bin("cook"));
    common::with_isolated_config(&mut cmd, dir);
    cmd.current_dir(dir)
        .arg("shopping-list")
        .arg("--ignore-pantry")
        .arg("-o")
        .arg(name);
    Command::from_std(cmd)
}

/// `-o list.yaml` wrote the human table, because only `.json` was ever
/// inferred from the extension; `.yml` gets the same writer.
/// https://github.com/cooklang/cookcli/issues/909
#[test]
fn test_shopping_list_yaml_extension_writes_yaml() {
    let dir = week_dir();

    for name in ["list.yaml", "list.yml"] {
        shopping_list_written_to(dir.path(), name)
            .arg("stew.cook")
            .assert()
            .success();
    }
    shopping_list_written_to(dir.path(), "list.json")
        .arg("stew.cook")
        .assert()
        .success();

    let yaml: serde_json::Value =
        serde_yaml::from_str(&fs::read_to_string(dir.path().join("list.yaml")).unwrap())
            .expect("`.yaml` output must parse as YAML");
    let alias: serde_json::Value =
        serde_yaml::from_str(&fs::read_to_string(dir.path().join("list.yml")).unwrap())
            .expect("`.yml` output must parse as YAML");
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.path().join("list.json")).unwrap())
            .expect("`.json` output must parse as JSON");

    // The same document, which is what the two writers promise.
    assert_eq!(yaml, json, "`.yaml` must describe what `.json` does");
    assert_eq!(alias, yaml, "`.yml` is the same extension");
    assert_eq!(yaml[0]["category"], "other", "{yaml}");
    assert_eq!(yaml[0]["items"][0]["name"], "beans", "{yaml}");
}

/// The remaining extensions keep their own writers: `.md` markdown, `.txt`
/// (and anything unrecognised) the human table.
#[test]
fn test_shopping_list_markdown_and_text_extensions() {
    let dir = week_dir();

    for name in ["list.md", "list.txt"] {
        shopping_list_written_to(dir.path(), name)
            .arg("stew.cook")
            .assert()
            .success();
    }

    let md = fs::read_to_string(dir.path().join("list.md")).unwrap();
    assert!(md.contains("# other"), "{md}");
    assert!(md.contains("- *200 g* beans"), "{md}");

    let txt = fs::read_to_string(dir.path().join("list.txt")).unwrap();
    assert!(txt.contains("[other]"), "{txt}");
    assert!(txt.contains("beans"), "{txt}");
    assert!(!txt.contains("# other"), "not markdown: {txt}");
    assert!(!txt.contains("- *"), "not markdown: {txt}");
}

/// `--format` still wins over the extension, so a script that names the format
/// keeps getting it whatever the file is called.
#[test]
fn test_shopping_list_format_flag_beats_extension() {
    let dir = week_dir();

    shopping_list_written_to(dir.path(), "list.yaml")
        .args(["-f", "json", "stew.cook"])
        .assert()
        .success();

    let written = fs::read_to_string(dir.path().join("list.yaml")).unwrap();
    serde_json::from_str::<serde_json::Value>(&written).expect("`-f json` must win");
}
