//! Repair R1: a chained Ogg muxed by an external tool keeps every section.
//!
//! S8 made a chained Ogg import whole, tested with files from the crate's own
//! encoder. An independent audit found that ffmpeg-muxed files, whose short
//! sections each fit in ONE audio page, still lost every section but the last
//! while the import reported the full length. The fixture here is exactly
//! that shape: three 0.2 s mono sine sections (330, 363 and 400 Hz, 48 kHz),
//! each a header page plus one audio page. How it was made is in
//! `tests/fixtures/formats/README.md`. Runs everywhere (no encoder needed).

use std::path::{Path, PathBuf};

use yes_master_lib::decode;

const RATE: u32 = 48_000;
/// Each section declares 0.2 s (granule 9,600).
const SECTION_FRAMES: usize = 9_600;
const SECTIONS: usize = 3;
const TONES: [f32; SECTIONS] = [330.0, 363.0, 400.0];

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/formats/chained-three-short.ogg")
}

/// Energy of `freq` in a mono buffer (Goertzel).
fn energy_at(samples: &[f32], freq: f32) -> f32 {
    let w = std::f32::consts::TAU * freq / RATE as f32;
    let coeff = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0_f32, 0.0_f32);
    for &x in samples {
        let s0 = x + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    s1 * s1 + s2 * s2 - coeff * s1 * s2
}

/// The middle of section `index`, away from its edges.
fn middle_of_section(samples: &[f32], index: usize) -> &[f32] {
    let start = index * SECTION_FRAMES + SECTION_FRAMES / 5;
    &samples[start..start + SECTION_FRAMES * 3 / 5]
}

#[test]
fn every_section_of_an_externally_muxed_chain_is_decoded() {
    let pcm = decode::decode_full(&fixture()).unwrap();
    assert_eq!((pcm.sample_rate, pcm.channels), (RATE, 1));
    let frames = pcm.samples.len();
    assert!(
        frames >= SECTIONS * SECTION_FRAMES,
        "decoded {frames} frames for three 9,600-frame sections: audio is missing"
    );
    // Each section's own tone, in its own place, and not quiet.
    for (index, &tone) in TONES.iter().enumerate() {
        let window = middle_of_section(&pcm.samples, index);
        let rms = (window.iter().map(|s| s * s).sum::<f32>() / window.len() as f32).sqrt();
        assert!(
            rms > 0.05,
            "section {} is near silent (rms {rms})",
            index + 1
        );
        let own = energy_at(window, tone);
        for &other in TONES.iter().filter(|&&t| t != tone) {
            assert!(
                own > 20.0 * energy_at(window, other),
                "section {} should be {tone} Hz, not {other} Hz",
                index + 1
            );
        }
    }
}

#[test]
fn the_waveform_draws_every_section() {
    let pcm = decode::decode_full(&fixture()).unwrap();
    let peaks = decode::decode_to_peaks(&fixture(), 300).unwrap();
    assert!(
        peaks.total_samples as usize >= SECTIONS * SECTION_FRAMES,
        "the waveform covers {} frames of a 28,800-frame file",
        peaks.total_samples
    );
    assert_eq!(peaks.total_samples as usize, pcm.samples.len());
    let pixels = &peaks.channels[0];
    for third in 0..SECTIONS {
        let part = &pixels[third * pixels.len() / SECTIONS..(third + 1) * pixels.len() / SECTIONS];
        let loudest = part.iter().copied().fold(0.0_f32, f32::max);
        assert!(
            loudest > 0.08,
            "waveform third {} is empty ({loudest})",
            third + 1
        );
    }
}

#[test]
fn the_import_duration_is_the_audio_that_is_delivered() {
    let path = fixture();
    let decoded = decode::decode_full(&path).unwrap().samples.len() as f64 / f64::from(RATE);
    let imported = tauri::async_runtime::block_on(yes_master_lib::files::import_tracks(vec![path
        .to_string_lossy()
        .into_owned()]))
    .unwrap();
    let shown = imported[0].duration_seconds.expect("duration");
    assert!(
        (shown - decoded).abs() < 0.01,
        "import shows {shown:.3} s but {decoded:.3} s of audio is delivered"
    );
}
