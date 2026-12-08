//! Beta-fix S8: a chained Ogg file (two complete Vorbis streams back to back)
//! imports whole, or fails with a clear message. Never a silent partial.
//!
//! The chained file is built here from two short, distinguishable Vorbis
//! streams made with the crate's own encoder, so these tests need the staged
//! encoder package (like the other encoded-format matrices). The section
//! compatibility rule itself is unit-tested in `decode.rs` without it.
#![cfg(feature = "app-runner")]

use std::path::Path;

use yes_master_lib::decode;
use yes_master_lib::export_encoding::{self, Encoder};
use yes_master_lib::export_format::ExportEncoding;

fn tone(rate: u32, seconds: f32, freq: f32, channels: u16) -> Vec<f32> {
    let frames = (rate as f32 * seconds) as usize;
    let mut out = Vec::with_capacity(frames * usize::from(channels));
    for n in 0..frames {
        let s = 0.5 * (std::f32::consts::TAU * freq * n as f32 / rate as f32).sin();
        for _ in 0..channels {
            out.push(s);
        }
    }
    out
}

fn vorbis(
    encoder: &Encoder,
    dir: &Path,
    name: &str,
    samples: &[f32],
    rate: u32,
    channels: u16,
) -> Vec<u8> {
    let encoded = export_encoding::write(
        encoder,
        &dir.join(name),
        samples,
        rate,
        channels,
        24,
        ExportEncoding::Ogg { quality: 6 },
        None,
    )
    .unwrap();
    std::fs::read(encoded.path).unwrap()
}

/// Ogg chaining is plain concatenation of complete physical streams whose
/// logical streams have different serial numbers (bytes 14..18 of a page).
fn chain(first: &[u8], second: &[u8]) -> Vec<u8> {
    assert_eq!(&first[..4], b"OggS");
    assert_eq!(&second[..4], b"OggS");
    assert_ne!(
        first[14..18],
        second[14..18],
        "the two streams need distinct serials"
    );
    [first, second].concat()
}

/// Energy of `freq` in an interleaved buffer's channel 0 (Goertzel).
fn energy_at(samples: &[f32], channels: usize, rate: u32, freq: f32) -> f32 {
    let w = std::f32::consts::TAU * freq / rate as f32;
    let coeff = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0_f32, 0.0_f32);
    for frame in samples.chunks_exact(channels) {
        let s0 = frame[0] + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    s1 * s1 + s2 * s2 - coeff * s1 * s2
}

#[test]
#[ignore = "requires the staged qualified encoder package"]
fn a_chained_ogg_decodes_and_draws_whole() {
    let encoder = Encoder::packaged().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let rate = 44_100;
    let first = vorbis(
        &encoder,
        dir.path(),
        "a.ogg",
        &tone(rate, 0.6, 440.0, 2),
        rate,
        2,
    );
    let second = vorbis(
        &encoder,
        dir.path(),
        "b.ogg",
        &tone(rate, 0.6, 1_500.0, 2),
        rate,
        2,
    );
    let path = dir.path().join("chained.ogg");
    std::fs::write(&path, chain(&first, &second)).unwrap();

    // Each section alone, for the expected length.
    let one = decode::decode_full(&dir.path().join("a.ogg")).unwrap();
    let one_frames = one.samples.len() / 2;

    let pcm = decode::decode_full(&path).unwrap();
    assert_eq!((pcm.sample_rate, pcm.channels), (rate, 2));
    let frames = pcm.samples.len() / 2;
    assert!(
        frames >= one_frames * 2 - 64,
        "decoded {frames} frames; one section alone is {one_frames}: the second section is missing"
    );
    // The second section's tone is really there, at the end.
    let tail = &pcm.samples[(frames - rate as usize / 4) * 2..];
    let head = &pcm.samples[..(rate as usize / 4) * 2];
    assert!(energy_at(tail, 2, rate, 1_500.0) > 100.0 * energy_at(tail, 2, rate, 440.0));
    assert!(energy_at(head, 2, rate, 440.0) > 100.0 * energy_at(head, 2, rate, 1_500.0));

    let peaks = decode::decode_to_peaks(&path, 1_200).unwrap();
    assert_eq!(
        peaks.total_samples as usize, frames,
        "the waveform covers the whole file"
    );
    // The waveform is drawn at the requested resolution over the whole file
    // (the container header alone describes only the first section).
    let pixels = &peaks.channels[0];
    assert!(
        (1_150..=1_250).contains(&pixels.len()),
        "{} waveform pixels for a 1200-pixel request",
        pixels.len()
    );
    let tail = &pixels[pixels.len() * 9 / 10..];
    let loudest_tail = tail.iter().copied().fold(0.0_f32, f32::max);
    assert!(
        loudest_tail > 0.3,
        "the waveform's end is the second tone, not silence ({loudest_tail})"
    );

    // The import shows the whole file's duration, not the first section's.
    let imported = tauri::async_runtime::block_on(yes_master_lib::files::import_tracks(vec![path
        .to_string_lossy()
        .into_owned()]))
    .unwrap();
    let shown = imported[0].duration_seconds.expect("duration");
    let decoded = frames as f64 / f64::from(rate);
    assert!(
        (shown - decoded).abs() < 0.01,
        "import shows {shown:.3} s for a {decoded:.3} s file"
    );
}

#[test]
#[ignore = "requires the staged qualified encoder package"]
fn a_chained_ogg_whose_sample_rate_changes_fails_clearly() {
    let encoder = Encoder::packaged().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let first = vorbis(
        &encoder,
        dir.path(),
        "a.ogg",
        &tone(44_100, 0.5, 440.0, 2),
        44_100,
        2,
    );
    let second = vorbis(
        &encoder,
        dir.path(),
        "b.ogg",
        &tone(48_000, 0.5, 1_500.0, 2),
        48_000,
        2,
    );
    let path = dir.path().join("chained-rates.ogg");
    std::fs::write(&path, chain(&first, &second)).unwrap();

    for err in [
        decode::decode_full(&path).map(|_| ()).unwrap_err(),
        decode::decode_to_peaks(&path, 1_200)
            .map(|_| ())
            .unwrap_err(),
    ] {
        let message = err.to_string();
        assert!(
            message.contains("different formats")
                && message.contains("44100 Hz stereo")
                && message.contains("48000 Hz stereo"),
            "unclear failure: {message}"
        );
    }
}

#[test]
#[ignore = "requires the staged qualified encoder package"]
fn a_chained_ogg_whose_channel_count_changes_fails_clearly() {
    let encoder = Encoder::packaged().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let first = vorbis(
        &encoder,
        dir.path(),
        "a.ogg",
        &tone(44_100, 0.5, 440.0, 2),
        44_100,
        2,
    );
    let second = vorbis(
        &encoder,
        dir.path(),
        "b.ogg",
        &tone(44_100, 0.5, 1_500.0, 1),
        44_100,
        1,
    );
    let path = dir.path().join("chained-channels.ogg");
    std::fs::write(&path, chain(&first, &second)).unwrap();
    let message = decode::decode_full(&path).unwrap_err().to_string();
    assert!(
        message.contains("44100 Hz stereo then 44100 Hz mono"),
        "{message}"
    );
}
