#!/usr/bin/env bash
# valoric-install.sh — one-command installer
# Usage: curl -fsSL https://valoric.dev/install.sh | bash
#   or:  bash install.sh

set -euo pipefail

REPO="valoric-pure-rust"
BIN="valoric-shell"
INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"

echo "◆ Valoric installer"

# Check for rust/cargo
if command -v cargo &>/dev/null; then
    echo "  cargo found — building from source..."
    TMPDIR=$(mktemp -d)
    cd "$TMPDIR"
    git clone --depth 1 "https://github.com/valoric/$REPO.git" .
    cargo build --release --bin "$BIN"
    cp "target/release/$BIN" "$INSTALL_DIR/$BIN"
    rm -rf "$TMPDIR"
else
    echo "  cargo not found — downloading prebuilt binary..."
    ARCH=$(uname -m)
    OS=$(uname -s | tr '[:upper:]' '[:lower:]')
    case "$ARCH" in
        x86_64)  ARCH="x86_64" ;;
        arm64)   ARCH="aarch64" ;;
        *)       echo "unsupported arch: $ARCH"; exit 1 ;;
    esac
    URL="https://github.com/valoric/$REPO/releases/latest/download/${BIN}-${OS}-${ARCH}.tar.gz"
    curl -fsSL "$URL" | tar -xz -C "$INSTALL_DIR" "$BIN"
fi

echo "  installed: $INSTALL_DIR/$BIN"
echo "  run: $BIN generate \"a todo app\" -o out.html"
