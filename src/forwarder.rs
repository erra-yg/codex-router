//! Thin HTTPS forwarder to GLM's chat-completions endpoint (reqwest, rustls).

use std::time::Duration;

use crate::error::ProxyError;
use crate::server::AppState;

pub fn build_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(600))
        .connect_timeout(Duration::from_secs(30))
        .build()
        .expect("failed to build reqwest client")
}

/// POST a chat-completions request to GLM. `chat_req` already has model/stream set
/// by the handler; auth is injected here from the env-provided token.
pub async fn forward_chat(
    state: &AppState,
    chat_req: serde_json::Value,
) -> Result<reqwest::Response, ProxyError> {
    let url = format!("{}/chat/completions", state.cfg.upstream_base_url);
    state
        .client
        .post(&url)
        .bearer_auth(&state.cfg.upstream_token)
        .json(&chat_req)
        .send()
        .await
        .map_err(|e| ProxyError::ForwardFailed(format!("GLM POST {url}: {e}")))
}
