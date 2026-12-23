//! The three providers as pure functions: build the request, read the streamed answer, read the model
//! list, read an error. Nothing here touches the network, so every shape is tested without one.
//!
//! Shapes follow each provider's published API reference (read 21 Dec 2026):
//! Anthropic `POST /v1/messages` with `stream: true`; OpenAI `POST /v1/responses` with `stream: true`;
//! Gemini `POST /v1beta/models/{model}:streamGenerateContent?alt=sse`.

use std::fmt;

use serde_json::{Value, json};

use crate::sse;

/// The Anthropic API version header (the version the reference documents today).
pub const ANTHROPIC_VERSION: &str = "2026-10-21";
/// Enough for a long reply in a document without letting a runaway answer run for ever.
pub const MAX_OUTPUT_TOKENS: u32 = 8192;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Provider {
    Claude,
    ChatGpt,
    Gemini,
}

impl Provider {
    pub const ALL: [Provider; 3] = [Provider::Claude, Provider::ChatGpt, Provider::Gemini];

    /// A stable id for settings and for the site's route.
    pub fn id(self) -> &'static str {
        match self {
            Provider::Claude => "claude",
            Provider::ChatGpt => "chatgpt",
            Provider::Gemini => "gemini",
        }
    }

    pub fn from_id(id: &str) -> Option<Provider> {
        Provider::ALL.into_iter().find(|p| p.id() == id)
    }

    /// The name shown on the button and in the panel header.
    pub fn name(self) -> &'static str {
        match self {
            Provider::Claude => "Claude",
            Provider::ChatGpt => "ChatGPT",
            Provider::Gemini => "Gemini",
        }
    }

    /// Who receives the text, as the consent line names it: the product's own name. The three product names are the only
    /// third-party names the apps show (the N5 rule); the companies behind them are not named.
    pub fn company(self) -> &'static str {
        self.name()
    }

    /// The host a direct request goes to.
    pub fn base(self) -> &'static str {
        match self {
            Provider::Claude => "https://api.anthropic.com",
            Provider::ChatGpt => "https://api.openai.com",
            Provider::Gemini => "https://generativelanguage.googleapis.com",
        }
    }

    /// The provider's own web chat, shown in the panel.
    pub fn home_url(self) -> &'static str {
        match self {
            Provider::Claude => "https://claude.ai/new",
            Provider::ChatGpt => "https://chatgpt.com/",
            Provider::Gemini => "https://gemini.google.com/app",
        }
    }

    /// Where the user creates their own key.
    pub fn key_page(self) -> &'static str {
        match self {
            Provider::Claude => "https://platform.claude.com/settings/keys",
            Provider::ChatGpt => "https://platform.openai.com/api-keys",
            Provider::Gemini => "https://aistudio.google.com/api-keys",
        }
    }
}

/// A secret. It never prints: not in `Debug`, not in logs.
#[derive(Clone, PartialEq, Eq)]
pub struct Key(String);

impl Key {
    pub fn new(text: &str) -> Option<Key> {
        let t = text.trim();
        (!t.is_empty() && t.len() <= 512 && t.chars().all(|c| c.is_ascii_graphic())).then(|| Key(t.to_string()))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(…)")
    }
}

/// How a request is authorised: the user's own key straight to the provider (mode a), or the add-on's
/// token to waraqapps.com, where the key lives on the server (mode b, later).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Auth {
    Own(Key),
    Site(Key),
}

/// Where a request goes and how it is authorised. Mode (a) is [`Route::direct`]; mode (b) will be a
/// site route with the same request bodies, so nothing above this type changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub base: String,
    pub auth: Auth,
}

impl Route {
    pub fn direct(provider: Provider, key: Key) -> Route {
        Route { base: provider.base().to_string(), auth: Auth::Own(key) }
    }

    /// The same, against another host (tests point it at a local mock server).
    pub fn direct_at(base: &str, key: Key) -> Route {
        Route { base: base.trim_end_matches('/').to_string(), auth: Auth::Own(key) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

#[derive(Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl fmt::Debug for HttpRequest {
    /// Header values are hidden: the key is among them.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.headers.iter().map(|(k, _)| k.as_str()).collect();
        write!(f, "HttpRequest {{ {:?} {} headers: {:?}, body: {} bytes }}", self.method, self.url, names, self.body.len())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub role: Role,
    pub text: String,
}

impl Message {
    pub fn user(text: &str) -> Message {
        Message { role: Role::User, text: text.to_string() }
    }

    pub fn assistant(text: &str) -> Message {
        Message { role: Role::Assistant, text: text.to_string() }
    }
}

fn headers(provider: Provider, route: &Route, post: bool) -> Vec<(String, String)> {
    let mut h = Vec::new();
    match (&route.auth, provider) {
        (Auth::Site(token), _) => h.push(("Authorization".to_string(), format!("Bearer {}", token.expose()))),
        (Auth::Own(key), Provider::Claude) => {
            h.push(("x-api-key".to_string(), key.expose().to_string()));
            h.push(("anthropic-version".to_string(), ANTHROPIC_VERSION.to_string()));
        }
        (Auth::Own(key), Provider::ChatGpt) => h.push(("Authorization".to_string(), format!("Bearer {}", key.expose()))),
        (Auth::Own(key), Provider::Gemini) => h.push(("x-goog-api-key".to_string(), key.expose().to_string())),
    }
    if post {
        h.push(("content-type".to_string(), "application/json".to_string()));
        h.push(("accept".to_string(), "text/event-stream".to_string()));
    }
    h
}

/// The streaming chat request. The provider is asked not to store the exchange where its API allows.
pub fn chat_request(provider: Provider, route: &Route, model: &str, system: &str, messages: &[Message]) -> HttpRequest {
    let role = |r: Role, user: &'static str, assistant: &'static str| if r == Role::User { user } else { assistant };
    let (url, body) = match provider {
        Provider::Claude => (
            format!("{}/v1/messages", route.base),
            json!({
                "model": model,
                "max_tokens": MAX_OUTPUT_TOKENS,
                "stream": true,
                "system": system,
                "messages": messages.iter().map(|m| json!({"role": role(m.role, "user", "assistant"), "content": m.text})).collect::<Vec<_>>(),
            }),
        ),
        Provider::ChatGpt => (
            format!("{}/v1/responses", route.base),
            json!({
                "model": model,
                "instructions": system,
                "input": messages.iter().map(|m| json!({"role": role(m.role, "user", "assistant"), "content": m.text})).collect::<Vec<_>>(),
                "stream": true,
                "store": false,
            }),
        ),
        Provider::Gemini => (
            format!("{}/v1beta/models/{}:streamGenerateContent?alt=sse", route.base, model),
            json!({
                "systemInstruction": {"parts": [{"text": system}]},
                "contents": messages.iter().map(|m| json!({"role": role(m.role, "user", "model"), "parts": [{"text": m.text}]})).collect::<Vec<_>>(),
            }),
        ),
    };
    HttpRequest { method: Method::Post, url, headers: headers(provider, route, true), body: body.to_string().into_bytes() }
}

/// The request for the provider's own model list.
pub fn models_request(provider: Provider, route: &Route) -> HttpRequest {
    let url = match provider {
        Provider::Claude => format!("{}/v1/models?limit=1000", route.base),
        Provider::ChatGpt => format!("{}/v1/models", route.base),
        Provider::Gemini => format!("{}/v1beta/models?pageSize=1000", route.base),
    };
    HttpRequest { method: Method::Get, url, headers: headers(provider, route, false), body: Vec::new() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelInfo {
    /// What goes into the request.
    pub id: String,
    /// What the picker shows.
    pub name: String,
    /// Anthropic's model line (`opus`, `sonnet`, …) when the list gives one.
    pub line: Option<String>,
}

const SKIP: [&str; 17] = [
    "embedding",
    "embed",
    "tts",
    "image",
    "audio",
    "live",
    "realtime",
    "transcribe",
    "whisper",
    "moderation",
    "imagen",
    "veo",
    "aqa",
    "robotics",
    "dall-e",
    "sora",
    "computer-use",
];

fn usable(id: &str) -> bool {
    let l = id.to_ascii_lowercase();
    !SKIP.iter().any(|s| l.contains(s))
}

/// Reads a model-list answer into the models that can chat, in the provider's own order (newest first
/// where it says so).
pub fn parse_models(provider: Provider, body: &[u8]) -> Result<Vec<ModelInfo>, Failure> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Failure::new(FailureKind::Other, "unreadable model list"))?;
    let mut out = Vec::new();
    match provider {
        Provider::Claude => {
            for m in v["data"].as_array().into_iter().flatten() {
                let Some(id) = m["id"].as_str() else { continue };
                if m["lifecycle"].as_str().is_some_and(|l| l != "active") {
                    continue;
                }
                out.push(ModelInfo {
                    id: id.to_string(),
                    name: m["display_name"].as_str().unwrap_or(id).to_string(),
                    line: m["line"].as_str().map(str::to_string),
                });
            }
        }
        Provider::ChatGpt => {
            for m in v["data"].as_array().into_iter().flatten() {
                let Some(id) = m["id"].as_str() else { continue };
                let chat = id.starts_with("gpt-")
                    || id.starts_with("chatgpt-")
                    || (id.starts_with('o') && id[1..].starts_with(|c: char| c.is_ascii_digit()));
                if chat && usable(id) && m["shutdown_date"].is_null() {
                    out.push(ModelInfo { id: id.to_string(), name: id.to_string(), line: None });
                }
            }
            // The list has no order: newest first by the `created` stamp.
            let created =
                |id: &str| v["data"].as_array().and_then(|a| a.iter().find(|m| m["id"] == id)).and_then(|m| m["created"].as_i64()).unwrap_or(0);
            out.sort_by_key(|m| std::cmp::Reverse(created(&m.id)));
        }
        Provider::Gemini => {
            for m in v["models"].as_array().into_iter().flatten() {
                let Some(name) = m["name"].as_str() else { continue };
                let can = m["supportedGenerationMethods"].as_array().is_some_and(|a| a.iter().any(|x| x == "generateContent"));
                let id = m["baseModelId"].as_str().filter(|s| !s.is_empty()).unwrap_or_else(|| name.strip_prefix("models/").unwrap_or(name));
                if can && usable(id) && id.starts_with("gemini") {
                    out.push(ModelInfo { id: id.to_string(), name: m["displayName"].as_str().unwrap_or(id).to_string(), line: None });
                }
            }
        }
    }
    Ok(out)
}

/// Numbers inside a model id, dates left out: `gpt-6.3-astra` gives `[6, 3]`.
fn version_key(id: &str) -> Vec<u64> {
    let mut v = Vec::new();
    let mut cur = String::new();
    for c in id.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() {
            cur.push(c);
        } else if !cur.is_empty() {
            if let Ok(n) = cur.parse::<u64>()
                && n < 10_000
            {
                v.push(n);
            }
            cur.clear();
        }
    }
    v
}

/// The tiers a provider names its models by, best first. A model matches a tier by its line or by a word in
/// its id. The provider's docs name the current flagship; this order follows them, and the picker still
/// lists every model, so a wrong guess is one click away.
fn tiers(provider: Provider) -> &'static [&'static str] {
    match provider {
        Provider::Claude => &["fable", "opus", "sonnet", "haiku"],
        Provider::ChatGpt => &["astra", "sol", "terra", "luna"],
        Provider::Gemini => &["carbon", "neon", "pro", "helium", "flash"],
    }
}

fn in_tier(m: &ModelInfo, tier: &str) -> bool {
    m.line.as_deref() == Some(tier) || m.id.to_ascii_lowercase().contains(tier)
}

/// The provider's latest flagship among the listed models: best tier first, then the highest version.
/// Falls back to the first listed model.
pub fn default_model(provider: Provider, models: &[ModelInfo]) -> Option<usize> {
    for tier in tiers(provider) {
        let best = models
            .iter()
            .enumerate()
            .filter(|(_, m)| in_tier(m, tier) && !m.id.contains("-lite"))
            .max_by(|(ia, a), (ib, b)| version_key(&a.id).cmp(&version_key(&b.id)).then(b.id.len().cmp(&a.id.len())).then(ib.cmp(ia)));
        if let Some((i, _)) = best {
            return Some(i);
        }
    }
    (!models.is_empty()).then_some(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureKind {
    /// 401 / 403: the key is wrong, expired or not allowed.
    Key,
    /// 429 and the quota and spend-limit answers.
    Limit,
    /// 5xx and 529: try again later.
    Busy,
    /// 400 / 404 / 422: the request was refused (a model gone, a text too long).
    Refused,
    /// The provider's safety filter stopped the answer.
    Blocked,
    /// The connection broke or never opened.
    Network,
    /// The stream ended before the provider said it was done.
    Interrupted,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub kind: FailureKind,
    /// The provider's own words, never containing the key.
    pub message: String,
    pub status: Option<u16>,
    /// Seconds the provider asked us to wait.
    pub retry_after: Option<u64>,
}

impl Failure {
    pub fn new(kind: FailureKind, message: &str) -> Failure {
        Failure { kind, message: message.chars().take(300).collect(), status: None, retry_after: None }
    }

    /// Whether trying the same request again later can work.
    pub fn retryable(&self) -> bool {
        matches!(self.kind, FailureKind::Busy | FailureKind::Network | FailureKind::Interrupted)
            || (self.kind == FailureKind::Limit && self.retry_after.is_some())
    }
}

/// The provider's message out of an error body: `{"error":{"message":…}}` in all three shapes.
fn error_message(body: &[u8]) -> String {
    let v: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    v["error"]["message"]
        .as_str()
        .or_else(|| v["message"].as_str())
        .map(str::to_string)
        .unwrap_or_else(|| String::from_utf8_lossy(body).chars().take(200).collect())
}

/// An answer that was not a success, read into a [`Failure`].
pub fn failure_from_status(status: u16, body: &[u8], retry_after: Option<u64>) -> Failure {
    let kind = match status {
        401 | 403 => FailureKind::Key,
        402 | 429 => FailureKind::Limit,
        408 | 500..=599 => FailureKind::Busy,
        400 | 404 | 413 | 422 => FailureKind::Refused,
        _ => FailureKind::Other,
    };
    let mut f = Failure::new(kind, &error_message(body));
    f.status = Some(status);
    f.retry_after = retry_after;
    f
}

/// One step of a streamed answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Text(String),
    /// The answer is complete; `truncated` when the provider stopped at its length limit.
    Done {
        truncated: bool,
    },
    Failed(Failure),
}

/// Reads a streamed answer, whatever size the pieces arrive in.
pub struct StreamParser {
    provider: Provider,
    sse: sse::Reader,
    done: bool,
    finished: bool,
    truncated: bool,
    any_text: bool,
}

impl StreamParser {
    pub fn new(provider: Provider) -> StreamParser {
        StreamParser { provider, sse: sse::Reader::new(), done: false, finished: false, truncated: false, any_text: false }
    }

    /// Whether the answer already ended (complete or failed).
    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Item> {
        let events = self.sse.feed(bytes);
        self.events(events)
    }

    /// The connection closed.
    pub fn finish(&mut self) -> Vec<Item> {
        let events = self.sse.finish();
        let mut out = self.events(events);
        if !self.done {
            self.done = true;
            // Gemini has no closing event: its last chunk carries the finish reason.
            if self.provider == Provider::Gemini && self.finished && self.any_text {
                out.push(Item::Done { truncated: self.truncated });
            } else if self.finished || self.any_text {
                out.push(Item::Failed(Failure::new(FailureKind::Interrupted, "the answer stopped before the end")));
            } else {
                out.push(Item::Failed(Failure::new(FailureKind::Interrupted, "no answer arrived")));
            }
        }
        out
    }

    fn events(&mut self, events: Vec<sse::Event>) -> Vec<Item> {
        let mut out = Vec::new();
        for e in events {
            if self.done {
                break;
            }
            if e.data.trim() == "[DONE]" {
                if self.any_text {
                    self.done = true;
                    out.push(Item::Done { truncated: self.truncated });
                }
                continue;
            }
            let Ok(v) = serde_json::from_str::<Value>(&e.data) else { continue };
            match self.provider {
                Provider::Claude => self.claude(&v, &mut out),
                Provider::ChatGpt => self.openai(&v, &mut out),
                Provider::Gemini => self.gemini(&v, &mut out),
            }
        }
        out
    }

    fn text(&mut self, t: &str, out: &mut Vec<Item>) {
        if !t.is_empty() {
            self.any_text = true;
            out.push(Item::Text(t.to_string()));
        }
    }

    fn fail(&mut self, kind: FailureKind, message: &str, out: &mut Vec<Item>) {
        self.done = true;
        out.push(Item::Failed(Failure::new(kind, message)));
    }

    fn claude(&mut self, v: &Value, out: &mut Vec<Item>) {
        match v["type"].as_str() {
            Some("content_block_delta") if v["delta"]["type"] == "text_delta" => {
                if let Some(t) = v["delta"]["text"].as_str() {
                    self.text(t, out);
                }
            }
            Some("message_delta") => {
                if v["delta"]["stop_reason"] == "max_tokens" {
                    self.truncated = true;
                } else if v["delta"]["stop_reason"] == "refusal" {
                    self.fail(FailureKind::Blocked, "the model declined this request", out);
                }
            }
            Some("message_stop") if !self.done => {
                self.done = true;
                out.push(Item::Done { truncated: self.truncated });
            }
            Some("error") => {
                let kind = match v["error"]["type"].as_str() {
                    Some("overloaded_error") | Some("api_error") => FailureKind::Busy,
                    Some("rate_limit_error") => FailureKind::Limit,
                    Some("authentication_error") | Some("permission_error") => FailureKind::Key,
                    Some("invalid_request_error") => FailureKind::Refused,
                    _ => FailureKind::Other,
                };
                self.fail(kind, v["error"]["message"].as_str().unwrap_or("error"), out);
            }
            _ => {}
        }
    }

    fn openai(&mut self, v: &Value, out: &mut Vec<Item>) {
        match v["type"].as_str() {
            Some("response.output_text.delta") => {
                if let Some(t) = v["delta"].as_str() {
                    self.text(t, out);
                }
            }
            Some("response.completed") => {
                self.done = true;
                out.push(Item::Done { truncated: false });
            }
            Some("response.incomplete") => {
                self.done = true;
                out.push(Item::Done { truncated: true });
            }
            Some("response.failed") => {
                let m = v["response"]["error"]["message"].as_str().unwrap_or("the request failed");
                self.fail(FailureKind::Other, m, out);
            }
            Some("error") => {
                let kind = match v["code"].as_str() {
                    Some(c) if c.contains("rate_limit") || c.contains("quota") || c.contains("spend") => FailureKind::Limit,
                    Some("server_is_overloaded") => FailureKind::Busy,
                    _ => FailureKind::Other,
                };
                self.fail(kind, v["message"].as_str().unwrap_or("error"), out);
            }
            _ => {}
        }
    }

    fn gemini(&mut self, v: &Value, out: &mut Vec<Item>) {
        if let Some(e) = v.get("error") {
            let m = e["message"].as_str().unwrap_or("error");
            let kind = match e["code"].as_i64() {
                Some(401) | Some(403) => FailureKind::Key,
                Some(429) => FailureKind::Limit,
                Some(500..=599) => FailureKind::Busy,
                Some(400) | Some(404) => FailureKind::Refused,
                _ => FailureKind::Other,
            };
            return self.fail(kind, m, out);
        }
        if v["promptFeedback"]["blockReason"].is_string() {
            return self.fail(FailureKind::Blocked, "the request was blocked by the provider's filter", out);
        }
        let cand = &v["candidates"][0];
        for p in cand["content"]["parts"].as_array().into_iter().flatten() {
            // Thought summaries are not part of the answer.
            if p["thought"] != true
                && let Some(t) = p["text"].as_str()
            {
                self.text(t, out);
            }
        }
        match cand["finishReason"].as_str() {
            None | Some("") => {}
            Some("STOP") => self.finished = true,
            Some("MAX_TOKENS") => {
                self.finished = true;
                self.truncated = true;
            }
            Some(_) => self.fail(FailureKind::Blocked, "the answer was stopped by the provider's filter", out),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> Key {
        Key::new("sk-test-123").unwrap()
    }

    fn drain(p: Provider, wire: &str, piece: usize) -> Vec<Item> {
        let mut s = StreamParser::new(p);
        let mut out = Vec::new();
        for c in wire.as_bytes().chunks(piece) {
            out.extend(s.feed(c));
        }
        out.extend(s.finish());
        out
    }

    fn text(items: &[Item]) -> String {
        items.iter().filter_map(|i| if let Item::Text(t) = i { Some(t.as_str()) } else { None }).collect()
    }

    const CLAUDE: &str = "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"content\":[]}}\n\n\
event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n\
event: ping\ndata: {\"type\":\"ping\"}\n\n\
event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"مرحبا\"}}\n\n\
event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\" بك\"}}\n\n\
event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"}}\n\n\
event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n";

    const OPENAI: &str = "event: response.created\ndata: {\"type\":\"response.created\"}\n\n\
event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"delta\":\"Revenue \"}\n\n\
event: response.output_text.delta\ndata: {\"type\":\"response.output_text.delta\",\"delta\":\"rose 12%.\"}\n\n\
event: response.output_text.done\ndata: {\"type\":\"response.output_text.done\"}\n\n\
event: response.completed\ndata: {\"type\":\"response.completed\"}\n\n";

    const GEMINI: &str = "data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"Hello \"}]}}]}\n\n\
data: {\"candidates\":[{\"content\":{\"role\":\"model\",\"parts\":[{\"text\":\"there\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{}}\n\n";

    #[test]
    fn every_provider_streams_its_text_whatever_the_piece_size() {
        for piece in [1, 3, 7, 64, 10_000] {
            let c = drain(Provider::Claude, CLAUDE, piece);
            assert_eq!(text(&c), "مرحبا بك", "claude {piece}");
            assert_eq!(c.last(), Some(&Item::Done { truncated: false }));
            let o = drain(Provider::ChatGpt, OPENAI, piece);
            assert_eq!(text(&o), "Revenue rose 12%.");
            assert_eq!(o.last(), Some(&Item::Done { truncated: false }));
            let g = drain(Provider::Gemini, GEMINI, piece);
            assert_eq!(text(&g), "Hello there");
            assert_eq!(g.last(), Some(&Item::Done { truncated: false }));
        }
    }

    #[test]
    fn a_stream_that_stops_early_is_an_interruption_with_the_text_so_far() {
        let cut = &CLAUDE[..CLAUDE.find("event: message_delta").unwrap()];
        let items = drain(Provider::Claude, cut, 16);
        assert_eq!(text(&items), "مرحبا بك");
        assert!(matches!(items.last(), Some(Item::Failed(f)) if f.kind == FailureKind::Interrupted));
        let none = drain(Provider::ChatGpt, "", 8);
        assert!(matches!(none.last(), Some(Item::Failed(f)) if f.kind == FailureKind::Interrupted));
    }

    #[test]
    fn errors_inside_a_stream_are_failures() {
        let c = drain(
            Provider::Claude,
            "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n",
            5,
        );
        assert!(matches!(&c[0], Item::Failed(f) if f.kind == FailureKind::Busy && f.retryable()));
        let o = drain(Provider::ChatGpt, "data: {\"type\":\"error\",\"code\":\"rate_limit_exceeded\",\"message\":\"slow\"}\n\n", 5);
        assert!(matches!(&o[0], Item::Failed(f) if f.kind == FailureKind::Limit));
        let g = drain(Provider::Gemini, "data: {\"error\":{\"code\":403,\"message\":\"no\"}}\n\n", 5);
        assert!(matches!(&g[0], Item::Failed(f) if f.kind == FailureKind::Key));
        let b = drain(Provider::Gemini, "data: {\"candidates\":[{\"finishReason\":\"SAFETY\"}]}\n\n", 5);
        assert!(matches!(&b[0], Item::Failed(f) if f.kind == FailureKind::Blocked));
    }

    #[test]
    fn a_length_stop_is_marked() {
        let c = "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"x\"}}\n\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"max_tokens\"}}\n\ndata: {\"type\":\"message_stop\"}\n\n";
        assert_eq!(drain(Provider::Claude, c, 9).last(), Some(&Item::Done { truncated: true }));
        let o = "data: {\"type\":\"response.output_text.delta\",\"delta\":\"x\"}\n\ndata: {\"type\":\"response.incomplete\"}\n\n";
        assert_eq!(drain(Provider::ChatGpt, o, 9).last(), Some(&Item::Done { truncated: true }));
    }

    #[test]
    fn requests_have_the_documented_shape_and_hide_the_key() {
        let msgs = [Message::user("Summarise"), Message::assistant("Sure"), Message::user("Shorter")];
        let c = chat_request(Provider::Claude, &Route::direct(Provider::Claude, key()), "claude-x", "SYS", &msgs);
        assert_eq!(c.url, "https://api.anthropic.com/v1/messages");
        let b: Value = serde_json::from_slice(&c.body).unwrap();
        assert_eq!(b["stream"], true);
        assert_eq!(b["system"], "SYS");
        assert_eq!(b["messages"][1]["role"], "assistant");
        assert!(c.headers.iter().any(|(k, v)| k == "x-api-key" && v == "sk-test-123"));
        assert!(c.headers.iter().any(|(k, v)| k == "anthropic-version" && v == ANTHROPIC_VERSION));

        let o = chat_request(Provider::ChatGpt, &Route::direct(Provider::ChatGpt, key()), "gpt-x", "SYS", &msgs);
        assert_eq!(o.url, "https://api.openai.com/v1/responses");
        let b: Value = serde_json::from_slice(&o.body).unwrap();
        assert_eq!(b["instructions"], "SYS");
        assert_eq!(b["store"], false);
        assert_eq!(b["input"][2]["content"], "Shorter");
        assert!(o.headers.iter().any(|(k, v)| k == "Authorization" && v == "Bearer sk-test-123"));

        let g = chat_request(Provider::Gemini, &Route::direct(Provider::Gemini, key()), "gemini-x", "SYS", &msgs);
        assert_eq!(g.url, "https://generativelanguage.googleapis.com/v1beta/models/gemini-x:streamGenerateContent?alt=sse");
        assert!(!g.url.contains("sk-test"), "the key never goes in the address");
        let b: Value = serde_json::from_slice(&g.body).unwrap();
        assert_eq!(b["contents"][1]["role"], "model");
        assert_eq!(b["systemInstruction"]["parts"][0]["text"], "SYS");

        for r in [&c, &o, &g] {
            assert!(!format!("{r:?}").contains("sk-test"), "Debug must not print the key");
        }
        assert!(!format!("{:?}", key()).contains("sk-test"));
    }

    #[test]
    fn model_lists_are_read_and_the_flagship_is_picked() {
        let claude = br#"{"data":[
            {"id":"claude-opus-5-5","display_name":"Claude Opus 5.5","lifecycle":"active","line":"opus"},
            {"id":"claude-fable-5-2","display_name":"Claude Fable 5.2","lifecycle":"active","line":"fable"},
            {"id":"claude-fable-5-1","display_name":"Claude Fable 5.1","lifecycle":"active","line":"fable"},
            {"id":"claude-old","display_name":"Old","lifecycle":"retired","line":"opus"}]}"#;
        let m = parse_models(Provider::Claude, claude).unwrap();
        assert_eq!(m.len(), 3);
        assert_eq!(m[default_model(Provider::Claude, &m).unwrap()].id, "claude-fable-5-2");

        let openai = br#"{"object":"list","data":[
            {"id":"gpt-6.2-sol","created":2,"shutdown_date":null},
            {"id":"gpt-6.3-astra","created":3,"shutdown_date":null},
            {"id":"text-embedding-x","created":4,"shutdown_date":null},
            {"id":"gpt-6-luna","created":1,"shutdown_date":null},
            {"id":"gpt-old","created":0,"shutdown_date":"2026-01-01"}]}"#;
        let m = parse_models(Provider::ChatGpt, openai).unwrap();
        assert_eq!(m.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), ["gpt-6.3-astra", "gpt-6.2-sol", "gpt-6-luna"]);
        assert_eq!(m[default_model(Provider::ChatGpt, &m).unwrap()].id, "gpt-6.3-astra");

        let gemini = br#"{"models":[
            {"name":"models/gemini-4-carbon","baseModelId":"gemini-4-carbon","displayName":"Gemini 4 Carbon","supportedGenerationMethods":["generateContent"]},
            {"name":"models/gemini-3.5-flash-lite","displayName":"Flash Lite","supportedGenerationMethods":["generateContent"]},
            {"name":"models/gemini-embedding","supportedGenerationMethods":["embedContent"]},
            {"name":"models/imagen-4","supportedGenerationMethods":["predict"]}]}"#;
        let m = parse_models(Provider::Gemini, gemini).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(m[default_model(Provider::Gemini, &m).unwrap()].id, "gemini-4-carbon");
        assert_eq!(default_model(Provider::Gemini, &[]), None);
    }

    #[test]
    fn a_list_with_no_known_tier_falls_back_to_the_first() {
        let m = vec![ModelInfo { id: "gpt-9".into(), name: "x".into(), line: None }];
        assert_eq!(default_model(Provider::ChatGpt, &m), Some(0));
    }

    #[test]
    fn failures_read_the_status_and_the_providers_words() {
        let f = failure_from_status(401, br#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#, None);
        assert_eq!(f.kind, FailureKind::Key);
        assert_eq!(f.message, "invalid x-api-key");
        let f = failure_from_status(429, br#"{"error":{"message":"slow down","code":"slow_down"}}"#, Some(7));
        assert!(f.kind == FailureKind::Limit && f.retryable());
        assert_eq!(failure_from_status(503, b"oops", None).kind, FailureKind::Busy);
        assert_eq!(
            failure_from_status(400, br#"{"error":{"code":400,"message":"bad","status":"INVALID_ARGUMENT"}}"#, None).kind,
            FailureKind::Refused
        );
    }

    #[test]
    fn the_consent_line_names_only_the_three_product_names() {
        for p in Provider::ALL {
            assert!(["Claude", "ChatGPT", "Gemini"].contains(&p.company()), "{:?}", p.company());
            assert_eq!(p.company(), p.name());
        }
    }

    #[test]
    fn keys_must_be_plain_text() {
        assert!(Key::new("  sk-abc  ").is_some());
        assert!(Key::new("").is_none());
        assert!(Key::new("has space inside").is_none());
        assert!(Key::new("عربي").is_none());
    }
}
