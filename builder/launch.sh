#!/bin/bash
set -e
BUILDER_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BINARY="$BUILDER_DIR/target/release/winemoji"

# Reuse the compiled application until its Rust sources or build inputs change.
if [ ! -x "$BINARY" ] || [ -n "$(find "$BUILDER_DIR/src" "$BUILDER_DIR/Cargo.toml" "$BUILDER_DIR/Cargo.lock" "$BUILDER_DIR/build.rs" -type f -newer "$BINARY" -print -quit 2>/dev/null)" ]; then
    CARGO_BIN="$(command -v cargo || true)"
    if [ -z "$CARGO_BIN" ] && [ -x "$HOME/.cargo/bin/cargo" ]; then
        CARGO_BIN="$HOME/.cargo/bin/cargo"
    fi
    if [ -z "$CARGO_BIN" ]; then
        echo "Rust 1.100 or newer and Cargo are required to build Winemoji." >&2
        exit 1
    fi
    "$CARGO_BIN" build --release --locked --manifest-path "$BUILDER_DIR/Cargo.toml" --target-dir "$BUILDER_DIR/target" --quiet
fi
exec "$BINARY" "$@"
