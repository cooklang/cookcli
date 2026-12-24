//! The page of a family of a recipe's metadata (`/detail/<family>/<recipe>`).
//!
//! No family has a page of its own yet, so every address answers as a missing page, as the recipe's
//! own page does for a recipe that is not there, and a static build writes none. The families that
//! will have one are tested through the renderer registry (`family_renderers`).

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
    std::fs::write(
        recipes.join("Mains/Soup.cook"),
        "---\nservings: 2\nfile:\n  modified-at: 2026-08-24\n---\nMix @flour{200%g}.\n",
    )
    .unwrap();
    std::fs::write(
        recipes.join("Week.menu"),
        "== Monday ==\n\nDinner:\n- @./Mains/Soup{}\n",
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
async fn an_address_that_no_family_owns_says_the_page_is_not_there() {
    let server = start_server(&[]).await;
    for path in [
        // a family that has no page of its own, or none at all
        "/detail/file/Mains/Soup",
        "/detail/nutrition/Mains/Soup",
        "/detail/bogus/Mains/Soup",
        // a menu, a recipe that is not there, a folder
        "/detail/file/Week.menu",
        "/detail/file/Missing",
        "/detail/file/Mains",
        // not a recipe
        "/detail/file/Mains/Soup.txt",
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
    }
}

#[tokio::test]
async fn a_recipes_only_visitor_is_not_asked_to_sign_in_for_the_page_of_a_recipe() {
    // `/detail` is a recipe read like `/recipe`: the visitor gets the page's own answer (a missing
    // page, since no family has one yet), not a request to sign in.
    let server = start_server(&["--recipes-only"]).await;
    let (status, body) = get(&server, "/detail/file/Mains/Soup").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("not found"), "{body}");
    let (status, _) = get(&server, "/recipe/Mains/Soup").await;
    assert_eq!(status, StatusCode::OK);
}

#[test]
fn a_static_build_writes_no_page_of_a_family_that_has_none() {
    let dir = TempDir::new().unwrap();
    let recipes = dir.path().join("recipes");
    write_fixture(&recipes);
    let out = dir.path().join("out");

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

    assert!(out.join("recipe/Mains/Soup.html").exists());
    assert!(!out.join("detail").exists());
}
