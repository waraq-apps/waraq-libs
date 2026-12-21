//! Sending a request and reading the answer as it arrives, behind a small trait so tests (and CI) use a mock
//! and never a real provider.

use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use crate::provider::{
    Failure, FailureKind, HttpRequest, Item, ModelInfo, Provider, Route, StreamParser, chat_request, failure_from_status, models_request, parse_models,
};
use crate::provider::Message;

/// The answer's first line: status and any `Retry-After`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Head {
    pub status: u16,
    pub retry_after: Option<u64>,
}

/// The connection could not be made or broke.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetError(pub String);

pub trait Transport: Send + Sync {
    /// Sends the request. `on_head` is called once with the status; `on_chunk` with each piece of the body as it
    /// arrives, and returns `false` to stop reading.
    fn send(&self, req: &HttpRequest, on_head: &mut dyn FnMut(Head), on_chunk: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), NetError>;
}

/// A failed connection as a [`Failure`].
fn net_failure(e: NetError) -> Failure {
    Failure::new(FailureKind::Network, &e.0)
}

/// How much of an error body is kept: enough for the provider's message.
const ERROR_BODY_LIMIT: usize = 64 * 1024;

/// One chat request: who, where, which model and what to say.
pub struct Ask<'a> {
    pub provider: Provider,
    pub route: &'a Route,
    pub model: &'a str,
    pub system: &'a str,
    pub messages: &'a [Message],
}

/// Runs one chat request and reports each step to `emit`. Returns when the answer is complete, failed or
/// `cancel` was set (then nothing more is emitted).
pub fn stream_chat(transport: &dyn Transport, ask: &Ask<'_>, cancel: &AtomicBool, emit: &mut dyn FnMut(Item)) {
    let provider = ask.provider;
    let req = chat_request(provider, ask.route, ask.model, ask.system, ask.messages);
    let head: Cell<Option<Head>> = Cell::new(None);
    let mut parser = StreamParser::new(provider);
    let mut error_body: Vec<u8> = Vec::new();
    let mut stopped = false;
    let result = transport.send(
        &req,
        &mut |h| head.set(Some(h)),
        &mut |chunk| {
            if cancel.load(Ordering::Relaxed) {
                stopped = true;
                return false;
            }
            match head.get() {
                Some(h) if (200..300).contains(&h.status) => {
                    for item in parser.feed(chunk) {
                        emit(item);
                    }
                }
                _ => {
                    if error_body.len() < ERROR_BODY_LIMIT {
                        error_body.extend_from_slice(chunk);
                    }
                }
            }
            true
        },
    );
    if stopped || cancel.load(Ordering::Relaxed) {
        return;
    }
    match (result, head.get()) {
        (Err(_), _) if parser.is_done() => {}
        (Err(e), _) => {
            // A break after text arrived is an interruption the panel can show with the text so far.
            for item in parser.finish() {
                if matches!(item, Item::Failed(_)) {
                    emit(Item::Failed(net_failure(e.clone())));
                    return;
                }
                emit(item);
            }
            emit(Item::Failed(net_failure(e)));
        }
        (Ok(()), Some(h)) if (200..300).contains(&h.status) => {
            for item in parser.finish() {
                emit(item);
            }
        }
        (Ok(()), Some(h)) => emit(Item::Failed(failure_from_status(h.status, &error_body, h.retry_after))),
        (Ok(()), None) => emit(Item::Failed(Failure::new(FailureKind::Network, "no answer"))),
    }
}

/// Reads the provider's model list.
pub fn fetch_models(transport: &dyn Transport, provider: Provider, route: &Route) -> Result<Vec<ModelInfo>, Failure> {
    let req = models_request(provider, route);
    let head: Cell<Option<Head>> = Cell::new(None);
    let mut body: Vec<u8> = Vec::new();
    transport
        .send(
            &req,
            &mut |h| head.set(Some(h)),
            &mut |chunk| {
                if body.len() < 4 * 1024 * 1024 {
                    body.extend_from_slice(chunk);
                }
                true
            },
        )
        .map_err(net_failure)?;
    match head.get() {
        Some(h) if (200..300).contains(&h.status) => parse_models(provider, &body),
        Some(h) => Err(failure_from_status(h.status, &body, h.retry_after)),
        None => Err(Failure::new(FailureKind::Network, "no answer")),
    }
}

/// A chat request running on its own thread. The panel polls it each frame and cancels it when asked.
pub struct Job {
    rx: Receiver<Item>,
    cancel: Arc<AtomicBool>,
}

impl Job {
    /// `wake` is called after items arrive so the window can repaint.
    pub fn spawn(
        transport: Arc<dyn Transport>,
        provider: Provider,
        route: Route,
        model: String,
        system: String,
        messages: Vec<Message>,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Job {
        let (tx, rx) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        thread::spawn(move || {
            let mut emit = |item: Item| {
                let _ = tx.send(item);
                wake();
            };
            let ask = Ask { provider, route: &route, model: &model, system: &system, messages: &messages };
            stream_chat(transport.as_ref(), &ask, &flag, &mut emit);
        });
        Job { rx, cancel }
    }

    /// Everything that arrived since the last call.
    pub fn poll(&self) -> Vec<Item> {
        self.rx.try_iter().collect()
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// A model-list request on its own thread.
pub struct ModelsJob {
    rx: Receiver<Result<Vec<ModelInfo>, Failure>>,
}

impl ModelsJob {
    pub fn spawn(transport: Arc<dyn Transport>, provider: Provider, route: Route, wake: Arc<dyn Fn() + Send + Sync>) -> ModelsJob {
        let (tx, rx) = channel();
        thread::spawn(move || {
            let _ = tx.send(fetch_models(transport.as_ref(), provider, &route));
            wake();
        });
        ModelsJob { rx }
    }

    pub fn poll(&self) -> Option<Result<Vec<ModelInfo>, Failure>> {
        self.rx.try_recv().ok()
    }
}

/// The real transport: HTTPS through `ureq`.
#[cfg(feature = "net")]
pub struct UreqTransport {
    agent: ureq::Agent,
}

#[cfg(feature = "net")]
impl Default for UreqTransport {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "net")]
impl UreqTransport {
    pub fn new() -> UreqTransport {
        use std::time::Duration;
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(180)))
            .timeout_recv_body(Some(Duration::from_secs(900)))
            .build();
        UreqTransport { agent: ureq::Agent::new_with_config(config) }
    }
}

#[cfg(feature = "net")]
impl Transport for UreqTransport {
    fn send(&self, req: &HttpRequest, on_head: &mut dyn FnMut(Head), on_chunk: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), NetError> {
        use std::io::Read;

        use crate::provider::Method;

        let mut response = match req.method {
            Method::Get => {
                let mut r = self.agent.get(&req.url);
                for (k, v) in &req.headers {
                    r = r.header(k, v);
                }
                r.call().map_err(|e| NetError(e.to_string()))?
            }
            Method::Post => {
                let mut r = self.agent.post(&req.url);
                for (k, v) in &req.headers {
                    r = r.header(k, v);
                }
                r.send(req.body.as_slice()).map_err(|e| NetError(e.to_string()))?
            }
        };
        let retry_after = response.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|s| s.trim().parse::<u64>().ok());
        on_head(Head { status: response.status().as_u16(), retry_after });
        let mut reader = response.body_mut().as_reader();
        let mut buf = [0u8; 8192];
        loop {
            let n = reader.read(&mut buf).map_err(|e| NetError(e.to_string()))?;
            if n == 0 || !on_chunk(&buf[..n]) {
                return Ok(());
            }
        }
    }
}

/// A scripted transport for tests: replies with fixed pieces, records what it was asked.
#[cfg(test)]
pub(crate) mod mock {
    use std::sync::Mutex;

    use super::*;

    pub struct Mock {
        pub status: u16,
        pub pieces: Vec<Vec<u8>>,
        pub fail_after: Option<NetError>,
        pub seen: Mutex<Vec<HttpRequest>>,
    }

    impl Mock {
        pub fn ok(pieces: &[&str]) -> Mock {
            Mock { status: 200, pieces: pieces.iter().map(|p| p.as_bytes().to_vec()).collect(), fail_after: None, seen: Mutex::new(Vec::new()) }
        }
    }

    impl Transport for Mock {
        fn send(&self, req: &HttpRequest, on_head: &mut dyn FnMut(Head), on_chunk: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), NetError> {
            self.seen.lock().unwrap().push(req.clone());
            on_head(Head { status: self.status, retry_after: None });
            for p in &self.pieces {
                if !on_chunk(p) {
                    return Ok(());
                }
            }
            match &self.fail_after {
                Some(e) => Err(e.clone()),
                None => Ok(()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::mock::Mock;
    use super::*;
    use crate::provider::Key;

    fn route(p: Provider) -> Route {
        Route::direct(p, Key::new("k-1").unwrap())
    }

    fn run(t: &Mock, p: Provider) -> Vec<Item> {
        let mut out = Vec::new();
        let cancel = AtomicBool::new(false);
        let r = route(p);
        let msgs = [Message::user("hi")];
        stream_chat(t, &Ask { provider: p, route: &r, model: "m", system: "sys", messages: &msgs }, &cancel, &mut |i| out.push(i));
        out
    }

    #[test]
    fn a_good_stream_ends_with_done() {
        let t = Mock::ok(&["data: {\"type\":\"response.output_text.delta\",\"delta\":\"A\"}\n\n", "data: {\"type\":\"response.completed\"}\n\n"]);
        let out = run(&t, Provider::ChatGpt);
        assert_eq!(out, vec![Item::Text("A".into()), Item::Done { truncated: false }]);
        assert_eq!(t.seen.lock().unwrap().len(), 1);
    }

    #[test]
    fn an_error_status_becomes_one_failure_with_the_providers_message() {
        let mut t = Mock::ok(&["{\"error\":{\"message\":\"bad key\"}}"]);
        t.status = 401;
        let out = run(&t, Provider::ChatGpt);
        assert!(matches!(&out[..], [Item::Failed(f)] if f.kind == FailureKind::Key && f.message == "bad key" && f.status == Some(401)));
    }

    #[test]
    fn a_connection_that_breaks_keeps_the_text_and_reports_the_network() {
        let mut t = Mock::ok(&["data: {\"type\":\"response.output_text.delta\",\"delta\":\"A\"}\n\n"]);
        t.fail_after = Some(NetError("reset".into()));
        let out = run(&t, Provider::ChatGpt);
        assert_eq!(out[0], Item::Text("A".into()));
        assert!(matches!(&out[1], Item::Failed(f) if f.kind == FailureKind::Network));
    }

    #[test]
    fn cancel_stops_reading_and_says_nothing_more() {
        let t = Mock::ok(&["data: {\"type\":\"response.output_text.delta\",\"delta\":\"A\"}\n\n", "data: {\"type\":\"response.completed\"}\n\n"]);
        let cancel = AtomicBool::new(true);
        let mut out = Vec::new();
        let r = route(Provider::ChatGpt);
        stream_chat(&t, &Ask { provider: Provider::ChatGpt, route: &r, model: "m", system: "s", messages: &[] }, &cancel, &mut |i| out.push(i));
        assert!(out.is_empty());
    }

    #[test]
    fn model_lists_come_back_through_the_same_door() {
        let t = Mock::ok(&["{\"data\":[{\"id\":\"gpt-6.3-astra\",\"created\":1,\"shutdown_date\":null}]}"]);
        let m = fetch_models(&t, Provider::ChatGpt, &route(Provider::ChatGpt)).unwrap();
        assert_eq!(m[0].id, "gpt-6.3-astra");
        let mut bad = Mock::ok(&["{}"]);
        bad.status = 403;
        assert_eq!(fetch_models(&bad, Provider::ChatGpt, &route(Provider::ChatGpt)).unwrap_err().kind, FailureKind::Key);
    }

    #[test]
    fn a_job_delivers_items_to_the_poller() {
        let t: Arc<dyn Transport> = Arc::new(Mock::ok(&["data: {\"type\":\"response.output_text.delta\",\"delta\":\"A\"}\n\n", "data: {\"type\":\"response.completed\"}\n\n"]));
        let job = Job::spawn(t, Provider::ChatGpt, route(Provider::ChatGpt), "m".into(), "s".into(), vec![Message::user("x")], Arc::new(|| {}));
        let mut got = Vec::new();
        for _ in 0..200 {
            got.extend(job.poll());
            if got.len() >= 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(got, vec![Item::Text("A".into()), Item::Done { truncated: false }]);
    }
}
