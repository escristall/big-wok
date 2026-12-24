# 大锅 Big Wok

A first-person game about one working day of a chain-smoking cook with one enormous arm, in a
very small restaurant in a Chinese city in the 1990s. Keep the wok going. Keep smoking.

    cargo run --release -p game        # play
    scripts/web.sh && python3 -m http.server -d dist    # the browser demo, on port 8000

There are no instructions in the game, on purpose. The keys are in
[docs/controls.md](docs/controls.md), for people who would rather not find out.

Linux needs `libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-0`. Anyone changing the
game should start with [AGENTS.md](AGENTS.md).

Fonts: Long Cang and Noto Sans SC, both under the SIL Open Font License (`assets/fonts/`).
Speech: synthetic, made with Kokoro-82M (Apache 2.0, `assets/speech/README.md`). Everything
else, pictures and sounds included, is made by the code when the game starts.
