//! The page of a recipe's nutrition (`/detail/nutrition/<recipe>`).
//!
//! The recipe page only shows a chip with the energy of a serving and the worst rating, which opens
//! the page with the donut, the cards and the table. `cook build web` writes the same pages as
//! `detail/nutrition/<recipe>.html`.

#![cfg(feature = "server")]

use reqwest::StatusCode;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

#[path = "common/mod.rs"]
mod common;

fn write_fixture(recipes: &Path) {
    std::fs::create_dir_all(recipes.join("Mains")).unwrap();
    for (file, front) in [
        (
            "Mains/Soup.cook",
            "servings: 2\nweight: 720g\nnutrition:\n  calories: 300\n  fatContent: 10\n  \
             carbohydrateContent: 30\n  proteinContent: 20\n  saturatedFatContent: 6.2\n",
        ),
        ("Plain.cook", "servings: 2\n"),
        // a weight, and a nutrition that is no table: nothing uses the weight, so it stays
        (
            "Words.cook",
            "servings: 2\nweight: 900g\nnutrition: low fat\n",
        ),
        (
            "Listed.cook",
            "servings: 2\nweight: 900g\nnutrition:\n  - 258%kcal\n",
        ),
        // the same recipe written twice: with schema.org's key names, then with plain ones
        (
            "Alpha.cook",
            "servings: 2\nweight: 720g\nnutrition:\n  calories: 300\n  fatContent: 10\n  \
             saturatedFatContent: 6.2\n  transFatContent: 0.1\n  carbohydrateContent: 30\n  \
             sugarContent: 4\n  fiberContent: 3\n  proteinContent: 20\n  cholesterolContent: 25\n  \
             sodiumContent: 480\n  calcium: 120\n  iron: 2.5\n  potassium: 400\n  vitaminC: 15\n  \
             vitaminD: 2\n  vitaminB12: 1.1\n",
        ),
        (
            "Bravo.cook",
            "servings: 2\nweight: 720g\nnutrition:\n  calories: 300\n  fat: 10\n  \
             saturated fat: 6.2\n  trans fat: 0.1\n  carbohydrates: 30\n  sugars: 4\n  fiber: 3\n  \
             protein: 20\n  cholesterol: 25\n  sodium: 480\n  calcium: 120\n  iron: 2.5\n  \
             potassium: 400\n  vitamin c: 15\n  vitamin d: 2\n  vitamin b12: 1.1\n",
        ),
        // a name with characters that end a path in a URL
        (
            "Soup #2.cook",
            "servings: 2\nweight: 720g\nnutrition:\n  calories: 300\n  fatContent: 10\n",
        ),
    ] {
        std::fs::write(
            recipes.join(file),
            format!("---\n{front}---\nMix @flour{{200%g}}.\n"),
        )
        .unwrap();
    }
    std::fs::write(
        recipes.join("Week.menu"),
        "== Monday ==\n\nDinner:\n- @./Plain{}\n",
    )
    .unwrap();
}

/// Kills the spawned server when the test ends, pass or panic.
struct ServerGuard {
    child: Child,
    port: u16,
    #[allow(dead_code)] // keeps the fixture directory alive for the server's lifetime
    dir: TempDir,
}

impl ServerGuard {
    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{}", self.port, path)
    }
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

/// `free_port` only reserves a port long enough to learn its number, so retry with a fresh one when
/// another test's server claims it first.
async fn start_server(args: &[&str]) -> ServerGuard {
    for _ in 0..5 {
        if let Some(server) = try_start_server(args).await {
            return server;
        }
    }
    panic!("could not start cook server on a free port after 5 attempts");
}

async fn try_start_server(args: &[&str]) -> Option<ServerGuard> {
    let dir = TempDir::new().expect("temp dir");
    write_fixture(&dir.path().join("recipes"));

    let port = free_port();
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("cook"));
    cmd.arg("server")
        .arg(dir.path().join("recipes"))
        .arg("--port")
        .arg(port.to_string())
        .args(args);
    let child = common::with_isolated_config(&mut cmd, dir.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn cook server");

    let mut guard = ServerGuard { child, port, dir };

    let client = reqwest::Client::new();
    let url = guard.url("/tags");
    for _ in 0..200 {
        if guard.child.try_wait().expect("poll server").is_some() {
            return None;
        }
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                return Some(guard);
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("cook server on port {port} never became ready");
}

async fn get(server: &ServerGuard, path: &str) -> (StatusCode, String) {
    let resp = reqwest::get(server.url(path)).await.unwrap();
    let status = resp.status();
    (status, resp.text().await.unwrap())
}

#[tokio::test]
async fn the_recipe_page_has_a_chip_and_its_own_page_has_the_table() {
    let server = start_server(&[]).await;

    let (status, recipe) = get(&server, "/recipe/Mains/Soup").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        recipe.contains(r#"href="/detail/nutrition/Mains/Soup""#),
        "{recipe}"
    );
    assert!(recipe.contains("family-chip"));
    // the table is not on the recipe page any more
    assert!(!recipe.contains(r#"id="nutrition-table""#));
    assert!(!recipe.contains("nutri-ring\""));

    let (status, page) = get(&server, "/detail/nutrition/Mains/Soup").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains(r#"id="nutrition-table""#));
    assert!(page.contains(r#"class="nutri-ring""#));
    // open from the start: there is no button, and nothing is hidden
    assert!(!page.contains("nutri-more"));
    assert!(!page.contains(r#"id="nutrition-full" class="nutri-full" data-col="tot" hidden"#));
    // the way back
    assert!(page.contains(r#"href="/recipe/Mains/Soup""#));
    assert!(page.contains(r#"href="/directory/Mains""#));
}

#[tokio::test]
async fn the_page_shows_the_servings_the_recipe_page_was_at() {
    let server = start_server(&[]).await;

    let (_, recipe) = get(&server, "/recipe/Mains/Soup?servings=4").await;
    assert!(
        recipe.contains(r#"href="/detail/nutrition/Mains/Soup?servings=4""#),
        "{recipe}"
    );
    // and the original size needs no query
    let (_, recipe) = get(&server, "/recipe/Mains/Soup").await;
    assert!(recipe.contains(r#"href="/detail/nutrition/Mains/Soup""#));

    let (_, page) = get(&server, "/detail/nutrition/Mains/Soup?servings=4").await;
    assert!(page.contains("<b>4</b> servings"), "{page}");
    assert!(page.contains(r#"href="/recipe/Mains/Soup?servings=4""#));
}

#[tokio::test]
async fn a_page_that_does_not_exist_says_so_like_the_recipe_page_does() {
    let server = start_server(&[]).await;
    for path in [
        // a recipe without the family
        "/detail/nutrition/Plain",
        // a menu
        "/detail/nutrition/Week.menu",
        // a family with no page of its own, or none at all
        "/detail/file/Mains/Soup",
        "/detail/bogus/Mains/Soup",
        // not a recipe
        "/detail/nutrition/Mains/Soup.txt",
        "/detail/nutrition/Missing",
        // a folder, which has no file to read (#915)
        "/detail/nutrition/Mains",
    ] {
        let (status, body) = get(&server, path).await;
        assert!(
            status == StatusCode::NOT_FOUND || status == StatusCode::BAD_REQUEST,
            "GET {path} answered {status}"
        );
        assert!(
            body.contains("not found") || body.contains("Invalid path"),
            "GET {path}: {body}"
        );
        assert!(!body.contains(r#"id="nutrition-table""#), "GET {path}");
    }
}

#[tokio::test]
async fn a_recipes_only_visitor_reads_the_page_like_the_recipe() {
    let server = start_server(&["--recipes-only"]).await;
    let (status, page) = get(&server, "/detail/nutrition/Mains/Soup").await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains(r#"id="nutrition-table""#));
}

#[test]
fn the_static_site_has_the_same_pages() {
    let dir = TempDir::new().unwrap();
    let recipes = dir.path().join("recipes");
    write_fixture(&recipes);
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

    // a page at `detail/nutrition/Mains/Soup.html`, three folders down (so `../../..` to the
    // root), and not for a recipe
    // without nutrition
    let page = std::fs::read_to_string(out.join("detail/nutrition/Mains/Soup.html")).unwrap();
    assert!(page.contains(r#"id="nutrition-table""#));
    assert!(
        page.contains(r#"href="../../../recipe/Mains/Soup.html""#),
        "{page}"
    );
    // a static site has no servings to pick and no standard to choose
    assert!(!page.contains(r#"<select class="nutri-pick""#));
    assert!(!out.join("detail/nutrition/Plain.html").exists());

    let recipe = std::fs::read_to_string(out.join("recipe/Mains/Soup.html")).unwrap();
    assert!(
        recipe.contains(r#"href="../../detail/nutrition/Mains/Soup.html""#),
        "{recipe}"
    );
    assert!(!recipe.contains(r#"id="nutrition-table""#));
}

#[tokio::test]
async fn the_weight_goes_when_the_page_uses_it_and_stays_when_it_does_not() {
    let server = start_server(&[]).await;
    // Soup has a table: the weight is its 100 g column, not a pill
    let (_, soup) = get(&server, "/recipe/Mains/Soup").await;
    assert!(!soup.contains("720"), "{soup}");
    // a nutrition written as words or as a list has no such column: the weight is shown
    for recipe in ["Words", "Listed"] {
        let (status, page) = get(&server, &format!("/recipe/{recipe}")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            page.contains("900"),
            "{recipe}: the weight is missing\n{page}"
        );
    }
}

#[tokio::test]
async fn the_link_to_the_page_survives_a_hash_or_a_question_mark_in_the_name() {
    let server = start_server(&[]).await;
    let (status, recipe) = get(&server, "/recipe/Soup%20%232").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        recipe.contains(r#"href="/detail/nutrition/Soup%20%232""#),
        "{recipe}"
    );
    let (status, page) = get(&server, "/detail/nutrition/Soup%20%232").await;
    assert_eq!(status, StatusCode::OK);
    // and so does the way back
    assert!(page.contains(r#"href="/recipe/Soup%20%232""#), "{page}");
}

/// `Alpha` and `Bravo` are one recipe, written with schema.org's key names and with plain ones. Both
/// ways of writing it must give the very same chip and page, whatever the recipe is called.
#[tokio::test]
async fn plain_key_names_give_the_same_pages_as_schema_org_ones() {
    let server = start_server(&[]).await;

    for path in ["/recipe/", "/detail/nutrition/"] {
        let (status, alpha) = get(&server, &format!("{path}Alpha")).await;
        assert_eq!(status, StatusCode::OK, "{path}Alpha");
        let (status, bravo) = get(&server, &format!("{path}Bravo")).await;
        assert_eq!(status, StatusCode::OK, "{path}Bravo");

        let alpha = alpha.replace("Alpha", "Recipe");
        let bravo = bravo.replace("Bravo", "Recipe");
        // two pages that said nothing would be the same too
        assert!(alpha.contains("300"), "{path}: the energy is missing");
        assert_eq!(alpha, bravo, "{path}: the two ways of writing differ");
    }

    let (_, page) = get(&server, "/detail/nutrition/Bravo").await;
    assert!(page.contains(r#"id="nutrition-table""#));
    // a nutrient written in plain words reaches the table, not only the energy
    assert!(page.contains("480") && page.contains("6.2"), "{page}");
}
