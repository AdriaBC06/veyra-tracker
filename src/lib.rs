// SPDX-License-Identifier: MIT
// Copyright (C) 2026 Adrià Bonnin Catalán
//! veyra-tracker: a text tracker (`.vtrk`) and a chip synthesiser. `std` only.
//!
//! ```
//! let song = veyra_tracker::tracker::Song::parse(include_str!("../examples/demo_loop.vtrk")).unwrap();
//! let pcm = song.render_loop(veyra_tracker::synth::SAMPLE_RATE);
//! let wav = veyra_tracker::wav::encode(&pcm, veyra_tracker::synth::SAMPLE_RATE);
//! assert!(wav.len() > 44);
//! ```

pub mod synth;
pub mod tracker;
pub mod wav;
