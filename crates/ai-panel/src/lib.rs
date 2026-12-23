//! The AI panels of the Waraq apps (Claude, ChatGPT, Gemini): provider clients with streaming, the person's own key
//! in the Windows Credential Manager, a document-context trait each app implements, consent and the panel skins.
//!
//! Nothing here sends anything by itself: a request is built from what the person typed and what they agreed to share,
//! and the app's transport sends it. Tests use a scripted transport; no real key or call is ever involved.

pub mod chat;
pub mod host;
pub mod keystore;
pub mod provider;
pub mod sse;
pub mod transport;
#[cfg(all(feature = "ui", feature = "web"))]
pub mod web;
#[cfg(feature = "ui")]
pub mod ui;

pub use chat::{Context, MAX_DOCUMENT_CHARS, Outgoing, Share, Summary, build};
pub use host::Host;
pub use keystore::{KeyStore, MemoryStore};
pub use provider::{
    Failure, FailureKind, Item, Key, Message, ModelInfo, Provider, Role, Route, default_model,
};
pub use transport::{Job, ModelsJob, Transport};

#[cfg(all(windows, feature = "keystore"))]
pub use keystore::CredentialStore;
#[cfg(feature = "net")]
pub use transport::UreqTransport;
#[cfg(all(feature = "ui", feature = "web"))]
pub use web::Parent;
#[cfg(feature = "ui")]
pub use ui::{Events, Lang, MarkPainter, Panel, Skin, plain, ribbon_group};
