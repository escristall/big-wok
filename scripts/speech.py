#!/usr/bin/env python3
"""Makes assets/speech/ from the spoken strings in content/strings.ron. Runs offline.

Usage: scripts/speech.py KOKORO_DIR [ASR_DIR]

KOKORO_DIR: https://github.com/k2-fsa/sherpa-onnx/releases/tag/tts-models
            kokoro-multi-lang-v1_1 (Apache 2.0, so the audio may be shipped)
ASR_DIR:    https://github.com/k2-fsa/sherpa-onnx/releases/tag/asr-models
            sherpa-onnx-paraformer-zh-2023-09-14. With it, each clip is written down again by
            a speech recognizer and compared with what it should say. Nothing of it is shipped.

Needs: pip install sherpa-onnx numpy scipy, and ffmpeg.
"""
import pathlib
import re
import subprocess
import sys

import numpy as np
import scipy.signal as sig
import sherpa_onnx

VOICE = 15  # A woman with one of the lower voices.
RATE = 22050
root = pathlib.Path(__file__).resolve().parent.parent
model = pathlib.Path(sys.argv[1]).resolve()
out = root / "assets/speech"
out.mkdir(parents=True, exist_ok=True)

tts = sherpa_onnx.OfflineTts(
    sherpa_onnx.OfflineTtsConfig(
        model=sherpa_onnx.OfflineTtsModelConfig(
            kokoro=sherpa_onnx.OfflineTtsKokoroModelConfig(
                model=str(model / "model.onnx"),
                voices=str(model / "voices.bin"),
                tokens=str(model / "tokens.txt"),
                data_dir=str(model / "espeak-ng-data"),
                dict_dir=str(model / "dict"),
                lexicon=f"{model}/lexicon-us-en.txt,{model}/lexicon-zh.txt",
            ),
            num_threads=4,
        )
    )
)

ears = None
if len(sys.argv) > 2:
    asr = pathlib.Path(sys.argv[2]).resolve()
    ears = sherpa_onnx.OfflineRecognizer.from_paraformer(
        paraformer=str(asr / "model.int8.onnx"), tokens=str(asr / "tokens.txt"), num_threads=4
    )


def through_the_hatch(x):
    """A small tiled room and a narrow opening: no lows, no highs, short hard echoes."""
    x = sig.sosfilt(sig.butter(2, [260, 4200], "bandpass", fs=RATE, output="sos"), x)
    x = np.concatenate([x, np.zeros(int(0.22 * RATE))])
    wet = x.copy()
    for ms, gain in [(11, 0.38), (19, 0.30), (31, 0.24), (47, 0.17), (71, 0.11), (103, 0.07)]:
        n = int(ms * RATE / 1000)
        wet[n:] += gain * x[:-n]
    # Raised voices are not subtle.
    wet = np.tanh(wet / max(1e-6, np.sqrt((wet**2).mean())) * 0.55)
    return wet / np.abs(wet).max() * 0.8


def heard(x, rate):
    s = ears.create_stream()
    s.accept_waveform(rate, np.concatenate([np.zeros(rate // 2), x, np.zeros(rate // 2)]).astype("f4"))
    ears.decode_stream(s)
    return s.result.text.replace(" ", "")


plain = lambda s: re.sub(r"[^\u4e00-\u9fff]", "", s)


def say(text, speed, trim):
    """One attempt. Very short lines tend to end in a mumble, which `trim` cuts off."""
    audio = tts.generate(text, sid=VOICE, speed=speed)
    x = sig.resample_poly(np.array(audio.samples), RATE, audio.sample_rate)
    hop = RATE // 100
    level = np.sqrt(np.convolve(x**2, np.ones(hop) / hop, "same"))[::hop]
    loud = np.flatnonzero(level > 0.06 * level.max())
    first, last = loud[0], loud[-1]
    if trim:
        # The quietest moment after everything should have been said.
        due = first + int(len(plain(text)) * 26 / speed)
        if due + 4 < last:
            last = due + int(np.argmin(level[due : last + 1]))
    x = x[max(0, first * hop - 300) : last * hop + 500]
    x[-300:] *= np.linspace(1, 0, 300)
    return x


lines = subprocess.run(
    ["cargo", "run", "-q", "-p", "cli", "--", "spoken"], cwd=root, capture_output=True, text=True, check=True
).stdout.splitlines()
for line in lines:
    name, text = line.split("\t")
    note, best = "", None
    # The first attempt that a recognizer writes down correctly wins.
    for trim in (False, True):
        for speed in (0.95, 1.05, 0.85, 1.15, 0.75):
            x = say(text, speed, trim)
            got = plain(heard(x, RATE)) if ears else plain(text)
            if best is None or (got == plain(text) and note):
                best, note = x, "" if got == plain(text) else f"HEARD AS {got}"
            if not note:
                break
        if not note:
            break
    y = through_the_hatch(best)
    raw = (y * 32767).astype("<i2").tobytes()
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-",
         "-c:a", "libvorbis", "-q:a", "2", str(out / f"{name}.ogg")],
        input=raw, check=True,
    )
    after = plain(heard(y, RATE)) if ears else ""
    print(f"{name:24} {text:12} {len(y) / RATE:4.1f} s  {note or 'recognized'}  (in the kitchen: {after})")
