#!/usr/bin/env bash
# Cuts the fonts down to the characters in content/strings.ron. Run it after adding any.
# Usage: scripts/fonts.sh DIRECTORY, holding the full fonts:
#   https://github.com/google/fonts/raw/main/ofl/longcang/LongCang-Regular.ttf
#   https://github.com/google/fonts/raw/main/ofl/zcoolxiaowei/ZCOOLXiaoWei-Regular.ttf
# Needs Python with fonttools.
set -euo pipefail
from=$(realpath "${1:?where are the full fonts?}")
cd "$(dirname "$0")/.."
chars=$(mktemp)
cargo run -q -p cli -- characters > "$chars"
cut_down() {
  python3 -m fontTools.subset "$(find "$from" -name "$1" | head -1)" --text-file="$chars" \
    --no-hinting --desubroutinize --layout-features='' --output-file="assets/fonts/$2"
}
cut_down LongCang-Regular.ttf hand.ttf
cut_down ZCOOLXiaoWei-Regular.ttf print.ttf
rm "$chars"
ls -l assets/fonts/*.ttf
