# The `.vtrk` format

Plain text, one statement per line, blank lines ignored. `#` starts a comment **only at the
start of a word**, so `F#4` is a note and `# text` is a comment.

```text
song Level One              # name (free text)
tempo 128 4                 # BPM, rows per beat
echo 0.23 0.3 0.2           # delay seconds, feedback, mix (0 = off; default off)

inst lead                   # an instrument: macros, one per line
  vol 11 13 14 | 13 / 10 7 4 2 0
  duty 1
  vib 0.2 5.5 0.25

drum k kick C2              # drum token (lowercase letters), instrument, note

pattern hook 16             # name, rows
  p1 lead | E5 . . . A5 . . . G5 . E5 . D5 . C5 . |
  noi     | k . h . s . h . k . h . s . h . |

order                       # the song: one frame per line
  hook
  2x hook bass+5
```

Names (instruments, patterns) use letters, digits and `_`, and may not be a keyword
(`song tempo echo inst drum pattern order`) or a channel name.

## Channels

`p1`, `p2` (pulse), `tri` (triangle), `noi` (noise), `wav` (4-bit wavetable). One note at a time
per channel: a new note replaces the one ringing. Mix weights are fixed per channel; five
channels at full volume stay below clipping.

## Instruments

Fields inside an `inst` block, all optional:

| Field | Meaning |
|---|---|
| `vol v…` | volume per tick, 0–15 (none = a constant 15) |
| `arp s…` | semitone offsets per tick (absolute, not accumulated) |
| `pitch p…` | pitch offsets per tick in 1/16 semitone |
| `duty d…` | pulse width index per tick: 0 = 12.5 %, 1 = 25 %, 2 = 50 % (default), 3 = 75 %. On the noise channel: 0 = long LFSR (hiss), 1 = short LFSR (metallic, tonal) |
| `vib depth rate delay` | vibrato: semitones, Hz, seconds before it starts |
| `sweep s` | pitch slide in semitones per second from note-on (negative = falls: kicks) |
| `wave <32 hex digits>` | the wavetable for the `wav` channel, samples 0–F |

Macros advance **60 times per second**. Inside a macro:

- `|` marks the **loop point**: when the sequence ends it jumps back there. Without one, the last
  value holds.
- `/` marks the **release point**: on `=` (note off) the macro jumps there and plays the rest.
  Everything before `/` is the sustain part.
- **Without a `/` in `vol`, `=` cuts the note.** With it, the note rings out through the release.

The triangle has a fixed shape (its `vol` still works); the noise channel's pitch sets how bright
the noise is. A `drum` maps a token to an instrument and a note, which is the noise pitch:

```text
inst kick
  vol 15 14 11 8 5 3 1 0
  sweep -60
drum k kick C2
```

## Patterns

`pattern <name> <rows>`, then one line per channel:

```text
<channel> [instrument] | step step step … |
```

Exactly `<rows>` steps per line (the `|` between bars are cosmetic). A channel appears once per
pattern. A step is:

| Step | Meaning |
|---|---|
| `.` | nothing: the previous note keeps ringing |
| `C4`, `F#5`, `Bb3` | a note (`C4` = MIDI 60, octaves -1 to 9); needs the line's instrument |
| `=` | note off: release (cut if the instrument has no `/`) |
| `^` | cut now |
| a drum token | on the noise line, no instrument needed |

Add `:v` for velocity in hex, `0`–`f` (default `f`): `h:6`, `C5:a`.

One row is `1 / rows-per-beat` of a beat. With `tempo 128 4` a 4/4 bar is 16 rows; with
`tempo 144 3` (swing/triplet grid) it is 12 rows; 6/8 can use `tempo 300 2` (an eighth = 2 rows).
Every pattern has its own length, so the meter can change from bar to bar.

## Order

Each line is a **frame**: the patterns on it play together (layered), and the frame lasts as
long as its longest pattern. Two patterns in one frame may not use the same channel.

```text
order
  hook bass+5               # layer two patterns; bass transposed up 5 semitones
  2x hook bass              # repeat the frame twice
  fill@p2-12%pad            # a one-line pattern moved to channel p2, down an octave,
                            # its notes switched to instrument `pad`
  tempo 140 ~8              # from here: 140 BPM, gliding there over 8 rows
  loop                      # everything before is an intro (played once)
```

Modifiers after a pattern name, in any order: `+n` / `-n` transpose in semitones (never the noise
channel or drum tokens), `@ch` moves a pattern that has exactly one line to another channel,
`%inst` swaps the instrument of its notes (not drums).

`tempo <bpm> [<rows per beat>] [~<rows>]` inside the order changes tempo from that row on; `~n`
glides to it over `n` rows (accelerando, ritardando).

## Looping

The whole order loops. A `loop` line, once, after the intro's frames, makes what came before it
an **intro** played once and only what follows it loops. A loop renders without a seam: the echo
and the releases of the end carry over into the start.

## Output

Mono, 44.1 kHz, `f32`; `wav::encode` writes 16-bit PCM. `Song::render_loop` is one loop,
`render_intro` the intro plus the first loop pass (`None` without a `loop` line), `render_once`
the order played once plus its tail (jingles).
