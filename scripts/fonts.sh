#!/usr/bin/env bash
# Cuts the fonts down to the characters in content/strings.ron. Run it after adding any.
# Usage: scripts/fonts.sh DIRECTORY, holding the full fonts:
#   https://github.com/google/fonts/raw/main/ofl/longcang/LongCang-Regular.ttf
#   https://github.com/google/fonts/raw/main/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf, saved as NotoSansSC.ttf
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
# One weight of the variable font: heavy enough to survive being drawn very small.
heavy=$(mktemp -d)
python3 -m fontTools.varLib.instancer "$(find "$from" -name NotoSansSC.ttf | head -1)" wght=620 \
  --output "$heavy/NotoSansSC-620.ttf" --quiet
from=$heavy cut_down NotoSansSC-620.ttf print.ttf
rm "$chars"
ls -l assets/fonts/*.ttf
