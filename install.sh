#!/usr/bin/env bash
# install.sh — build codex-router and install it to ~/.cargo/bin/codex-router.
#
# codex-router is a localhost Responses↔chat-completions translation router (pure
# Rust + axum). It is provider-agnostic: at launch the codex-glm / codex-oc zshrc
# functions point it at an upstream chat endpoint via CCR_* env vars.
# No GUI/webkit/gtk deps — only rustup (no sudo).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Load cargo env if rustup is installed.
# shellcheck disable=SC1091
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

echo "==> [1/3] check rust toolchain"
if ! command -v cargo >/dev/null 2>&1; then
    cat >&2 <<'EOF'
cargo not found. Install rustup (no sudo, no GUI deps):
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  . "$HOME/.cargo/env"
Then re-run this script.
EOF
    exit 1
fi
echo "    cargo = $(command -v cargo) ($(cargo --version))"

echo "==> [2/3] build release (target redirected to ~/.cache; first run is a few minutes)"
export CARGO_TARGET_DIR="$HOME/.cache/codex-router-build"
cargo build --release --manifest-path "$SCRIPT_DIR/Cargo.toml"

echo "==> [3/3] install to ~/.cargo/bin/codex-router"
BIN="$HOME/.cargo/bin/codex-router"
mkdir -p "$(dirname "$BIN")"
install -m 0755 "$CARGO_TARGET_DIR/release/codex-router" "$BIN"
[ -x "$BIN" ] || { echo "install failed" >&2; exit 1; }
echo "    installed: $BIN"

cat <<EOF

==> Done. Add launcher functions to your shell rc (see examples/zshrc-functions.zsh):
    codex-oc     codex(Responses) -> local router :8135 -> opencode-go (DeepSeek, ...)
    codex-glm    codex(Responses) -> local router :8134 -> GLM (chat)
    The router starts on demand (health-checked, reused); logs at ~/.codex/<label>-router.log
    Verbose logs: CCR_LOG=info codex-oc
EOF
