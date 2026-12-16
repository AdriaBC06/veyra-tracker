# veyra-tracker: agent guide

You are working with a text tracker and a chip synth. Songs are `.vtrk` text files. You cannot
listen to audio, so you work from numbers (`vtrk check`) and from the user's ears. Never claim a
song "sounds good": say what you wrote and what the numbers show, and ask the user to listen.

Read before writing a song: [`docs/FORMAT.md`](docs/FORMAT.md) (the format, exact) and, for a
level, boss or jingle track, [`docs/LEVEL-MUSIC.md`](docs/LEVEL-MUSIC.md) (the recipe).

## The loop

1. Write or edit the `.vtrk`.
2. `cargo run -q -- check song.vtrk`. A parse error names the line; fix it and run again.
   Read the loop length and the per-channel levels.
3. `cargo run -q -- render song.vtrk out.wav` (2 loops, so the seam is audible). Tell the user
   where the WAV is and ask for their ears; do not play audio on their speakers unasked.
4. Change one thing per round, as the user asks. Keep the previous version until they approve.

Use a fresh output directory for renders, and never `rm` with a variable or a glob.

## Rules that save rounds

- **Write the music by hand.** Pick the notes, the harmony and the rhythm yourself for this
  piece. Do not generate a track from a template or a script that loops the same pattern;
  listeners hear it. Each track needs its own idea (a hook, a rhythm, an instrument choice).
- **Lively from bar 1.** A game track is heard for minutes on a loop; no slow build-up.
- **One melody on top.** The lead channel is the loudest part; everything else supports it.
- `#` starts a comment only at the start of a word (`F#4` is a note).
- Every pattern line needs exactly as many steps as the pattern has rows, and a channel can
  appear once per pattern. Bars are separated with `|` (cosmetic): count the steps per bar.
- A note rings until the next note on that channel, `=` (release) or `^` (cut). Write a `=`
  before a gap, or the note holds through it.
- `=` on an instrument whose `vol` has no `/` release point **cuts** the note instead.
- Never hold a fast looping arpeggio as a chord pad: it sounds like a constant buzz. Use short
  chords that die away, or a slow `arp` with a decay.
- Transposing (`+n`/`-n`) never moves the noise channel or drum tokens.
- Check the loop seam: the end must lead back into bar 1 (a dominant chord, a fill).

## Code

`src/synth.rs`, `src/tracker.rs`, `src/wav.rs` are `std` only; `src/main.rs` is the `vtrk` CLI.
Run `cargo test` and `cargo clippy --all-targets -- -D warnings` after changing them. Keep
everything deterministic, and keep `examples/*.vtrk` parsing (a test checks it).
