//! /v1/responses handler: codex Responses -> upstream chat -> codex Responses.
//!
//! Flow: parse codex Responses body -> build tool context -> convert to chat
//! (transform_codex_chat) -> forward to upstream -> if stream, convert chat SSE to
//! Responses SSE (streaming_codex_chat); else convert chat JSON to Responses JSON.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use bytes::Bytes;

use crate::error::ProxyError;
use crate::server::AppState;
use crate::translator::streaming_codex_chat::create_responses_sse_stream_from_chat_with_context;
use crate::translator::transform_codex_chat::{
    build_codex_tool_context_from_request, chat_completion_to_response_with_context,
    responses_to_chat_completions,
};

pub async fn health(State(_): State<Arc<AppState>>) -> &'static str {
    "ok"
}

pub async fn handle_models(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let m = &state.cfg.upstream_model;
    axum::Json(serde_json::json!({
        "object": "list",
        "data": [{ "id": m, "object": "model", "owned_by": "codex-router" }]
    }))
}

pub async fn handle_responses(
    State(state): State<Arc<AppState>>,
    body: Bytes,
) -> Result<Response, ProxyError> {
    let req: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|e| ProxyError::InvalidRequest(format!("parse codex Responses body: {e}")))?;

    let is_stream = req.get("stream").and_then(|v| v.as_bool()).unwrap_or(false);
    let tool_context = build_codex_tool_context_from_request(&req);

    // Codex Responses -> OpenAI Chat Completions request.
    let mut chat_req = responses_to_chat_completions(req)
        .map_err(|e| ProxyError::TransformError(format!("responses->chat: {e}")))?;
    if let Some(obj) = chat_req.as_object_mut() {
        // Pass the codex-requested model through to the upstream; ensure stream flag.
        obj.insert("stream".into(), serde_json::json!(is_stream));
    }

    let upstream = crate::forwarder::forward_chat(&state, chat_req).await?;
    let status = upstream.status();
    if !status.is_success() {
        let body_text = upstream.text().await.unwrap_or_default();
        return Err(ProxyError::UpstreamError {
            status: status.as_u16(),
            body: Some(body_text),
        });
    }

    let is_sse = upstream
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.contains("text/event-stream"))
        .unwrap_or(false);

    if is_stream || is_sse {
        let stream = upstream.bytes_stream();
        let sse = create_responses_sse_stream_from_chat_with_context(stream, tool_context);
        let mut h = HeaderMap::new();
        h.insert("content-type", "text/event-stream".parse().unwrap());
        h.insert("cache-control", "no-cache".parse().unwrap());
        Ok((StatusCode::OK, h, Body::from_stream(sse)).into_response())
    } else {
        let bytes = upstream
            .bytes()
            .await
            .map_err(|e| ProxyError::Internal(format!("read upstream body: {e}")))?;
        let chat_resp: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|e| ProxyError::TransformError(format!("parse chat response: {e}")))?;
        let resp = chat_completion_to_response_with_context(chat_resp, &tool_context)
            .map_err(|e| ProxyError::TransformError(format!("chat->responses: {e}")))?;
        Ok(axum::Json(resp).into_response())
    }
}
