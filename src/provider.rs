//! Minimal `provider` module — only what the vendored translator references
//! from `crate::provider::` (just `CodexChatReasoningConfig`). The full cc-switch
//! provider module is ~4600 LOC and DB-coupled; we need none of that for GLM-only.

use serde::{Deserialize, Serialize};

/// Codex Responses -> Chat Completions reasoning-capability descriptor.
/// (Vendored verbatim from cc-switch src/provider.rs.)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct CodexChatReasoningConfig {
    #[serde(rename = "supportsThinking", skip_serializing_if = "Option::is_none")]
    pub supports_thinking: Option<bool>,
    #[serde(rename = "supportsEffort", skip_serializing_if = "Option::is_none")]
    pub supports_effort: Option<bool>,
    #[serde(rename = "thinkingParam", skip_serializing_if = "Option::is_none")]
    pub thinking_param: Option<String>,
    #[serde(rename = "effortParam", skip_serializing_if = "Option::is_none")]
    pub effort_param: Option<String>,
    #[serde(rename = "effortValueMode", skip_serializing_if = "Option::is_none")]
    pub effort_value_mode: Option<String>,
    #[serde(rename = "outputFormat", skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,
}
