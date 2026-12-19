//! Optional ingredients on the web shopping list (spec proposal 0018): choosing
//! them when a recipe is added, the `? name{quantity}` selection lines that
//! stores in `.shopping-list`, and how the generated list marks them.
//!
//! Each test boots `cook server` against a temporary recipe directory on its
//! own port, as `menu_api_test` does.

#![cfg(feature = "server")]

#[path = "common/mod.rs"]
mod common;

use serde_json::{json, Value};
use std::net::TcpListener;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

/// Kills the spawned server when the test ends, pass or panic.
struct ServerGuard {
    child: Child,
    port: u16,
    dir: TempDir,
}

impl ServerGuard {
    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{}", self.port, path)
    }

    fn list_file(&self) -> String {
        std::fs::read_to_string(self.dir.path().join(".shopping-list")).unwrap_or_default()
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

fn write_fixture(dir: &TempDir) {
    let root = dir.path();
    std::fs::write(
        root.join("Eggs on toast.cook"),
        "Fry @eggs{2} in @butter{10%g}.\n\n\
         Serve on @toast{2%slices}, garnished with @?chives and @?chilli flakes{1%pinch}.\n",
    )
    .unwrap();
    std::fs::write(root.join("Cake.cook"), "Bake @flour{200%g}.\n").unwrap();
    std::fs::write(
        root.join("Plan.menu"),
        "==Day 1==\n\nBreakfast: @./Eggs on toast{}\n\nDessert: @?./Cake{}\n",
    )
    .unwrap();
}

/// `free_port` only reserves a port long enough to learn its number, so with
/// several tests booting servers at once another one can claim it first. The
/// server exits 1 on a bound port, so retry with a fresh one.
async fn start_server() -> ServerGuard {
    for _ in 0..5 {
        if let Some(server) = try_start_server().await {
            return server;
        }
    }
    panic!("could not start cook server on a free port after 5 attempts");
}

async fn try_start_server() -> Option<ServerGuard> {
    let dir = TempDir::new().expect("temp dir");
    write_fixture(&dir);

    let port = free_port();
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("cook"));
    cmd.arg("server")
        .arg(dir.path())
        .arg("--port")
        .arg(port.to_string());
    let child = common::with_isolated_config(&mut cmd, dir.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn cook server");

    let mut guard = ServerGuard { child, port, dir };

    let client = reqwest::Client::new();
    let url = guard.url("/api/shopping_list/items");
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

async fn post(server: &ServerGuard, path: &str, body: Value) -> Value {
    let resp = reqwest::Client::new()
        .post(server.url(path))
        .json(&body)
        .send()
        .await
        .unwrap_or_else(|e| panic!("POST {path}: {e}"));
    let status = resp.status();
    let text = resp.text().await.expect("response body");
    assert!(status.is_success(), "POST {path} answered {status}: {text}");
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

/// `(name, optional, quantities)` for every item of a generated list.
fn items(list: &Value) -> Vec<(String, bool, Vec<Value>)> {
    list["categories"]
        .as_array()
        .expect("categories")
        .iter()
        .flat_map(|c| c["items"].as_array().expect("items").clone())
        .map(|i| {
            (
                i["name"].as_str().expect("name").to_string(),
                i["optional"].as_bool().expect("optional is a bool"),
                i["quantities"].as_array().expect("quantities").clone(),
            )
        })
        .collect()
}

/// A chosen optional ingredient is stored with its amount at the recipe's
/// scale, and comes back on the list marked optional; one not chosen stays
/// off it.
#[tokio::test]
async fn a_chosen_optional_ingredient_is_stored_and_listed_as_optional() {
    let server = start_server().await;

    post(
        &server,
        "/api/shopping_list/add",
        json!({
            "path": "Eggs on toast.cook",
            "scale": 2.0,
            "optional_ingredients": ["chilli flakes"],
        }),
    )
    .await;

    assert_eq!(
        server.list_file(),
        "./Eggs on toast.cook{2}\n  ? chilli flakes{2%pinch}\n"
    );

    let stored: Value = reqwest::get(server.url("/api/shopping_list/items"))
        .await
        .expect("GET items")
        .json()
        .await
        .expect("items are JSON");
    let entry = &stored[0];
    assert_eq!(
        entry["optional_ingredients"],
        json!([{ "name": "chilli flakes", "quantity": "2%pinch" }])
    );

    // What the list page posts back: the stored entry as it came.
    let list = post(
        &server,
        "/api/shopping_list",
        json!([{
            "recipe": entry["path"],
            "scale": entry["scale"],
            "optional_ingredients": entry["optional_ingredients"],
        }]),
    )
    .await;

    let got: Vec<(String, bool)> = items(&list)
        .into_iter()
        .map(|(name, optional, _)| (name, optional))
        .collect();
    assert!(got.contains(&("eggs".to_string(), false)), "{got:?}");
    assert!(
        got.contains(&("chilli flakes".to_string(), true)),
        "{got:?}"
    );
    assert!(
        !got.iter().any(|(name, _)| name == "chives"),
        "an optional ingredient nobody chose stays off the list: {got:?}"
    );

    // The amount is the stored one, not scaled by the entry's ×2 again.
    let chilli = items(&list)
        .into_iter()
        .find(|(name, _, _)| name == "chilli flakes")
        .expect("chilli flakes listed");
    assert_eq!(chilli.2.len(), 1);
    assert_eq!(chilli.2[0]["unit"], "pinch");
    assert_eq!(
        chilli.2[0]["value"]["value"]["value"],
        json!(2.0),
        "{:?}",
        chilli.2
    );
}

/// Adding a recipe without choosing anything leaves its optional ingredients
/// off entirely.
#[tokio::test]
async fn optional_ingredients_are_left_off_unless_chosen() {
    let server = start_server().await;

    let list = post(
        &server,
        "/api/shopping_list",
        json!([{ "recipe": "Eggs on toast.cook", "scale": 1.0 }]),
    )
    .await;

    let names: Vec<String> = items(&list).into_iter().map(|(name, ..)| name).collect();
    assert_eq!(names.len(), 3, "eggs, butter and toast only: {names:?}");
    assert!(items(&list).iter().all(|(_, optional, _)| !optional));
}

/// A menu is added whole, and an optional recipe in it (`@?./Cake{}`) is not
/// part of that.
#[tokio::test]
async fn a_menu_leaves_out_its_optional_recipes() {
    let server = start_server().await;

    post(
        &server,
        "/api/shopping_list/add_menu",
        json!({ "path": "Plan.menu", "scale": 1.0 }),
    )
    .await;

    let file = server.list_file();
    assert!(file.contains("./Eggs on toast"), "{file}");
    assert!(!file.contains("Cake"), "{file}");
}

/// A menu whose recipe contains an unaccepted optional reference (`@?./Sauces/Aioli{}`)
/// does not store or buy that optional recipe when nobody selected it.
#[tokio::test]
async fn a_menu_recipe_with_unaccepted_optional_link_does_not_buy_it() {
    let server = start_server().await;
    let root = server.dir.path();
    std::fs::create_dir_all(root.join("Dinner")).unwrap();
    std::fs::create_dir_all(root.join("Sauces")).unwrap();
    std::fs::write(
        root.join("Sauces/Aioli.cook"),
        "Crush @garlic{1%clove} into @mayonnaise{100%g}.\n",
    )
    .unwrap();
    std::fs::write(
        root.join("Dinner/Baked potato.cook"),
        "Bake @potato{2}.\n\nServe with @?./Sauces/Aioli{1}.\n",
    )
    .unwrap();
    std::fs::write(
        root.join("Week.menu"),
        "== Day 1 ==\n\nDinner: @./Dinner/Baked potato{}\n",
    )
    .unwrap();

    post(
        &server,
        "/api/shopping_list/add_menu",
        json!({ "path": "Week.menu", "scale": 1.0 }),
    )
    .await;

    let stored: Value = reqwest::get(server.url("/api/shopping_list/items"))
        .await
        .expect("GET items")
        .json()
        .await
        .expect("items JSON");
    let menu_entry = &stored[0];
    let recipe_entry = &menu_entry["recipes"][0];
    assert_eq!(recipe_entry["included_references"], json!([]));

    let list = post(
        &server,
        "/api/shopping_list",
        json!([{
            "recipe": recipe_entry["path"],
            "scale": recipe_entry["scale"],
            "menu": menu_entry["path"],
            "included_references": recipe_entry["included_references"],
        }]),
    )
    .await;

    let got = items(&list);
    assert_eq!(got.len(), 1, "only potato expected: {got:?}");
    assert_eq!(got[0].0, "potato");
    assert!(!got[0].1);
}

/// A recipe using the same sub-recipe as both required and optional keeps
/// those uses separate: required-only buys the required use once, and an
/// accepted `? ./Sauces/Aioli` adds only the optional use without double-buying.
#[tokio::test]
async fn required_and_optional_uses_of_the_same_recipe_do_not_double_buy() {
    let server = start_server().await;
    let root = server.dir.path();
    std::fs::create_dir_all(root.join("Sauces")).unwrap();
    std::fs::write(root.join("Sauces/Aioli.cook"), "Crush @garlic{1%clove}.\n").unwrap();
    std::fs::write(
        root.join("Dish.cook"),
        "Base with @./Sauces/Aioli{1}.\n\nExtra @?./Sauces/Aioli{1}.\n",
    )
    .unwrap();

    // Required only: 1 clove required, 0 optional.
    let required_only = post(
        &server,
        "/api/shopping_list",
        json!([{
            "recipe": "Dish.cook",
            "scale": 1.0,
            "included_references": ["Sauces/Aioli"],
        }]),
    )
    .await;
    let got_req = items(&required_only);
    assert_eq!(got_req.len(), 1, "{got_req:?}");
    assert_eq!(got_req[0].0, "garlic");
    assert!(!got_req[0].1);
    assert_eq!(got_req[0].2[0]["value"]["value"]["value"], json!(1.0));

    // Stored `? ./Sauces/Aioli` accepted without required `included_references`:
    // buys 1 optional clove, not 2.
    std::fs::write(
        root.join(".shopping-list"),
        "./Dish.cook\n  ? ./Sauces/Aioli\n",
    )
    .unwrap();
    let stored: Value = reqwest::get(server.url("/api/shopping_list/items"))
        .await
        .expect("GET items")
        .json()
        .await
        .expect("items JSON");
    let entry = &stored[0];
    assert_eq!(entry["included_references"], json!([]));
    assert_eq!(
        entry["optional_references"],
        json!([{ "path": "Sauces/Aioli", "scale": 1.0 }])
    );

    let opt_only = post(
        &server,
        "/api/shopping_list",
        json!([{
            "recipe": entry["path"],
            "scale": entry["scale"],
            "included_references": entry["included_references"],
            "optional_references": entry["optional_references"],
        }]),
    )
    .await;
    let got_opt = items(&opt_only);
    assert_eq!(got_opt.len(), 1, "{got_opt:?}");
    assert_eq!(got_opt[0].0, "garlic");
    assert!(got_opt[0].1, "must be marked optional: {got_opt:?}");
    assert_eq!(got_opt[0].2[0]["value"]["value"]["value"], json!(1.0));
}

/// Everything an accepted optional recipe reference adds comes back with
/// `optional: true` and stays separate from any required amount of the same
/// ingredient. Also verifies `{n}` scales as `entry_scale * n`.
#[tokio::test]
async fn accepted_optional_recipe_stays_optional_and_scales_by_entry_times_n() {
    let server = start_server().await;
    let root = server.dir.path();
    std::fs::create_dir_all(root.join("Sauces")).unwrap();
    std::fs::write(
        root.join("Sauces/Aioli.cook"),
        "Crush @garlic{1%clove} into @mayonnaise{50%g}.\n",
    )
    .unwrap();
    std::fs::write(
        root.join("Baked potato.cook"),
        "Bake @potato{1} with @garlic{2%clove} and @?./Sauces/Aioli{1}.\n",
    )
    .unwrap();
    std::fs::write(
        root.join(".shopping-list"),
        "./Baked potato.cook{2}\n  ? ./Sauces/Aioli{3}\n",
    )
    .unwrap();

    let stored: Value = reqwest::get(server.url("/api/shopping_list/items"))
        .await
        .expect("GET items")
        .json()
        .await
        .expect("items JSON");
    let entry = &stored[0];
    assert_eq!(
        entry["optional_references"],
        json!([{ "path": "Sauces/Aioli", "scale": 3.0 }])
    );

    let list = post(
        &server,
        "/api/shopping_list",
        json!([{
            "recipe": entry["path"],
            "scale": entry["scale"],
            "included_references": entry["included_references"],
            "optional_references": entry["optional_references"],
        }]),
    )
    .await;

    let got = items(&list);
    let req_garlic = got
        .iter()
        .find(|(name, opt, _)| name == "garlic" && !*opt)
        .expect("required garlic");
    let opt_garlic = got
        .iter()
        .find(|(name, opt, _)| name == "garlic" && *opt)
        .expect("optional garlic");
    let opt_mayo = got
        .iter()
        .find(|(name, opt, _)| name == "mayonnaise" && *opt)
        .expect("optional mayonnaise");

    assert_eq!(req_garlic.2[0]["value"]["value"]["value"], json!(4.0));
    assert_eq!(opt_garlic.2[0]["value"]["value"]["value"], json!(6.0));
    assert_eq!(opt_mayo.2[0]["value"]["value"]["value"], json!(300.0));
}

/// An accepted optional recipe whose file is missing warns rather than failing
/// the whole shopping list with a 400.
#[tokio::test]
async fn missing_accepted_optional_recipe_does_not_fail_the_list() {
    let server = start_server().await;
    let list = post(
        &server,
        "/api/shopping_list",
        json!([{
            "recipe": "Eggs on toast.cook",
            "scale": 1.0,
            "optional_references": [{ "path": "Sauces/Gone", "scale": 1.0 }],
        }]),
    )
    .await;

    let got = items(&list);
    assert!(
        got.iter().any(|(name, opt, _)| name == "eggs" && !*opt),
        "remaining required ingredients still returned: {got:?}"
    );
}
