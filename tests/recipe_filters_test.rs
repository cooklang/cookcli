//! End-to-end tests for the recipe listing's filters.
//!
//! A listing offers each course, cuisine, diet and tag its recipe cards carry,
//! with how many carry it, and — when the server has a pantry — the recipes
//! it holds every ingredient for. The cards carry the same values as `data-`
//! attributes for `static/js/recipe-filter.js` to match against.

#![cfg(feature = "server")]

use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

#[path = "common/mod.rs"]
mod common;

const PANTRY: &str = "[pantry]\nflour = \"1%kg\"\neggs = \"6\"\nrice = \"1%kg\"\n";

fn write_fixture(recipes: &Path, pantry: Option<&str>) {
    std::fs::create_dir_all(recipes.join("Sides")).unwrap();
    for (file, front, body) in [
        (
            "Pancakes.cook",
            "course: Breakfast\ncuisine: French\ndiet: [vegetarian]\ntags: [quick]",
            "Whisk @flour{200%g} and @eggs{2}.",
        ),
        (
            "Omelette.cook",
            "course: breakfast\ncuisine: french\ndiet: vegetarian, gluten-free\ntags: [quick]",
            "Beat @eggs{3} with @?chives{}.",
        ),
        (
            "Curry.cook",
            "course: dinner\ncuisine: Thai\ntags: [weekend]",
            "Simmer @chicken{500%g} with @rice{300%g}.",
        ),
        ("Plain.cook", "", "Boil @rice{200%g}."),
        ("Croissant.cook", "cuisine: French", "Fold @butter{250%g}."),
        // Another folder's recipe is not a card here, so not counted.
        (
            "Sides/Chips.cook",
            "course: side\ncuisine: British",
            "Fry @potatoes{1%kg}.",
        ),
    ] {
        let front = if front.is_empty() {
            String::new()
        } else {
            format!("---\n{front}\n---\n")
        };
        std::fs::write(recipes.join(file), format!("{front}{body}\n")).unwrap();
    }
    if let Some(pantry) = pantry {
        std::fs::create_dir_all(recipes.join("config")).unwrap();
        std::fs::write(recipes.join("config/pantry.conf"), pantry).unwrap();
    }
}

/// Kills the spawned server when the test ends, pass or panic.
struct ServerGuard {
    child: Child,
    port: u16,
    #[allow(dead_code)] // keeps the fixture directory alive for the server's lifetime
    dir: TempDir,
}

impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

/// Retries on a fresh port, as another test may take the one reserved.
async fn start_server(pantry: Option<&str>) -> ServerGuard {
    start_server_with(pantry, &[]).await
}

async fn start_server_with(pantry: Option<&str>, args: &[&str]) -> ServerGuard {
    for _ in 0..5 {
        if let Some(server) = try_start_server(pantry, args).await {
            return server;
        }
    }
    panic!("could not start cook server on a free port after 5 attempts");
}

async fn try_start_server(pantry: Option<&str>, args: &[&str]) -> Option<ServerGuard> {
    let dir = TempDir::new().expect("temp dir");
    let recipes = dir.path().join("recipes");
    write_fixture(&recipes, pantry);

    let port = free_port();
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("cook"));
    cmd.arg("server")
        .arg(&recipes)
        .arg("--port")
        .arg(port.to_string())
        .args(args);
    let child = common::with_isolated_config(&mut cmd, dir.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn cook server");

    let mut guard = ServerGuard { child, port, dir };
    let url = format!("http://127.0.0.1:{port}/");
    for _ in 0..200 {
        if guard.child.try_wait().expect("poll server").is_some() {
            return None;
        }
        if let Ok(resp) = reqwest::get(&url).await {
            if resp.status().is_success() {
                return Some(guard);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("cook server on port {port} never became ready");
}

async fn listing(server: &ServerGuard) -> String {
    reqwest::get(format!("http://127.0.0.1:{}/", server.port))
        .await
        .unwrap()
        .text()
        .await
        .unwrap()
}

/// The opening tag of the card linking to `/recipe/<path>`.
fn card<'a>(html: &'a str, path: &str) -> &'a str {
    let start = html
        .find(&format!(r#"href="/recipe/{path}""#))
        .unwrap_or_else(|| panic!("no card for {path}"));
    let end = html[start..].find('>').unwrap() + start;
    &html[start..end]
}

/// The chips of one filter group, as `(value, label, count)`, in page order.
fn chips(html: &str, group: &str) -> Vec<(String, String, String)> {
    let start = html
        .find(&format!(r#"data-filter-group="{group}""#))
        .unwrap_or_else(|| panic!("no {group} filters"));
    let end = html[start..].find("</div>").unwrap() + start;
    html[start..end]
        .split(r#"class="facet-chip" data-filter=""#)
        .skip(1)
        .map(|chip| {
            let value = chip.split(r#"data-value=""#).nth(1).unwrap();
            let value = &value[..value.find('"').unwrap()];
            let texts: Vec<&str> = chip
                .split("<span")
                .skip(1)
                .map(|span| {
                    let text = &span[span.find('>').unwrap() + 1..];
                    text[..text.find("</span>").unwrap()].trim()
                })
                .collect();
            (
                value.to_string(),
                texts[0].to_string(),
                texts[1].to_string(),
            )
        })
        .collect()
}

fn chip(value: &str, label: &str, count: usize) -> (String, String, String) {
    (value.to_string(), label.to_string(), count.to_string())
}

#[tokio::test]
async fn cards_carry_what_they_are_filtered_by() {
    let server = start_server(Some(PANTRY)).await;
    let html = listing(&server).await;

    let pancakes = card(&html, "Pancakes");
    assert!(
        pancakes.contains(r#"data-course="breakfast""#),
        "{pancakes}"
    );
    assert!(pancakes.contains(r#"data-cuisine="french""#), "{pancakes}");
    assert!(pancakes.contains(r#"data-diet="vegetarian""#), "{pancakes}");
    assert!(pancakes.contains(r#"data-cookable="yes""#), "{pancakes}");

    // A comma-separated diet is several diets; an absent optional
    // ingredient does not stop it being cookable.
    let omelette = card(&html, "Omelette");
    assert!(
        omelette.contains(r#"data-diet="vegetarian|gluten-free""#),
        "{omelette}"
    );
    assert!(omelette.contains(r#"data-cookable="yes""#), "{omelette}");

    let curry = card(&html, "Curry");
    assert!(!curry.contains("data-cookable"), "no chicken: {curry}");
    assert!(!curry.contains("data-diet"), "{curry}");

    let plain = card(&html, "Plain");
    assert!(!plain.contains("data-course"), "{plain}");
    assert!(plain.contains(r#"data-cookable="yes""#), "{plain}");
}

#[tokio::test]
async fn the_listing_offers_each_value_its_cards_carry() {
    let server = start_server(Some(PANTRY)).await;
    let html = listing(&server).await;

    // Spellings are one value, shown as most cards spell it (French, two
    // to one), the first of them on a tie (breakfast: Omelette, before
    // Pancakes); the most common value first.
    assert_eq!(
        chips(&html, "course"),
        [
            chip("breakfast", "breakfast", 2),
            chip("dinner", "dinner", 1)
        ]
    );
    assert_eq!(
        chips(&html, "cuisine"),
        [chip("french", "French", 3), chip("thai", "Thai", 1)]
    );
    assert_eq!(
        chips(&html, "diet"),
        [
            chip("vegetarian", "vegetarian", 2),
            chip("gluten-free", "gluten-free", 1)
        ]
    );
    assert_eq!(
        chips(&html, "tag"),
        [chip("quick", "quick", 2), chip("weekend", "weekend", 1)]
    );
    assert_eq!(chips(&html, "cookable"), [chip("yes", "Can make now", 3)]);

    // Picking two courses or cuisines shows either; two diets or tags, both.
    assert!(html.contains(r#"data-filter-group="course" data-any>"#));
    assert!(html.contains(r#"data-filter-group="cuisine" data-any>"#));
    assert!(html.contains(r#"data-filter-group="diet">"#));
    assert!(html.contains(r#"data-filter-group="tag">"#));
    assert!(html.contains("/static/js/recipe-filter.js"));
}

#[tokio::test]
async fn without_a_pantry_there_is_no_can_make_filter() {
    let server = start_server(None).await;
    let html = listing(&server).await;

    assert!(!html.contains(r#"data-filter-group="cookable""#));
    assert!(!html.contains("data-cookable"));
    assert_eq!(chips(&html, "course").len(), 2, "the rest still filters");
}

/// A pantry that cannot be read costs the listing its "can make now" filter,
/// not the page.
#[tokio::test]
async fn an_unreadable_pantry_only_drops_the_can_make_filter() {
    let server = start_server(Some("this is not toml = = =")).await;
    let html = listing(&server).await;

    assert!(!html.contains(r#"data-filter-group="cookable""#));
    assert_eq!(chips(&html, "course").len(), 2);
}

/// A `--recipes-only` guest cannot open the pantry page, so their listing
/// must not say what the pantry stocks either. The other filters only
/// repeat what the cards already show, so they stay.
#[tokio::test]
async fn a_recipes_only_guest_is_not_told_what_the_pantry_stocks() {
    let server = start_server_with(Some(PANTRY), &["--recipes-only"]).await;
    let html = listing(&server).await;

    assert!(!html.contains(r#"data-filter-group="cookable""#));
    assert!(!html.contains("data-cookable"));
    assert_eq!(chips(&html, "course").len(), 2, "the rest still filters");
}

#[test]
fn the_static_site_filters_without_the_pantry() {
    let dir = TempDir::new().unwrap();
    let recipes = dir.path().join("recipes");
    write_fixture(&recipes, Some(PANTRY));
    let out = dir.path().join("_site");

    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("cook"));
    cmd.arg("build")
        .arg("web")
        .arg(&out)
        .arg("--base-path")
        .arg(&recipes);
    let status = common::with_isolated_config(&mut cmd, dir.path())
        .stdout(Stdio::null())
        .status()
        .expect("run cook build web");
    assert!(status.success());

    let index = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert_eq!(chips(&index, "course").len(), 2);
    // Built once, "can make now" would be wrong as soon as the pantry changed.
    assert!(!index.contains(r#"data-filter-group="cookable""#));
    assert!(!index.contains("data-cookable"));
    assert!(out.join("static/js/recipe-filter.js").is_file());
}
