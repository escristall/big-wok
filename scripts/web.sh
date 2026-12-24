#!/usr/bin/env bash
# Builds the browser demo into dist/, ready to be served as static files.
set -euo pipefail
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
want=$(sed -n '/^name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p}' Cargo.lock)
have=$(wasm-bindgen --version 2>/dev/null | cut -d' ' -f2 || true)
if [ "$want" != "$have" ]; then
  echo "wasm-bindgen $want is needed (found: ${have:-none})." >&2
  echo "Run: cargo install wasm-bindgen-cli --version $want --locked" >&2
  exit 1
fi
cargo build -p game --profile wasm-release --target wasm32-unknown-unknown
rm -rf dist
mkdir -p dist
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-name game --out-dir dist \
  "$target"/wasm32-unknown-unknown/wasm-release/game.wasm
cp web/* dist/
du -h dist/*
echo "gzipped: $(gzip -c dist/game_bg.wasm | wc -c | numfmt --to=iec)"
