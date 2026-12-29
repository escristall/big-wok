#!/usr/bin/env bash
# Captures the standard set of pictures into out/. Look at them. Usage: scripts/shots.sh [GAME]
# Needs a Vulkan driver but no display. On a machine without a GPU, install Mesa's lavapipe.
set -euo pipefail
cd "$(dirname "$0")/.."
game=${1:-target/debug/game}
mkdir -p out
shot() {
  "$game" --screenshot "out/$1.png" "${@:2}" >"out/$1.log" 2>&1 || { cat "out/$1.log"; exit 1; }
}
export -f shot
export game

# Alone, because it compiles the shaders that the others then find in the driver's cache.
shot work --at work
xargs -P 3 -I{} bash -c 'set -e; shot {}' <<'LIST'
evening --at evening
evening_lights_out --at lights_out --after -1.3
evening_primer --at read:primer:0
evening_cookbook --at read:cookbook:0
evening_newspaper --at read:newspaper:1
walk_in --at walk_in --frames 6 --every 1.2
lighting --at lighting --after -1.2 --frames 6 --every 0.25
ticket --at ticket
taken --at taken
scoop --at scoop
toss --at toss --after -0.45 --frames 8 --every 0.1
pour --at pour
passed --at passed
cigarette --at cigarette
light_up --at light_up
rush --at rush
flare --cook reckless --at flare
lighter --cook cold --at lighter --after 0.3 --look 48,12
spiked --at spiked
closing --at closing --frames 8 --every 2.2
payment --at payment
payment_poor --cook absent --at payment
tomorrow --at payment --after 10
craving_1 --at rush --craving 0.5
craving_2 --at rush --craving 0.75
craving_3 --at rush --craving 0.95
break_scramble --at ticket --craving 0.9 --break scramble
break_backwards --at rush --craving 0.9 --break backwards --look 12,40
break_wok_of_butts --at rush --craving 0.9 --break wok_of_butts
break_brick_hatch --at rush --craving 0.9 --break brick_hatch --look -20,10
break_all_labels --at rush --craving 0.9 --break all_labels
break_she_smokes --at rush --craving 0.9 --break she_smokes --look -28,14
break_walk_in_again --at rush --craving 0.9 --break walk_in_again
LIST
if grep -HE " ERROR |panicked" out/*.log; then exit 1; fi
echo "pictures are in out/"
