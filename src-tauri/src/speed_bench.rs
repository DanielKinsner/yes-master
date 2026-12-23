//! Opt-in timing of the waits a person sits through (speed hunt, 2026-12-08).
//! Never runs in CI: every test here is `#[ignore]` and does nothing without
//! `YES_SPEED_FILES`.
//!
//! ```text
//! YES_SPEED_FILES="a.wav;b.mp3" [YES_SPEED_RUNS=5] [YES_MASTER_LOGICAL_CORES=4] \
//!   cargo test --release --lib speed_bench -- --ignored --nocapture --test-threads=1
//! ```
//!
//! `YES_MASTER_LOGICAL_CORES` (test builds only) makes the shared offline
//! budget behave as on a machine with that many logical cores. Combine it
//! with a process affinity mask of the same width so the operating system
//! also runs the whole process on that many cores.
use crate::analysis::*;
use crate::types::*;
use std::path::Path;
use std::time::Instant;

fn files() -> Vec<String> {
    std::env::var("YES_SPEED_FILES")
        .unwrap_or_default()
        .split(';')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

fn runs() -> usize {
    std::env::var("YES_SPEED_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5)
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = values.len();
    if n == 0 {
        f64::NAN
    } else if n % 2 == 1 {
        values[n / 2]
    } else {
        0.5 * (values[n / 2 - 1] + values[n / 2])
    }
}

fn name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Rows of (stage, seconds per run), printed as medians with ranges.
struct Table(Vec<(&'static str, Vec<f64>)>);

impl Table {
    fn new() -> Self {
        Self(Vec::new())
    }
    fn add(&mut self, stage: &'static str, seconds: f64) {
        match self.0.iter_mut().find(|(s, _)| *s == stage) {
            Some((_, v)) => v.push(seconds),
            None => self.0.push((stage, vec![seconds])),
        }
    }
    fn time<T>(&mut self, stage: &'static str, f: impl FnOnce() -> T) -> T {
        let t = Instant::now();
        let out = f();
        self.add(stage, t.elapsed().as_secs_f64());
        out
    }
    fn print(&mut self, title: &str) {
        eprintln!("== {title}");
        for (stage, values) in &mut self.0 {
            let lo = values.iter().cloned().fold(f64::INFINITY, f64::min);
            let hi = values.iter().cloned().fold(0.0, f64::max);
            let n = values.len();
            eprintln!(
                "   {stage:<28} median {:>8.3} s  range {lo:.3}-{hi:.3}  n={n}",
                median(values)
            );
        }
    }
}

fn print_machine() {
    eprintln!(
        "available_parallelism={:?} YES_MASTER_LOGICAL_CORES={:?} offline_budget={}",
        std::thread::available_parallelism().map(|n| n.get()),
        std::env::var("YES_MASTER_LOGICAL_CORES").ok(),
        crate::peak_meter::offline_budget_for_bench(),
    );
}

/// The settings a fresh import exports with: Universal at 50%, the default
/// Streaming Universal delivery (48 kHz, 24-bit, -14 LUFS, -1 dBTP), and the
/// adaptive profile the app resolves from this track's analysis.
fn app_settings(result: &AnalysisResult, intensity: f32) -> MasteringSettings {
    let mut settings = crate::audio::bench_settings_for_speed(intensity);
    let store = crate::profile_store::SourceProfileStore::default();
    crate::engine::populate_profile_store(&store, std::slice::from_ref(result));
    let id = &result.track_id;
    let deep = store.get_deep(id);
    crate::profile_store::apply_resolved_profile(&mut settings, store.get(id), false);
    crate::profile_store::apply_resolved_confidence(&mut settings, deep.clone(), false);
    crate::profile_store::apply_resolved_compression_guards(
        &mut settings,
        deep,
        store.get_stand_down(id),
        false,
    );
    settings
}

#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_analysis_stages() {
    print_machine();
    for path in files() {
        let mut table = Table::new();
        for _ in 0..runs() {
            let total = Instant::now();
            let pcm = table.time("decode", || {
                crate::decode::decode_full(Path::new(&path)).unwrap()
            });
            let (s, rate, ch) = (&pcm.samples, pcm.sample_rate, pcm.channels);
            let chu = usize::from(ch);
            table.time("ebur128 I+LRA+TP", || {
                let mut ebu = ebur128::EbuR128::new(
                    u32::from(ch),
                    rate,
                    ebur128::Mode::I | ebur128::Mode::LRA | ebur128::Mode::TRUE_PEAK,
                )
                .unwrap();
                ebu.add_frames_f32(s).unwrap();
                (
                    ebu.loudness_global().unwrap(),
                    ebu.loudness_range().unwrap(),
                )
            });
            table.time("width+3band+zcr", || {
                (
                    compute_stereo_width(s, chu),
                    compute_spectral_balance(s, rate, chu),
                    compute_transient_density(s, chu),
                )
            });
            table.time("6-band Welch FFT", || {
                compute_spectral_balance_6band(s, rate, chu)
            });
            table.time("flux+corr+dr", || {
                (
                    compute_transient_flux(s, rate, chu),
                    compute_stereo_correlation(s, chu),
                    compute_dynamic_range_p95_p10(s, rate, chu),
                )
            });
            table.time("short-term max", || {
                compute_short_term_max_lufs(s, rate, ch)
            });
            table.time("31-band Welch FFT", || {
                compute_spectral_balance_31band(s, rate, chu)
            });
            table.time("deep window scan", || {
                crate::deep_analysis::scan_windows_with_progress(s, rate, chu, &mut |_| {})
            });
            table.add("sum of stages", total.elapsed().as_secs_f64());
            table.time("analyze_one (production)", || {
                analyze_one(TrackId("speed".into()), Path::new(&path), true).unwrap()
            });
            table.time("waveform (decode_to_peaks)", || {
                crate::decode::decode_to_peaks(Path::new(&path), 1200).unwrap()
            });
        }
        table.print(&format!("analysis: {}", name(&path)));
    }
}

fn diagnostics_lines(dir: &Path, needle: &str) -> Vec<String> {
    std::fs::read_to_string(dir.join("yes-master.log"))
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains(needle))
        .map(str::to_owned)
        .collect()
}

/// Parse "decode 42ms, chain 2053ms, tail+src 148ms, measure 1199ms, write
/// 109ms, total 3553ms" into the table.
fn add_render_line(table: &mut Table, line: &str) {
    for (label, stage) in [
        ("decode ", "  decode"),
        ("chain ", "  chain"),
        ("tail+src ", "  tail+src"),
        ("measure ", "  measure"),
        ("write ", "  write (+encode)"),
    ] {
        if let Some(at) = line.find(label) {
            let rest = &line[at + label.len()..];
            if let Some(ms) = rest.split("ms").next().and_then(|v| v.parse::<f64>().ok()) {
                table.add(stage, ms / 1000.0);
            }
        }
    }
}

#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_track_export() {
    print_machine();
    let log = tempfile::tempdir().unwrap();
    crate::diagnostics::init(log.path().to_path_buf());
    let encodings: Vec<(&str, crate::export_format::ExportEncoding)> =
        std::env::var("YES_SPEED_FORMATS")
            .unwrap_or_else(|_| "wav;mp3".into())
            .split(';')
            .filter_map(|f| {
                use crate::export_format::ExportEncoding as E;
                Some(match f {
                    "wav" => ("WAV 24-bit", E::Wav),
                    "mp3" => ("MP3 320", E::Mp3 { bitrate_kbps: 320 }),
                    "flac" => ("FLAC", E::Flac),
                    "m4a" => ("M4A 256", E::M4a { bitrate_kbps: 256 }),
                    _ => return None,
                })
            })
            .collect();
    for path in files() {
        let analysis = analyze_one(TrackId("speed".into()), Path::new(&path), true).unwrap();
        for (label, encoding) in &encodings {
            let mut table = Table::new();
            for run in 0..runs() {
                let out = tempfile::tempdir().unwrap();
                // A new intensity per run, as after a knob move.
                let settings = app_settings(&analysis, 0.5 + 0.05 * (run % 4) as f32);
                let before = diagnostics_lines(log.path(), "render Master job").len();
                table.time("export total", || {
                    crate::engine::mastering_render_format_with_cancel(
                        TrackId("speed".into()),
                        Path::new(&path),
                        &settings,
                        out.path(),
                        RenderKind::Master,
                        crate::engine::RenderJobOptions::default(),
                        *encoding,
                    )
                    .unwrap()
                });
                if let Some(line) = diagnostics_lines(log.path(), "render Master job").get(before) {
                    add_render_line(&mut table, line);
                }
            }
            table.print(&format!("track export {label}: {}", name(&path)));
        }
    }
}

/// Settings no earlier measurement in this process has seen: Universal at
/// 50%, Custom delivery, ceiling -1, and a loudness target a hundredth of a
/// dB away from every other, so no cache can answer for it. `priority` is
/// `None` for the switch off.
fn gain_staging_settings(
    analysis: &AnalysisResult,
    priority: Option<LoudnessPriority>,
) -> MasteringSettings {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut settings = app_settings(analysis, 0.5);
    settings.delivery_profile = DeliveryProfile::Custom;
    settings.advanced.lufs_offset_db = Some(-9.0 - 0.01 * n as f32);
    settings.advanced.ceiling_dbtp = Some(-1.0);
    settings.advanced.auto_gain_staging = priority.map(|priority| AutoGainStagingSettings {
        enabled: true,
        priority,
    });
    settings
}

/// Auto gain staging on (the 2026-12-08 review's speed set): the export with
/// nothing resolved and after audition has resolved the same settings, and
/// what the prepare job does after an edit once the audition worker has
/// settled it. `YES_SPEED_PRIORITIES="clean;reach"` (default `clean`).
#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_gain_staging_waits() {
    use crate::export_format::ExportEncoding;
    print_machine();
    let log = tempfile::tempdir().unwrap();
    crate::diagnostics::init(log.path().to_path_buf());
    let priorities: Vec<(&str, LoudnessPriority)> = std::env::var("YES_SPEED_PRIORITIES")
        .unwrap_or_else(|_| "clean".into())
        .split(';')
        .filter_map(|p| match p {
            "clean" => Some(("Clean", LoudnessPriority::Clean)),
            "reach" => Some(("Reach target", LoudnessPriority::ReachTarget)),
            _ => None,
        })
        .collect();
    let export = |path: &str, settings: &MasteringSettings| {
        let out = tempfile::tempdir().unwrap();
        crate::engine::mastering_render_format_with_cancel(
            TrackId("speed".into()),
            Path::new(path),
            settings,
            out.path(),
            RenderKind::Master,
            crate::engine::RenderJobOptions::default(),
            ExportEncoding::Wav,
        )
        .unwrap()
    };
    for path in files() {
        let analysis = analyze_one(TrackId("speed".into()), Path::new(&path), true).unwrap();
        let song = crate::audio::BenchSong::load(Path::new(&path));
        for (label, priority) in &priorities {
            let mut table = Table::new();
            for _ in 0..runs() {
                let off = gain_staging_settings(&analysis, None);
                table.time("export, switch off", || export(&path, &off));
                let cold = gain_staging_settings(&analysis, Some(*priority));
                table.time("export, on, nothing resolved", || export(&path, &cold));
                let warm = gain_staging_settings(&analysis, Some(*priority));
                table.time("  (audition resolves it)", || {
                    song.resolve_exact(&warm, ExportEncoding::Wav)
                });
                let reused = diagnostics_lines(log.path(), "already resolved in audition").len();
                table.time("export, on, after audition", || export(&path, &warm));
                // What that export pays to know the gains are for its audio.
                table.time("  (its content check alone)", || song.content_check());
                // 1 when that export took audition's resolution, 0 when it
                // searched for itself.
                table.add(
                    "  (reused: 1 = yes)",
                    (diagnostics_lines(log.path(), "already resolved in audition").len() - reused)
                        as f64,
                );
                let edit = gain_staging_settings(&analysis, Some(*priority));
                table.time("  (worker settles an edit)", || {
                    song.worker_settles(&edit, ExportEncoding::Wav)
                });
                table.time("prepare job after the worker", || {
                    song.prepare_level(&edit, ExportEncoding::Wav)
                });
            }
            table.print(&format!("gain staging {label}: {}", name(&path)));
        }
    }
}

/// A Reach target export whose search stops at its peak check and delivers
/// an earlier pass (the 2026-12-08 review's `perf-4`): that pass taken from
/// the buffers it was rendered into, against rendered a second time as
/// before. Both ways run in this one process, back to back. Targets that do
/// not end that way on a song are reported and skipped.
/// `YES_SPEED_TARGETS="-9;-11"` (default).
#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_reach_target_delivered_pass() {
    use crate::gain_staging::{render_export, render_keeping, DriveStop};
    print_machine();
    let targets: Vec<f32> = std::env::var("YES_SPEED_TARGETS")
        .unwrap_or_else(|_| "-9;-11".into())
        .split(';')
        .filter_map(|t| t.parse().ok())
        .collect();
    for path in files() {
        let analysis = analyze_one(TrackId("speed".into()), Path::new(&path), true).unwrap();
        let pcm = crate::decode::decode_full(Path::new(&path)).unwrap();
        for target in &targets {
            let mut settings =
                gain_staging_settings(&analysis, Some(LoudnessPriority::ReachTarget));
            settings.advanced.lufs_offset_db = Some(*target);
            let rate = settings.effective_sample_rate(pcm.sample_rate);
            let bits = settings.effective_bit_depth();
            let mut table = Table::new();
            let mut shape = None;
            for _ in 0..runs() {
                let mut twice = settings.clone();
                let rendered_twice = table.time("delivered pass rendered twice", || {
                    render_keeping(
                        &pcm.samples,
                        pcm.sample_rate,
                        pcm.channels,
                        &mut twice,
                        None,
                        rate,
                        bits,
                        0,
                        None,
                        &|_| {},
                    )
                    .unwrap()
                    .unwrap()
                });
                let mut kept = settings.clone();
                let delivered = table.time("delivered pass kept", || {
                    render_export(
                        &pcm.samples,
                        pcm.sample_rate,
                        pcm.channels,
                        &mut kept,
                        rate,
                        bits,
                        None,
                        &|_| {},
                    )
                    .unwrap()
                    .unwrap()
                });
                assert!(delivered.samples == rendered_twice.samples, "the same file");
                shape = Some((
                    delivered.stop,
                    delivered.passes,
                    delivered.delivered_pass,
                    delivered.history.clone(),
                ));
            }
            let (stop, passes, delivered_pass, history) = shape.unwrap();
            for (index, pass) in history.iter().enumerate() {
                println!(
                    "   pass {}: drive {:+.2} dB, {:.3} LUFS",
                    index + 1,
                    pass.drive_db,
                    pass.delivered_lufs
                );
            }
            let title = format!(
                "Reach target at {target}: {} ({stop:?}, {passes} passes, pass {} delivered)",
                name(&path),
                delivered_pass + 1
            );
            if stop == DriveStop::PeakCheck && delivered_pass + 1 < passes {
                table.print(&title);
            } else {
                println!("== {title}: the last pass is delivered, nothing to save");
            }
        }
    }
}

/// F09: audition's fast estimate (priority Clean) against the worker budget,
/// on real songs. The estimate splits a song into as many chunks as it has
/// worker threads at that moment, so its answer can differ between machines
/// and, on one machine, with whatever else borrows from the budget. Each
/// reading here is taken with the budget pinned (1 to 16 workers), next to
/// the exact result for the same settings. A measurement, not a timing.
/// `YES_SPEED_TARGETS="-9;-11;-14"` (default).
#[test]
#[ignore = "opt-in real-audio measurement; set YES_SPEED_FILES"]
fn estimate_against_the_worker_budget() {
    use crate::export_format::ExportEncoding;
    print_machine();
    let targets: Vec<f32> = std::env::var("YES_SPEED_TARGETS")
        .unwrap_or_else(|_| "-9;-11;-14".into())
        .split(';')
        .filter_map(|t| t.parse().ok())
        .collect();
    for path in files() {
        let analysis = analyze_one(TrackId("speed".into()), Path::new(&path), true).unwrap();
        let song = crate::audio::BenchSong::load(Path::new(&path));
        for target in &targets {
            let mut settings = gain_staging_settings(&analysis, Some(LoudnessPriority::Clean));
            settings.advanced.lufs_offset_db = Some(*target);
            let exact = song.resolve_exact(&settings, ExportEncoding::Wav);
            println!(
                "== the Clean estimate by worker budget: {} at {target}",
                name(&path)
            );
            println!(
                "   exact:      level in {:+.3} dB, drive {:+.3} dB",
                exact.level_in_db, exact.limiter_drive_db
            );
            let (mut drives, mut heard) = (Vec::new(), Vec::new());
            for budget in 1..=16_usize {
                let _pinned = crate::peak_meter::PinnedRangeBudget::pin(budget);
                let estimate = song
                    .estimate(&settings, ExportEncoding::Wav)
                    .expect("Clean has an estimate");
                let drive = estimate.resolution.gains.limiter_drive_db;
                let landing = 20.0 * estimate.landing_gain_lin.log10();
                println!(
                    "   budget {budget:2}: level in {:+.3} dB, drive {drive:+.3} dB, predicted landing {landing:+.3} dB, predicted {:.3} LUFS",
                    estimate.resolution.gains.level_in_db, estimate.resolution.delivered_lufs
                );
                drives.push(drive);
                heard.push(drive + landing);
            }
            let spread = |values: &[f32]| {
                values.iter().copied().fold(f32::NEG_INFINITY, f32::max)
                    - values.iter().copied().fold(f32::INFINITY, f32::min)
            };
            let from_exact = drives
                .iter()
                .map(|d| (d - exact.limiter_drive_db).abs())
                .fold(0.0_f32, f32::max);
            println!(
                "   across budgets 1 to 16: drive differs by {:.3} dB, drive plus predicted landing by {:.3} dB; furthest from the exact drive {:.3} dB",
                spread(&drives),
                spread(&heard),
                from_exact
            );
        }
    }
}

/// The one preview-worker ticket (the 2026-12-08 review's `perf-5`): how long
/// the Advanced line takes to show numbers that are already resolved while
/// the audition worker holds the ticket to measure another edit's level.
#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_ticket_waits() {
    use crate::export_format::ExportEncoding;
    print_machine();
    for path in files() {
        let analysis = analyze_one(TrackId("speed".into()), Path::new(&path), true).unwrap();
        let song = crate::audio::BenchSong::load(Path::new(&path));
        let mut table = Table::new();
        for _ in 0..runs() {
            let resolved = gain_staging_settings(&analysis, Some(LoudnessPriority::Clean));
            song.resolve_exact(&resolved, ExportEncoding::Wav);
            table.time("line, resolved, ticket free", || {
                song.advanced_line(&resolved, ExportEncoding::Wav)
            });
            // Just after the song is selected: its audio is not in the
            // prewarmed slot yet.
            table.time("line, resolved, before prewarm", || {
                song.advanced_line_before_prewarm(&resolved, ExportEncoding::Wav)
            });
            // The worker takes the ticket to measure another edit's level.
            let other = gain_staging_settings(&analysis, None);
            let busy = song.worker_measures_in_background(&other, ExportEncoding::Wav);
            table.time("line, resolved, ticket busy", || {
                song.advanced_line(&resolved, ExportEncoding::Wav)
            });
            table.time("  (the worker's measuring, rest)", || busy.join().unwrap());
            let other = gain_staging_settings(&analysis, None);
            let busy = song.worker_measures_in_background(&other, ExportEncoding::Wav);
            table.time("line, resolved, before prewarm, busy", || {
                song.advanced_line_before_prewarm(&resolved, ExportEncoding::Wav)
            });
            busy.join().unwrap();
        }
        table.print(&format!(
            "the Advanced line and the ticket: {}",
            name(&path)
        ));
    }
}

#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES (album = all files)"]
fn speed_album_export() {
    print_machine();
    let log = tempfile::tempdir().unwrap();
    crate::diagnostics::init(log.path().to_path_buf());
    let paths = files();
    let analyses: Vec<AnalysisResult> = paths
        .iter()
        .enumerate()
        .map(|(i, p)| analyze_one(TrackId(format!("t{i}")), Path::new(p), true).unwrap())
        .collect();
    let durations: Vec<f64> = paths
        .iter()
        .map(|p| {
            let pcm = crate::decode::decode_full(Path::new(p)).unwrap();
            pcm.samples.len() as f64 / f64::from(pcm.channels) / f64::from(pcm.sample_rate)
        })
        .collect();
    let refs: Vec<&AnalysisResult> = analyses.iter().collect();
    let plan =
        crate::album::build_album_plan("Speed".into(), &refs, &durations, AlbumArc::default(), 1.0);
    let tracks: Vec<crate::engine::AlbumTrackRenderInput> = paths
        .iter()
        .zip(&analyses)
        .map(|(p, a)| crate::engine::AlbumTrackRenderInput {
            track_id: a.track_id.clone(),
            source_path: p.clone(),
            settings: crate::audio::bench_settings_for_speed(0.5),
            override_album: false,
        })
        .collect();
    let request = crate::engine::AlbumPlanRenderRequest { plan, tracks };
    let mut table = Table::new();
    for _ in 0..runs() {
        let out = tempfile::tempdir().unwrap();
        table.time("album total", || {
            crate::album_render::render_album_plan_impl(&request, out.path(), None).unwrap()
        });
    }
    for line in diagnostics_lines(log.path(), "album") {
        eprintln!("   log: {}", line.split("[INFO] ").nth(1).unwrap_or(&line));
    }
    table.print(&format!("album export of {} tracks", paths.len()));
}

/// The MP3 step of an export, split: LAME encode, then the receipt (decode the
/// delivered bytes, BS.1770 and qualified peak). Uses the source at 48 kHz.
#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_mp3_stages() {
    print_machine();
    for path in files() {
        let pcm = crate::decode::decode_full(Path::new(&path)).unwrap();
        let samples = if pcm.sample_rate == 48_000 {
            pcm.samples.clone()
        } else {
            crate::sample_rate::convert_interleaved(
                &pcm.samples,
                pcm.sample_rate,
                48_000,
                pcm.channels,
            )
            .unwrap()
        };
        let mut table = Table::new();
        for _ in 0..runs() {
            let out = tempfile::tempdir().unwrap();
            let written = table.time("lame encode (write)", || {
                crate::mp3::write(
                    &out.path().join("speed.mp3"),
                    samples.iter().map(|s| Ok(s * 0.5)),
                    48_000,
                    pcm.channels,
                    320,
                    None,
                )
                .unwrap()
            });
            table.time("receipt (decode+measure)", || {
                crate::mp3::measure_details(&written, None).unwrap()
            });
        }
        table.print(&format!("mp3 step: {}", name(&path)));
    }
}

/// Launch with a restored session: the app analyses every restored track in
/// one batch (`analyze_tracks_incremental_sync`, as `analyze_tracks` does) and
/// draws each waveform as its analysis lands.
#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES to the session's tracks"]
fn speed_restore_session() {
    print_machine();
    let paths = files();
    let mut table = Table::new();
    for _ in 0..runs() {
        let requests: Vec<crate::engine::AnalyzeRequest> = paths
            .iter()
            .enumerate()
            .map(|(i, p)| crate::engine::AnalyzeRequest {
                id: TrackId(format!("t{i}")),
                path: p.clone(),
            })
            .collect();
        let started = Instant::now();
        let first_ready = std::sync::Mutex::new(None::<f64>);
        let results = crate::engine::analyze_tracks_incremental_sync(
            requests,
            |_, _, _, _, _| {},
            |_| {
                let mut first = first_ready.lock().unwrap();
                if first.is_none() {
                    *first = Some(started.elapsed().as_secs_f64());
                }
            },
        )
        .unwrap();
        table.add("first track ready", first_ready.lock().unwrap().unwrap());
        table.add("all tracks analysed", started.elapsed().as_secs_f64());
        assert_eq!(results.len(), paths.len());
        table.time("all waveforms (serial)", || {
            for p in &paths {
                crate::decode::decode_to_peaks(Path::new(p), 1200).unwrap();
            }
        });
    }
    table.print(&format!("restore session of {} tracks", paths.len()));
}

/// The qualified peak measurement of a real master, split: the finite-sinc
/// pass (its block grid and its serial refinement), the reconstruction-filter
/// pass, at one thread and at the budget. Uses the mastered delivery PCM.
#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_peak_parts() {
    print_machine();
    for path in files() {
        let pcm = crate::decode::decode_full(Path::new(&path)).unwrap();
        let analysis = analyze_one(TrackId("speed".into()), Path::new(&path), true).unwrap();
        let settings = app_settings(&analysis, 0.5);
        let ch = usize::from(pcm.channels);
        let mut rendered = pcm.samples.clone();
        let mut chain = crate::dsp::MasteringChain::new(pcm.sample_rate, ch, &settings);
        chain.process_interleaved(&mut rendered, ch);
        chain.flush_render_tail(&mut rendered, ch);
        let rate = settings.effective_sample_rate(pcm.sample_rate);
        let delivery = if rate == pcm.sample_rate {
            rendered
        } else {
            crate::sample_rate::convert_interleaved(&rendered, pcm.sample_rate, rate, pcm.channels)
                .unwrap()
        };
        let mut table = Table::new();
        for _ in 0..runs() {
            for (label, workers) in [("1 thread", 1usize), ("budget", 0)] {
                let report = crate::peak_meter::bench_parts(&delivery, ch, workers);
                for (stage, seconds) in report {
                    table.add(
                        match (label, stage) {
                            ("1 thread", "finite") => "finite pass, 1 thread",
                            ("1 thread", "lowpass") => "lowpass pass, 1 thread",
                            ("1 thread", "total") => "measure_source, 1 thread",
                            ("budget", "finite") => "finite pass, budget",
                            ("budget", "lowpass") => "lowpass pass, budget",
                            ("budget", "total") => "measure_source, budget",
                            (_, "refined") => "refined/examined blocks %",
                            _ => "other",
                        },
                        seconds,
                    );
                }
            }
        }
        table.print(&format!("peak meter: {}", name(&path)));
    }
}

/// The chain's three stages on one thread each, on the app's settings for
/// the file (the offline render runs them side by side, so the slowest one
/// sets the pace).
#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_chain_stages() {
    print_machine();
    for path in files() {
        let pcm = crate::decode::decode_full(Path::new(&path)).unwrap();
        let analysis = analyze_one(TrackId("speed".into()), Path::new(&path), true).unwrap();
        let ch = usize::from(pcm.channels);
        let mut table = Table::new();
        for run in 0..runs() {
            let settings = app_settings(&analysis, 0.5 + 0.05 * (run % 4) as f32);
            let mut samples = pcm.samples.clone();
            let mut chain = crate::dsp::MasteringChain::new(pcm.sample_rate, ch, &settings);
            let [eq, dynamics, limiter] = chain.bench_stage_seconds(&mut samples, ch);
            table.add("EQ", eq);
            table.add("dynamics", dynamics);
            table.add("limiter + gains", limiter);
        }
        table.print(&format!("chain stages: {}", name(&path)));
    }
}

/// Owner-option data only (nothing ships from this): how long LAME takes at
/// 320 kbps CBR for each quality setting the app could use. The app encoded at
/// `Quality::Best` through 0.9.5 and at `Quality::NearBest` (quality 2) from
/// 0.9.6, by the owner's choice; any other setting changes the MP3 bytes.
#[test]
#[ignore = "opt-in real-audio timing; set YES_SPEED_FILES"]
fn speed_lame_quality_options() {
    use mp3lame_encoder::{Bitrate, Builder, FlushGap, InterleavedPcm, Quality, VbrMode};
    for path in files() {
        let pcm = crate::decode::decode_full(Path::new(&path)).unwrap();
        assert_eq!(pcm.channels, 2);
        let samples = if pcm.sample_rate == 48_000 {
            pcm.samples.clone()
        } else {
            crate::sample_rate::convert_interleaved(&pcm.samples, pcm.sample_rate, 48_000, 2)
                .unwrap()
        };
        let mut table = Table::new();
        for _ in 0..runs() {
            for (label, quality) in [
                ("q0 Best (app to 0.9.5)", Quality::Best),
                ("q2 NearBest (app now)", Quality::NearBest),
                ("q3 VeryNice", Quality::VeryNice),
                ("q5 Good", Quality::Good),
            ] {
                let t = Instant::now();
                let mut encoder = Builder::new()
                    .unwrap()
                    .with_num_channels(2)
                    .unwrap()
                    .with_sample_rate(48_000)
                    .unwrap()
                    .with_brate(Bitrate::Kbps320)
                    .unwrap()
                    .with_quality(quality)
                    .unwrap()
                    .with_vbr_mode(VbrMode::Off)
                    .unwrap()
                    .build()
                    .unwrap();
                let mut out = Vec::new();
                for chunk in samples.chunks(8192) {
                    let input: Vec<f32> = chunk.iter().map(|s| s * 0.5).collect();
                    // The encoder writes into spare capacity; reserve as the
                    // app's writer does.
                    out.reserve(65_536);
                    encoder
                        .encode_to_vec(InterleavedPcm(&input), &mut out)
                        .unwrap();
                }
                out.reserve(65_536);
                encoder.flush_to_vec::<FlushGap>(&mut out).unwrap();
                table.add(label, t.elapsed().as_secs_f64());
            }
        }
        table.print(&format!("LAME 320 kbps encode: {}", name(&path)));
    }
}

/// Owner-option data only: how close each LAME quality's decoded MP3 stays to
/// the PCM it encoded (signal-to-error ratio over the aligned whole song).
/// Nothing ships from this.
#[test]
#[ignore = "opt-in real-audio comparison; set YES_SPEED_FILES"]
fn speed_lame_quality_accuracy() {
    use mp3lame_encoder::{Bitrate, Builder, FlushGap, InterleavedPcm, Quality, VbrMode};
    for path in files() {
        let pcm = crate::decode::decode_full(Path::new(&path)).unwrap();
        assert_eq!(pcm.channels, 2);
        let source: Vec<f32> = if pcm.sample_rate == 48_000 {
            pcm.samples.clone()
        } else {
            crate::sample_rate::convert_interleaved(&pcm.samples, pcm.sample_rate, 48_000, 2)
                .unwrap()
        }
        .iter()
        .map(|s| s * 0.5)
        .collect();
        let dir = tempfile::tempdir().unwrap();
        let mut decoded = Vec::new();
        for (label, quality) in [
            ("q0", Quality::Best),
            ("q2", Quality::NearBest),
            ("q3", Quality::VeryNice),
        ] {
            let mut encoder = Builder::new()
                .unwrap()
                .with_num_channels(2)
                .unwrap()
                .with_sample_rate(48_000)
                .unwrap()
                .with_brate(Bitrate::Kbps320)
                .unwrap()
                .with_quality(quality)
                .unwrap()
                .with_vbr_mode(VbrMode::Off)
                .unwrap()
                .build()
                .unwrap();
            let mut out = Vec::new();
            for chunk in source.chunks(8192) {
                out.reserve(65_536);
                encoder
                    .encode_to_vec(InterleavedPcm(chunk), &mut out)
                    .unwrap();
            }
            out.reserve(65_536);
            encoder.flush_to_vec::<FlushGap>(&mut out).unwrap();
            let file = dir.path().join(format!("{label}.mp3"));
            std::fs::write(&file, &out).unwrap();
            decoded.push((label, crate::decode::decode_full(&file).unwrap().samples));
        }
        // All three share LAME's encoder delay; find it once against the source.
        let reference = &decoded[0].1;
        let window = 48_000 * 2;
        let start = source.len() / 3;
        let best_lag = (0..4_000_usize)
            .min_by(|&a, &b| {
                let err = |lag: usize| -> f64 {
                    (0..window)
                        .map(|i| {
                            let d = f64::from(reference[start + 2 * lag + i])
                                - f64::from(source[start + i]);
                            d * d
                        })
                        .sum()
                };
                err(a).partial_cmp(&err(b)).unwrap()
            })
            .unwrap();
        let snr = |a: &[f32], lag: usize| -> f64 {
            let n = source.len().min(a.len().saturating_sub(2 * lag));
            let (mut signal, mut error) = (0.0_f64, 0.0_f64);
            for i in 0..n {
                let x = f64::from(source[i]);
                let d = f64::from(a[2 * lag + i]) - x;
                signal += x * x;
                error += d * d;
            }
            10.0 * (signal / error).log10()
        };
        eprintln!(
            "== LAME 320 kbps accuracy: {} (delay {best_lag} frames)",
            name(&path)
        );
        for (label, samples) in &decoded {
            eprintln!(
                "   {label}: signal-to-error {:.2} dB",
                snr(samples, best_lag)
            );
        }
        let q0 = &decoded[0].1;
        for (label, samples) in decoded.iter().skip(1) {
            let n = q0.len().min(samples.len());
            let (mut signal, mut diff) = (0.0_f64, 0.0_f64);
            for i in 0..n {
                signal += f64::from(q0[i]) * f64::from(q0[i]);
                let d = f64::from(samples[i]) - f64::from(q0[i]);
                diff += d * d;
            }
            eprintln!(
                "   {label} vs q0: difference {:.2} dB below the music",
                10.0 * (signal / diff).log10()
            );
        }
    }
}
