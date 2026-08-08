//! Vendored translation core (Responses ↔ OpenAI Chat) from cc-switch
//! proxy/providers/. Stripped of DB/Tauri; `crate::proxy::` paths redirected to
//! top-level modules. This is the valuable, proven part — do not hand-edit the
//! bodies unless fixing a path redirect the sed missed.

pub mod codex_chat_common;
pub mod codex_responses_sse;
pub mod streaming_codex_chat;
pub mod transform;
pub mod transform_codex_chat;
