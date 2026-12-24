#!/usr/bin/env bash
# Every check there is. Nothing runs on GitHub: run this before pushing.
#   scripts/check.sh          format, lints, tests, content, a thousand random days, a native day
#   scripts/check.sh --all    and the standard pictures, and the browser demo in a real browser
set -euo pipefail
cd "$(dirname "$0")/.."
step() { printf '\n== %s\n' "$*"; }

step format
cargo fmt --all --check
step lints
cargo clippy --workspace --all-targets -- -D warnings
step tests
cargo test --workspace --quiet
step content
cargo run --quiet -p cli -- validate
cp docs/chinese-review.md /tmp/chinese-review.before
cargo run --quiet -p cli -- review
cmp docs/chinese-review.md /tmp/chinese-review.before || {
  echo "docs/chinese-review.md was out of date and has been written again: commit it"; exit 1; }
step "random days"
cargo build --quiet --release -p cli
target/release/cli random --count 1000
target/release/cli pay --count 100
step "a native day, from the yard to tomorrow"
cargo build --quiet -p game
mkdir -p out
target/debug/game --cook good --at payment --after 7 --screenshot out/tomorrow.png 2>&1 | tee /tmp/day.log
grep -q "day 2 begins" /tmp/day.log
if [ "${1:-}" = --all ]; then
  step pictures
  scripts/shots.sh
  step "browser demo"
  scripts/web.sh
  NODE_PATH=${NODE_PATH:-$(npm root -g)} node scripts/web_smoke.cjs
fi
step "all is well"
