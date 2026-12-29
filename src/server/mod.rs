// This file includes a substantial portion of code from
// https://github.com/Zheoni/cooklang-chef
//
// The original code is licensed under the MIT License, a copy of which
// is provided below in addition to our project's license.
//
//

// MIT License

// Copyright (c) 2023 Francisco J. Sanchez

// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:

// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.

// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

use crate::util::resolve_to_absolute_path;
use crate::Context;
use anyhow::{bail, Result};
use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Path},
    http::{header, HeaderValue, Response, StatusCode},
    routing::{get, post},
    Router,
};
use camino::Utf8PathBuf;
use clap::{Args, Subcommand};
#[cfg(feature = "sync")]
use std::sync::Mutex;
use std::{net::IpAddr, net::SocketAddr, sync::Arc};
use tower_http::{services::ServeDir, set_header::SetResponseHeader};
use tracing::{error, info};

mod activity;
mod aisle_file;
pub mod auth;
mod connections;
mod cors;
mod fs_atomic;
mod handlers;
mod local;
mod lsp_bridge;
mod plan_text;
mod private_paths;
mod rename;
mod search;
mod shopping_list_watcher;
mod static_files;
mod title_image;
mod ui;

#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true)]
pub struct ServerArgs {
    #[command(subcommand)]
    command: Option<ServerCommand>,

    /// Root directory containing your recipe files
    ///
    /// The server will recursively scan this directory for .cook files
    /// and make them available through the web interface. Defaults to
    /// the current directory if not specified.
    #[arg(value_hint = clap::ValueHint::DirPath)]
    base_path: Option<Utf8PathBuf>,

    /// Allow connections from external hosts (not just localhost)
    ///
    /// By default, the server only accepts connections from localhost
    /// for security. Use this flag to allow access from other devices
    /// on your network. If an IP address is provided the server will
    /// only listen on that address. Be cautious when using this flag
    /// on public networks. A device that opens the web UI by host name
    /// rather than IP address (e.g. http://nas.local:9080) also needs that
    /// origin passed to --cors-origin, or the server refuses to answer it.
    #[arg(long, num_args = 0..=1, value_name = "ADDRESS")]
    host: Option<Option<IpAddr>>,

    /// Port number for the HTTP server
    ///
    /// The server will listen on this port. Make sure the port is not
    /// already in use by another application.
    #[arg(short = 'p', long, default_value_t = 9080)]
    port: u16,

    /// URL prefix for running behind a reverse proxy at a subpath
    ///
    /// When set, all routes will be served under this prefix. For example,
    /// --url-prefix "/cook" will make the server available at /cook/ instead
    /// of /. This is useful when running behind a reverse proxy like nginx
    /// that maps a subpath to this server. The prefix must start with "/".
    /// For a proxy that removes the prefix before forwarding, add
    /// --proxy-strips-prefix.
    #[arg(long)]
    url_prefix: Option<String>,

    /// The reverse proxy removes --url-prefix before forwarding requests
    ///
    /// Routes stay at / while links, redirects and cookies still carry the
    /// prefix, as Home Assistant ingress, Traefik's StripPrefix or nginx's
    /// `proxy_pass http://127.0.0.1:9080/;` need.
    #[arg(long, requires = "url_prefix")]
    proxy_strips_prefix: bool,

    /// Automatically open the web interface in your default browser
    ///
    /// When enabled, the server will launch your default web browser
    /// and navigate to the server URL after startup.
    // #[cfg(feature = "ui")]
    #[arg(long, default_value_t = false)]
    open: bool,

    /// Origin allowed to make cross-origin browser requests (repeatable)
    ///
    /// Pass once per origin, e.g. --cors-origin http://localhost:3000. By
    /// default no other origin may read from the server. Use "*" to let any
    /// origin read; under it the server still refuses cross-origin writes
    /// with 403, and keeps the cook.md sign-in state and the Preferences page
    /// to itself. Naming explicit origins lets those origins read and write.
    /// "*" cannot be combined with explicit origins. The host of a named
    /// origin is also one the server answers at: any host name other than
    /// localhost has to be named this way, even to open the web UI there.
    /// Requests with no Origin header -- curl and other non-browser clients --
    /// are affected only by that last rule. Origins may
    /// also be named in COOK_CORS_ORIGIN, separated by commas, which this flag
    /// overrides -- for containers, where a flag means restating the whole
    /// command.
    #[arg(long, value_name = "ORIGIN")]
    cors_origin: Vec<String>,

    /// Allow cross-origin requests to carry cookies and credentials
    ///
    /// Requires at least one explicit --cors-origin; browsers reject
    /// credentialed requests against a wildcard origin.
    #[arg(long, default_value_t = false)]
    cors_allow_credentials: bool,

    /// Disable same-origin enforcement: the Host check, writes, the cook.md
    /// sign-in state and the editor's language server
    ///
    /// By default the server answers only requests sent to localhost, an IP
    /// address, or the host of a --cors-origin. Any other host name has to be
    /// named, or a site could point a domain of its own at the server (DNS
    /// rebinding) and read it as its own. A browser request that would modify
    /// recipes is rejected unless its Origin is likewise the server's own
    /// address or is named by --cors-origin, and the same rule decides which
    /// browsers may open the recipe editor's language server, and which may
    /// read the cook.md sign-in state and the Preferences page. This has
    /// nothing to do with the cross-origin read policy the other --cors-*
    /// flags configure. Use it only when a reverse proxy rewrites Host in a
    /// way that cannot be expressed with --cors-origin. The former spelling
    /// --no-cors still works.
    #[arg(long = "no-csrf-check", alias = "no-cors", action = clap::ArgAction::SetFalse)]
    csrf_check: bool,

    /// Maximum number of language server sessions to run at once
    ///
    /// The built-in editor opens one websocket per edit tab, and each one runs
    /// a `cook lsp` subprocess for as long as that tab stays open. Once this
    /// many are running, further connections are refused with 503 until one
    /// closes; the editor reconnects on its own, so a refused tab recovers
    /// when a slot frees up. Raise it if you keep many tabs open. Set it to 0
    /// to turn the bridge off entirely, which is worth doing when serving
    /// --host on a network you do not control.
    #[arg(long, value_name = "N", default_value_t = lsp_bridge::DEFAULT_MAX_SESSIONS)]
    max_lsp_sessions: u16,

    /// Users who may sign in to make changes
    ///
    /// When a users file exists, anyone can still browse, but creating,
    /// editing or deleting recipes and changing the pantry or the shopping
    /// list needs a signed-in user. Without one the server is open to anyone
    /// who can reach it. Defaults to the COOK_USERS_FILE environment variable
    /// when set, otherwise users.toml in the configuration directory. Manage
    /// it with `cook server user`.
    #[arg(long, value_name = "PATH", value_hint = clap::ValueHint::FilePath)]
    users_file: Option<Utf8PathBuf>,

    /// Requests come through a reverse proxy
    ///
    /// Someone who keeps failing to sign in has to wait before trying again.
    /// Behind a proxy every visitor arrives from the proxy's address, so tell
    /// them apart by the last address in the X-Forwarded-For header it sets.
    /// Leave it off when visitors also reach the server directly: anyone can
    /// send that header. Also turned on by setting COOK_BEHIND_PROXY to 1,
    /// true or yes.
    #[arg(long)]
    behind_proxy: bool,

    /// Show visitors who are not signed in only the recipes
    ///
    /// They can browse, search and read recipes and menus, and pick a
    /// language, but get no shopping list, pantry, editor, preferences or
    /// API beyond reading recipes; the rest asks them to sign in. Signed-in
    /// users keep everything their role allows. Without a users file nobody
    /// can sign in, so this applies to every visitor. Also turned on by
    /// setting COOK_RECIPES_ONLY to 1, true or yes.
    #[arg(long)]
    recipes_only: bool,
}

#[derive(Debug, Subcommand)]
enum ServerCommand {
    /// Manage the users who can sign in to make changes
    ///
    /// Examples:
    ///   cook server user add alice      # Prompt for alice's password
    ///   cook server user passwd alice   # Change it
    ///   cook server user remove alice
    ///   cook server user list
    User(auth::cli::UserArgs),
    /// Print an argon2 hash of a password, for editing users.toml by hand
    HashPassword,
}

impl ServerArgs {
    pub fn get_base_path(&self) -> Option<Utf8PathBuf> {
        self.base_path.clone()
    }
}

pub fn run(ctx: Context, mut args: ServerArgs) -> Result<()> {
    match args.command.take() {
        Some(ServerCommand::User(user_args)) => auth::cli::run_user(user_args),
        Some(ServerCommand::HashPassword) => auth::cli::run_hash_password(),
        None => serve(ctx, args),
    }
}

#[tokio::main]
async fn serve(ctx: Context, args: ServerArgs) -> Result<()> {
    let addr = match args.host {
        Some(Some(addr)) => addr,
        Some(None) => "::".parse()?,
        None => [127, 0, 0, 1].into(),
    };
    let addr = SocketAddr::from((addr, args.port));
    let open = args.open;

    // Validate before binding or printing anything, so a bad flag combination
    // fails immediately rather than after the "Listening on ..." banner.
    let cors = Arc::new(cors::CorsConfig::from_args(
        &cors_origins(&args),
        args.cors_allow_credentials,
    )?);

    let listens_beyond_localhost = args.host.is_some();
    let proxy_strips_prefix = args.proxy_strips_prefix;
    let state = build_state(ctx, args, Arc::clone(&cors))?;

    // Where the server itself answers: without the prefix when the proxy
    // strips it.
    let route_prefix = if proxy_strips_prefix {
        ""
    } else {
        state.url_prefix.as_str()
    };
    println!("Listening on http://{addr}{route_prefix}");
    if proxy_strips_prefix {
        println!(
            "Links start with {}, for a proxy that strips it.",
            state.url_prefix
        );
    }

    // #[cfg(feature = "ui")]
    if open {
        let url = format!("http://{addr}{route_prefix}");
        println!("Serving Web UI on {url}");
        tokio::task::spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            if let Err(e) = open::that(url) {
                tracing::error!("Could not open the web browser: {e}");
            }
        });
    }

    // Start sync if already logged in (non-fatal: server starts regardless)
    #[cfg(feature = "sync")]
    {
        let session_guard = state.sync_session.lock().unwrap();
        if let Some(ref session) = *session_guard {
            match crate::sync::sync_db_path() {
                Ok(db_path) => {
                    match crate::sync::start_sync(session, state.base_path.to_string(), db_path) {
                        Ok(handle) => {
                            *state.last_sync_reason.lock().unwrap() = None;
                            // Safe to use try_lock here: no contention before the server accepts connections
                            if let Ok(mut guard) = state.sync_handle.try_lock() {
                                *guard = Some(handle);
                            }
                            tracing::info!("Sync started on server boot");
                        }
                        Err(e) => tracing::warn!("Failed to start sync: {e}"),
                    }
                }
                Err(e) => tracing::warn!("Failed to resolve sync DB path: {e}"),
            }
        }

        // Start token refresh task (cancelled on shutdown via shutdown_token)
        crate::sync::runner::start_token_refresh(
            Arc::clone(&state.sync_session),
            state.session_path.clone(),
            state.shutdown_token.child_token(),
        );
    }

    println!("Serving recipe files from: {:?}", state.base_path);
    match &state.auth {
        Some(auth) => {
            let users = auth.users();
            println!(
                "Sign-in: on, {} user(s) in {}. Guests can browse but not make changes.",
                users.len(),
                auth.users_path()
            );
            if users.is_empty() {
                println!("No users are listed, so nobody can make changes.");
            }
            if !state.csrf_check {
                tracing::warn!(
                    "--no-csrf-check with sign-in on: signed-in browsers are protected from \
                     other sites only by their cookie's SameSite=Lax"
                );
            }
        }
        None if listens_beyond_localhost => println!(
            "Sign-in: off. Anyone who can reach this server can change your recipes; \
             add a user with `cook server user add <name>` to require sign-in."
        ),
        None => {}
    }
    if state.recipes_only {
        println!(
            "Recipes only: {} only browse recipes.",
            if state.auth.is_some() {
                "guests"
            } else {
                "visitors"
            }
        );
    }

    // Maximum request body size: 1MB (reasonable for recipe files)
    const MAX_BODY_SIZE: usize = 1024 * 1024;

    let inner = Router::new()
        .nest("/api", api(&state)?)
        .merge(ui::ui())
        .route("/static/{*file}", get(serve_static))
        // `no-cache` makes the browser ask again each time, which ServeDir
        // answers with a 304 unless the file changed. Without it a title
        // picture replaced under the same name keeps showing the old one.
        .nest_service(
            "/api/static",
            Router::new()
                .fallback_service(SetResponseHeader::overriding(
                    ServeDir::new(&state.base_path),
                    header::CACHE_CONTROL,
                    HeaderValue::from_static("no-cache"),
                ))
                .layer(axum::middleware::from_fn_with_state(
                    Arc::clone(&state),
                    static_files::only_pictures,
                )),
        )
        // Inside the prefix nest, so it sees paths without the prefix; after
        // every route, so it covers them all.
        .layer(axum::middleware::from_fn_with_state(
            Arc::clone(&state),
            auth::middleware::middleware,
        ));

    let app = if route_prefix.is_empty() {
        inner
    } else {
        Router::new().nest(route_prefix, inner)
    };

    // Capture url_prefix before state is consumed by with_state.
    let url_prefix_for_features = state.url_prefix.clone();
    let csrf_check = state.csrf_check;

    #[cfg(feature = "sync")]
    let state_for_shutdown = state.clone();

    let cors_layer = cors.layer();

    let app = app
        .with_state(state)
        .layer(DefaultBodyLimit::max(MAX_BODY_SIZE))
        .layer(axum::middleware::from_fn_with_state(
            url_prefix_for_features,
            crate::web::language::features_middleware,
        ))
        .layer(axum::middleware::from_fn(
            crate::web::language::language_middleware,
        ));

    // Inside the CORS layer, so preflights are answered before it runs.
    // `--no-csrf-check` omits it entirely.
    let app = if csrf_check {
        app.layer(axum::middleware::from_fn_with_state(
            Arc::clone(&cors),
            cors::write_guard,
        ))
    } else {
        app
    };

    // No `--cors-origin`, no CORS headers: see `cors::CorsOrigins::None`.
    let app = match cors_layer {
        Some(cors_layer) => app.layer(cors_layer),
        None => app,
    };

    // Outside everything, so a host name the server does not trust gets no
    // answer at all, not even to a preflight. `--no-csrf-check` omits it too.
    let app = if csrf_check {
        app.layer(axum::middleware::from_fn_with_state(cors, cors::host_guard))
    } else {
        app
    };

    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(e) => {
            if e.kind() == std::io::ErrorKind::AddrInUse {
                error!("Port {} is already in use. Please stop the existing server or use a different port with --port", addr.port());
                return Err(anyhow::anyhow!("Port {} is already in use", addr.port()));
            } else {
                error!("Failed to bind to {}: {}", addr, e);
                return Err(anyhow::anyhow!("Failed to bind to {}: {}", addr, e));
            }
        }
    };

    // NormalizePath trims trailing slashes so /cook/ matches /cook
    let app = tower_http::normalize_path::NormalizePath::trim_trailing_slash(app);

    connections::serve(
        listener,
        app,
        connections::Limits::default(),
        shutdown_signal(),
    )
    .await;

    // Cancel background tasks (token refresh) and stop sync on shutdown
    #[cfg(feature = "sync")]
    {
        state_for_shutdown.shutdown_token.cancel();
        if let Some(handle) = state_for_shutdown.sync_handle.lock().await.take() {
            handle.stop().await;
        }
    }

    info!("Server stopped");

    Ok(())
}

/// The `--cors-origin` values to use: the flag when it is given, otherwise
/// `COOK_CORS_ORIGIN`.
///
/// The flag wins, so a command line can override whatever an image or a shell
/// profile put in the environment. There is deliberately no equivalent for
/// `--no-csrf-check`: turning the check off should take a command someone
/// typed, not a variable inherited from somewhere else.
fn cors_origins(args: &ServerArgs) -> Vec<String> {
    if !args.cors_origin.is_empty() {
        return args.cors_origin.clone();
    }
    std::env::var(cors::ORIGIN_ENV)
        .map(|value| cors::origins_from_env(&value))
        .unwrap_or_default()
}

/// Turns `--recipes-only` on from the environment, for containers.
const RECIPES_ONLY_ENV: &str = "COOK_RECIPES_ONLY";

/// Whether `--recipes-only` is on: the flag, or `COOK_RECIPES_ONLY`.
fn recipes_only(args: &ServerArgs) -> bool {
    args.recipes_only || std::env::var(RECIPES_ONLY_ENV).is_ok_and(|value| env_flag(&value))
}

/// Turns `--behind-proxy` on from the environment, for containers.
const BEHIND_PROXY_ENV: &str = "COOK_BEHIND_PROXY";

/// Whether an environment variable's value turns its switch on. An empty or
/// unrecognised value leaves it off.
fn env_flag(value: &str) -> bool {
    ["1", "true", "yes"]
        .iter()
        .any(|on| value.trim().eq_ignore_ascii_case(on))
}

fn build_state(
    ctx: Context,
    args: ServerArgs,
    cors: Arc<cors::CorsConfig>,
) -> Result<Arc<AppState>> {
    let recipes_only = recipes_only(&args);
    let behind_proxy =
        args.behind_proxy || std::env::var(BEHIND_PROXY_ENV).is_ok_and(|value| env_flag(&value));
    let base_path = ctx.base_path().to_path_buf();

    let path = args.base_path.as_ref().unwrap_or(&base_path);
    let absolute_path = resolve_to_absolute_path(path)?;

    if absolute_path.is_file() {
        bail!("Base path {} is not a directory", absolute_path);
    }

    tracing::info!("Using absolute base path: {:?}", absolute_path);

    // Normalize URL prefix: strip trailing slashes, ensure leading slash
    let url_prefix = match args.url_prefix {
        Some(prefix) => {
            let prefix = prefix.trim_end_matches('/').to_string();
            if !prefix.starts_with('/') {
                bail!("URL prefix must start with '/', got: {prefix}");
            }
            if !prefix
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.'))
            {
                bail!("URL prefix contains invalid characters: {prefix}");
            }
            prefix
        }
        None => String::new(),
    };

    // Create a new Context with the actual base path to properly search for config files
    let server_ctx = Context::discover(absolute_path.clone());
    let aisle_path = server_ctx.aisle().path().map(camino::Utf8Path::to_path_buf);
    let pantry_path = server_ctx
        .pantry()
        .path()
        .map(camino::Utf8Path::to_path_buf);

    // Before anything is started, so a bad users file stops the server
    // without leaving a watcher behind.
    let auth = auth::setup(args.users_file.as_deref(), &absolute_path)?;

    tracing::info!("Aisle configuration: {:?}", aisle_path);
    tracing::info!("Pantry configuration: {:?}", pantry_path);

    let users_file = args
        .users_file
        .as_deref()
        .and_then(|path| std::path::absolute(path).ok())
        .and_then(|path| Utf8PathBuf::from_path_buf(path).ok());
    let global_config = cookcli_core::global_config_path("session.json").ok();
    private_paths::register(
        &absolute_path,
        [
            global_config.as_deref(),
            aisle_path.as_deref(),
            pantry_path.as_deref(),
            users_file.as_deref(),
        ]
        .into_iter()
        .flatten()
        .filter_map(camino::Utf8Path::parent),
    );

    let shopping_list_events = match shopping_list_watcher::spawn(absolute_path.clone()) {
        Ok(tx) => Some(tx),
        Err(e) => {
            tracing::warn!("Failed to start shopping list watcher; live updates disabled: {e:#}");
            None
        }
    };

    #[cfg(feature = "sync")]
    let (session_path, session) = {
        let path = cookcli_core::global_config_path("session.json")
            .map(|p: Utf8PathBuf| p.into_std_path_buf())
            .unwrap_or_else(|_| std::path::PathBuf::from(".cook-session.json"));
        let session = match crate::sync::SyncSession::load(&path) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!("Failed to load sync session: {e}");
                None
            }
        };
        (path, session)
    };

    Ok(Arc::new(AppState {
        base_path: absolute_path,
        aisle_path,
        pantry_path,
        url_prefix,
        csrf_check: args.csrf_check,
        cors,
        auth,
        recipes_only,
        behind_proxy,
        lsp_sessions: lsp_bridge::SessionLimit::new(args.max_lsp_sessions),
        checked_log_lock: Arc::new(tokio::sync::Mutex::new(())),
        aisle_lock: tokio::sync::Mutex::new(()),
        pantry_lock: tokio::sync::Mutex::new(()),
        pantry_warnings: std::sync::Mutex::new(Vec::new()),
        shopping_list_events,
        #[cfg(feature = "sync")]
        sync_session: Arc::new(Mutex::new(session)),
        #[cfg(feature = "sync")]
        sync_handle: Arc::new(tokio::sync::Mutex::new(None)),
        #[cfg(feature = "sync")]
        last_sync_reason: Arc::new(Mutex::new(None)),
        #[cfg(feature = "sync")]
        pending_device_flow: Arc::new(tokio::sync::Mutex::new(None)),
        #[cfg(feature = "sync")]
        session_path,
        #[cfg(feature = "sync")]
        shutdown_token: tokio_util::sync::CancellationToken::new(),
    }))
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    };

    info!("Stopping server");
}

pub struct AppState {
    pub base_path: Utf8PathBuf,
    pub aisle_path: Option<Utf8PathBuf>,
    pub pantry_path: Option<Utf8PathBuf>,
    pub url_prefix: String,
    /// When true, every request must be sent to a host `cors` trusts, and
    /// browser requests that modify recipes, those behind
    /// [`cors::TrustedOrigin`], and browsers opening the LSP websocket, must
    /// come from an origin it trusts: the server's own address, or a
    /// `--cors-origin`. Cleared by `--no-csrf-check`.
    pub csrf_check: bool,
    /// The `--cors-origin` policy. Besides CORS, it decides which origins may
    /// modify recipes, read what [`cors::TrustedOrigin`] guards and open the
    /// LSP websocket, for the write guard, the new-recipe form and the bridge
    /// alike.
    pub cors: Arc<cors::CorsConfig>,
    /// Sign-in, when a users file exists. `None` leaves the server open to
    /// anyone who can reach it.
    pub auth: Option<Arc<auth::Auth>>,
    /// `--recipes-only`: whoever is not signed in only browses recipes.
    pub recipes_only: bool,
    /// `--behind-proxy`: visitors are told apart by `X-Forwarded-For`.
    pub behind_proxy: bool,
    /// How many LSP websockets — and so how many `cook lsp` subprocesses —
    /// may run at once. Set by `--max-lsp-sessions`.
    pub lsp_sessions: lsp_bridge::SessionLimit,
    /// Serializes access to `.shopping-checked` within this process.
    /// File-level `flock` doesn't prevent two tasks in the *same* process
    /// from racing on the file (the kernel treats them as one lock owner),
    /// so we need an in-process mutex on top. All check / uncheck / compact
    /// handlers acquire this before touching the checked log.
    pub checked_log_lock: Arc<tokio::sync::Mutex<()>>,
    /// Serializes changes to the aisle file, each a read, an edit and a
    /// write that must not interleave with another.
    pub aisle_lock: tokio::sync::Mutex<()>,
    /// The same for the pantry file.
    pub pantry_lock: tokio::sync::Mutex<()>,
    /// The pantry file's warnings as last logged, so the pantry page logs
    /// them once rather than on every view, and again only once they change.
    pub pantry_warnings: std::sync::Mutex<Vec<String>>,
    /// Broadcasts filesystem changes to `.shopping-list` / `.shopping-checked`
    /// to every open SSE subscriber. `None` means watcher init failed; SSE
    /// clients can still connect but will never receive events.
    pub shopping_list_events: Option<shopping_list_watcher::ChangeSender>,
    #[cfg(feature = "sync")]
    pub sync_session: Arc<Mutex<Option<crate::sync::SyncSession>>>,
    #[cfg(feature = "sync")]
    pub sync_handle: Arc<tokio::sync::Mutex<Option<crate::sync::SyncHandle>>>,
    /// Reason the most recent sync task stopped, surfaced by the status
    /// endpoint after the (now finished) `SyncHandle` that observed it has
    /// been cleaned up. Cleared whenever a new sync task starts or the user
    /// logs out.
    #[cfg(feature = "sync")]
    pub last_sync_reason: Arc<Mutex<Option<crate::sync::SyncFailureReason>>>,
    #[cfg(feature = "sync")]
    pub pending_device_flow: Arc<tokio::sync::Mutex<Option<crate::sync::PendingDeviceFlow>>>,
    #[cfg(feature = "sync")]
    pub session_path: std::path::PathBuf,
    #[cfg(feature = "sync")]
    pub shutdown_token: tokio_util::sync::CancellationToken,
}

impl AppState {
    /// The pantry file this server reads.
    ///
    /// A pantry file can be created while the server runs, by `cook pantry
    /// add` or by hand, and `cook pantry add` writes it into the recipe
    /// directory. Discovery only stats, so it runs again on every read: a
    /// pantry made after startup is used whether or not one existed then, and
    /// the local file wins over the global one exactly as it does at startup.
    /// The path found at startup is only a fallback, since it is discovery
    /// output itself. Unlike this, `aisle_file` below only ever looks at the
    /// local `config/aisle.conf`, because aisles have no global default.
    pub fn pantry_file(&self) -> Option<Utf8PathBuf> {
        cookcli_core::Context::discover(self.base_path.clone())
            .pantry()
            .path()
            .map(camino::Utf8Path::to_owned)
            .or_else(|| self.pantry_path.clone())
    }

    /// The aisle file the shopping list uses: the one found at startup, or
    /// else `config/aisle.conf` in the recipe directory once it exists, so a
    /// file created from the aisles page, or by hand, counts without a
    /// restart.
    pub fn aisle_file(&self) -> Option<Utf8PathBuf> {
        self.aisle_path.clone().or_else(|| {
            let local = self.local_aisle_file();
            local.is_file().then_some(local)
        })
    }

    /// Where the aisles page creates an aisle file when there is none.
    pub fn local_aisle_file(&self) -> Utf8PathBuf {
        self.base_path.join("config").join("aisle.conf")
    }
}

#[cfg(feature = "sync")]
impl AppState {
    /// Check sync status: returns (logged_in, email, syncing, reason).
    /// `reason` explains why sync is off (e.g. `"payment_required"`), and is
    /// `None` while syncing or when the last stop wasn't a known condition.
    /// Cleans up finished sync handles as a side effect.
    pub async fn sync_status(&self) -> (bool, Option<String>, bool, Option<String>) {
        let (logged_in, email) = {
            let session = self.sync_session.lock().unwrap();
            (
                session.is_some(),
                session.as_ref().and_then(|s| s.email.clone()),
            )
        };
        let syncing = {
            let mut guard = self.sync_handle.lock().await;
            match guard.as_ref() {
                Some(handle) if handle.is_running() => true,
                Some(handle) => {
                    if let Some(reason) = handle.last_error_reason() {
                        *self.last_sync_reason.lock().unwrap() = Some(reason);
                    }
                    guard.take();
                    false
                }
                None => false,
            }
        };
        let reason = if syncing {
            None
        } else {
            self.last_sync_reason
                .lock()
                .unwrap()
                .map(|r| r.as_str().to_string())
        };
        (logged_in, email, syncing, reason)
    }
}

fn api(_state: &AppState) -> Result<Router<Arc<AppState>>> {
    let router = Router::new()
        .route("/shopping_list", post(handlers::shopping_list))
        .route(
            "/shopping_list/items",
            get(handlers::get_shopping_list_items),
        )
        .route("/shopping_list/add", post(handlers::add_to_shopping_list))
        .route(
            "/shopping_list/add_menu",
            post(handlers::add_menu_to_shopping_list),
        )
        .route(
            "/shopping_list/remove",
            post(handlers::remove_from_shopping_list),
        )
        .route("/shopping_list/clear", post(handlers::clear_shopping_list))
        .route("/shopping_list/extra_items", get(handlers::get_extra_items))
        .route(
            "/shopping_list/remove_extra_item",
            post(handlers::remove_extra_item),
        )
        .route(
            "/shopping_list/recognize",
            post(handlers::recognize_typed_lines),
        )
        .route("/shopping_list/add_items", post(handlers::add_typed_items))
        .route(
            "/shopping_list/edit_extra_item",
            post(handlers::edit_extra_item),
        )
        .route("/shopping_list/check", post(handlers::check_shopping_item))
        .route(
            "/shopping_list/uncheck",
            post(handlers::uncheck_shopping_item),
        )
        .route("/shopping_list/checked", get(handlers::get_checked_items))
        .route("/shopping_list/compact", post(handlers::compact_checked))
        .route("/shopping_list/events", get(handlers::shopping_list_events))
        .route("/pantry", get(handlers::get_pantry))
        .route("/pantry/add", post(handlers::add_pantry_item))
        .route("/pantry/rename", post(handlers::rename_pantry_section))
        .route(
            "/pantry/raw",
            get(handlers::get_raw_pantry).put(handlers::put_raw_pantry),
        )
        .route("/pantry/expiring", get(handlers::get_expiring))
        .route("/pantry/depleted", get(handlers::get_depleted))
        .route(
            "/pantry/{section}/{name}",
            axum::routing::delete(handlers::remove_pantry_item),
        )
        .route(
            "/pantry/{section}/{name}",
            axum::routing::put(handlers::update_pantry_item),
        )
        .route(
            "/aisles",
            get(handlers::get_aisles).post(handlers::create_aisles),
        )
        .route("/aisles/changes", post(handlers::change_aisles))
        .route(
            "/aisles/raw",
            get(handlers::get_raw_aisles).put(handlers::put_raw_aisles),
        )
        .route("/aisles/uncategorized", get(handlers::get_uncategorized))
        .route("/recipes", get(handlers::all_recipes))
        .route("/recipes/raw/{*path}", get(handlers::recipe_raw)) // More specific route must come first
        .route(
            "/recipes/{*path}",
            get(handlers::recipe)
                .put(handlers::recipe_save)
                .delete(handlers::recipe_delete),
        )
        .route(
            "/recipe_image/{*path}",
            get(handlers::recipe_image_get)
                .put(handlers::recipe_image_put)
                .delete(handlers::recipe_image_delete)
                // A phone photo is well past the 1 MiB every other route is
                // held to; this layer sits inside that one, so it wins.
                .layer(DefaultBodyLimit::max(title_image::MAX_UPLOAD_BYTES)),
        )
        .route("/recipe_rename/{*path}", post(handlers::recipe_rename))
        .route("/menus", get(handlers::list_menus))
        .route("/menus/{*path}", get(handlers::get_menu))
        .route("/plans/{*path}", post(handlers::plan_edit))
        .route("/search", get(handlers::search))
        .route("/stats", get(handlers::stats))
        .route("/reload", get(handlers::reload).post(handlers::reload))
        .route("/ws/lsp", get(lsp_bridge::lsp_websocket));

    #[cfg(feature = "sync")]
    let router = router
        .route("/sync/status", get(handlers::sync_status))
        .route("/sync/login", post(handlers::sync_login))
        .route("/sync/cancel_login", post(handlers::sync_cancel_login))
        .route("/sync/logout", post(handlers::sync_logout));

    Ok(router)
}

async fn serve_static(Path(path): Path<String>) -> impl axum::response::IntoResponse {
    let path = path.trim_start_matches('/');

    crate::web::StaticFiles::get(path)
        .map(|content| {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime.as_ref())
                .body(Body::from(content.data))
                .unwrap()
        })
        .unwrap_or_else(|| {
            Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Body::from("404 Not Found"))
                .unwrap()
        })
}

#[cfg(test)]
mod tests {
    use crate::args::{CliArgs, Command};
    use clap::{CommandFactory, Parser};

    #[test]
    fn cli_definition_is_valid() {
        CliArgs::command().debug_assert();
    }

    #[test]
    fn recipes_only_env_values() {
        for value in ["1", "true", "TRUE", "yes", " Yes "] {
            assert!(super::env_flag(value), "{value:?}");
        }
        for value in ["", "0", "false", "no", "off", "2"] {
            assert!(!super::env_flag(value), "{value:?}");
        }
    }

    /// `cook server` takes an optional recipe directory *and* subcommands,
    /// so check clap tells them apart.
    #[test]
    fn subcommands_and_recipe_directory_are_told_apart() {
        let parse = |args: &[&str]| match CliArgs::try_parse_from(args).unwrap().command {
            Command::Server(server) => server,
            _ => panic!("not the server command"),
        };

        let serve = parse(&["cook", "server", "./recipes"]);
        assert!(serve.command.is_none());
        assert_eq!(
            serve.base_path.as_deref().map(|p| p.as_str()),
            Some("./recipes")
        );

        assert!(matches!(
            parse(&["cook", "server", "user", "add", "alice"]).command,
            Some(super::ServerCommand::User(_))
        ));
        assert!(matches!(
            parse(&["cook", "server", "hash-password"]).command,
            Some(super::ServerCommand::HashPassword)
        ));
    }
}
