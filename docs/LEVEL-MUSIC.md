# Making music for game levels

A recipe for the tracks a game needs: a level loop, a boss loop with an intro, short jingles.
Start from the examples: [`demo_loop`](../examples/demo_loop.vtrk),
[`demo_boss`](../examples/demo_boss.vtrk), [`demo_jingle`](../examples/demo_jingle.vtrk).
The format is in [`FORMAT.md`](FORMAT.md).

## 1. Decide before writing

Write down, in the song's header comment, one line each for:

- **Role**: exploration, tension, boss, victory, defeat, menu. It sets tempo and density.
- **Key and mode**: minor or a modal colour for dark levels, major for warm ones.
- **Meter and BPM** (rows per beat too).
- **The idea**: one hook of 1–2 bars the player will hum. Everything else serves it.
- **Instrument palette**: 4–7 instruments, each with a job (lead, counter-melody, bass, chord
  stabs or arpeggio, drums).

Give every track its own idea and palette. Two levels built the same way sound like one.

## 2. Level loop

- Aim for **8–16 bars**, 30–90 seconds, depending on how long a player stays on the level.
- **The hook is in bar 1.** No intro that builds, unless the level starts with a scene.
- Form: hook (A), a contrasting phrase (B), the hook again with a change (A'), and a last bar
  that leads back to bar 1 (a dominant chord, a rest before the downbeat, a snare fill).
- Give the second half something new: the lead an octave up (`+12`) or on another instrument
  (`%inst`), a second voice, a different bass rhythm. `demo_loop` does it with one `%bright`.
- Keep the density steady. A level loop is background: no long silences, no big climaxes.
- Check the seam: `vtrk render song.vtrk out.wav` plays 2 loops; the join must not jump.

## 3. Boss loop with an intro

- Put a `loop` line in the order. Before it: 1–4 bars that announce the fight (a roll, a rising
  bass, a stinger). After it: the loop, faster and denser than the level's.
- Driving bass (gallop: sixteenths with rests), stabs on a pulse with a tight duty, a hard beat.
- Raise the tension with the harmony (a major dominant that pulls back to the minor tonic).
- `tempo` glides in the order can speed it up for a second phase: a separate track is easier to
  switch in a game than a tempo change inside one.

## 4. Jingles and stingers

- 1–4 bars, no `loop`; render with `--once` (the echo and the releases ring out).
- Victory: rising arpeggio to a held chord. Defeat: a falling phrase in minor, slower.
  Pickup or level-up: 2–6 notes on a bright instrument.
- Keep the echo longer than in a loop; the tail is the point.

## 5. Mix with the numbers

`vtrk check song.vtrk` prints each channel soloed, raw. Rules of thumb:

- The **lead is the loudest part**, solo RMS about 0.08–0.12.
- Bass, harmony and arpeggios about 0.02–0.08, never above the lead.
- Drums (`noi`) about 0.03–0.05; the snare is a detail, not a wall.
- The whole mix is levelled by `vtrk render` to a long-term RMS of 0.05 with peaks under 0.95;
  "peak-limited" means a few spikes dominate: soften the loudest hit (a crash, a kick) with `:v`.
- To change a part's level, scale its instrument's `vol` values, or use velocities (`:a`).

Level the tracks of one game against each other the same way, and leave the master volume to
the game.

## 6. Checklist

- [ ] Header comment: role, key, BPM, the idea.
- [ ] `vtrk check` parses; loop length matches the plan.
- [ ] Hook in bar 1; last bar leads back to it.
- [ ] Lead loudest in the solo numbers; no part above it.
- [ ] Every `=` is on an instrument with a `/` (or you meant a cut).
- [ ] No fast looping arpeggio used as a sustained pad.
- [ ] The user listened to the WAV (2 loops) and approved it.
