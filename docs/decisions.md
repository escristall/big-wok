# Decisions

Newest last. What was chosen, and why.

1. **Same stack as Manner Lords**: Rust, Bevy pinned exactly, thin game over a pure sim. Copied, not
   depended on.
2. **Perception and sound are their own crates.** Perception only ever gets `&Sim`, so a break
   cannot change the truth even by accident. Sound has no Bevy, so tests and the command line
   measure exactly what the game plays.
3. **The sim runs at 50 steps a second**, whatever the frame rate. A day is a seed and a list of
   intents, which makes recordings small and captures repeatable.
4. **Food is numbers, not physics**: handfuls, doneness, scorch, ash. Pieces are drawn from those.
5. **Pay** is dishes by quality, plus a steady part for anyone who cooked something decent, less
   deductions. At least 1.2 yuan. A good cook makes about 30, a poor one about 8.
6. **The burner catches a moment before control passes**, so the first key pressed cannot throw the
   only lit cigarette away.
7. **The wok is lifted during the lighting** so that the flame can be seen.
8. **640x360 rather than 320x240.** Characters on labels have to be comparable. Textures with writing
   are sampled nine times for each pixel and do not slide, or thin strokes vanish.
9. **Print font is Noto Sans SC, heavy.** A more decorative one lost its thin strokes. Tickets are
   Long Cang, handwritten. Both are under the OFL, cut down to the characters used.
10. **Speech is Kokoro-82M v1.1-zh**, Apache 2.0, generated once and committed. Table numbers are
    called as "number N table" because shorter lines came out garbled.
11. **One mixer for all sound**, written here, instead of many Bevy sinks. It can muffle the world
    and not the cook's own breathing, and a whole day can be rendered to a file and measured.
12. **No GitHub workflow**, at Ellie's request. `scripts/check.sh` is everything.
13. **Escape quits the native game** and releases the mouse in the browser.
14. **Tomorrow is the next seed.** Nothing carries over.
15. **The Chinese name of the window is the title.** The page has no other text.
16. **The night before is not in the sim.** It has no rules that could go wrong, only a head, a hand
    and a page number. The day still begins at its first tick, so recordings and tests are as before.
17. **A click, on the couch only.** The player has to open the first book without having read one.
    At work the mouse still does nothing but turn the head.
18. **The books are data**, `content/books.ron`. Loading fails if an instruction uses a word that the
    primer does not teach, and a test holds every printed key against `input.rs`.
19. **It is 1990.** Newspapers were soon not allowed to advertise cigarettes.
20. **The television has no speech**, only rain and a tune.

## Dependencies

| Crate | Why |
|---|---|
| `bevy` | Engine. No UI, text, glTF or animation features, so there is nothing to make a menu with |
| `serde`, `ron` | Content and recordings |
| `ab_glyph` | Draws characters onto textures. Bevy's own text is for interfaces |
| `lewton` | Reads the speech clips. Bevy brings it anyway |
| `web-sys`, `wasm-bindgen` | The address in the browser |

No third-party Bevy plugins.
