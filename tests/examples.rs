// SPDX-License-Identifier: MIT
// Copyright (C) 2026 Adrià Bonnin Catalán
use veyra_tracker::synth::SAMPLE_RATE;
use veyra_tracker::tracker::Song;

#[test]
fn every_example_parses_and_renders() {
    let mut n = 0;
    for entry in std::fs::read_dir("examples").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "vtrk") {
            let text = std::fs::read_to_string(&path).unwrap();
            let song = Song::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let pcm = song.render_once(SAMPLE_RATE, 2.0);
            assert!(
                pcm.iter().any(|x| x.abs() > 0.01),
                "{} is silent",
                path.display()
            );
            n += 1;
        }
    }
    assert!(n >= 3);
}
