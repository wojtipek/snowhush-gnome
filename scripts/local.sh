#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
UUID="snowhush-gnome@wojtipek"
INSTALLED="$HOME/.local/share/gnome-shell/extensions/$UUID"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/snowhush-build}"
cd "$ROOT"

cargo build --release -p snow-engine

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
PKG="$STAGE/snowhush-gnome"
mkdir -p "$PKG"
cp -r "extension/$UUID" "$PKG/"
mkdir -p "$PKG/$UUID/bin"
cp "$CARGO_TARGET_DIR/release/snowhush-engine" "$PKG/$UUID/bin/"
if [ -f "$INSTALLED/bin/snowhush-helper" ]; then
    cp "$INSTALLED/bin/snowhush-helper" "$PKG/$UUID/bin/"
fi
cp LICENSE LICENSE-SNOWHUSH packaging/uninstall.sh "$PKG/$UUID/"
cp packaging/install.sh "$PKG/"
bash "$PKG/install.sh"
