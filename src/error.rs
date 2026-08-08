use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

/// Errors surfaced as HTTP responses to the Codex client.
///
/// Only the variants the live request path actually produces are kept. cc-switch
/// originally carried a much larger server-management / multi-provider / DB error
/// vocabulary; none of those were reachable in this stripped router, so they were
/// removed rather than left dead.
#[derive(Debug, Error)]
pub enum ProxyError {
    #[error("请求转发失败: {0}")]
    ForwardFailed(String),

    #[error("无效的请求: {0}")]
    InvalidRequest(String),

    #[error("格式转换错误: {0}")]
    TransformError(String),

    #[error("上游错误 (状态码 {status}): {body:?}")]
    UpstreamError { status: u16, body: Option<String> },

    #[error("内部错误: {0}")]
    Internal(String),
}

impl IntoResponse for ProxyError {
    fn into_response(self) -> Response {
        // UpstreamError forwards the upstream's own JSON error body (or wraps the
        // raw text); everything else reports this router's Display string.
        let (status, body) = match &self {
            ProxyError::UpstreamError {
                status: upstream_status,
                body: upstream_body,
            } => {
                let http_status =
                    StatusCode::from_u16(*upstream_status).unwrap_or(StatusCode::BAD_GATEWAY);

                let error_body = if let Some(body_str) = upstream_body {
                    if let Ok(json_body) = serde_json::from_str::<serde_json::Value>(body_str) {
                        json_body
                    } else {
                        json!({
                            "error": {
                                "message": body_str,
                                "type": "upstream_error",
                            }
                        })
                    }
                } else {
                    json!({
                        "error": {
                            "message": format!("Upstream error (status {})", upstream_status),
                            "type": "upstream_error",
                        }
                    })
                };

                (http_status, error_body)
            }
            ProxyError::ForwardFailed(_) => (
                StatusCode::BAD_GATEWAY,
                json!({ "error": { "message": self.to_string(), "type": "proxy_error" } }),
            ),
            ProxyError::InvalidRequest(_) => (
                StatusCode::BAD_REQUEST,
                json!({ "error": { "message": self.to_string(), "type": "proxy_error" } }),
            ),
            ProxyError::TransformError(_) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                json!({ "error": { "message": self.to_string(), "type": "proxy_error" } }),
            ),
            ProxyError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({ "error": { "message": self.to_string(), "type": "proxy_error" } }),
            ),
        };

        (status, Json(body)).into_response()
    }
}
