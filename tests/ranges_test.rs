//! Ranges (`@garlic{2-3%cloves}`) are numbers (spec proposal 0011): they scale
//! and add up like one. Before cooklang 0.23 they were text to CookCLI's
//! parser, so they stayed as written (#597).

#[path = "common/mod.rs"]
mod common;

use assert_cmd::Command;
use serde_json::{json, Value};
use std::fs;

fn cook_in(dir: &std::path::Path) -> Command {
    let mut cmd = std::process::Command::new(assert_cmd::cargo::cargo_bin("cook"));
    common::with_isolated_config(&mut cmd, dir);
    cmd.current_dir(dir);
    Command::from_std(cmd)
}

fn stdout(cmd: &mut Command) -> String {
    let output = cmd.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn recipe_dir(name: &str, recipe: &str) -> tempfile::TempDir {
    let dir = tempfile::TempDir::new().unwrap();
    fs::write(dir.path().join(name), recipe).unwrap();
    dir
}

/// #597: doubling `@flour{1-2%tbsp}` gives `@flour{2-4%tbsp}`.
#[test]
fn scaling_multiplies_both_ends() {
    let dir = recipe_dir("range.cook", "Add @flour{1-2%tbsp}.\n");
    let out =
        stdout(cook_in(dir.path()).args(["recipe", "read", "-f", "cooklang", "range.cook:2"]));

    assert!(out.contains("@flour{2-4%tbsp}"), "{out}");
}

#[test]
fn json_has_a_range() {
    let dir = recipe_dir("range.cook", "Add @flour{1-2%tbsp}.\n");
    let out = stdout(cook_in(dir.path()).args(["recipe", "read", "-f", "json", "range.cook"]));
    let recipe: Value = serde_json::from_str(&out).unwrap();

    assert_eq!(
        recipe["ingredients"][0]["quantity"]["value"],
        json!({
            "type": "range",
            "value": {
                "start": {"type": "regular", "value": 1.0},
                "end": {"type": "regular", "value": 2.0},
            },
        }),
        "{out}"
    );
}

/// Ranges add end to end, a number adds to both ends, and an en dash is a
/// separator too.
#[test]
fn the_shopping_list_adds_ranges() {
    let dir = recipe_dir(
        "soup.cook",
        "Crush @garlic{2-3%cloves}, then @garlic{2–3%cloves} more.\n\
         Add @salt{1%tsp}, then @salt{1-2%tsp} to taste.\n",
    );
    let out = stdout(cook_in(dir.path()).args([
        "shopping-list",
        "--ignore-pantry",
        "-f",
        "json",
        "soup.cook",
    ]));
    let list: Value = serde_json::from_str(&out).unwrap();

    let range = |start: f64, end: f64| {
        json!({
            "type": "range",
            "value": {
                "start": {"type": "regular", "value": start},
                "end": {"type": "regular", "value": end},
            },
        })
    };
    let items = list[0]["items"].as_array().unwrap();
    let quantity = |name: &str| {
        let item = items.iter().find(|item| item["name"] == name).unwrap();
        item["quantity"].clone()
    };
    assert_eq!(
        quantity("garlic"),
        json!([{"unit": "cloves", "value": range(4.0, 6.0)}]),
        "{out}"
    );
    assert_eq!(
        quantity("salt"),
        json!([{"unit": "tsp", "value": range(2.0, 3.0)}]),
        "{out}"
    );
}
