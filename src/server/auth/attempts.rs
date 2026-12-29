//! Failed sign-ins, counted per visitor and username.
//!
//! After [`MAX_FAILURES`] the same visitor waits before trying that username
//! again. Nobody else does: counting by username alone would let anyone keep
//! its owner out.

use axum::http::HeaderMap;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Failures allowed before a visitor has to wait.
pub const MAX_FAILURES: u32 = 10;

/// How long failures count, from the first one. The sign-in page names it
/// (`sign-in-wait`).
pub const WINDOW: Duration = Duration::from_secs(15 * 60);

/// Usernames one visitor may fail with in that time.
const MAX_NAMES: usize = 100;

/// Visitors remembered at once.
const MAX_VISITORS: usize = 2_000;

/// Characters of a username that are told apart.
const MAX_NAME_CHARS: usize = 64;

/// Where a sign-in comes from: an IPv4 address, or an IPv6 network, since a
/// single household gets a whole /64 to pick addresses from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Visitor(IpAddr);

impl Visitor {
    /// The visitor behind a request from `peer`.
    ///
    /// With `behind_proxy`, `peer` is the reverse proxy and the visitor is the
    /// last address in `X-Forwarded-For`, the one the proxy added. Without it
    /// the header is ignored, as any client can send one.
    pub fn new(peer: SocketAddr, headers: &HeaderMap, behind_proxy: bool) -> Self {
        let forwarded = behind_proxy.then(|| forwarded_for(headers)).flatten();
        Self(match forwarded.unwrap_or(peer.ip()).to_canonical() {
            IpAddr::V6(ip) => {
                let network = u128::from(ip) & !u128::from(u64::MAX);
                IpAddr::V6(Ipv6Addr::from(network))
            }
            v4 => v4,
        })
    }
}

fn forwarded_for(headers: &HeaderMap) -> Option<IpAddr> {
    let last = headers.get_all("x-forwarded-for").iter().next_back()?;
    let last = last.to_str().ok()?.rsplit(',').next()?.trim();
    // Some proxies add the port.
    last.parse()
        .ok()
        .or_else(|| last.parse::<SocketAddr>().ok().map(|addr| addr.ip()))
}

/// What became of an attempt before its password was looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attempt {
    Allowed,
    /// `first`: none was refused before it for the same visitor and username.
    Refused {
        first: bool,
    },
}

struct Failures {
    count: u32,
    since: Instant,
}

/// One visitor's failures, by username.
struct Record {
    names: HashMap<String, Failures>,
    /// Refused for trying too many usernames.
    too_many_names: bool,
    /// When the last attempt was allowed.
    last: Instant,
}

/// The failures of a running server; a restart forgets them.
#[derive(Default)]
pub struct Attempts {
    failures: Mutex<HashMap<Visitor, Record>>,
    /// One password check at a time per visitor, so that someone sending many
    /// waits for their own and not everybody else.
    turns: Mutex<HashMap<Visitor, Arc<Semaphore>>>,
}

impl Attempts {
    /// Counts an attempt, or refuses it after too many. Counted before the
    /// password is checked, so attempts sent together count too; one that
    /// succeeds is taken back with [`Self::succeeded`].
    ///
    /// Within the window nothing a visitor sends makes room for more: past
    /// [`MAX_NAMES`] a new username is refused rather than an old one
    /// forgotten.
    pub fn begin(&self, visitor: Visitor, name: &str, now: Instant) -> Attempt {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let current = |since: Instant| now.duration_since(since) < WINDOW;

        if failures.len() >= MAX_VISITORS && !failures.contains_key(&visitor) {
            failures.retain(|_, record| current(record.last));
            if failures.len() >= MAX_VISITORS {
                let oldest = failures
                    .iter()
                    .min_by_key(|(_, record)| record.last)
                    .map(|(visitor, _)| *visitor);
                if let Some(oldest) = oldest {
                    failures.remove(&oldest);
                }
            }
        }

        let record = failures.entry(visitor).or_insert_with(|| Record {
            names: HashMap::new(),
            too_many_names: false,
            last: now,
        });
        let key = key(name);
        if !record.names.contains_key(&key) && record.names.len() >= MAX_NAMES {
            record.names.retain(|_, failures| current(failures.since));
            if record.names.len() >= MAX_NAMES {
                let first = !std::mem::replace(&mut record.too_many_names, true);
                return Attempt::Refused { first };
            }
            record.too_many_names = false;
        }
        let failures = record.names.entry(key).or_insert(Failures {
            count: 0,
            since: now,
        });
        if !current(failures.since) {
            *failures = Failures {
                count: 0,
                since: now,
            };
        }
        // One past the limit once an attempt was refused.
        if failures.count >= MAX_FAILURES {
            let first = failures.count == MAX_FAILURES;
            failures.count = MAX_FAILURES + 1;
            return Attempt::Refused { first };
        }
        failures.count += 1;
        record.last = now;
        Attempt::Allowed
    }

    /// Forgets `visitor`'s failures for `name`, who has signed in.
    pub fn succeeded(&self, visitor: Visitor, name: &str) {
        let mut failures = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(record) = failures.get_mut(&visitor) {
            record.names.remove(&key(name));
        }
    }

    /// Waits until no other password check of `visitor` runs. The next one
    /// starts once the permit is dropped.
    pub async fn turn(&self, visitor: Visitor) -> Option<OwnedSemaphorePermit> {
        let turn = {
            let mut turns = self.turns.lock().unwrap_or_else(|e| e.into_inner());
            // Those nobody holds or waits for.
            turns.retain(|_, turn| Arc::strong_count(turn) > 1);
            let turn = turns
                .entry(visitor)
                .or_insert_with(|| Arc::new(Semaphore::new(1)));
            Arc::clone(turn)
        };
        turn.acquire_owned().await.ok()
    }
}

fn key(name: &str) -> String {
    name.chars().take(MAX_NAME_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from(peer: &str, forwarded: &[&'static str], behind_proxy: bool) -> Visitor {
        let mut headers = HeaderMap::new();
        for value in forwarded {
            headers.append("x-forwarded-for", value.parse().unwrap());
        }
        Visitor::new(
            SocketAddr::new(peer.parse().unwrap(), 1),
            &headers,
            behind_proxy,
        )
    }

    fn visitor(address: &str) -> Visitor {
        from(address, &[], false)
    }

    #[test]
    fn a_forwarded_address_counts_only_behind_a_proxy() {
        assert_eq!(from("10.0.0.1", &["7.7.7.7"], false), visitor("10.0.0.1"));
        assert_eq!(from("10.0.0.1", &["7.7.7.7"], true), visitor("7.7.7.7"));
        // Only the last address is the proxy's own word.
        for header in [&["1.1.1.1, 7.7.7.7"][..], &["1.1.1.1", "7.7.7.7"]] {
            assert_eq!(from("10.0.0.1", header, true), visitor("7.7.7.7"));
        }
        assert_eq!(from("10.0.0.1", &["7.7.7.7:80"], true), visitor("7.7.7.7"));
        for header in [&[][..], &["unknown"], &["7.7.7.7, "]] {
            assert_eq!(from("10.0.0.1", header, true), visitor("10.0.0.1"));
        }
    }

    #[test]
    fn one_network_is_one_visitor() {
        assert_eq!(visitor("2001:db8:1:2::1"), visitor("2001:db8:1:2:ff::9"));
        assert_ne!(visitor("2001:db8:1:2::1"), visitor("2001:db8:1:3::1"));
        assert_ne!(visitor("192.168.0.1"), visitor("192.168.0.2"));
        assert_eq!(visitor("::ffff:192.168.0.1"), visitor("192.168.0.1"));
    }

    const ALLOWED: Attempt = Attempt::Allowed;
    const REFUSED: Attempt = Attempt::Refused { first: false };
    const REFUSED_FIRST: Attempt = Attempt::Refused { first: true };

    #[test]
    fn only_the_failing_visitor_waits_and_only_for_that_name() {
        let attempts = Attempts::default();
        let (here, there) = (visitor("192.0.2.1"), visitor("192.0.2.2"));
        let start = Instant::now();
        for _ in 0..MAX_FAILURES {
            assert_eq!(attempts.begin(here, "alice", start), ALLOWED);
        }
        assert_eq!(attempts.begin(here, "alice", start), REFUSED_FIRST);
        assert_eq!(attempts.begin(here, "alice", start), REFUSED);
        assert_eq!(attempts.begin(here, "bob", start), ALLOWED);
        assert_eq!(attempts.begin(there, "alice", start), ALLOWED);

        let almost = start + WINDOW - Duration::from_secs(1);
        assert_eq!(attempts.begin(here, "alice", almost), REFUSED);
        for _ in 0..MAX_FAILURES {
            assert_eq!(attempts.begin(here, "alice", start + WINDOW), ALLOWED);
        }
        assert_eq!(attempts.begin(here, "alice", start + WINDOW), REFUSED_FIRST);
    }

    /// Trying many other names does not bring the first one back.
    #[test]
    fn a_visitor_cannot_push_out_their_own_failures() {
        for failures in [MAX_FAILURES, MAX_FAILURES - 1] {
            let attempts = Attempts::default();
            let here = visitor("192.0.2.1");
            let now = Instant::now();
            for _ in 0..failures {
                attempts.begin(here, "alice", now);
            }
            let later = now + Duration::from_secs(1);
            let allowed = (0..20_000)
                .filter(|n| attempts.begin(here, &n.to_string(), later) == ALLOWED)
                .count();
            assert_eq!(allowed, MAX_NAMES - 1);
            let left = (0..20)
                .filter(|_| attempts.begin(here, "alice", later) == ALLOWED)
                .count();
            assert_eq!(left as u32, MAX_FAILURES - failures);
            // It passes like any other failure.
            assert_eq!(attempts.begin(here, "new", later + WINDOW), ALLOWED);
        }
    }

    #[test]
    fn signing_in_forgets_the_failures() {
        let attempts = Attempts::default();
        let here = visitor("192.0.2.1");
        let now = Instant::now();
        for _ in 0..3 {
            for _ in 0..MAX_FAILURES {
                assert_eq!(attempts.begin(here, "alice", now), ALLOWED);
            }
            attempts.succeeded(here, "alice");
        }
    }

    #[test]
    fn the_table_stays_small() {
        let attempts = Attempts::default();
        let now = Instant::now();
        for n in 0..MAX_VISITORS as u32 + 5 {
            let peer = SocketAddr::from((n.to_be_bytes(), 1));
            let visitor = Visitor::new(peer, &HeaderMap::new(), false);
            assert_eq!(attempts.begin(visitor, &"é".repeat(1_000), now), ALLOWED);
        }
        let failures = attempts.failures.lock().unwrap();
        assert_eq!(failures.len(), MAX_VISITORS);
        let names = failures.values().flat_map(|record| record.names.keys());
        assert!(names
            .into_iter()
            .all(|name| name.len() <= 2 * MAX_NAME_CHARS));
    }

    #[tokio::test]
    async fn a_visitor_waits_for_their_own_turn_only() {
        let attempts = Attempts::default();
        let (here, there) = (visitor("192.0.2.1"), visitor("192.0.2.2"));
        let first = attempts.turn(here).await;
        assert!(first.is_some());
        let second = tokio::time::timeout(Duration::from_millis(20), attempts.turn(here)).await;
        assert!(second.is_err(), "the first turn is not over");
        assert!(attempts.turn(there).await.is_some());
        drop(first);
        assert!(attempts.turn(here).await.is_some());
        assert_eq!(attempts.turns.lock().unwrap().len(), 1);
    }
}
