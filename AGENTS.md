# Working on Big Wok

First-person cooking game in Rust and Bevy. `docs/design.md` says what it must and must not be:
read it before changing rules or anything visible. Log significant choices in `docs/decisions.md`.

## Commands

Run everything from the repository root. The toolchain is pinned in `rust-toolchain.toml`.

**Nothing runs on GitHub, and nothing should: do not add a workflow.** Run `scripts/check.sh`
before pushing, and `scripts/check.sh --all` after touching `crates/game` or `crates/sound`.

| To | Run |
|---|---|
| Play | `cargo run -p game` |
| Play, but skip the evening | `cargo run -p game -- --at work --cook keys` |
| Every check | `scripts/check.sh`, or `--all` for pictures and the browser too |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Test everything | `cargo test --workspace` |
| Test the rules (no Bevy) | `cargo test -p wok-sim -p wok-perception -p wok-content` |
| Read a day as a list of events | `cargo run -p cli -- day --cook good --seed 7` |
| Thousands of random days | `cargo run --release -p cli -- random --count 4000` |
| What each kind of cook earns | `cargo run --release -p cli -- pay` |
| Take a picture | `cargo run -p game -- --scenario first_day --seed 7 --at rush --craving 0.9 --screenshot out/rush.png` |
| Take a sequence | `cargo run -p game -- --at toss --after -0.4 --frames 8 --every 0.1 --screenshot out/toss.png` |
| The standard pictures | `cargo build -p game && scripts/shots.sh` |
| Record a day, perform it again | `cargo run -p game -- --record out/day.ron`, then `--replay out/day.ron` |
| Write a day to a sound file and measure it | `cargo run --release -p cli -- sound out/day.wav` |
| Build the browser demo into `dist/` | `scripts/web.sh` |
| Check it in a headless browser | `NODE_PATH=$(npm root -g) node scripts/web_smoke.cjs` |
| Draw the closed shutter again | `cargo run -p game -- --shutter web/shutter.png` |

`cargo run -p game -- --help` lists the moments, cooks and breaks. In the browser the same
options go in the address: `?at=rush&craving=0.9`.

**Open every picture you take.** Files that exist have been wrong in many ways already.

In a debug build `--debug` prints the true state once a second, and saving a file in `content/`
applies it to the same second of the same day.

Linux packages: `libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-0`, and for pictures
without a GPU `mesa-vulkan-drivers`. No display is needed for them.

## Where things go

| Crate | Holds |
|---|---|
| `content` | Types, loading and checking of `content/*.ron`. No rules |
| `sim` | Every rule. No Bevy, no clocks. Same content, seed and intents: same events. Also the automated cooks (`bot.rs`) |
| `perception` | What the cook makes of it: craving stages and reality breaks. Reads the sim, **never** writes |
| `sound` | Synthesizer, mixer and the score that decides what is heard. No Bevy |
| `game` | Keys into intents, state into pictures. No rules: if it matters how long an egg has been in the wok, it belongs in `sim` |
| `cli` | Everything without graphics |

- Input becomes an `Intent` in `game/src/input.rs` and nowhere else. Tracked hands would
  replace that file.
- `game/src/stage.rs` owns the head: scripted while walking, otherwise the player's. Effects bend
  the picture or the hands, never the camera.
- Whatever draws or makes a sound asks `perception` what things seem to be.
- `evening.rs` is the night before, `flat.rs` its room, `books.rs` sets the pages of
  `content/books.ron`. Without `--at` or a cook, the game begins there.
- `layout.rs` has every position in the kitchen. `canvas.rs` is rebuilt each frame and holds what moves.

## Chinese

Nobody on this project reads it. Every string is in `content/strings.ron` with pinyin, literal
and intended meaning, place and how sure we are. After changing one:

1. `cargo run -p cli -- review` writes `docs/chinese-review.md` again.
2. New characters: `scripts/fonts.sh DIR`. New spoken lines: `scripts/speech.py`. Both say at the
   top what to download. The tests fail until this is done.

No Chinese in the code, and no English in the game except in the primer (`content/books.ron`).
What the cookbook and the paper instruct may only use words that the primer teaches: `validate`
says which are missing.

**Ellie plays blind.** Never put controls, or readable pages of the books, into a message, a pull
request or a picture for them.

## Bevy 0.20 surprises

Check the API against the pinned version, in `~/.cargo/registry/src/*/bevy*-0.20.1`, not from memory.

- Shaders are WESL: `.wesl` files, `import bevy_pbr::render::mesh_functions::{...}`,
  `@group(constants::MATERIAL_BIND_GROUP)`.
- `RenderTarget` is a component beside `Camera`, not a field in it.
- `Assets::get_mut` returns a guard: `if let Some(mut m) = ...`.
- `Tonemapping::None` complains unless `DebandDither::Disabled` is there too.
- Pipelines compile in the background and whatever is not ready is silently not drawn. Captures
  wait for `PipelineCache::waiting_pipelines` to be empty.
- WebGL has no `noperspective`. The sliding textures send `uv * w` and `w` and divide again.
- Without a GPU Bevy still draws, through Mesa's lavapipe.
- `wasm-bindgen` must match `Cargo.lock`; `--remove-name-section` halves the download.
- In headless Chromium a real pointer lock causes an endless stream of mouse events and a frame
  takes ten seconds. `web_smoke.cjs` replaces it. It is not the game being slow.
- The browser mixes sound on the same thread as everything else: keep `mixer.rs` free of
  `exp`, `tan` and `powf` for each sample.
