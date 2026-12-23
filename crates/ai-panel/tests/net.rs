//! The real transport against a local mock server. No provider, no key, no internet.
#![cfg(feature = "net")]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use waraq_ai_panel::provider::{Item, Key, Message, Provider, Route};
use waraq_ai_panel::transport::{Ask, UreqTransport, fetch_models, stream_chat};

/// What the mock saw: the request line, the headers and the body.
#[derive(Default, Clone)]
struct Seen {
    head: String,
    body: String,
}

fn read_request(stream: &mut TcpStream) -> Seen {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while !buf.ends_with(b"\r\n\r\n") {
        if stream.read(&mut byte).unwrap_or(0) == 0 {
            break;
        }
        buf.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&buf).to_string();
    let len =
        head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse::<usize>().ok())).unwrap_or(0);
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body).ok();
    Seen { head, body: String::from_utf8_lossy(&body).to_string() }
}

/// Serves one request: `status`, then the pieces as chunked body parts with a short pause between them.
fn serve(status: &str, pieces: Vec<String>) -> (String, Arc<Mutex<Seen>>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Seen::default()));
    let out = seen.clone();
    let status = status.to_string();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        *out.lock().unwrap() = read_request(&mut stream);
        let head = format!("HTTP/1.1 {status}\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n");
        stream.write_all(head.as_bytes()).unwrap();
        for p in pieces {
            stream.write_all(format!("{:x}\r\n{}\r\n", p.len(), p).as_bytes()).unwrap();
            stream.flush().unwrap();
            thread::sleep(Duration::from_millis(15));
        }
        stream.write_all(b"0\r\n\r\n").unwrap();
    });
    (base, seen, handle)
}

fn key() -> Key {
    Key::new("sk-mock-key").unwrap()
}

fn ask_with<'a>(p: Provider, route: &'a Route, msgs: &'a [Message]) -> Ask<'a> {
    Ask { provider: p, route, model: "model-x", system: "SYS", messages: msgs }
}

#[test]
fn a_streamed_answer_arrives_piece_by_piece_with_the_key_in_the_header_only() {
    let pieces = vec![
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"Reve\"}}\n\n".to_string(),
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"nue\"}}\n\nevent: message_stop\ndata: {\"type\":\"message_stop\"}\n\n".to_string(),
    ];
    let (base, seen, handle) = serve("200 OK", pieces);
    let route = Route::direct_at(&base, key());
    let msgs = [Message::user("Summarise this")];
    let mut out = Vec::new();
    stream_chat(&UreqTransport::new(), &ask_with(Provider::Claude, &route, &msgs), &AtomicBool::new(false), &mut |i| out.push(i));
    handle.join().unwrap();
    assert_eq!(out, vec![Item::Text("Reve".into()), Item::Text("nue".into()), Item::Done { truncated: false }]);
    let s = seen.lock().unwrap().clone();
    assert!(s.head.starts_with("POST /v1/messages "), "{}", s.head);
    assert!(s.head.to_ascii_lowercase().contains("x-api-key: sk-mock-key"));
    assert!(!s.body.contains("sk-mock-key"), "the key must not be in the body");
    assert!(s.body.contains("Summarise this") && s.body.contains("\"stream\":true"));
}

#[test]
fn the_other_two_providers_use_their_own_paths_and_headers() {
    let (base, seen, h) = serve(
        "200 OK",
        vec!["data: {\"type\":\"response.output_text.delta\",\"delta\":\"ok\"}\n\ndata: {\"type\":\"response.completed\"}\n\n".into()],
    );
    let route = Route::direct_at(&base, key());
    let msgs = [Message::user("hi")];
    let mut out = Vec::new();
    stream_chat(&UreqTransport::new(), &ask_with(Provider::ChatGpt, &route, &msgs), &AtomicBool::new(false), &mut |i| out.push(i));
    h.join().unwrap();
    assert_eq!(out.last(), Some(&Item::Done { truncated: false }));
    let s = seen.lock().unwrap().clone();
    assert!(s.head.starts_with("POST /v1/responses "));
    assert!(s.head.to_ascii_lowercase().contains("authorization: bearer sk-mock-key"));

    let (base, seen, h) =
        serve("200 OK", vec!["data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"hey\"}]},\"finishReason\":\"STOP\"}]}\n\n".into()]);
    let route = Route::direct_at(&base, key());
    let mut out = Vec::new();
    stream_chat(&UreqTransport::new(), &ask_with(Provider::Gemini, &route, &msgs), &AtomicBool::new(false), &mut |i| out.push(i));
    h.join().unwrap();
    assert_eq!(out, vec![Item::Text("hey".into()), Item::Done { truncated: false }]);
    let s = seen.lock().unwrap().clone();
    assert!(s.head.starts_with("POST /v1beta/models/model-x:streamGenerateContent?alt=sse "), "{}", s.head);
    assert!(s.head.to_ascii_lowercase().contains("x-goog-api-key: sk-mock-key"));
    assert!(!s.head.split("\r\n").next().unwrap().contains("sk-mock"), "never in the address");
}

#[test]
fn a_refusal_is_one_failure_with_the_providers_words() {
    let (base, _seen, h) = serve("401 Unauthorized", vec!["{\"error\":{\"message\":\"Incorrect API key\"}}".into()]);
    let route = Route::direct_at(&base, key());
    let msgs = [Message::user("hi")];
    let mut out = Vec::new();
    stream_chat(&UreqTransport::new(), &ask_with(Provider::ChatGpt, &route, &msgs), &AtomicBool::new(false), &mut |i| out.push(i));
    h.join().unwrap();
    assert!(matches!(&out[..], [Item::Failed(f)] if f.status == Some(401) && f.message == "Incorrect API key"));
}

#[test]
fn the_model_list_is_fetched_and_read() {
    let (base, seen, h) = serve(
        "200 OK",
        vec!["{\"data\":[{\"id\":\"claude-fable-5-2\",\"display_name\":\"Claude Fable 5.2\",\"lifecycle\":\"active\",\"line\":\"fable\"}]}".into()],
    );
    let route = Route::direct_at(&base, key());
    let m = fetch_models(&UreqTransport::new(), Provider::Claude, &route).unwrap();
    h.join().unwrap();
    assert_eq!(m[0].id, "claude-fable-5-2");
    assert!(seen.lock().unwrap().head.starts_with("GET /v1/models"));
}

#[test]
fn a_server_that_is_not_there_is_a_network_failure() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    drop(listener);
    let route = Route::direct_at(&base, key());
    let msgs = [Message::user("hi")];
    let mut out = Vec::new();
    stream_chat(&UreqTransport::new(), &ask_with(Provider::Claude, &route, &msgs), &AtomicBool::new(false), &mut |i| out.push(i));
    assert!(matches!(&out[..], [Item::Failed(f)] if f.kind == waraq_ai_panel::FailureKind::Network));
}
