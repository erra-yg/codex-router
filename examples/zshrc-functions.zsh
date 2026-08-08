# examples/zshrc-functions.zsh — sample zsh launchers for codex-router.
#
# Two reusable helpers (_codex_router_start, _codex_via_router) plus two sample
# provider functions (codex-oc, codex-glm). Copy what you need into your ~/.zshrc.
#
# Credential handling: the samples read upstream creds from env vars (OC_*, GLM_*).
# Keep the token in a mode-600 file sourced separately, e.g.
#   ~/.config/codex-router/oc.env   ->   export OC_TOKEN=sk-...
# and `source` it from your .zshrc (or read it at call time). NEVER hard-code a
# token in this file or pass it on the command line. (The author's real setup uses
# a private claude-profiles secret store; the env approach here is the portable one.)

# >>> codex multi-provider launchers (shared ~/.codex; local Responses↔chat router) >>>

# Start codex-router on demand: if the health probe fails, launch it in the
# background and poll until ready (or give up).
#   $1=port $2=upstream_base $3=upstream_token $4=upstream_model $5=label(log name)
_codex_router_start() {
    local port="$1" base="$2" token="$3" model="$4" label="${5:-router}"
    local bin="$HOME/.cargo/bin/codex-router"
    [[ -x "$bin" ]] || { print -u2 "codex($label): router binary missing at $bin (run install.sh first)"; return 1; }
    curl -sf "http://127.0.0.1:$port/health" >/dev/null 2>&1 && return 0
    mkdir -p "$HOME/.codex"
    CCR_BASE_URL="$base" CCR_TOKEN="$token" CCR_MODEL="$model" \
    CCR_LISTEN_PORT="$port" RUST_LOG="${CCR_LOG:-warning}" \
    nohup "$bin" >>"$HOME/.codex/${label}-router.log" 2>&1 &
    local i
    for i in {1..50}; do curl -sf "http://127.0.0.1:$port/health" >/dev/null 2>&1 && return 0; sleep 0.2; done
    print -u2 "codex($label): router failed to start (see ~/.codex/${label}-router.log)"
    return 1
}

# Run codex through the local router, sharing ~/.codex and switching provider via
# -c overrides. codex gets a placeholder key; the router injects the real one.
#   $1=port $2=provider $3=model   then passed through to codex (e.g. exec "prompt").
#   NOTE: switch models with CODEX_*_MODEL env, NOT -m — the appended -c model overrides -m.
_codex_via_router() {
    local port="$1" provider="$2" model="$3"
    shift 3
    # -c overrides MUST come after "$@": codex's exec subcommand does not inherit
    # top-level -c flags placed before it.
    CODEX_ROUTER_TOKEN="PROXY_MANAGED" command codex "$@" \
        -c "model_provider=$provider" \
        -c "model=$model" \
        -c "model_providers.$provider.name=\"$provider\"" \
        -c "model_providers.$provider.base_url=\"http://127.0.0.1:$port/v1\"" \
        -c "model_providers.$provider.wire_api=\"responses\"" \
        -c "model_providers.$provider.env_key=\"CODEX_ROUTER_TOKEN\""
}

# codex-oc: codex(Responses) -> local router :8135 -> opencode-go (DeepSeek, ...). Shared ~/.codex.
# Requires: OC_BASE_URL, OC_TOKEN (OC_MODEL defaults to deepseek-v4-flash).
# Runtime model switch: CODEX_OC_MODEL=<id> codex-oc
codex-oc() {
    : "${OC_BASE_URL:?set OC_BASE_URL (e.g. https://opencode.ai/zen/go/v1)}"
    : "${OC_TOKEN:?set OC_TOKEN}"
    : "${OC_MODEL:=deepseek-v4-flash}"
    local port=8135 model="${CODEX_OC_MODEL:-$OC_MODEL}"
    _codex_router_start "$port" "$OC_BASE_URL" "$OC_TOKEN" "$model" oc || return 1
    _codex_via_router "$port" oc "$model" "$@"
}

# codex-glm: codex(Responses) -> local router :8134 -> GLM (chat). Shared ~/.codex.
# Requires: GLM_BASE_URL, GLM_TOKEN (GLM_MODEL defaults to glm-5.2).
# GLM exposes an Anthropic-style endpoint; rewrite it to the OpenAI chat one, and
# strip a trailing "[1m]" suffix (the chat endpoint rejects it).
# Runtime model switch: CODEX_GLM_MODEL=<id> codex-glm
codex-glm() {
    : "${GLM_BASE_URL:?set GLM_BASE_URL}"
    : "${GLM_TOKEN:?set GLM_TOKEN}"
    : "${GLM_MODEL:=glm-5.2}"
    local port=8134 chat_base chat_model
    chat_base="${GLM_BASE_URL%/anthropic}/coding/paas/v4"
    if [[ "$GLM_MODEL" == *"[1m]" ]]; then chat_model="${GLM_MODEL:0:-4}"; else chat_model="$GLM_MODEL"; fi
    chat_model="${CODEX_GLM_MODEL:-$chat_model}"
    _codex_router_start "$port" "$chat_base" "$GLM_TOKEN" "$chat_model" glm || return 1
    _codex_via_router "$port" glm "$chat_model" "$@"
}

# <<< codex multi-provider launchers <<<
