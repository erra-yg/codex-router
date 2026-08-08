//! codex-router — a localhost codex(Responses) ↔ chat-completions translation router.
//!
//! Lets the Codex CLI (Responses-API-only) talk to any OpenAI-compatible chat
//! backend (GLM, opencode-go DeepSeek, ...). Vendored translation core from
//! cc-switch (proxy/providers/*), stripped of Tauri/DB/multi-provider-failover.
//! Upstream creds/model come from env (CCR_* variables), set by the launcher.

mod config;
mod error;
mod forwarder;
mod handler;
mod json_canonical;
mod provider;
mod server;
mod sse;
mod translator;

use std::sync::Arc;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let cfg = match config::Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("codex-router: config error: {e}");
            std::process::exit(2);
        }
    };
    let addr = format!("{}:{}", cfg.listen_addr, cfg.listen_port);
    log::info!(
        "codex-router: base={} model={} -> listening on {addr}",
        cfg.upstream_base_url,
        cfg.upstream_model
    );

    let client = forwarder::build_client();
    let state = Arc::new(server::AppState { cfg, client });
    server::serve(state, addr).await;
}
