//! Serves connections, and closes those that wait for nothing.
//!
//! `axum::serve` keeps every connection until the client closes it, also one
//! that never sends a request. Here a connection with no request in progress
//! has a deadline. A request in progress has none, however long its answer
//! takes: the shopping list's event stream stays open with the page.
//!
//! When there are more than the server has room for, nobody new is turned
//! away. The visitor holding the most loses a connection instead; see
//! [`Room`].

use super::auth::Visitor;
use axum::{
    body::Body,
    extract::{ConnectInfo, Request},
    http::HeaderMap,
    response::Response,
    serve::Listener,
};
use hyper::body::{Body as HttpBody, Bytes, Frame, Incoming, SizeHint};
use hyper_util::{
    rt::{TokioExecutor, TokioIo},
    server::conn::auto,
    service::TowerToHyperService,
};
use std::{
    collections::{BTreeMap, HashMap},
    convert::Infallible,
    future::Future,
    net::SocketAddr,
    pin::{pin, Pin},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex, MutexGuard,
    },
    task::{Context, Poll},
    time::Duration,
};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{mpsc, watch, Notify},
    time::Instant,
};
use tower::{Service, ServiceExt};
use tower_http::timeout::TimeoutBody;

/// How long a connection may wait.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// For its first request, and for what is left once it was asked to close.
    request: Duration,
    /// Between two requests. Longer than reverse proxies keep an unused
    /// connection (nginx 60 s, Traefik 90 s, Caddy 2 min), so that they close
    /// it first and never send a request into one just closed.
    idle: Duration,
    /// For the next piece of a request's body.
    body: Duration,
    /// Connections and answers in progress at once, all visitors together.
    room: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            request: Duration::from_secs(30),
            idle: Duration::from_secs(150),
            body: Duration::from_secs(30),
            room: room_for(raise_open_file_limit()),
        }
    }
}

/// Most connections and answers held at once, however many files may be open.
const MAX_ROOM: usize = 4096;

/// How much fits when `open_files` may be open: every connection is a file,
/// and an answer may be reading one. Half is left for everything else.
fn room_for(open_files: Option<u64>) -> usize {
    open_files
        .and_then(|limit| usize::try_from(limit / 2).ok())
        .map_or(MAX_ROOM, |half| half.clamp(16, MAX_ROOM))
}

/// Raises how many files this process may open as far as [`MAX_ROOM`] needs
/// and the system lets it, and returns the limit. The usual one, 256 on macOS
/// and 1024 on Linux, is meant for programs that hold few.
#[cfg(unix)]
fn raise_open_file_limit() -> Option<u64> {
    // Also the most macOS accepts.
    const ENOUGH: libc::rlim_t = 10_240;

    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `limit` is a valid `rlimit` for both calls to use.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } != 0 {
        return None;
    }
    let wanted = ENOUGH.min(limit.rlim_max);
    if limit.rlim_cur < wanted {
        let raised = libc::rlimit {
            rlim_cur: wanted,
            ..limit
        };
        // SAFETY: as above.
        if unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raised) } == 0 {
            limit = raised;
        }
    }
    // `rlim_t` is signed on FreeBSD and not 64 bits wide everywhere.
    #[allow(clippy::useless_conversion, clippy::unnecessary_fallible_conversions)]
    u64::try_from(limit.rlim_cur).ok()
}

#[cfg(not(unix))]
fn raise_open_file_limit() -> Option<u64> {
    None
}

/// Serves `service` on `listener` until `shutdown` resolves, then returns once
/// the connections still open are done.
///
/// Every request carries the address it came from as a [`ConnectInfo`].
pub async fn serve<S>(
    mut listener: TcpListener,
    service: S,
    limits: Limits,
    shutdown: impl Future<Output = ()>,
) where
    S: Service<Request, Response = Response, Error = Infallible> + Clone + Send + 'static,
    S::Future: Send,
{
    let (stop, stopping) = watch::channel(false);
    // Closed once every connection has dropped its sender.
    let (open, mut all_closed) = mpsc::channel::<()>(1);
    let mut shutdown = pin!(shutdown);
    let room = Arc::new(Room::new(limits.room));

    loop {
        let (stream, peer) = tokio::select! {
            accepted = Listener::accept(&mut listener) => accepted,
            () = &mut shutdown => break,
        };
        let connection = serve_connection(
            stream,
            peer,
            service.clone(),
            limits,
            stopping.clone(),
            Arc::clone(&room),
        );
        let open = open.clone();
        tokio::spawn(async move {
            connection.await;
            drop(open);
        });
    }

    drop(listener);
    let _ = stop.send(true);
    drop(open);
    let _ = all_closed.recv().await;
}

async fn serve_connection<S>(
    stream: TcpStream,
    peer: SocketAddr,
    service: S,
    limits: Limits,
    mut stopping: watch::Receiver<bool>,
    room: Arc<Room>,
) where
    S: Service<Request, Response = Response, Error = Infallible> + Clone + Send + 'static,
    S::Future: Send,
{
    let activity = Arc::new(Activity::new(Arc::clone(&room)));
    let _place = room.enter(peer, &activity);
    let counted = {
        let activity = Arc::clone(&activity);
        tower::service_fn(move |request: Request<Incoming>| {
            let in_progress = InProgress::start(&activity);
            let mut request = request.map(|body| Body::new(TimeoutBody::new(limits.body, body)));
            request.extensions_mut().insert(ConnectInfo(peer));
            let answer = service.clone().oneshot(request);
            async move {
                let answer = answer.await?;
                Ok::<_, Infallible>(answer.map(|body| CountedBody {
                    body,
                    _in_progress: in_progress,
                }))
            }
        })
    };

    let builder = auto::Builder::new(TokioExecutor::new());
    let mut connection = pin!(builder
        .serve_connection_with_upgrades(TokioIo::new(stream), TowerToHyperService::new(counted)));
    let mut closing = false;

    loop {
        let deadline = activity.deadline(limits, closing);
        tokio::select! {
            result = connection.as_mut() => {
                if let Err(error) = result {
                    tracing::trace!("connection from {peer} ended: {error:#}");
                }
                return;
            }
            _ = stopping.changed(), if !closing => {
                connection.as_mut().graceful_shutdown();
                closing = true;
                activity.restart_clock();
            }
            () = activity.evicted.notified() => {
                tracing::debug!("closed a connection from {peer} to make room");
                return;
            }
            // A request came in or was answered, which moves the deadline.
            () = activity.changed.notified() => {}
            () = until(deadline) => {
                if closing || !activity.has_served() {
                    return;
                }
                connection.as_mut().graceful_shutdown();
                closing = true;
                activity.restart_clock();
            }
        }
    }
}

/// Resolves at `deadline`, or never without one.
async fn until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

/// What a connection is doing.
struct Activity {
    state: Mutex<ActivityState>,
    changed: Notify,
    /// The connection has to go, see [`Room`].
    evicted: Notify,
    room: Arc<Room>,
}

struct ActivityState {
    /// Requests whose answer is not sent yet.
    in_progress: usize,
    /// Since when there are none.
    idle_since: Instant,
    served: bool,
}

impl Activity {
    fn new(room: Arc<Room>) -> Self {
        Self {
            state: Mutex::new(ActivityState {
                in_progress: 0,
                idle_since: Instant::now(),
                served: false,
            }),
            changed: Notify::new(),
            evicted: Notify::new(),
            room,
        }
    }

    fn state(&self) -> MutexGuard<'_, ActivityState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// When the connection has waited long enough; `None` during a request.
    fn deadline(&self, limits: Limits, closing: bool) -> Option<Instant> {
        let state = self.state();
        let wait = if state.served && !closing {
            limits.idle
        } else {
            limits.request
        };
        (state.in_progress == 0).then(|| state.idle_since + wait)
    }

    fn has_served(&self) -> bool {
        self.state().served
    }

    fn restart_clock(&self) {
        self.state().idle_since = Instant::now();
    }
}

/// One request, from its arrival to the end of its answer.
struct InProgress(Arc<Activity>);

impl InProgress {
    fn start(activity: &Arc<Activity>) -> Self {
        let mut state = activity.state();
        state.in_progress += 1;
        state.served = true;
        drop(state);
        activity.changed.notify_one();
        activity.room.take_place();
        Self(Arc::clone(activity))
    }
}

impl Drop for InProgress {
    fn drop(&mut self) {
        let mut state = self.0.state();
        state.in_progress -= 1;
        state.idle_since = Instant::now();
        drop(state);
        self.0.changed.notify_one();
        self.0.room.leave_place();
    }
}

/// The connections open, and how many the server has room for.
///
/// Each takes one place, and one more for every request in progress on it.
/// Over the limit, the visitor who takes the most places loses a connection:
/// one that is doing nothing if there is any, and the oldest of those.
/// Turning newcomers away would let whoever holds the most keep everyone else
/// out.
struct Room {
    limit: usize,
    /// Places taken, those of connections about to close included.
    taken: AtomicUsize,
    /// By age, without those about to close.
    connections: Mutex<BTreeMap<u64, (Visitor, Arc<Activity>)>>,
    next_id: AtomicUsize,
}

impl Room {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            taken: AtomicUsize::new(0),
            connections: Mutex::new(BTreeMap::new()),
            next_id: AtomicUsize::new(0),
        }
    }

    fn connections(&self) -> MutexGuard<'_, BTreeMap<u64, (Visitor, Arc<Activity>)>> {
        self.connections.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Adds a connection, until what this returns is dropped.
    fn enter(self: &Arc<Self>, peer: SocketAddr, activity: &Arc<Activity>) -> Place {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) as u64;
        let visitor = Visitor::new(peer, &HeaderMap::new(), false);
        self.connections()
            .insert(id, (visitor, Arc::clone(activity)));
        self.take_place();
        Place {
            room: Arc::clone(self),
            id,
        }
    }

    fn take_place(&self) {
        if self.taken.fetch_add(1, Ordering::Relaxed) >= self.limit {
            self.make_room();
        }
    }

    fn leave_place(&self) {
        self.taken.fetch_sub(1, Ordering::Relaxed);
    }

    fn make_room(&self) {
        let mut connections = self.connections();
        let mut places: HashMap<Visitor, usize> = HashMap::new();
        for (visitor, activity) in connections.values() {
            *places.entry(*visitor).or_default() += 1 + activity.state().in_progress;
        }
        while places.values().sum::<usize>() > self.limit {
            let Some(most) = places.iter().max_by_key(|(_, n)| **n).map(|(v, _)| *v) else {
                return;
            };
            let Some(id) = connections
                .iter()
                .filter(|(_, (visitor, _))| *visitor == most)
                .min_by_key(|(id, (_, activity))| (activity.state().in_progress > 0, **id))
                .map(|(id, _)| *id)
            else {
                return;
            };
            if let Some((_, activity)) = connections.remove(&id) {
                activity.evicted.notify_one();
                let freed = 1 + activity.state().in_progress;
                if let Some(n) = places.get_mut(&most) {
                    *n = n.saturating_sub(freed);
                }
            }
        }
    }
}

/// A connection's own place in the [`Room`].
struct Place {
    room: Arc<Room>,
    id: u64,
}

impl Drop for Place {
    fn drop(&mut self) {
        self.room.connections().remove(&self.id);
        self.room.leave_place();
    }
}

/// An answer's body, which keeps its request in progress until it is sent.
struct CountedBody {
    body: Body,
    _in_progress: InProgress,
}

impl HttpBody for CountedBody {
    type Data = Bytes;
    type Error = axum::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, axum::Error>>> {
        Pin::new(&mut self.body).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body.size_hint()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        routing::{get, post},
        Router,
    };
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::sync::oneshot;
    use tokio::time::timeout;

    const SHORT: Limits = Limits {
        request: Duration::from_millis(200),
        idle: Duration::from_millis(2_000),
        body: Duration::from_millis(200),
        room: 100,
    };

    /// A server with `limits`; dropping or firing the sender stops it.
    async fn start(
        limits: Limits,
    ) -> (SocketAddr, oneshot::Sender<()>, tokio::task::JoinHandle<()>) {
        let app = Router::new()
            .route("/", get(|| async { "hello" }))
            .route(
                "/echo",
                get(|ws: axum::extract::WebSocketUpgrade| async {
                    ws.on_upgrade(|mut socket| async move {
                        while let Some(Ok(message)) = socket.recv().await {
                            let _ = socket.send(message).await;
                        }
                    })
                }),
            )
            .route(
                "/length",
                post(|body: Bytes| async move { body.len().to_string() }),
            )
            .route(
                "/peer",
                get(|ConnectInfo(peer): ConnectInfo<SocketAddr>| async move { peer.to_string() }),
            )
            .route(
                "/slow",
                get(|| async {
                    let pieces = futures_util::stream::unfold(0, |n| async move {
                        tokio::time::sleep(Duration::from_millis(300)).await;
                        (n < 5).then(|| (Ok::<_, Infallible>(format!("piece{n} ")), n + 1))
                    });
                    Body::from_stream(pieces)
                }),
            );
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (stop, stopped) = oneshot::channel();
        let server = tokio::spawn(serve(listener, app, limits, async {
            let _ = stopped.await;
        }));
        (address, stop, server)
    }

    /// Everything the server sends until it closes the connection.
    async fn read_to_close(stream: &mut TcpStream) -> String {
        let mut answer = Vec::new();
        let read = timeout(Duration::from_secs(10), stream.read_to_end(&mut answer));
        // A reset is a close too.
        let _ = read.await.expect("the server closes the connection");
        String::from_utf8_lossy(&answer).into_owned()
    }

    async fn read_until(stream: &mut TcpStream, end: &str) -> String {
        let mut answer = String::new();
        while !answer.contains(end) {
            let mut piece = [0; 1024];
            let read = timeout(Duration::from_secs(10), stream.read(&mut piece));
            let n = read.await.expect("an answer").unwrap();
            assert_ne!(n, 0, "closed after {answer:?}");
            answer.push_str(&String::from_utf8_lossy(&piece[..n]));
        }
        answer
    }

    const GET: &[u8] = b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n";

    #[tokio::test]
    async fn a_connection_without_a_whole_request_is_closed() {
        let (address, _stop, _server) = start(SHORT).await;
        for sent in [
            &b""[..],
            b"G",
            b"PRI * HT",
            b"PRI * HTTP/2.0\r\n\r\nSM",
            b"GET / HTTP/1.1\r\nHost: loc",
        ] {
            let mut stream = TcpStream::connect(address).await.unwrap();
            stream.write_all(sent).await.unwrap();
            let answer = read_to_close(&mut stream).await;
            assert!(!answer.contains("hello"), "{answer}");
        }
    }

    #[tokio::test]
    async fn a_slow_trickle_does_not_move_the_deadline() {
        let (address, _stop, _server) = start(SHORT).await;
        let mut stream = TcpStream::connect(address).await.unwrap();
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(5) {
            if stream.write_all(b"G").await.is_err() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("still open");
    }

    #[tokio::test]
    async fn an_idle_connection_is_reused_then_closed() {
        let (address, _stop, _server) = start(SHORT).await;
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream.write_all(GET).await.unwrap();
        read_until(&mut stream, "hello").await;
        // Past the first request's limit, within the idle one.
        tokio::time::sleep(Duration::from_millis(500)).await;
        stream.write_all(GET).await.unwrap();
        read_until(&mut stream, "hello").await;
        assert_eq!(read_to_close(&mut stream).await, "");
    }

    #[tokio::test]
    async fn half_a_second_request_is_closed_too() {
        let (address, _stop, _server) = start(SHORT).await;
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream.write_all(GET).await.unwrap();
        read_until(&mut stream, "hello").await;
        stream.write_all(b"GET / HTTP/1.1\r\nHo").await.unwrap();
        read_to_close(&mut stream).await;
    }

    #[tokio::test]
    async fn an_answer_may_take_longer_than_every_limit() {
        let (address, _stop, _server) = start(SHORT).await;
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream
            .write_all(b"GET /slow HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .await
            .unwrap();
        read_until(&mut stream, "piece4").await;
    }

    /// A websocket has left HTTP behind, and its limits.
    #[tokio::test]
    async fn a_websocket_may_be_quiet_for_longer_than_every_limit() {
        use futures_util::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::Message;

        let (address, _stop, _server) = start(Limits {
            idle: Duration::from_millis(300),
            ..SHORT
        })
        .await;
        let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/echo"))
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(1_500)).await;
        socket.send(Message::text("still here")).await.unwrap();
        let answer = timeout(Duration::from_secs(5), socket.next()).await;
        assert_eq!(
            answer.expect("an answer").unwrap().unwrap(),
            Message::text("still here")
        );
    }

    #[tokio::test]
    async fn a_body_that_stops_coming_ends_the_request() {
        let (address, _stop, _server) = start(SHORT).await;
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream
            .write_all(b"POST /length HTTP/1.1\r\nHost: localhost\r\nContent-Length: 10\r\n\r\nabc")
            .await
            .unwrap();
        let answer = read_to_close(&mut stream).await;
        assert!(answer.starts_with("HTTP/1.1 4"), "{answer}");
    }

    #[tokio::test]
    async fn requests_carry_the_address_they_came_from() {
        let (address, _stop, _server) = start(SHORT).await;
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream
            .write_all(b"GET /peer HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let own = stream.local_addr().unwrap().to_string();
        let answer = read_to_close(&mut stream).await;
        assert!(answer.ends_with(&own), "{answer} from {own}");
    }

    /// Connections as [`Room`] sees them, from `10.0.0.<visitor>`.
    fn enter(room: &Arc<Room>, visitor: u8) -> (Arc<Activity>, Place) {
        let activity = Arc::new(Activity::new(Arc::clone(room)));
        let place = room.enter(SocketAddr::from(([10, 0, 0, visitor], 1)), &activity);
        (activity, place)
    }

    #[tokio::test]
    async fn the_busiest_visitor_makes_room() {
        let evicted = |activity: &Arc<Activity>| {
            let activity = Arc::clone(activity);
            async move {
                timeout(Duration::from_millis(10), activity.evicted.notified())
                    .await
                    .is_ok()
            }
        };
        let room = Arc::new(Room::new(5));
        let quiet = enter(&room, 1);
        let busy: Vec<_> = (0..3).map(|_| enter(&room, 2)).collect();
        // The oldest of the busy visitor's has a request, so the next goes.
        let request = InProgress::start(&busy[0].0);
        assert!(!evicted(&busy[1].0).await, "five places are taken");

        let newcomer = enter(&room, 3);
        assert!(evicted(&busy[1].0).await);
        for (activity, _) in [&quiet, &busy[0], &busy[2], &newcomer] {
            assert!(!evicted(activity).await);
        }

        // An answer takes a place too.
        drop(busy);
        drop(request);
        let requests: Vec<_> = (0..4).map(|_| InProgress::start(&newcomer.0)).collect();
        assert!(evicted(&newcomer.0).await);
        assert!(!evicted(&quiet.0).await);
        drop((requests, newcomer, quiet));
        assert_eq!(room.taken.load(Ordering::Relaxed), 0);
        assert!(room.connections().is_empty());
    }

    #[tokio::test]
    async fn a_full_server_still_answers() {
        let (address, _stop, _server) = start(Limits {
            room: 20,
            ..Limits::default()
        })
        .await;
        let mut held = Vec::new();
        for _ in 0..60 {
            held.push(TcpStream::connect(address).await.unwrap());
        }
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream.write_all(GET).await.unwrap();
        read_until(&mut stream, "hello").await;
        assert_eq!(read_to_close(&mut held[0]).await, "");
    }

    #[test]
    fn room_follows_the_open_file_limit() {
        assert_eq!(room_for(None), MAX_ROOM);
        assert_eq!(room_for(Some(256)), 128);
        assert_eq!(room_for(Some(8)), 16);
        assert_eq!(room_for(Some(u64::MAX)), MAX_ROOM);
        if cfg!(unix) {
            assert!(raise_open_file_limit().is_some());
        }
    }

    #[tokio::test]
    async fn stopping_finishes_the_answer_in_progress() {
        let (address, stop, server) = start(Limits::default()).await;
        let _unused = TcpStream::connect(address).await.unwrap();
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream
            .write_all(b"GET /slow HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .await
            .unwrap();
        read_until(&mut stream, "piece0").await;
        stop.send(()).unwrap();
        assert!(read_to_close(&mut stream).await.contains("piece4"));
        timeout(Duration::from_secs(5), server)
            .await
            .expect("the server stops")
            .unwrap();
        assert!(TcpStream::connect(address).await.is_err());
    }
}
