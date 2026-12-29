//! Opt-in sign-in for `cook server`.
//!
//! With no users file the server is open, as it always was. Once a users file
//! exists (see [`users`]), anyone can still browse, but every request that
//! changes something needs a signed-in user whose role allows it: the
//! shopping list and the pantry, recipes and the editor's language server, and
//! — for admins only — the cook.md sync binding.
//! [`middleware::middleware`] enforces that for every route in one place.
//!
//! Users are managed on the server only, with `cook server user …`; the
//! browser can do no more than sign in and out.

mod attempts;
pub mod cli;
pub mod handlers;
pub mod middleware;
pub mod revoked;
pub mod session;
pub mod users;
mod watcher;

use crate::web::viewer::Viewer;
use anyhow::{bail, Context as _, Result};
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
pub use attempts::Visitor;
use attempts::{Attempt, Attempts};
use axum::http::HeaderMap;
use camino::{Utf8Path, Utf8PathBuf};
use revoked::Revoked;
use session::{KeyFileError, SessionKey};
use std::sync::{Arc, OnceLock, RwLock};
use users::Users;

/// Longest password accepted, so a sign-in attempt cannot make the server
/// hash megabytes.
pub const MAX_PASSWORD_LEN: usize = 1024;

/// How many password checks may run at once. Each argon2 verification holds
/// about 19 MiB for a noticeable fraction of a second; unbounded, a burst of
/// sign-in attempts would exhaust memory rather than merely queue.
const CONCURRENT_VERIFICATIONS: usize = 2;

/// Sign-in state for a server that has a users file.
pub struct Auth {
    users_path: Utf8PathBuf,
    users: RwLock<Arc<Users>>,
    key: SessionKey,
    revoked: Revoked,
    verifications: Arc<tokio::sync::Semaphore>,
    attempts: Attempts,
}

/// How an attempt to sign in ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignIn {
    Correct,
    Wrong,
    /// Not looked at: too many failures before it. See [`attempts`].
    Refused {
        /// The first one refused, the only one worth logging.
        first: bool,
    },
}

impl Auth {
    fn new(users_path: Utf8PathBuf, users: Users, key: SessionKey, revoked: Revoked) -> Self {
        Self {
            users_path,
            users: RwLock::new(Arc::new(users)),
            key,
            revoked,
            verifications: Arc::new(tokio::sync::Semaphore::new(CONCURRENT_VERIFICATIONS)),
            attempts: Attempts::default(),
        }
    }

    /// The users file this server reads.
    pub fn users_path(&self) -> &Utf8Path {
        &self.users_path
    }

    /// The current list of users.
    pub fn users(&self) -> Arc<Users> {
        let users = self.users.read().unwrap_or_else(|e| e.into_inner());
        Arc::clone(&*users)
    }

    /// Swaps in a reloaded list. Cookies of removed users, and of users whose
    /// password changed, stop verifying from this point on.
    fn replace_users(&self, users: Users) {
        *self.users.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(users);
    }

    /// Who sent this request: a signed-in user if it carries a valid session
    /// cookie that was not signed out, a guest otherwise.
    ///
    /// The role comes from the current users file, not the cookie, so a
    /// changed role applies to the very next request.
    pub fn viewer(&self, headers: &HeaderMap) -> Viewer {
        let users = self.users();
        session::read_cookie(headers)
            .and_then(|value| {
                self.key
                    .verify(value, session::now(), |name| users.hash(name))
            })
            .filter(|session| !self.revoked.contains(session.id))
            .and_then(|session| Some((users.role(session.user)?, session.user)))
            .map_or_else(Viewer::guest, |(role, user)| Viewer::signed_in(user, role))
    }

    /// Ends the session this request's cookie stands for, so no copy of the
    /// cookie works again. Does nothing for a request without a valid one:
    /// only genuine sessions are recorded, which keeps the list short.
    pub async fn sign_out(self: &Arc<Self>, headers: &HeaderMap) {
        let Some(value) = session::read_cookie(headers).map(str::to_owned) else {
            return;
        };
        let auth = Arc::clone(self);
        // On the blocking pool: recording a sign-out writes a file.
        let signed_out = tokio::task::spawn_blocking(move || {
            let now = session::now();
            let users = auth.users();
            let session = auth.key.verify(&value, now, |name| users.hash(name))?;
            auth.revoked.insert(session.id, session.expiry, now);
            Some(session.user.to_string())
        })
        .await
        .ok()
        .flatten();
        if let Some(user) = signed_out {
            crate::server::activity::record_as(&user, "signed out");
        }
    }

    /// Whether `visitor` may sign in as `name` with `password`.
    pub async fn sign_in(&self, visitor: Visitor, name: &str, password: String) -> SignIn {
        let now = std::time::Instant::now();
        if let Attempt::Refused { first } = self.attempts.begin(visitor, name, now) {
            return SignIn::Refused { first };
        }
        if self.check_password(visitor, name, password).await {
            self.attempts.succeeded(visitor, name);
            SignIn::Correct
        } else {
            SignIn::Wrong
        }
    }

    /// Whether `password` is `name`'s password.
    ///
    /// An unknown name is checked against a stand-in hash, so a wrong
    /// username takes as long to refuse as a wrong password and the timing
    /// does not reveal who has an account.
    async fn check_password(&self, visitor: Visitor, name: &str, password: String) -> bool {
        if password.len() > MAX_PASSWORD_LEN {
            return false;
        }
        let hash = self.users().hash(name).map(str::to_owned);
        let turn = self.attempts.turn(visitor).await;
        let Ok(permit) = Arc::clone(&self.verifications).acquire_owned().await else {
            return false;
        };
        tokio::task::spawn_blocking(move || {
            // Held until the hash is done.
            let _permits = (turn, permit);
            match hash {
                Some(hash) => verify_password(&password, &hash),
                None => {
                    verify_password(&password, stand_in_hash());
                    false
                }
            }
        })
        .await
        .unwrap_or(false)
    }

    /// A session cookie value for `name`, or `None` if they no longer exist.
    pub fn issue_session(&self, name: &str) -> Option<String> {
        let users = self.users();
        let hash = users.hash(name)?;
        Some(
            self.key
                .sign(name, session::now() + session::SESSION_SECONDS, hash),
        )
    }
}

/// Hashes `password` for the users file, with argon2's default parameters
/// and a fresh random salt.
pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut argon2::password_hash::rand_core::OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| anyhow::anyhow!("could not hash the password: {e}"))
}

fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok()
    })
}

/// A hash no password matches in practice, made with the same default
/// parameters as the ones `cook server user add` writes.
fn stand_in_hash() -> &'static str {
    static HASH: OnceLock<String> = OnceLock::new();
    HASH.get_or_init(|| {
        let mut secret = [0u8; 32];
        argon2::password_hash::rand_core::RngCore::fill_bytes(
            &mut argon2::password_hash::rand_core::OsRng,
            &mut secret,
        );
        hash_password(&format!("{secret:?}")).unwrap_or_default()
    })
}

/// Sets up sign-in for a server rooted at `base_path`, or returns `None` when
/// there is no users file and the server stays open.
///
/// Anything wrong with a users file that does exist stops the server: an
/// administrator who asked for sign-in must not end up with an open server
/// because of a typo. The same goes for not being able to tell whether there
/// is one; see `users_file_exists`.
pub fn setup(users_file: Option<&Utf8Path>, base_path: &Utf8Path) -> Result<Option<Arc<Auth>>> {
    let location = users::locate(users_file)?;
    if !users_file_exists(&location.path)? {
        if location.explicit {
            bail!(
                "the users file {} does not exist. Create it with `cook server user add <name>`, \
                 or unset {} / --users-file to run without sign-in.",
                location.path,
                users::USERS_FILE_ENV
            );
        }
        return Ok(None);
    }

    // Absolute, so the watcher has a directory to watch, but not canonical:
    // on Windows that would print as `\\?\C:\…` in every message.
    let users_path = std::path::absolute(location.path.as_std_path())
        .ok()
        .and_then(|path| Utf8PathBuf::from_path_buf(path).ok())
        .with_context(|| format!("could not resolve {}", location.path))?;
    refuse_inside(base_path, &users_path, "The users file")?;
    let users = Users::load(&users_path)?;

    // Sign-outs are kept beside the key, so they are on disk exactly when
    // the cookies they revoke can outlive this process.
    let (key, revoked) = match session::secret_path() {
        Ok(path) => {
            refuse_inside(base_path, &path, "The session key")?;
            match SessionKey::load_or_create(&path) {
                Ok(key) => (
                    key,
                    Revoked::load(revoked::path_beside(&path), session::now())?,
                ),
                Err(KeyFileError::Malformed(message)) => bail!(message),
                Err(KeyFileError::Io(err)) => {
                    tracing::warn!(
                        "could not read or create the session key {path}: {err}. \
                         Using a temporary one: everyone will have to sign in again \
                         after a restart."
                    );
                    (SessionKey::random(), Revoked::in_memory())
                }
            }
        }
        Err(err) => {
            tracing::warn!("{err:#}. Using a temporary session key.");
            (SessionKey::random(), Revoked::in_memory())
        }
    };

    let auth = Arc::new(Auth::new(users_path, users, key, revoked));
    if let Err(err) = watcher::spawn(Arc::clone(&auth)) {
        tracing::warn!(
            "could not watch {} for changes ({err:#}); restart the server after editing it",
            auth.users_path
        );
    }
    Ok(Some(auth))
}

/// Whether there is a users file at `path`, or an error when that cannot be
/// told.
///
/// Not `Path::exists`, which answers "no" to every failure.
fn users_file_exists(path: &Utf8Path) -> Result<bool> {
    use std::io::ErrorKind;

    match path.metadata() {
        Ok(_) => return Ok(true),
        // `NotADirectory` is a plain file, or `/dev/null`, where a directory
        // should be. Nothing can be below it, so the file is just missing.
        Err(err) if matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
        Err(err) => {
            return Err(err).with_context(|| {
                format!(
                    "could not look for the users file {path}, so sign-in may be meant to be on. \
                     Let the user running the server into its directory, set {} to another \
                     directory, or pass --users-file for the users file.",
                    cookcli_core::CONFIG_DIR_ENV
                )
            })
        }
    }

    // A link to nothing, and on Windows a drive or network share out of
    // reach, are "not found" as well. The nearest entry that is there tells
    // them from a missing file: normally it is a directory.
    let absolute =
        std::path::absolute(path).with_context(|| format!("could not resolve {path}"))?;
    let nearest = absolute
        .ancestors()
        .find(|entry| entry.symlink_metadata().is_ok());
    match nearest {
        Some(entry) if entry.exists() => Ok(false),
        Some(link) => bail!(
            "could not look for the users file {path}: {} is a broken link. Repair it or \
             remove it.",
            link.display()
        ),
        None => bail!(
            "could not look for the users file {path}: the drive or network share it is on \
             cannot be reached. Connect it, or set {} to another directory.",
            cookcli_core::CONFIG_DIR_ENV
        ),
    }
}

/// Replaces the file at `path` with `contents`, creating its directory if
/// needed.
///
/// Written to a sibling and renamed into place, so a reader never sees half a
/// file. On Unix only the owner may read it.
pub fn write_private_file(path: &Utf8Path, contents: &str) -> Result<()> {
    use std::io::Write;

    let dir = path
        .parent()
        .filter(|dir| !dir.as_str().is_empty())
        .unwrap_or(Utf8Path::new("."));
    std::fs::create_dir_all(dir).with_context(|| format!("could not create {dir}"))?;

    let file_name = path.file_name().context("the path names no file")?;
    let staging = dir.join(format!(".{file_name}.{}.tmp", std::process::id()));

    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let result = options
        .open(&staging)
        .and_then(|mut file| {
            file.write_all(contents.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| {
            crate::server::fs_atomic::rename_replace(staging.as_std_path(), path.as_std_path())
        });
    if result.is_err() {
        let _ = std::fs::remove_file(&staging);
    }
    result.with_context(|| format!("could not write {path}"))
}

/// Refuses a file that `/api/static` would hand to anyone who asks.
///
/// That route serves everything under the recipe directory, dotfiles
/// included, so password hashes or the session key stored there would be
/// public, and the key would let anyone forge a sign-in.
fn refuse_inside(base_path: &Utf8Path, path: &Utf8Path, what: &str) -> Result<()> {
    let base = base_path
        .canonicalize_utf8()
        .unwrap_or_else(|_| base_path.to_path_buf());
    if crate::util::canonical_or_nearest(path).starts_with(&base) {
        bail!(
            "{what} {path} is inside the recipe directory {base_path}, which the server \
             publishes. Keep it elsewhere: set {} to another directory, or pass --users-file \
             for the users file.",
            cookcli_core::CONFIG_DIR_ENV
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_verify() {
        let hash = hash_password("correct horse").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("correct horse", &hash));
        assert!(!verify_password("wrong", &hash));
        assert!(!verify_password("correct horse", "not a hash"));
    }

    /// The broken cases are in `tests/server_auth_test.rs`.
    #[test]
    fn a_missing_users_file_is_not_an_error() {
        let root = tempfile::TempDir::new().unwrap();
        let dir = Utf8PathBuf::from_path_buf(root.path().join("config")).unwrap();
        let path = dir.join("users.toml");

        assert!(!users_file_exists(&path).unwrap(), "no directory either");
        std::fs::write(&dir, "").unwrap();
        assert!(!users_file_exists(&path).unwrap(), "a file, not a folder");
        std::fs::remove_file(&dir).unwrap();
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!users_file_exists(&path).unwrap());
        std::fs::write(&path, "[users]\n").unwrap();
        assert!(users_file_exists(&path).unwrap());
    }

    /// A relative path has no `/` among its own ancestors, which must not
    /// read as a drive that cannot be reached.
    #[test]
    fn a_missing_relative_users_file_is_not_an_error() {
        let path = Utf8Path::new("no-such-config-directory").join("users.toml");
        assert!(!users_file_exists(&path).unwrap());
    }

    #[test]
    fn a_sign_in_keeps_its_slot_until_the_hash_is_done() {
        use std::time::Duration;

        // One blocking thread, kept busy until `release` is dropped, so no
        // hash can finish before the test has looked.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .max_blocking_threads(1)
            .build()
            .unwrap();
        runtime.block_on(async {
            let (release, released) = std::sync::mpsc::channel::<()>();
            tokio::task::spawn_blocking(move || released.recv());

            let auth = Auth::new(
                "users.toml".into(),
                Users::default(),
                SessionKey::random(),
                Revoked::in_memory(),
            );
            for n in 0..CONCURRENT_VERIFICATIONS {
                let peer = std::net::SocketAddr::from(([192, 0, 2, n as u8], 1));
                let visitor = Visitor::new(peer, &HeaderMap::new(), false);
                let request = auth.check_password(visitor, "nobody", "made up".to_string());
                // Running out of time drops the request.
                assert!(tokio::time::timeout(Duration::from_millis(1), request)
                    .await
                    .is_err());
            }
            assert_eq!(auth.verifications.available_permits(), 0);

            // Every slot comes back once the hashes are done.
            drop(release);
            let all = auth
                .verifications
                .acquire_many(CONCURRENT_VERIFICATIONS as u32);
            assert!(tokio::time::timeout(Duration::from_secs(60), all)
                .await
                .is_ok_and(|permits| permits.is_ok()));
        });
    }

    #[test]
    fn refuses_files_inside_the_recipe_directory() {
        let dir = tempfile::TempDir::new().unwrap();
        let base = Utf8PathBuf::from_path_buf(dir.path().join("recipes")).unwrap();
        std::fs::create_dir_all(base.join(".cook-config")).unwrap();
        let outside = Utf8PathBuf::from_path_buf(dir.path().join("config")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();

        // Existing and not-yet-created files alike.
        assert!(refuse_inside(&base, &base.join(".cook-config").join("auth-secret"), "x").is_err());
        assert!(refuse_inside(&base, &base.join("new").join("users.toml"), "x").is_err());
        assert!(refuse_inside(&base, &outside.join("users.toml"), "x").is_ok());
    }
}
