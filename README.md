# codex-router

A tiny localhost proxy that lets the **OpenAI Codex CLI** talk to any
**OpenAI-compatible chat-completions** backend — GLM, opencode-go's DeepSeek,
Kimi, Qwen, anything that speaks `/v1/chat/completions`.

It is *not* an API key, *not* a model, and *not* a managed service. It is a
~1000-line Rust process that translates Codex's **Responses API** stream into a
**chat-completions** request, then translates the upstream's chat SSE back into
the Responses SSE events Codex expects. One binary, one port, one upstream.

```
  codex (Responses API)
        │  POST /v1/responses
        ▼
  127.0.0.1:<port>   ← codex-router  (Responses ↔ chat translation, SSE streaming)
        │  POST {upstream}/chat/completions
        ▼
  upstream (GLM / opencode-go / any OpenAI chat endpoint)
```

## Why does this exist?

The Codex CLI is **Responses-API-only**. It dropped `wire_api = "chat"` in early
2026 and ships no built-in chat adapter. So Codex cannot use most cheap/free
model endpoints directly, because those only expose the OpenAI
**chat-completions** shape. Two dead-ends that motivated this router:

- **opencode-go** (`https://opencode.ai/zen/go/v1`) *does* offer a `/responses`
  endpoint, but its gateway mangles Codex's tool definitions
  (`tools[N].function: missing field name`). Since Codex always sends its full
  tool set, the endpoint is unusable directly.
- **GLM's coding plan** only exposes chat-completions; there is no Responses
  endpoint at all.

`codex-router` sits in between and does the translation, so Codex works against
either (and any other chat-only backend) unmodified.

## How it works

- **Model pass-through.** The handler only forces `stream = true`; whatever model
  Codex requests is forwarded verbatim. Switching models is done on the Codex
  side, not the router.
- **Provider-agnostic.** The router knows nothing about GLM or opencode-go. It is
  pointed at an upstream entirely through environment variables at launch.
- **One instance per upstream.** Launch one router per port/upstream. It is
  health-checked and reused across invocations.

### HTTP surface

Only what Codex needs:

| Method | Route                  | Purpose                                  |
|--------|------------------------|------------------------------------------|
| GET    | `/health`              | Liveness probe → `ok`                    |
| GET    | `/v1/models` (`/models`) | Codex startup probe; returns `CCR_MODEL` |
| POST   | `/v1/responses` (`/responses`) | The actual translation endpoint    |

### Configuration (environment variables)

| Variable          | Required | Meaning                                                       |
|-------------------|----------|---------------------------------------------------------------|
| `CCR_BASE_URL`    | yes      | Upstream base URL, e.g. `https://opencode.ai/zen/go/v1`       |
| `CCR_TOKEN`       | yes      | Upstream bearer token (injected; never logged)                |
| `CCR_MODEL`       | yes      | Model advertised at `GET /v1/models` (see note below)         |
| `CCR_LISTEN_PORT` | no       | Listen port (default `8134`; launchers set it explicitly)     |
| `CCR_LISTEN_ADDR` | no       | Listen address (default `127.0.0.1`)                          |
| `CCR_LOG`         | no       | Sets `RUST_LOG` (default `warning`; `info`/`debug` to trace)  |

> **Note on `CCR_MODEL`.** It only feeds the router's own `/v1/models` endpoint
> for Codex's startup probe. The model used in each request is whatever Codex
> sends (pass-through), so you switch models on the Codex side, not here.

## Install

Requires Rust (rustup). No GUI/webkit/gtk dependencies.

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
. "$HOME/.cargo/env"

git clone <this repo> codex-router && cd codex-router
./install.sh        # builds release, installs to ~/.cargo/bin/codex-router
```

## Usage: the `-c` override pattern

Codex keeps all of its configuration (`AGENTS.md`, hooks, rules, sessions,
skills) in a single `CODEX_HOME` (default `~/.codex`). Rather than maintain a
separate home per provider, point every provider at the **same** `~/.codex` and
switch provider + model with `-c` overrides at launch.

`examples/zshrc-functions.zsh` has ready-to-use launchers. The core idea:

```sh
# Launch the router for an upstream (start once, reuse via health check)
_codex_router_start <port> <upstream_base> <upstream_token> <model> <label>

# Run codex through it, overriding provider/model with -c
CODEX_ROUTER_TOKEN="PROXY_MANAGED" codex "$@" \
    -c model_provider=oc \
    -c model=deepseek-v4-flash \
    -c model_providers.oc.name=oc \
    -c model_providers.oc.base_url=http://127.0.0.1:8135/v1 \
    -c model_providers.oc.wire_api=responses \
    -c model_providers.oc.env_key=CODEX_ROUTER_TOKEN
```

`codex-oc` / `codex-glm` are thin wrappers that read your credentials and call
those two helpers. See the examples file for full, copy-pasteable definitions,
including the GLM-specific bits (Anthropic → chat endpoint rewrite, `[1m]` suffix
stripping).

## ⚠️ Gotchas

Real footguns — read before filing an issue.

1. **`-c` overrides must come *after* `"$@"` (after the subcommand).** Codex's
   `exec` subcommand does **not** inherit top-level `-c` flags placed before it.
   `codex -c model_provider=oc exec …` silently falls back to the default
   provider; `codex exec … -c model_provider=oc` works. The example launchers
   append all `-c` flags at the end for this reason.

2. **`codex exec` hangs on stdin in non-TTY contexts.** When scripting
   `codex exec "prompt"`, close stdin: `… </dev/null`. Otherwise it prints
   `Reading additional input from stdin...` and blocks forever (looks exactly
   like a model hang).

3. **Context window is clamped by Codex, not the upstream.** The router forwards
   any amount of context transparently, but **Codex caps effective context at
   ~258K regardless of what you set** (~272K input + 128K output reserved + ~5%
   headroom — see [openai/codex#19185](https://github.com/openai/codex/issues/19185)
   and [#19464](https://github.com/openai/codex/issues/19464)). Setting
   `-c model_context_window=1000000` is *accepted* and does not break tool use,
   but you will **not** get 1M usable through Codex until those issues ship. If
   you genuinely need >258K single-shot, use the upstream's native client (e.g.
   opencode's own TUI), not Codex.

4. **The "Model metadata for X not found → fallback" warning is benign.** Codex
   has no catalog entry for GLM/opencode models and falls back to default
   metadata. It does not block the model. Side effect: the `tokens used` /
   context-used display is an estimate (no accurate tokenizer for these models),
   so treat it as approximate.

5. **Switch models with an env var, not `-m`.** Because the `-c model=…`
   override is appended *after* the subcommand, it overrides any `-m` flag. The
   example launchers use `CODEX_OC_MODEL` / `CODEX_GLM_MODEL` env vars for
   runtime model switching.

## Security

- Credentials are injected into the router via environment variables at launch
  and are never logged. Keep your token in a mode-600 file in a private config
  dir (e.g. `~/.config/codex-router/`) and read it into the env at call time —
  not inline in your shell rc, not on the command line.
- Codex itself is handed a placeholder key (`PROXY_MANAGED`); the router ignores
  it and injects the real upstream token.
- Changing the upstream token requires restarting the router (no hot reload).

## Status & provenance

- Personal tool. Not affiliated with or endorsed by OpenAI or opencode; neither
  project documents this integration path.
- Translation core vendored from
  [`farion1231/cc-switch`](https://github.com/farion1231/cc-switch)
  (`proxy/providers/*`), stripped of the Tauri UI, SQLite store, and
  multi-provider failover.
- Built and used on WSL2 / Linux. Pure Rust + axum; no native GUI deps.

## License

MIT — see [LICENSE](LICENSE).
