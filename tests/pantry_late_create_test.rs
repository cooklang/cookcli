//! A pantry file created while the server runs (#854).
//!
//! The server discovers `config/pantry.conf` at startup and discovery only
//! returns a path for a file that is already there. A file made afterwards —
//! by `cook pantry add`, by hand, or by moving one into place — used to be
//! invisible until the next restart: the page said "No pantry configuration
//! found" and the shopping list asked for everything already at home.

#![cfg(feature = "server")]

use reqwest::StatusCode;
use serde_json::Value;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tempfile::TempDir;

#[path = "common/mod.rs"]
mod common;

const LATE_PANTRY: &str = "\
[garden]
rosemary = \"1\"
";

struct ServerGuard {
    child: Child,
    port: u16,
    dir: TempDir,
}

impl ServerGuard {
    fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{}", self.port, path)
    }

    fn pantry_file(&self) -> PathBuf {
        self.dir.path().join("recipes/config/pantry.conf")
    }

    async fn get(&self, path: &str) -> (StatusCode, Value) {
        let resp = reqwest::get(self.url(path)).await.expect("GET");
        let status = resp.status();
        (status, resp.json().await.expect("JSON body"))
    }

    async fn text(&self, path: &str) -> String {
        reqwest::get(self.url(path))
            .await
            .expect("GET")
            .text()
            .await
            .expect("body")
    }

    async fn post(&self, path: &str, body: serde_json::Value) -> (StatusCode, Value) {
        let resp = reqwest::Client::new()
            .post(self.url(path))
            .json(&body)
            .send()
            .await
            .expect("POST");
        let status = resp.status();
        (status, resp.json().await.expect("JSON body"))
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

/// Starts the server on a recipe directory with no pantry file, and returns it
/// once it answers.
async fn start_server_without_pantry() -> ServerGuard {
    for _ in 0..5 {
        if let Some(server) = try_start_server_without_pantry().await {
            return server;
        }
    }
    panic!("could not start cook server on a free port after 5 attempts");
}

async fn try_start_server_without_pantry() -> Option<ServerGuard> {
    let dir = TempDir::new().expect("temp dir");
    let recipes = dir.path().join("recipes");
    std::fs::create_dir_all(recipes.join("config")).unwrap();
    std::fs::write(
        recipes.join("cake.cook"),
        "Mix @flour{1%cup} and @rosemary{1}.\n",
    )
    .unwrap();

    let port = free_port();
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("cook"));
    cmd.arg("server")
        .arg(&recipes)
        .arg("--port")
        .arg(port.to_string());
    let log = std::fs::File::create(dir.path().join("server-stderr.log")).expect("server log");
    let child = common::with_isolated_config(&mut cmd, dir.path())
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .expect("spawn cook server");

    let mut guard = ServerGuard { child, port, dir };

    let client = reqwest::Client::new();
    let url = guard.url("/api/recipes");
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

/// Starts the server with a *global* pantry file already in place, so startup
/// discovers it, and returns it once it answers.
async fn start_server_with_global_pantry() -> ServerGuard {
    let dir = TempDir::new().expect("temp dir");
    let recipes = dir.path().join("recipes");
    std::fs::create_dir_all(recipes.join("config")).unwrap();
    std::fs::write(
        recipes.join("cake.cook"),
        "Mix @flour{1%cup} and @rosemary{1}.\n",
    )
    .unwrap();
    // common::with_isolated_config creates this directory, and it runs after
    // the pantry file is written here.
    std::fs::create_dir_all(dir.path().join(".cook-config")).unwrap();
    std::fs::write(
        dir.path().join(".cook-config/pantry.conf"),
        "[garden]\nbasil = \"1\"\n",
    )
    .unwrap();

    let port = free_port();
    let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("cook"));
    cmd.arg("server")
        .arg(&recipes)
        .arg("--port")
        .arg(port.to_string());
    let log = std::fs::File::create(dir.path().join("server-stderr.log")).expect("server log");
    let child = common::with_isolated_config(&mut cmd, dir.path())
        .stdout(Stdio::null())
        .stderr(log)
        .spawn()
        .expect("spawn cook server");

    let mut guard = ServerGuard { child, port, dir };

    let client = reqwest::Client::new();
    let url = guard.url("/api/recipes");
    for _ in 0..200 {
        if guard.child.try_wait().expect("poll server").is_some() {
            panic!("server exited during startup");
        }
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                return guard;
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("cook server on port {port} never became ready");
}

#[tokio::test]
async fn a_local_pantry_created_while_the_server_runs_wins_over_the_global_one() {
    let server = start_server_with_global_pantry().await;

    // 1. Startup found the global pantry, so that is what is served.
    let (status, pantry) = server.get("/api/pantry").await;
    assert_eq!(status, StatusCode::OK, "{pantry}");
    assert_eq!(pantry["garden"][0]["name"], "basil", "{pantry}");

    // 2. A local pantry created mid-run takes over, as it would at startup.
    std::fs::write(server.pantry_file(), LATE_PANTRY).unwrap();
    let (status, pantry) = server.get("/api/pantry").await;
    assert_eq!(status, StatusCode::OK, "{pantry}");
    assert_eq!(pantry["garden"][0]["name"], "rosemary", "{pantry}");

    // 3. And the other readers follow the local file too.
    let (status, stats) = server.get("/api/stats").await;
    assert_eq!(status, StatusCode::OK, "{stats}");
    assert!(
        stats["pantry_item_count"].as_u64().unwrap_or(0) > 0,
        "stats should count the local pantry: {stats}"
    );
}

#[tokio::test]
async fn a_pantry_file_created_while_the_server_runs_is_used() {
    let server = start_server_without_pantry().await;

    // 1. The pre-state: no pantry file, so no pantry.
    let (status, body) = server.get("/api/pantry").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert!(
        server
            .text("/pantry")
            .await
            .contains("No pantry configuration found"),
        "the page should say the pantry is not configured before the file exists"
    );

    // 2. Created while the server runs: the API answers, and answers with the
    //    file's contents rather than an empty pantry.
    std::fs::write(server.pantry_file(), LATE_PANTRY).unwrap();
    let (status, pantry) = server.get("/api/pantry").await;
    assert_eq!(status, StatusCode::OK, "{pantry}");
    assert_eq!(pantry["garden"][0]["name"], "rosemary", "{pantry}");

    // 3. The page shows the row and no longer reports the pantry as missing.
    let page = server.text("/pantry").await;
    assert!(page.contains("rosemary"), "the pantry page should list it");
    assert!(
        !page.contains("No pantry configuration found"),
        "the page should no longer say the pantry is missing"
    );

    // 4. The readers that are not the pantry page see it too: stats counts it,
    //    and the shopping list stops asking for what is already at home.
    let (status, stats) = server.get("/api/stats").await;
    assert_eq!(status, StatusCode::OK, "{stats}");
    assert!(
        stats["pantry_item_count"].as_u64().unwrap_or(0) > 0,
        "stats should count the new pantry: {stats}"
    );

    let (status, list) = server
        .post(
            "/api/shopping_list",
            serde_json::json!([{ "recipe": "cake.cook" }]),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let asked: Vec<&str> = list["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["items"].as_array())
        .flatten()
        .filter_map(|i| i["name"].as_str())
        .collect();
    assert!(
        !asked.contains(&"rosemary"),
        "the shopping list still asks for what is in the pantry: {asked:?} in {list}"
    );
    assert!(
        list["pantry_items"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|i| i.as_str() == Some("rosemary")),
        "the list should say it used the pantry: {list}"
    );

    // 5. The shape `cook pantry add` writes: a name with no quantity. The
    //    pantry is still found, but core's subtraction rule does not count an
    //    empty quantity, so the shopping list keeps asking for it. That rule is
    //    a separate defect in the same path and is unchanged here.
    std::fs::write(server.pantry_file(), "[garden]\nrosemary = \"\"\n").unwrap();
    let (status, pantry) = server.get("/api/pantry").await;
    assert_eq!(status, StatusCode::OK, "{pantry}");
    assert_eq!(pantry["garden"][0]["name"], "rosemary", "{pantry}");
    let (status, list) = server
        .post(
            "/api/shopping_list",
            serde_json::json!([{ "recipe": "cake.cook" }]),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let asked: Vec<&str> = list["categories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["items"].as_array())
        .flatten()
        .filter_map(|i| i["name"].as_str())
        .collect();
    assert!(
        asked.contains(&"rosemary"),
        "an empty quantity is not subtracted, so the list still asks: {asked:?} in {list}"
    );

    // 6. A server that never gets a file still answers 404.
    let other = start_server_without_pantry().await;
    let (status, body) = other.get("/api/pantry").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}
