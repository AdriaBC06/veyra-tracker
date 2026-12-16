// SPDX-License-Identifier: MIT
// Copyright (C) 2026 Adrià Bonnin Catalán
//! `vtrk`: the command line of veyra-tracker. Made for an AI agent's loop:
//! write a `.vtrk`, `check` it, `render` it, read the numbers, fix, repeat.

use std::process::ExitCode;
use veyra_tracker::synth::{Channel, SAMPLE_RATE};
use veyra_tracker::tracker::Song;
use veyra_tracker::wav;

/// Long-term RMS and peak ceiling of a levelled render (the level a game would mix at).
const TARGET_RMS: f32 = 0.05;
const MAX_PEAK: f32 = 0.95;

const USAGE: &str = "\
vtrk check  <song.vtrk>...                     parse; print length, loop and levels
vtrk render <song.vtrk> <out.wav> [options]    render to a 16-bit mono WAV
    --loops N          loop N times (default 2, so the seam can be heard); with an
                       intro (`loop` line in the order) it plays once first
    --once             play the order once with its tail (jingles, stingers)
    --channels p1,tri  keep only these channels (p1 p2 tri noi wav)
    --raw              no levelling: the synth's own output (to measure a part)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("check") if args.len() > 1 => args[1..].iter().try_for_each(|f| check(f)),
        Some("render") if args.len() > 2 => render(&args[1], &args[2], &args[3..]),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn load(path: &str) -> Result<Song, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Song::parse(&text).map_err(|e| format!("{path}: {e}"))
}

fn channel(name: &str) -> Result<Channel, String> {
    Ok(match name {
        "p1" => Channel::Pulse1,
        "p2" => Channel::Pulse2,
        "tri" => Channel::Triangle,
        "noi" => Channel::Noise,
        "wav" => Channel::Wave,
        _ => return Err(format!("unknown channel '{name}' (p1 p2 tri noi wav)")),
    })
}

fn stats(pcm: &[f32]) -> (f32, f32) {
    let rms = (pcm.iter().map(|x| x * x).sum::<f32>() / pcm.len().max(1) as f32).sqrt();
    (rms, pcm.iter().fold(0.0, |m, x| m.max(x.abs())))
}

fn secs(samples: usize) -> f32 {
    samples as f32 / SAMPLE_RATE as f32
}

fn check(path: &str) -> Result<(), String> {
    let song = load(path)?;
    let looped = song.render_loop(SAMPLE_RATE);
    let intro = song
        .render_intro(SAMPLE_RATE)
        .map_or(0, |i| i.len() - looped.len());
    let (rms, peak) = stats(&looped);
    println!("{path}: \"{}\"", song.name);
    println!(
        "  {} instruments, {} rows, {:.1} s loop{}",
        song.instruments.len(),
        song.rows,
        secs(looped.len()),
        if intro > 0 {
            format!(" after a {:.1} s intro", secs(intro))
        } else {
            String::new()
        }
    );
    println!("  whole mix (raw): rms {rms:.3}  peak {peak:.2}");
    // One solo render per channel that the song uses, raw: the balance between parts.
    for (name, ch) in [
        ("p1", Channel::Pulse1),
        ("p2", Channel::Pulse2),
        ("tri", Channel::Triangle),
        ("noi", Channel::Noise),
        ("wav", Channel::Wave),
    ] {
        let mut solo = load(path)?;
        solo.events.retain(|e| e.ch == ch);
        if solo.events.is_empty() {
            continue;
        }
        let (rms, peak) = stats(&solo.render_loop(SAMPLE_RATE));
        println!("  {name:<3} solo (raw): rms {rms:.3}  peak {peak:.2}");
    }
    Ok(())
}

fn render(input: &str, output: &str, opts: &[String]) -> Result<(), String> {
    let mut song = load(input)?;
    let (mut loops, mut once, mut raw) = (2usize, false, false);
    let mut it = opts.iter();
    while let Some(o) = it.next() {
        match o.as_str() {
            "--loops" => {
                loops = it
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|&n| n > 0)
                    .ok_or("--loops needs a number above 0")?
            }
            "--once" => once = true,
            "--raw" => raw = true,
            "--channels" => {
                let keep = it
                    .next()
                    .ok_or("--channels needs a list")?
                    .split(',')
                    .map(channel)
                    .collect::<Result<Vec<_>, _>>()?;
                song.events.retain(|e| keep.contains(&e.ch));
            }
            _ => return Err(format!("unknown option '{o}'\n{USAGE}")),
        }
    }
    let mut pcm = if once {
        song.render_once(SAMPLE_RATE, 4.0)
    } else {
        let one = song.render_loop(SAMPLE_RATE);
        match song.render_intro(SAMPLE_RATE) {
            Some(intro) => [intro, one.repeat(loops - 1)].concat(),
            None => one.repeat(loops),
        }
    };
    let (rms, peak) = stats(&pcm);
    let mut note = String::new();
    if !raw {
        let gain = (TARGET_RMS / rms.max(1e-9)).min(MAX_PEAK / peak.max(1e-9));
        pcm.iter_mut().for_each(|x| *x *= gain);
        note = format!(", gain {gain:.2}");
        if gain * rms < TARGET_RMS * 0.95 {
            note += " (peak-limited: the mix is spiky, soften the loudest part)";
        }
    }
    std::fs::write(output, wav::encode(&pcm, SAMPLE_RATE)).map_err(|e| format!("{output}: {e}"))?;
    println!("{output} ({:.1} s{note})", secs(pcm.len()));
    Ok(())
}
