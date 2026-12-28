#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
git clone -q --depth 1 https://github.com/mbezruchko/Snowhush "$TMP/upstream"
rm -rf "$ROOT/snow-core/src"
cp -r "$TMP/upstream/core/src" "$ROOT/snow-core/src"
rm -rf "$ROOT/snow-core/assets"
cp -r "$TMP/upstream/core/assets" "$ROOT/snow-core/assets"
rm -rf "$ROOT/locales"
cp -r "$TMP/upstream/locales" "$ROOT/locales"
for crate in depth net; do
    rm -rf "$ROOT/$crate"
    cp -r "$TMP/upstream/$crate" "$ROOT/$crate"
    rm -f "$ROOT/$crate/Cargo.lock"
    python3 - "$ROOT/$crate/Cargo.toml" <<'PY'
import re, sys
path = sys.argv[1]
text = open(path).read().replace('path = "../core"', 'path = "../snow-core"')
text = re.sub(r'\n# [^\n]*(?:\n# [^\n]*)*(?=\n\[profile)', '', text)
text = re.sub(r'\n\[profile[^\n]*\](?:\n(?!\[)[^\n]*)*', '', text)
open(path, 'w').write(text.rstrip('\n') + '\n')
PY
done
sed -i 's/crate-type = \["staticlib", "rlib"\]/crate-type = ["rlib"]/' "$ROOT/net/Cargo.toml"
cp "$TMP/upstream/LICENSE" "$ROOT/LICENSE-SNOWHUSH"
echo "Wersja oryginału: $(git -C "$TMP/upstream" log -1 --format='%h %cs %s')"
echo "Shadery z linux/src/shaders trzeba przenieść ręcznie (maski okien)."
cd "$ROOT" && cargo test --release -p snowhush-core
