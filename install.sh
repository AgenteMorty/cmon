#!/usr/bin/env bash
set -euo pipefail

BOLD='\033[1m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
RED='\033[0;31m'
RESET='\033[0m'

info()  { echo -e "${GREEN}${BOLD}==>${RESET}${BOLD} $1${RESET}"; }
warn()  { echo -e "${YELLOW}${BOLD}==> WARNING:${RESET}${BOLD} $1${RESET}"; }
error() { echo -e "${RED}${BOLD}==> ERROR:${RESET}${BOLD} $1${RESET}"; exit 1; }

INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

# --- Preflight checks ---

if [[ "$(uname)" != "Darwin" ]]; then
    error "cmon only supports macOS (detected: $(uname))"
fi

if ! command -v rustc &>/dev/null; then
    warn "Rust is not installed."
    info "Installing Rust via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Ensure cargo is in PATH for this session
if ! command -v cargo &>/dev/null; then
    source "$HOME/.cargo/env" 2>/dev/null || true
fi

command -v cargo &>/dev/null || error "cargo not found. Please restart your shell and try again."

# --- Build ---

info "Building cmon (release mode)..."
cd "$SCRIPT_DIR"
cargo build --release

BINARY="$SCRIPT_DIR/target/release/cmon"

if [[ ! -f "$BINARY" ]]; then
    error "Build failed — binary not found at $BINARY"
fi

# --- Install ---

info "Installing cmon to $INSTALL_DIR..."

if [[ -w "$INSTALL_DIR" ]]; then
    cp "$BINARY" "$INSTALL_DIR/cmon"
else
    warn "Need sudo to write to $INSTALL_DIR"
    sudo cp "$BINARY" "$INSTALL_DIR/cmon"
fi

chmod +x "$INSTALL_DIR/cmon"

# --- Verify ---

if command -v cmon &>/dev/null; then
    info "Done! Run ${GREEN}cmon${RESET} to start monitoring."
else
    warn "Installed to $INSTALL_DIR/cmon but it's not in your PATH."
    echo "  Add this to your shell profile:"
    echo "    export PATH=\"$INSTALL_DIR:\$PATH\""
fi
