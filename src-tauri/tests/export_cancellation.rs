//! Beta-fix S7: Cancel works until an export has truly finished.
//!
//! Each test raises the cancel flag at exactly one render stage (through the
//! renderers' stage observer) and then checks the destination folder: no
//! output, no temporary file, an existing file at the chosen name and an
//! unrelated earlier render untouched, the source untouched, and the existing
//! cancelled status returned.
#![cfg(feature = "app-runner")]

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use yes_master_lib::engine::{
    mastering_render_format_staged, AlbumPlanRenderRequest, AlbumTrackRenderInput,
    RenderJobOptions, RenderStage,
};
use yes_master_lib::export_format::ExportEncoding;
use yes_master_lib::types::{JobStatus, RenderKind, TrackId};

mod common;

fn write_tone(path: &Path, sample_rate: u32, seconds: f32, channels: u16) {
    let spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    let frames = (sample_rate as f32 * seconds) as usize;
    for n in 0..frames {
        let t = n as f32 / sample_rate as f32;
        let s = 0.4 * (std::f32::consts::TAU * 330.0 * t).sin()
            + 0.2 * (std::f32::consts::TAU * 2_100.0 * t).sin();
        for _ in 0..channels {
            w.write_sample((s * 8_388_607.0) as i32).unwrap();
        }
    }
    w.finalize().unwrap();
}

/// Everything in `dir` (recursively), as (relative path, bytes).
fn snapshot(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.push((
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    std::fs::read(&path).unwrap(),
                ));
            }
        }
    }
    walk(dir, dir, &mut out);
    out.sort();
    out
}

struct Folder {
    _tmp: tempfile::TempDir,
    source: PathBuf,
    exports: PathBuf,
}

fn folder(source_rate: u32) -> Folder {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source.wav");
    write_tone(&source, source_rate, 1.5, 2);
    let exports = tmp.path().join("exports");
    std::fs::create_dir(&exports).unwrap();
    // An earlier render the user kept, and a file already at the name a
    // second export would choose: neither may be touched.
    std::fs::write(exports.join("earlier-master.wav"), b"earlier render").unwrap();
    Folder {
        _tmp: tmp,
        source,
        exports,
    }
}

fn cancel_at(stage: RenderStage, encoding: ExportEncoding, chosen_exists: bool) {
    // SRC only runs when the delivery rate differs from the source rate.
    let f = folder(44_100);
    let chosen = f
        .exports
        .join("chosen")
        .with_extension(encoding.extension());
    if chosen_exists {
        std::fs::write(&chosen, b"already here").unwrap();
    }
    let before_exports = snapshot(&f.exports);
    let before_source = std::fs::read(&f.source).unwrap();

    let mut settings = common::default_master_settings();
    settings.advanced.target_sample_rate = Some(48_000);
    settings.advanced.bit_depth = Some(24);
    let cancel = AtomicBool::new(false);
    let events: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let on_progress = |fraction: f32| events.borrow_mut().push(format!("progress {fraction}"));
    let on_stage = |at: RenderStage| {
        events.borrow_mut().push(format!("{at:?}"));
        if at == stage {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let job = mastering_render_format_staged(
        TrackId("cancel".into()),
        &f.source,
        &settings,
        &f.exports,
        RenderKind::Master,
        RenderJobOptions {
            on_progress: Some(&on_progress),
            output_path: Some(&chosen),
            job_id: Some("job-cancel"),
            cancel_flag: Some(&cancel),
        },
        encoding,
        &on_stage,
    )
    .unwrap_or_else(|e| panic!("{stage:?} {encoding:?}: cancelled render must not error: {e}"));

    let label = format!("{stage:?} / {encoding:?} / chosen exists {chosen_exists}");
    assert!(
        events.borrow().iter().any(|e| e == &format!("{stage:?}")),
        "{label}: the render never reached the stage"
    );
    assert!(matches!(job.status, JobStatus::Cancelled), "{label}");
    assert_eq!(job.job_id, "job-cancel", "{label}");
    assert!(job.output_paths.is_empty(), "{label}");
    assert_eq!(
        snapshot(&f.exports),
        before_exports,
        "{label}: the folder must be exactly as before (no output, no temp file, \
         nothing existing touched)"
    );
    assert_eq!(std::fs::read(&f.source).unwrap(), before_source, "{label}");
}

const TRACK_STAGES: [RenderStage; 6] = [
    RenderStage::Decode,
    RenderStage::Dsp,
    RenderStage::Tail,
    RenderStage::SampleRate,
    RenderStage::Verify,
    RenderStage::Write,
];

#[test]
fn cancel_at_every_track_stage_leaves_the_folder_untouched_wav() {
    for stage in TRACK_STAGES {
        cancel_at(stage, ExportEncoding::Wav, false);
        cancel_at(stage, ExportEncoding::Wav, true);
    }
}

#[test]
fn cancel_at_every_track_stage_leaves_the_folder_untouched_mp3() {
    for stage in TRACK_STAGES {
        cancel_at(stage, ExportEncoding::Mp3 { bitrate_kbps: 320 }, false);
        cancel_at(stage, ExportEncoding::Mp3 { bitrate_kbps: 320 }, true);
    }
}

#[test]
#[ignore = "requires the staged qualified encoder package"]
fn cancel_at_every_track_stage_leaves_the_folder_untouched_encoded_formats() {
    for encoding in [
        ExportEncoding::Flac,
        ExportEncoding::M4a { bitrate_kbps: 256 },
        ExportEncoding::Ogg { quality: 6 },
    ] {
        for stage in TRACK_STAGES {
            cancel_at(stage, encoding, false);
        }
    }
}

/// What raises the cancel flag in a gain staging export.
#[derive(Clone, Copy, Debug)]
enum CancelWhen {
    Never,
    Stage(RenderStage),
    /// The first progress report at or past this fraction: inside the gain
    /// staging render, between the Dsp and Write stages.
    Progress(f32),
}

/// One export with auto gain staging switched on. Returns the job, the
/// ordered events and whether the destination folder and source are exactly
/// as before.
fn gain_staged_export(when: CancelWhen) -> (yes_master_lib::types::RenderJob, Vec<String>, bool) {
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source.wav");
    write_tone(&source, 44_100, 6.0, 2);
    let exports = tmp.path().join("exports");
    std::fs::create_dir(&exports).unwrap();
    std::fs::write(exports.join("earlier-master.wav"), b"earlier render").unwrap();
    let chosen = exports.join("chosen.wav");
    let before_exports = snapshot(&exports);
    let before_source = std::fs::read(&source).unwrap();

    let mut settings = common::default_master_settings();
    settings.delivery_profile = yes_master_lib::types::DeliveryProfile::Custom;
    settings.advanced.lufs_offset_db = Some(-9.0);
    settings.advanced.ceiling_dbtp = Some(-1.0);
    settings.advanced.target_sample_rate = Some(48_000);
    settings.advanced.bit_depth = Some(24);
    settings.advanced.auto_gain_staging = Some(yes_master_lib::types::AutoGainStagingSettings {
        enabled: true,
        priority: yes_master_lib::types::LoudnessPriority::Clean,
    });
    let cancel = AtomicBool::new(false);
    let events: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let on_progress = |fraction: f32| {
        events.borrow_mut().push(format!("progress {fraction}"));
        if matches!(when, CancelWhen::Progress(at) if fraction >= at) {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let on_stage = |at: RenderStage| {
        events.borrow_mut().push(format!("{at:?}"));
        if matches!(when, CancelWhen::Stage(stage) if stage == at) {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let job = mastering_render_format_staged(
        TrackId("staged".into()),
        &source,
        &settings,
        &exports,
        RenderKind::Master,
        RenderJobOptions {
            on_progress: Some(&on_progress),
            output_path: Some(&chosen),
            job_id: Some("job-staged"),
            cancel_flag: Some(&cancel),
        },
        ExportEncoding::Wav,
        &on_stage,
    )
    .unwrap_or_else(|e| panic!("{when:?}: a gain staging export must not error: {e}"));
    let untouched =
        snapshot(&exports) == before_exports && std::fs::read(&source).unwrap() == before_source;
    (job, events.into_inner(), untouched)
}

/// Merge of the feature stack with the release line (2026-12-08): with auto
/// gain staging on, the export takes the gain staging render in place of the
/// three-lane chain render. Cancel must work on that path too: at each stage
/// it passes, and in the middle of its own work.
#[test]
fn cancel_with_auto_gain_staging_on_leaves_the_folder_untouched() {
    // Control: the same export, never cancelled, finishes, took the gain
    // staging render (its receipt line, and none of the plain render's Tail,
    // SampleRate or Verify stages) and reported progress on the way.
    let (job, events, _) = gain_staged_export(CancelWhen::Never);
    assert!(matches!(job.status, JobStatus::Done), "{events:?}");
    let line = job
        .measurements
        .as_ref()
        .and_then(|m| m.auto_gain_staging_digest.clone())
        .expect("the gain staging receipt line");
    assert!(line.starts_with("Auto gain staging: level in"), "{line}");
    assert_eq!(events[0], "progress 0", "{events:?}");
    assert_eq!(events[1], "Decode", "{events:?}");
    for stage in ["Tail", "SampleRate", "Verify"] {
        assert!(!events.iter().any(|e| e == stage), "{stage}: {events:?}");
    }
    let dsp = events.iter().position(|e| e == "Dsp").expect("Dsp stage");
    let write = events
        .iter()
        .position(|e| e == "Write")
        .expect("Write stage");
    let mid_render = events[dsp..write]
        .iter()
        .filter_map(|e| e.strip_prefix("progress ")?.parse::<f32>().ok())
        .any(|fraction| (0.2..1.0).contains(&fraction));
    assert!(mid_render, "no progress inside the render: {events:?}");

    for when in [
        CancelWhen::Stage(RenderStage::Decode),
        CancelWhen::Stage(RenderStage::Dsp),
        CancelWhen::Progress(0.2),
        CancelWhen::Stage(RenderStage::Write),
    ] {
        let (job, events, untouched) = gain_staged_export(when);
        assert!(
            matches!(job.status, JobStatus::Cancelled),
            "{when:?}: {events:?}"
        );
        assert_eq!(job.job_id, "job-staged", "{when:?}");
        assert!(job.output_paths.is_empty(), "{when:?}");
        assert!(
            untouched,
            "{when:?}: the folder must be exactly as before (no output, no temp file,              nothing existing touched)"
        );
        if let CancelWhen::Progress(_) = when {
            // Stopped inside the gain staging render, by its own cancel
            // checks: it never reported finishing, and the write never began.
            let furthest = events
                .iter()
                .filter_map(|e| e.strip_prefix("progress ")?.parse::<f32>().ok())
                .fold(0.0_f32, f32::max);
            assert!(furthest < 1.0, "the render ran to its end: {events:?}");
            assert!(!events.iter().any(|e| e == "Write"), "{events:?}");
        }
    }
}

#[test]
fn the_job_is_published_before_the_source_decode() {
    // The first progress event is what tells the interface which job Cancel
    // targets; it must come before the (uncancellable) decode starts.
    let f = folder(48_000);
    let events: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let on_progress = |fraction: f32| events.borrow_mut().push(format!("progress {fraction}"));
    let on_stage = |at: RenderStage| events.borrow_mut().push(format!("{at:?}"));
    let job = mastering_render_format_staged(
        TrackId("published".into()),
        &f.source,
        &common::default_master_settings(),
        &f.exports,
        RenderKind::Master,
        RenderJobOptions {
            on_progress: Some(&on_progress),
            output_path: Some(&f.exports.join("published.wav")),
            job_id: Some("job-published"),
            cancel_flag: None,
        },
        ExportEncoding::Wav,
        &on_stage,
    )
    .unwrap();
    assert!(matches!(job.status, JobStatus::Done));
    let events = events.into_inner();
    assert_eq!(events[0], "progress 0", "events: {events:?}");
    assert_eq!(events[1], "Decode", "events: {events:?}");
    assert_eq!(events.last().unwrap(), "progress 1", "events: {events:?}");
}

#[test]
fn cancel_during_album_assembly_leaves_no_album_and_keeps_earlier_files() {
    let tmp = tempfile::tempdir().unwrap();
    let mut tracks = Vec::new();
    let mut analyses = Vec::new();
    for i in 0..2 {
        let path = tmp.path().join(format!("song-{i}.wav"));
        write_tone(&path, 44_100, 1.0, 2);
        analyses.push(
            yes_master_lib::engine::analyze_tracks_core_with_progress_sync(
                vec![yes_master_lib::engine::AnalyzeRequest {
                    id: TrackId(format!("song-{i}")),
                    path: path.to_string_lossy().into_owned(),
                }],
                |_, _| {},
            )
            .unwrap()
            .remove(0),
        );
        tracks.push(AlbumTrackRenderInput {
            track_id: TrackId(format!("song-{i}")),
            source_path: path.to_string_lossy().into_owned(),
            settings: common::default_master_settings(),
            override_album: false,
        });
    }
    let refs: Vec<_> = analyses.iter().collect();
    let mut plan = yes_master_lib::album::build_album_plan(
        "Cancelled".into(),
        &refs,
        &[1.0, 1.0],
        yes_master_lib::types::AlbumArc::default(),
        0.6,
    );
    plan.delivery_sample_rate = Some(48_000);
    let request = AlbumPlanRenderRequest { plan, tracks };
    let out = tmp.path().join("albums");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(out.join("earlier-album.wav"), b"earlier album").unwrap();
    let before = snapshot(&out);

    let cancel = AtomicBool::new(false);
    let reached = RefCell::new(false);
    let on_stage = |at: RenderStage| {
        if at == RenderStage::AlbumAssembly {
            *reached.borrow_mut() = true;
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let report = yes_master_lib::album_render::render_album_plan_staged(
        &request,
        &out,
        None,
        Some(&cancel),
        Some("album-cancel"),
        &on_stage,
    )
    .unwrap();
    assert!(*reached.borrow(), "the render never reached assembly");
    assert!(matches!(report.status, JobStatus::Cancelled));
    assert_eq!(report.job_id, "album-cancel");
    assert_eq!(
        snapshot(&out),
        before,
        "a cancelled album leaves the folder exactly as it was"
    );
}
