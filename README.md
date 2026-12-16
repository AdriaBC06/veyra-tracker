# veyra-tracker

A small chip-tune **tracker and synthesiser** in Rust, with songs written as plain text (`.vtrk`).
It was created to make the music of [*Veyra: Dominion*](https://adriabc.top/veyra-dominion/), a
top-down survivors-like where a succubus razes a village: every track and sound effect in the
game was written with this tool. It is **designed to be driven by AI coding agents such as
Claude Code**: a song is a text file an agent can write, check and render in a loop, with no GUI
and no samples. A person can use it too, with any text editor.

- **Synth:** NES-style voices (2 pulse, triangle, noise) plus a 4-bit wavetable voice,
  FamiTracker-style instrument macros (volume, arpeggio, pitch, duty), vibrato, pitch sweep and a
  light SNES-style echo. Deterministic, mono, 44.1 kHz.
- **Tracker:** patterns, an order list, transposition, instrument swaps, tempo changes and
  glides, intros that play once, seamless loops.
- **Zero dependencies:** only `std`. Embeds in a game, or renders WAVs offline.

## Quick start

```sh
cargo build --release
./target/release/vtrk check  examples/demo_loop.vtrk                 # parse + lengths + levels
./target/release/vtrk render examples/demo_loop.vtrk loop.wav        # 2 loops, levelled
./target/release/vtrk render examples/demo_jingle.vtrk jingle.wav --once
```

`check` prints the loop length and the raw level of every channel soloed, which is how an agent
"hears" a song: see [`docs/LEVEL-MUSIC.md`](docs/LEVEL-MUSIC.md).

## Using it with an AI agent

Open this folder in Claude Code (or another coding agent) and ask for a track. It reads
[`AGENTS.md`](AGENTS.md) (`CLAUDE.md` points to it), which holds the rules, the workflow and the
common mistakes; the format is in [`docs/FORMAT.md`](docs/FORMAT.md) and the recipe for level,
boss and jingle music in [`docs/LEVEL-MUSIC.md`](docs/LEVEL-MUSIC.md). An agent cannot listen,
so it works from the numbers `vtrk check` prints and from your feedback: listen to the WAV and
tell it what to change.

## Using it in a game

Either ship the rendered audio (`vtrk render`, then convert to the format your engine likes), or
embed the synth and play the songs live:

```rust
use veyra_tracker::{synth::SAMPLE_RATE, tracker::Song};

let song = Song::parse(include_str!("level1.vtrk"))?;
let looped: Vec<f32> = song.render_loop(SAMPLE_RATE);      // mono f32, repeats with no seam
let intro: Option<Vec<f32>> = song.render_intro(SAMPLE_RATE); // intro + first loop pass, if the song has a `loop` line
let jingle: Vec<f32> = song.render_once(SAMPLE_RATE, 4.0);   // one pass plus its tail
```

Play the intro (when there is one), then repeat `looped` forever. The library has no audio
output: hand the samples to your engine, or to `wav::encode` for a WAV file.

## License and attribution

MIT, see [`LICENSE`](LICENSE). You can use it in commercial projects, modify it and redistribute
it. The one condition is attribution: keep the copyright notice and the licence text with the
copies you distribute (for a game, a credits or third-party-notices entry is enough), for example:

> Music tools: veyra-tracker © 2026 Adrià Bonnin Catalán (MIT licence)

The songs you make with it are yours. The tool puts no claim on its output.

## Origin

Created to make the music of [*Veyra: Dominion*](https://adriabc.top/veyra-dominion/) (game
page and wiki: https://adriabc.top/veyra-dominion/). Written by Claude (Anthropic) through Claude
Code, directed by Adrià Bonnin Catalán. How AI was used in the game:
https://adriabc.top/veyra-dominion/ai-notice/
