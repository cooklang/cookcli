//! Serves connections, and closes those that wait for nothing.
//!
//! `axum::serve` keeps every connection until the client closes it, also one
//! that never sends a request. Here a connection with no request in progress
//! has a deadline. A request in progress has none, however long its answer
//! takes: the shopping list's event stream stays open with the page.

use axum::{
    body::Body,
    extract::{ConnectInfo, Request},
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
    convert::Infallible,
    future::Future,
    net::SocketAddr,
    pin::{pin, Pin},
    sync::{Arc, Mutex, MutexGuard},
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
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            request: Duration::from_secs(30),
            idle: Duration::from_secs(150),
            body: Duration::from_secs(30),
        }
    }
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

    loop {
        let (stream, peer) = tokio::select! {
            accepted = Listener::accept(&mut listener) => accepted,
            () = &mut shutdown => break,
        };
        let connection = serve_connection(stream, peer, service.clone(), limits, stopping.clone());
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
) where
    S: Service<Request, Response = Response, Error = Infallible> + Clone + Send + 'static,
    S::Future: Send,
{
    let activity = Arc::new(Activity::new());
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
}

struct ActivityState {
    /// Requests whose answer is not sent yet.
    in_progress: usize,
    /// Since when there are none.
    idle_since: Instant,
    served: bool,
}

impl Activity {
    fn new() -> Self {
        Self {
            state: Mutex::new(ActivityState {
                in_progress: 0,
                idle_since: Instant::now(),
                served: false,
            }),
            changed: Notify::new(),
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
