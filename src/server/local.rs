//! Requests from the computer the server runs on.

use super::AppState;
use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{request::Parts, HeaderMap},
};
use std::{convert::Infallible, net::SocketAddr, sync::Arc};

/// Whether this request may see and change which cook.md account the server is
/// linked to.
///
/// With sign-in on that is up to the user's role, which the auth middleware
/// has checked by now. Without it everyone holds every role, so it takes a
/// request from this computer: the account linked decides where the recipes
/// are copied to.
pub struct MayLink(pub bool);

impl FromRequestParts<Arc<AppState>> for MayLink {
    type Rejection = Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Infallible> {
        let peer = parts.extensions.get::<ConnectInfo<SocketAddr>>();
        let local = !state.behind_proxy
            && peer.is_some_and(|ConnectInfo(peer)| is_local(*peer, &parts.headers));
        Ok(Self(state.auth.is_some() || local))
    }
}

/// Whether a request from `peer` was sent on this computer, and not passed on
/// by a reverse proxy running here.
fn is_local(peer: SocketAddr, headers: &HeaderMap) -> bool {
    const PASSED_ON: [&str; 6] = [
        "forwarded",
        "via",
        "x-forwarded-for",
        "x-forwarded-host",
        "x-forwarded-proto",
        "x-real-ip",
    ];
    peer.ip().to_canonical().is_loopback()
        && !PASSED_ON.iter().any(|name| headers.contains_key(*name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_direct_loopback_request_is_local() {
        let none = HeaderMap::new();
        let from = |address: &str| address.parse::<SocketAddr>().unwrap();
        for address in [
            "127.0.0.1:1",
            "127.8.0.1:1",
            "[::1]:1",
            "[::ffff:127.0.0.1]:1",
        ] {
            assert!(is_local(from(address), &none), "{address}");
        }
        for address in ["192.168.1.5:1", "[2001:db8::1]:1", "[::ffff:10.0.0.1]:1"] {
            assert!(!is_local(from(address), &none), "{address}");
        }
        for name in ["x-forwarded-for", "x-real-ip", "via", "forwarded"] {
            let mut headers = HeaderMap::new();
            headers.insert(name, "127.0.0.1".parse().unwrap());
            assert!(!is_local(from("127.0.0.1:1"), &headers), "{name}");
        }
    }
}
