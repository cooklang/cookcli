//! End-to-end tests for the tag pages (#785).
//!
//! `/tags` lists every tag with its count and `/tag/<slug>` every recipe and
//! menu carrying one, from any folder. `cook build web` writes the same pages
//! as `tags.html` and `tag/<slug>.html`.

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
    for dir in ["Mains/Pasta", "Desserts", "Menus"] {
        std::fs::create_dir_all(recipes.join(dir)).unwrap();
    }
    for (file, front) in [
        (
            "Omelette.cook",
            Some("tags: [Breakfast, quick]\ntime: 10 min\nservings: 2\ndifficulty: easy"),
        ),
        ("Plain.cook", None),
        (
            "Mains/Pasta/Carbonara.cook",
            Some("tags: dinner, pasta, Quick"),
        ),
        // The same tag twice still lists the recipe once.
        ("Mains/Steak Frites.cook", Some("tags: [dinner, Dinner]")),
        // #838: standard fields print as plain numbers, on the card and the
        // page alike, so the two cannot drift apart into `2 1/2` fractions.
        (
            "Mains/Timer.cook",
            Some("time: 1.5\nservings: 1.5\ndifficulty: 2.5\npreptime: 20"),
        ),
        ("Desserts/Crème brûlée.cook", Some("tags: [crème]")),
        (
            "Desserts/Tarte Tatin.cook",
            Some("tags: [french, Été, apple]"),
        ),
    ] {
        let front = front.map_or(String::new(), |f| format!("---\n{f}\n---\n"));
        std::fs::write(recipes.join(file), format!("{front}Mix @flour{{200%g}}.\n")).unwrap();
    }
    // A picture for the covers of `dinner` and `pasta`.
    std::fs::write(recipes.join("Mains/Pasta/Carbonara.jpg"), b"jpg").unwrap();
    std::fs::write(
        recipes.join("Menus/Week.menu"),
        "---\ntags: [dinner]\n---\n== Monday ==\n\nDinner:\n- @./Omelette{}\n",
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

/// `free_port` only reserves a port long enough to learn its number, so with
/// several tests booting servers at once another one can claim it first. The
/// server exits 1 on a bound port, so retry with a fresh one.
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
            // Port was taken between reserving and binding it.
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

/// The `<a>` element whose `href` is `href`, up to its closing tag.
fn link<'a>(html: &'a str, href: &str) -> &'a str {
    let start = html
        .find(&format!(r#"href="{href}""#))
        .unwrap_or_else(|| panic!("no link to {href}"));
    let end = html[start..].find("</a>").expect("closing tag") + start;
    &html[start..end]
}

/// The text of every card title on a page, in page order.
fn card_titles(html: &str) -> Vec<&str> {
    html.split(r#"<h2 class="recipe-card-title">"#)
        .skip(1)
        .map(|rest| &rest[..rest.find("</h2>").unwrap()])
        .collect()
}

/// The part of `html` from the element with `id` on.
fn from_id<'a>(html: &'a str, id: &str) -> &'a str {
    let start = html
        .find(&format!(r#"id="{id}""#))
        .unwrap_or_else(|| panic!("no #{id}"));
    &html[start..]
}

#[tokio::test]
async fn the_index_shows_the_most_used_tags_as_cards() {
    let server = start_server(&[]).await;
    let (status, html) = get(&server, "/tags").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("8 tags"), "{html}");

    // Most used first, then by name, six of them.
    let start = html.find(r#"id="tag-collections""#).unwrap();
    let end = html.find(r#"id="all-tags""#).unwrap();
    let cards = &html[start..end];
    let order: Vec<_> = cards
        .split(r#"class="collection-card" data-tag=""#)
        .skip(1)
        .map(|rest| &rest[..rest.find('"').unwrap()])
        .collect();
    assert_eq!(
        order,
        ["dinner", "quick", "apple", "breakfast", "crème", "french"]
    );
    let dinner = link(&html, "/tag/dinner");
    assert!(dinner.contains("#dinner"), "{dinner}");
    assert!(dinner.contains("3 recipes"), "{dinner}");
    assert!(
        dinner.contains("Carbonara · Steak Frites · Week"),
        "{dinner}"
    );
    assert!(
        dinner.contains(r#"<img src="/api/static/Mains/Pasta/Carbonara.jpg""#),
        "{dinner}"
    );
    let quick = link(&html, "/tag/quick");
    assert!(
        quick.contains("#Quick") && quick.contains("2 recipes"),
        "{quick}"
    );
}

#[tokio::test]
async fn the_index_lists_every_tag_a_to_z_below_the_cards() {
    let server = start_server(&[]).await;
    let (_, html) = get(&server, "/tags").await;
    let list = from_id(&html, "tags-list");
    let letters: Vec<_> = list
        .split(r#"<h3 class="tag-letter">"#)
        .skip(1)
        .map(|rest| &rest[..rest.find("</h3>").unwrap()])
        .collect();
    // `Été` and `crème` lose their accents to a letter.
    assert_eq!(letters, ["A", "B", "C", "D", "E", "F", "P", "Q"]);
    for (href, name, count) in [
        ("/tag/breakfast", "#Breakfast", 1),
        ("/tag/quick", "#Quick", 2),
        ("/tag/dinner", "#dinner", 3),
        ("/tag/pasta", "#pasta", 1),
        ("/tag/cr%C3%A8me", "#crème", 1),
        ("/tag/%C3%A9t%C3%A9", "#Été", 1),
    ] {
        let a = link(list, href);
        assert!(a.contains(name), "{href} is not named {name}: {a}");
        assert!(
            a.contains(&format!(">{count}<")),
            "{href} is not {count}: {a}"
        );
    }
    // The same tags, most used first, for the page to switch to.
    let by_count = from_id(&html, "tags-by-count");
    assert!(by_count.find("#dinner").unwrap() < by_count.find("#Quick").unwrap());
    assert!(by_count.find("#Quick").unwrap() < by_count.find("#apple").unwrap());
}

#[tokio::test]
async fn a_tag_page_gathers_recipes_and_menus_from_every_folder() {
    let server = start_server(&[]).await;
    let (status, html) = get(&server, "/tag/dinner").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(card_titles(&html), ["Carbonara", "Steak Frites", "Week"]);
    for href in [
        "/recipe/Mains/Pasta/Carbonara",
        "/recipe/Mains/Steak Frites",
        "/recipe/Menus/Week",
    ] {
        link(&html, href);
    }
    for folder in ["Mains/Pasta/", "Mains/", "Menus/"] {
        assert!(html.contains(&format!(">{folder}<")), "no folder {folder}");
    }
}

#[tokio::test]
async fn a_tag_page_can_be_narrowed_down_by_the_other_tags_of_its_recipes() {
    let server = start_server(&[]).await;
    let (_, html) = get(&server, "/tag/quick").await;
    let refine = from_id(&html, "tag-refine");
    let chips: Vec<_> = refine
        .split(r#"class="facet-chip" data-tag=""#)
        .skip(1)
        .map(|rest| &rest[..rest.find('"').unwrap()])
        .collect();
    assert_eq!(chips, ["breakfast", "dinner", "pasta"]);
    // Each card says which tags it carries, the page's own first.
    let carbonara = link(&html, "/recipe/Mains/Pasta/Carbonara");
    assert!(
        carbonara.contains(r#"data-tags="quick|dinner|pasta""#),
        "{carbonara}"
    );
    // The count line in every plural, for once it is narrowed down.
    assert!(
        html.contains(
            r#"data-labels="[&quot;0 recipes&quot;,&quot;1 recipe&quot;,&quot;2 recipes&quot;]""#
        ),
        "{html}"
    );
    // The cover holds Carbonara's picture.
    assert!(html.contains(r#"class="tag-mosaic tag-cover" data-count="1""#));
}

#[tokio::test]
async fn cards_show_the_time_servings_and_difficulty_of_a_recipe() {
    let server = start_server(&[]).await;
    for page in ["/", "/tag/breakfast"] {
        let (_, html) = get(&server, page).await;
        let omelette = link(&html, "/recipe/Omelette");
        for fact in [
            "Time:</span> 10 min",
            "Servings:</span> 2",
            "Difficulty:</span> easy",
        ] {
            assert!(
                omelette.contains(fact),
                "GET {page}: no {fact} in {omelette}"
            );
        }
    }
}

#[tokio::test]
async fn standard_fields_read_the_same_plain_number_on_the_card_and_the_page() {
    let server = start_server(&[]).await;
    let (_, list) = get(&server, "/directory/Mains").await;
    let card = link(&list, "/recipe/Mains/Timer");
    for fact in [
        "Time:</span> 1.5",
        "Servings:</span> 1.5",
        "Difficulty:</span> 2.5",
    ] {
        assert!(card.contains(fact), "no {fact} in {card}");
        assert!(!card.contains("1 1/2"), "a fraction slipped into {card}");
    }
    let (_, page) = get(&server, "/recipe/Mains/Timer").await;
    assert!(page.contains("📊 2.5"), "{page}");
    assert!(!page.contains("2 1/2"), "{page}");
    assert!(!page.contains("1 1/2"), "{page}");
    // `preptime` is a `get_field` alias, so it has the standard field's
    // wording and no `preptime: 20` custom pill beside it.
    assert!(page.contains("Prep Time: 20</span>"), "{page}");
    assert!(!page.contains("preptime: 20"), "{page}");
}

#[tokio::test]
async fn tags_match_whatever_their_case() {
    let server = start_server(&[]).await;
    for path in ["/tag/quick", "/tag/QUICK"] {
        let (status, html) = get(&server, path).await;
        assert_eq!(status, StatusCode::OK, "GET {path}");
        assert_eq!(card_titles(&html), ["Carbonara", "Omelette"], "GET {path}");
    }
}

#[tokio::test]
async fn a_tag_nothing_carries_is_a_404_page() {
    let server = start_server(&[]).await;
    let (status, html) = get(&server, "/tag/nothing").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(html.contains("#nothing"));
    assert!(html.contains("No recipe has this tag."));
}

#[tokio::test]
async fn a_recipe_links_its_tags_to_their_pages() {
    let server = start_server(&[]).await;
    let (status, html) = get(&server, "/recipe/Desserts/Cr%C3%A8me%20br%C3%BBl%C3%A9e").await;
    assert_eq!(status, StatusCode::OK);
    link(&html, "/tag/cr%C3%A8me");
    let (status, html) = get(&server, "/tag/cr%C3%A8me").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(card_titles(&html), ["Crème brûlée"]);
}

#[tokio::test]
async fn the_listing_links_the_tag_index() {
    let server = start_server(&[]).await;
    for page in ["/", "/directory/Mains"] {
        let (status, html) = get(&server, page).await;
        assert_eq!(status, StatusCode::OK, "GET {page}");
        link(&html, "/tags");
    }
}

#[tokio::test]
async fn guests_of_a_recipes_only_server_see_the_tag_pages() {
    let server = start_server(&["--recipes-only"]).await;
    for path in ["/tags", "/tag/dinner"] {
        let (status, _) = get(&server, path).await;
        assert_eq!(status, StatusCode::OK, "GET {path}");
    }
}

#[test]
fn the_static_site_has_the_same_tag_pages() {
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

    let index = std::fs::read_to_string(out.join("tags.html")).unwrap();
    link(&index, "./tag/dinner.html");
    link(&index, "./tag/cr%C3%A8me.html");
    // The covers' pictures from the site's root, the tag pages' from `tag/`.
    assert!(index.contains(r#"<img src="./api/static/Mains/Pasta/Carbonara.jpg""#));

    let dinner = std::fs::read_to_string(out.join("tag").join("dinner.html")).unwrap();
    assert_eq!(card_titles(&dinner), ["Carbonara", "Steak Frites", "Week"]);
    link(&dinner, "../recipe/Mains/Pasta/Carbonara.html");
    link(&dinner, "../menu/Menus/Week.html");
    link(&dinner, "../tags.html");
    assert!(dinner.contains(r#"<img src="../api/static/Mains/Pasta/Carbonara.jpg""#));

    assert!(out.join("tag").join("crème.html").is_file());
    let creme = std::fs::read_to_string(
        out.join("recipe")
            .join("Desserts")
            .join("Crème brûlée.html"),
    )
    .unwrap();
    link(&creme, "../../tag/cr%C3%A8me.html");

    let home = std::fs::read_to_string(out.join("index.html")).unwrap();
    link(&home, "./tags.html");
}
