#!/usr/bin/env bash
set -e

NAME="koronu"
BIN_SRC="./target/release/koronu"
LIB_SRC="./lib"

if [ ! -f "$BIN_SRC" ]; then
    echo "Building $NAME..."
    cargo build --release
fi

if [ ! -f "$BIN_SRC" ]; then
    echo "error: build failed, binary not found at $BIN_SRC"
    exit 1
fi

detect_prefix() {
    if [ -n "$PREFIX" ] && [ -d "$PREFIX" ]; then
        echo "$PREFIX"
    elif [ "$(uname -o 2>/dev/null)" = "Android" ]; then
        echo "/data/data/com.termux/files/usr"
    else
        echo "/usr/local"
    fi
}

PREFIX_DIR="$(detect_prefix)"
BIN_DIR="$PREFIX_DIR/bin"
SHARE_DIR="$PREFIX_DIR/share/koronuscript"

NEEDS_SUDO=""
if [ ! -w "$BIN_DIR" ]; then
    if command -v sudo >/dev/null 2>&1; then
        NEEDS_SUDO="sudo"
    else
        echo "error: no write permission to $BIN_DIR and sudo not available"
        exit 1
    fi
fi

echo "Installing $NAME to $PREFIX_DIR"
echo "  binary:  $BIN_DIR/$NAME"
echo "  libs:    $SHARE_DIR/lib"

$NEEDS_SUDO mkdir -p "$BIN_DIR"
$NEEDS_SUDO mkdir -p "$SHARE_DIR/lib"

$NEEDS_SUDO install -m 755 "$BIN_SRC" "$BIN_DIR/$NAME"

if [ -d "$LIB_SRC" ]; then
    for f in "$LIB_SRC"/*.kst; do
        [ -e "$f" ] || continue
        $NEEDS_SUDO install -m 644 "$f" "$SHARE_DIR/lib/"
    done
fi

echo "done."
echo "run: $NAME --version"
