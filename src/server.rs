//! Minimal axum server: only the routes codex needs (/v1/responses, /v1/models,
//! /health). No Claude/Gemini/Copilot routes, no DB state.

use std::sync::Arc;

use axum::{routing::get, Router};

use crate::config::Config;
use crate::handler;

pub struct AppState {
    pub cfg: Config,
    pub client: reqwest::Client,
}

pub async fn serve(state: Arc<AppState>, addr: String) {
    let app = Router::new()
        .route("/health", get(handler::health))
        .route("/v1/models", get(handler::handle_models))
        .route("/models", get(handler::handle_models))
        .route("/v1/responses", axum::routing::post(handler::handle_responses))
        .route("/responses", axum::routing::post(handler::handle_responses))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("bind {addr} failed: {e}"));
    log::info!("codex-router serving on {addr}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap_or_else(|e| panic!("server error: {e}"));
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("ctrl_c handler installed");
    log::info!("codex-router: shutdown signal received");
}
