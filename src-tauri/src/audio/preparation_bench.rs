//! Opt-in Preview LUFS preparation timing on real audio. Never runs in CI:
//!
//! ```text
//! YES_MASTER_PREVIEW_BENCH="a.wav;b.wav" \
//!   [YES_MASTER_PREVIEW_BENCH_LOOP_SECS=600] [YES_MASTER_PREVIEW_BENCH_RUNS=4] \
//!   [YES_MASTER_PREVIEW_BENCH_DEVICE_RATE=48000] [YES_MASTER_PREVIEW_BENCH_FILE_RATE=96000] \
//!   cargo test --release --lib preview_preparation_bench -- --ignored --nocapture
//! ```
//!
//! Each run is one "adjustment": a new intensity, so the processed response
//! differs and both preparation caches miss, exactly as after a knob move.
use super::*;
use crate::types::{AdvancedSettings, DeliveryProfile, EqBandFrequencies, Preset};
use ebur128::{EbuR128, Mode};
use std::time::Instant;

pub(super) fn bench_settings(intensity: f32, file_rate: Option<u32>) -> MasteringSettings {
    let mut advanced = AdvancedSettings::default();
    let delivery_profile = if let Some(rate) = file_rate {
        advanced.target_sample_rate = Some(rate);
        advanced.lufs_offset_db = Some(-14.);
        advanced.ceiling_dbtp = Some(-1.);
        advanced.bit_depth = Some(24);
        DeliveryProfile::Custom
    } else {
        DeliveryProfile::StreamingUniversal
    };
    MasteringSettings {
        preset: Preset::Universal,
        intensity,
        eq_sub_db: 0.0,
        eq_low_db: 0.0,
        eq_low_mid_db: 0.0,
        eq_mid_db: 0.0,
        eq_high_mid_db: 0.0,
        eq_high_db: 0.0,
        eq_sparkle_db: 0.0,
        eq_bands: EqBandFrequencies::default(),
        volume_match: false,
        source_lufs_integrated: None,
        input_gain_db: 0.0,
        output_gain_db: 0.0,
        delivery_profile,
        album: None,
        advanced,
    }
}

fn env_num<T: std::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok().and_then(|v| v.parse().ok())
}

fn lufs(samples: &[f32], rate: u32, channels: u16) -> f64 {
    let mut meter = EbuR128::new(u32::from(channels), rate, Mode::I).unwrap();
    for chunk in samples.chunks(4096 * usize::from(channels)) {
        meter.add_frames_f32(chunk).unwrap();
    }
    meter.loudness_global().unwrap()
}

#[test]
#[ignore = "opt-in real-audio timing; set YES_MASTER_PREVIEW_BENCH"]
fn preview_preparation_bench() {
    let Ok(paths) = std::env::var("YES_MASTER_PREVIEW_BENCH") else {
        eprintln!("set YES_MASTER_PREVIEW_BENCH to one or more ';'-separated audio paths");
        return;
    };
    let runs: usize = env_num("YES_MASTER_PREVIEW_BENCH_RUNS").unwrap_or(4);
    let device_rate: u32 = env_num("YES_MASTER_PREVIEW_BENCH_DEVICE_RATE").unwrap_or(48_000);
    let file_rate: Option<u32> = env_num("YES_MASTER_PREVIEW_BENCH_FILE_RATE");
    let loop_secs: Option<f64> = env_num("YES_MASTER_PREVIEW_BENCH_LOOP_SECS");
    let stages = std::env::var("YES_MASTER_PREVIEW_BENCH_STAGES").is_ok();
    for path in paths.split(';').filter(|p| !p.is_empty()) {
        let decoded = crate::decode::decode_full(std::path::Path::new(path)).unwrap();
        let channels = decoded.channels;
        let rate = decoded.sample_rate;
        let mut samples = decoded.samples;
        if let Some(target) = loop_secs {
            let wanted = (target * f64::from(rate)) as usize * usize::from(channels);
            let original = samples.clone();
            while samples.len() < wanted {
                let take = (wanted - samples.len()).min(original.len());
                samples.extend_from_slice(&original[..take]);
            }
        }
        let seconds = samples.len() as f64 / f64::from(channels) / f64::from(rate);
        let pcm = PlaybackPcm {
            samples: Arc::new(samples),
            sample_rate: rate,
            channels,
        };
        let name = std::path::Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        println!(
            "== {name}: {seconds:.1} s, {channels} ch @ {rate} Hz -> file {} Hz -> device {device_rate} Hz | {} logical cores",
            bench_settings(0.5, file_rate).effective_sample_rate(rate),
            std::thread::available_parallelism().map_or(0, |n| n.get())
        );
        let files = Mutex::new(Cache::new(FILE_PCM_BUDGET));
        let devices = Mutex::new(Cache::new(PCM_BUDGET));
        let cancel = AtomicBool::new(false);
        for run in 0..runs {
            let intensity = 0.50 + 0.05 * run as f32;
            let settings = bench_settings(intensity, file_rate);
            let started = Instant::now();
            let result =
                measure_device_with_cache(&files, &devices, &pcm, &settings, device_rate, &cancel)
                    .unwrap();
            println!(
                "ADJUSTMENT run {run} intensity {intensity:.2}: {:.3} s | file_gain {:e} ({:08x}) device_gain {:e} ({:08x})",
                started.elapsed().as_secs_f64(),
                result.file_gain,
                result.file_gain.to_bits(),
                result.device_gain,
                result.device_gain.to_bits()
            );
        }
        if !stages {
            continue;
        }
        // Stage breakdown of one cold response, mirroring prepare_preview_audio,
        // PreparedDevicePcm::new and the two finishes.
        let settings = bench_settings(0.6, file_rate);
        let file_rate_hz = settings.effective_sample_rate(rate);
        let count = usize::from(channels);
        let t = Instant::now();
        let mut rendered = Vec::with_capacity(pcm.samples.len());
        let mut chain = crate::dsp::MasteringChain::new(rate, count, &settings);
        for block in pcm.samples.chunks(8192 * count) {
            let start = rendered.len();
            rendered.extend_from_slice(block);
            chain.process_interleaved(&mut rendered[start..], count);
        }
        chain.flush_render_tail(&mut rendered, count);
        let dsp = t.elapsed().as_secs_f64();
        {
            // Same render, each block through the pre-limiter half first.
            let mut split = Vec::with_capacity(pcm.samples.len());
            let mut chain = crate::dsp::MasteringChain::new(rate, count, &settings);
            let (mut before, mut after) = (0.0, 0.0);
            for block in pcm.samples.chunks(8192 * count) {
                let start = split.len();
                split.extend_from_slice(block);
                let t = Instant::now();
                for frame in split[start..].chunks_mut(count) {
                    chain.process_frame_before_limiter(frame);
                }
                before += t.elapsed().as_secs_f64();
                let t = Instant::now();
                for frame in split[start..].chunks_mut(count) {
                    chain.process_frame_from_limiter(frame);
                }
                after += t.elapsed().as_secs_f64();
            }
            chain.flush_render_tail(&mut split, count);
            let identical = split.len() == rendered.len()
                && split
                    .iter()
                    .zip(&rendered)
                    .all(|(a, b)| a.to_bits() == b.to_bits());
            println!(
                "DSP SPLIT before-limiter {before:.3} | limiter+gains {after:.3} | bit-identical {identical}"
            );
        }
        let t = Instant::now();
        let file_pcm = crate::sample_rate::convert_interleaved_cancellable(
            &rendered,
            rate,
            file_rate_hz,
            channels,
            || false,
        )
        .unwrap();
        let src_file = t.elapsed().as_secs_f64();
        let t = Instant::now();
        crate::peak_meter::measure(&file_pcm, count, || false).unwrap();
        let peak_file = t.elapsed().as_secs_f64();
        let t = Instant::now();
        lufs(&file_pcm, file_rate_hz, channels);
        let lufs_file = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let device_pcm = crate::sample_rate::convert_interleaved_cancellable(
            &file_pcm,
            file_rate_hz,
            device_rate,
            channels,
            || false,
        )
        .unwrap();
        let src_device = t.elapsed().as_secs_f64();
        let t = Instant::now();
        crate::peak_meter::measure(&device_pcm, count, || false).unwrap();
        let peak_device = t.elapsed().as_secs_f64();
        let t = Instant::now();
        lufs(&device_pcm, device_rate, channels);
        let lufs_device = t.elapsed().as_secs_f64();
        println!(
            "STAGES dsp {dsp:.3} | src->file {src_file:.3} | file peak {peak_file:.3} lufs {lufs_file:.3} | src->device {src_device:.3} | device peak {peak_device:.3} lufs {lufs_device:.3}"
        );
        let t = Instant::now();
        let file =
            crate::engine::prepare_preview_audio(&pcm.samples, rate, channels, &settings, None)
                .unwrap();
        let prepare = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let device = crate::device_preparation::PreparedDevicePcm::new(
            file.raw_pcm(),
            file_rate_hz,
            channels,
            device_rate,
            None,
        )
        .unwrap();
        let device_prepare = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let file_result = file.finish(&settings, None).unwrap();
        let file_verify = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let gain = applied_source_landing(file_result.gain_lin);
        let device_result = if gain == 1. {
            device
                .finish(1., settings.effective_ceiling_dbtp(), None)
                .unwrap()
        } else {
            let actual = file
                .device_pcm_with_landing(gain, device_rate, None)
                .unwrap();
            device
                .finish_converted_gain(
                    actual,
                    gain,
                    file_result.gain_lin / gain,
                    settings.effective_ceiling_dbtp(),
                    None,
                )
                .unwrap()
        };
        let device_verify = t.elapsed().as_secs_f64();
        println!(
            "PHASES file_prepare {prepare:.3} | device_prepare {device_prepare:.3} | file_verify {file_verify:.3} | device_verify {device_verify:.3} (source landing gain {gain})"
        );
        drop(device_result);
    }
}
