//! Export-identity baseline for the 2026-12-01 beta-fix branch (plan D4).
//!
//! Renders a fixed set of synthetic mono/stereo sources (and, when the
//! private-fixture environment points at them, the two owner fixtures) in
//! every export format, then records for each output: the file's SHA-256,
//! the SHA-256 of the PCM the crate's own decoder reads back, and the
//! render report's measured loudness, true peak, rate and depth. No audio is
//! kept: renders go to a temporary directory and only the JSON is written.
//!
//! Opt-in (it needs the staged encoder and takes minutes):
//!
//! ```powershell
//! $env:YES_MASTER_EXPORT_BASELINE_OUT = "..\test-output\export-baseline\run.json"
//! cargo test --target-dir target\codex-rc --test export_baseline -- --ignored --nocapture
//! ```
//!
//! Compare two runs with any JSON/text diff. A file hash can legitimately
//! differ between runs only where a container embeds per-run data; the
//! decoded-PCM hash and the measurements must not. The run records whether
//! each file hash repeated within the same run so that case is visible.
#![cfg(feature = "app-runner")]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use yes_master_lib::{engine::*, export_format::ExportEncoding, *};

mod common;

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn pcm_hash(samples: &[f32]) -> String {
    let mut hasher = Sha256::new();
    for s in samples {
        hasher.update(s.to_bits().to_le_bytes());
    }
    format!("{:x}", hasher.finalize())
}

/// Deterministic LCG noise so the sources are identical on every machine.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

/// A short programme with tonal, percussive and noisy content, quiet and loud
/// sections, and distinct channels, so the chain's dynamics actually move.
fn write_synthetic(path: &Path, rate: u32, channels: u16, seconds: f32, spec: hound::WavSpec) {
    let mut writer = hound::WavWriter::create(path, spec).unwrap();
    let mut noise = Lcg(0x5EED_0000 + u64::from(rate) + u64::from(channels));
    let frames = (rate as f32 * seconds) as usize;
    for n in 0..frames {
        let t = n as f32 / rate as f32;
        let section = if (t % 4.0) < 2.0 { 0.25 } else { 0.7 };
        let beat = (t * 2.0).fract();
        let kick = (-beat * 18.0).exp() * (std::f32::consts::TAU * 55.0 * t).sin();
        let pad = 0.3 * (std::f32::consts::TAU * 220.0 * t).sin()
            + 0.2 * (std::f32::consts::TAU * 330.0 * t + 0.3).sin()
            + 0.1 * (std::f32::consts::TAU * 1_760.0 * t).sin();
        let hiss = noise.next() * 0.05 * (-(t * 8.0).fract() * 10.0).exp();
        for channel in 0..channels {
            let pan = if channel == 0 { 1.0 } else { 0.8 };
            let detune = if channel == 0 { 0.0 } else { 0.02 };
            let s = section
                * (0.6 * kick + pad * pan + hiss)
                * (1.0 + detune * (std::f32::consts::TAU * 0.5 * t).sin());
            let s = s.clamp(-1.0, 1.0);
            match (spec.sample_format, spec.bits_per_sample) {
                (hound::SampleFormat::Float, _) => writer.write_sample(s).unwrap(),
                (hound::SampleFormat::Int, 16) => writer
                    .write_sample((s * f32::from(i16::MAX)) as i16)
                    .unwrap(),
                (hound::SampleFormat::Int, 24) => {
                    writer.write_sample((s * 8_388_607.0) as i32).unwrap()
                }
                _ => unreachable!("unsupported synthetic spec"),
            }
        }
    }
    writer.finalize().unwrap();
}

struct Source {
    id: &'static str,
    path: PathBuf,
    private: bool,
}

fn synthetic_sources(dir: &Path) -> Vec<Source> {
    let cases: [(&str, u32, u16, f32, hound::SampleFormat, u16); 3] = [
        (
            "synthetic-mono-44k1-16",
            44_100,
            1,
            8.0,
            hound::SampleFormat::Int,
            16,
        ),
        (
            "synthetic-stereo-48k-24",
            48_000,
            2,
            8.0,
            hound::SampleFormat::Int,
            24,
        ),
        (
            "synthetic-stereo-96k-f32",
            96_000,
            2,
            4.0,
            hound::SampleFormat::Float,
            32,
        ),
    ];
    cases
        .iter()
        .map(|&(id, rate, channels, seconds, sample_format, bits)| {
            let path = dir.join(format!("{id}.wav"));
            write_synthetic(
                &path,
                rate,
                channels,
                seconds,
                hound::WavSpec {
                    channels,
                    sample_rate: rate,
                    bits_per_sample: bits,
                    sample_format,
                },
            );
            Source {
                id,
                path,
                private: false,
            }
        })
        .collect()
}

fn private_sources() -> Vec<Source> {
    let mut out = Vec::new();
    for (id, var) in [
        ("private-real", "AMS_REAL_FIXTURE_PATH"),
        ("private-bright", "AMS_BRIGHT_FIXTURE_PATH"),
    ] {
        if let Some(path) = std::env::var_os(var).map(PathBuf::from) {
            assert!(path.is_file(), "{var} is set but is not a file");
            out.push(Source {
                id,
                path,
                private: true,
            });
        }
    }
    out
}

fn encodings() -> Vec<(&'static str, ExportEncoding, Option<u16>)> {
    vec![
        ("wav-24", ExportEncoding::Wav, Some(24)),
        ("wav-16", ExportEncoding::Wav, Some(16)),
        ("wav-32f", ExportEncoding::Wav, Some(32)),
        ("flac", ExportEncoding::Flac, None),
        ("aiff", ExportEncoding::Aiff, None),
        ("mp3-320", ExportEncoding::Mp3 { bitrate_kbps: 320 }, None),
        ("m4a-256", ExportEncoding::M4a { bitrate_kbps: 256 }, None),
        ("aac-256", ExportEncoding::Aac { bitrate_kbps: 256 }, None),
        ("ogg-q6", ExportEncoding::Ogg { quality: 6 }, None),
    ]
}

/// Two settings shapes per source: the analysis recommendation as the app
/// seeds it, and a coloured variant that also forces sample-rate conversion
/// and a delivery profile (so SRC, dither and profile resolution are pinned).
fn settings_variants(analysis: &AnalysisResult) -> Vec<(&'static str, MasteringSettings)> {
    let mut recommended = analysis.recommended_universal.clone();
    recommended.advanced.source_profile = SourceProfile::from_analysis(analysis);

    let mut coloured = common::default_master_settings();
    coloured.preset = Preset::Loud;
    coloured.intensity = 0.8;
    coloured.eq_low_db = 2.0;
    coloured.eq_high_mid_db = -1.5;
    coloured.eq_sparkle_db = 1.0;
    coloured.delivery_profile = DeliveryProfile::Cd;
    coloured.source_lufs_integrated = Some(analysis.lufs_integrated);
    coloured.advanced.source_profile = SourceProfile::from_analysis(analysis);
    vec![("recommended", recommended), ("loud-cd", coloured)]
}

fn record(path: &Path, job_measurements: Option<&RenderedMeasurements>) -> serde_json::Value {
    let bytes = std::fs::read(path).unwrap();
    let decoded = decode::decode_full(path).unwrap();
    let m = job_measurements;
    serde_json::json!({
        "file_sha256": sha256_hex(&bytes),
        "file_bytes": bytes.len(),
        "decoded_pcm_sha256": pcm_hash(&decoded.samples),
        "decoded_frames": decoded.samples.len() / usize::from(decoded.channels.max(1)),
        "decoded_rate": decoded.sample_rate,
        "decoded_channels": decoded.channels,
        "report_lufs": m.map(|m| m.lufs_integrated),
        "report_true_peak_dbtp": m.map(|m| m.true_peak_dbtp),
        "report_lra_lu": m.map(|m| m.dynamic_range_lu),
        "report_rate": m.map(|m| m.sample_rate),
        "report_bit_depth": m.map(|m| m.bit_depth),
    })
}

#[test]
#[ignore = "opt-in D4 baseline: needs the staged encoder; set YES_MASTER_EXPORT_BASELINE_OUT"]
fn export_identity_baseline() {
    let out_json = PathBuf::from(
        std::env::var_os("YES_MASTER_EXPORT_BASELINE_OUT")
            .expect("set YES_MASTER_EXPORT_BASELINE_OUT to the JSON path to write"),
    );
    let temp = tempfile::tempdir().unwrap();
    let sources_dir = temp.path().join("sources");
    std::fs::create_dir_all(&sources_dir).unwrap();
    let mut sources = synthetic_sources(&sources_dir);
    sources.extend(private_sources());

    let mut tracks = BTreeMap::new();
    let mut synthetic_analyses = Vec::new();
    for source in &sources {
        let analysis = analyze_tracks_core_with_progress_sync(
            vec![AnalyzeRequest {
                id: TrackId(source.id.into()),
                path: source.path.to_string_lossy().into_owned(),
            }],
            |_, _| {},
        )
        .unwrap()
        .remove(0);
        let mut per_source = BTreeMap::new();
        per_source.insert(
            "source_analysis".to_string(),
            serde_json::json!({
                "lufs": analysis.lufs_integrated,
                "true_peak_dbtp": analysis.true_peak_dbtp,
                "lra_lu": analysis.dynamic_range_lu,
            }),
        );
        let variants = settings_variants(&analysis);
        for (variant, settings) in &variants {
            // The private fixtures are long; one settings variant is enough
            // to pin them, the synthetic set carries the variant matrix.
            if source.private && *variant != "recommended" {
                continue;
            }
            for (label, encoding, bits) in encodings() {
                let mut settings = settings.clone();
                if let Some(bits) = bits {
                    settings.advanced.bit_depth = Some(bits);
                }
                let out_dir = temp.path().join(format!("{}-{variant}-{label}", source.id));
                std::fs::create_dir_all(&out_dir).unwrap();
                let path = out_dir.join("master").with_extension(encoding.extension());
                let job = mastering_render_format_with_cancel(
                    analysis.track_id.clone(),
                    &source.path,
                    &settings,
                    &out_dir,
                    RenderKind::Master,
                    RenderJobOptions {
                        output_path: Some(&path),
                        ..Default::default()
                    },
                    encoding,
                )
                .unwrap_or_else(|e| panic!("{} {variant} {label}: {e}", source.id));
                let delivered = PathBuf::from(&job.output_paths[0]);
                let mut entry = record(&delivered, job.measurements.as_ref());
                // Render the same job a second time: a file hash that does
                // not repeat within one run is per-run container data, not
                // a change, and must be compared by decoded PCM instead.
                let again_dir = out_dir.join("again");
                std::fs::create_dir_all(&again_dir).unwrap();
                let again_path = again_dir
                    .join("master")
                    .with_extension(encoding.extension());
                let again = mastering_render_format_with_cancel(
                    analysis.track_id.clone(),
                    &source.path,
                    &settings,
                    &again_dir,
                    RenderKind::Master,
                    RenderJobOptions {
                        output_path: Some(&again_path),
                        ..Default::default()
                    },
                    encoding,
                )
                .unwrap();
                let again_bytes = std::fs::read(&again.output_paths[0]).unwrap();
                entry["file_hash_repeats_within_run"] = serde_json::Value::Bool(
                    sha256_hex(&again_bytes) == entry["file_sha256"].as_str().unwrap(),
                );
                per_source.insert(format!("{variant}/{label}"), entry);
                let _ = std::fs::remove_dir_all(&out_dir);
                eprintln!("baseline: {} {variant} {label}", source.id);
            }
        }
        if !source.private {
            synthetic_analyses.push((source.path.clone(), analysis));
        }
        tracks.insert(source.id.to_string(), serde_json::json!(per_source));
    }

    // One album of the three synthetic sources: per-track files and the
    // continuous file, WAV through the plan renderer and two encoded formats
    // through the album encoder, so Album final assembly is pinned too.
    let analyses: Vec<&AnalysisResult> = synthetic_analyses.iter().map(|(_, a)| a).collect();
    let plan = album::build_album_plan(
        "Baseline".into(),
        &analyses,
        &vec![1.0; analyses.len()],
        AlbumArc::default(),
        0.6,
    );
    let request = AlbumPlanRenderRequest {
        plan,
        tracks: synthetic_analyses
            .iter()
            .map(|(path, analysis)| AlbumTrackRenderInput {
                track_id: analysis.track_id.clone(),
                source_path: path.to_string_lossy().into_owned(),
                settings: common::default_master_settings(),
                override_album: false,
            })
            .collect(),
    };
    let mut album_records = BTreeMap::new();
    let wav = album_render::render_album_plan_impl(&request, &temp.path().join("album-wav"), None)
        .unwrap();
    album_records.insert(
        "wav/continuous".to_string(),
        record(Path::new(&wav.album_wav_path), None),
    );
    for (index, track) in wav.tracks.iter().enumerate() {
        album_records.insert(
            format!("wav/track-{index}"),
            record(Path::new(&track.output_path), None),
        );
    }
    for (label, encoding) in [
        ("flac", ExportEncoding::Flac),
        ("ogg-q6", ExportEncoding::Ogg { quality: 6 }),
    ] {
        let report = album_encoding::render_album(
            &request,
            &temp.path().join(format!("album-{label}")),
            None,
            None,
            Some("baseline"),
            encoding,
        )
        .unwrap();
        album_records.insert(
            format!("{label}/continuous"),
            record(Path::new(&report.album_wav_path), None),
        );
        for (index, track) in report.tracks.iter().enumerate() {
            album_records.insert(
                format!("{label}/track-{index}"),
                record(Path::new(&track.output_path), None),
            );
        }
    }
    tracks.insert(
        "album-synthetic".to_string(),
        serde_json::json!(album_records),
    );

    if let Some(parent) = out_json.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(
        &out_json,
        serde_json::to_vec_pretty(&serde_json::json!({
            "build_stamp": env!("YES_BUILD_STAMP"),
            "outputs": tracks,
        }))
        .unwrap(),
    )
    .unwrap();
    eprintln!("baseline written to {}", out_json.display());
}
