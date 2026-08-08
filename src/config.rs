//! Env-driven config. The launcher (codex-glm / codex-oc) reads upstream creds and
//! exports them here as CCR_* variables; the router never reads secret files itself
//! and persists nothing.

use std::env;

pub struct Config {
    pub listen_addr: String,
    pub listen_port: u16,
    /// Upstream OpenAI-compatible chat base, e.g. https://opencode.ai/zen/go/v4
    pub upstream_base_url: String,
    pub upstream_token: String,
    pub upstream_model: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let listen_addr = env::var("CCR_LISTEN_ADDR").unwrap_or_else(|_| "127.0.0.1".into());
        let listen_port: u16 = env::var("CCR_LISTEN_PORT")
            .unwrap_or_else(|_| "8134".into())
            .parse()
            .map_err(|_| "CCR_LISTEN_PORT must be a number")?;
        let upstream_base_url = env::var("CCR_BASE_URL")
            .map_err(|_| "CCR_BASE_URL missing (codex-glm must export it)")?;
        let upstream_token = env::var("CCR_TOKEN")
            .map_err(|_| "CCR_TOKEN missing (codex-glm must export it)")?;
        let upstream_model = env::var("CCR_MODEL")
            .map_err(|_| "CCR_MODEL missing (codex-glm must export it)")?;
        Ok(Self {
            listen_addr,
            listen_port,
            upstream_base_url: upstream_base_url.trim_end_matches('/').to_string(),
            upstream_token,
            upstream_model,
        })
    }
}
