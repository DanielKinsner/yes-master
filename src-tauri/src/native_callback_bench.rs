//! Opt-in, muted native callback evidence. Measures production MasteringSource
//! and meter work on a real CPAL output callback during whole-song preparation.
//! Separate probes cover callback timing and AudioPlayer lifecycle. Neither
//! certifies installed UI or listening.
use super::*;
use rodio::cpal::{self, traits::StreamTrait};
use serde_json::json;
use std::time::Instant;

/// Auto gain staging (plan Slice 5): time from a settings change to a settled
/// sound, against today's time to a settled loudness, on the production
/// AudioPlayer; Original/Mastered switching keeps the playhead; the line is
/// `Measuring` until the resolution applies, then exactly the cached
/// resolution; Volume Match still measures with the switch on. Muted.
#[test]
#[ignore = "muted production Mastered audition with auto gain staging; YES_MASTER_BENCH_MUTE, YES_MASTER_BENCH_FILE, YES_MASTER_GAIN_STAGING_REPORT"]
fn mastering_quality_auto_gain_staging_live() {
    assert!(std::env::var_os("YES_MASTER_BENCH_MUTE").is_some());
    let source = PathBuf::from(std::env::var("YES_MASTER_BENCH_FILE").unwrap());
    let output = PathBuf::from(std::env::var("YES_MASTER_GAIN_STAGING_REPORT").unwrap());
    assert!(!output.exists());
    let player = AudioPlayer::new();
    let track = TrackId("native-auto-gain-staging".into());
    // The app analyses a song before it can be mastered; the analysis
    // populates the profile store, which supplies level in at once (rule 8).
    let analysis = crate::analysis::analyze_one(track.clone(), &source, false).unwrap();
    crate::engine::populate_profile_store(&player.profile_store(), std::slice::from_ref(&analysis));
    let wait = |check: &dyn Fn(&PlaybackSnapshot) -> bool, seconds| {
        let start = Instant::now();
        loop {
            let snapshot = player.snapshot().unwrap();
            assert!(
                snapshot.playback_error.is_none() && !snapshot.device_lost,
                "{snapshot:?}"
            );
            if check(&snapshot) {
                return snapshot;
            }
            assert!(
                start.elapsed() < Duration::from_secs(seconds),
                "{snapshot:?}"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let settled_sound = |s: &PlaybackSnapshot| {
        !s.landing_pending
            && s.is_playing
            && s.requested_output_revision != 0
            && s.applied_output_revision == s.requested_output_revision
    };
    let gain_settled = |s: &PlaybackSnapshot| {
        matches!(
            s.auto_gain_staging,
            Some(AutoGainStagingReadout::Settled { .. })
        )
    };
    let mut settings = tests::settings_with_intensity(0.75);
    settings.advanced.compression_density = None;
    settings.preset = Preset::Universal;
    settings.delivery_profile = DeliveryProfile::Custom;
    settings.advanced.lufs_offset_db = Some(-11.0);
    settings.advanced.ceiling_dbtp = Some(-1.0);
    let mut rows = Vec::new();

    // Today: a cold Mastered start, then a target edit with the switch off.
    let start = Instant::now();
    player
        .play_master(track.clone(), &source, settings.clone(), 30., true, false)
        .unwrap();
    wait(&settled_sound, 300);
    rows.push(json!({"event":"cold_start_switch_off","settled_s":start.elapsed().as_secs_f64()}));
    for target in [-9.0, -14.0] {
        settings.advanced.lufs_offset_db = Some(target);
        let start = Instant::now();
        let before = player.snapshot().unwrap();
        player.update_chain(settings.clone(), true, false).unwrap();
        wait(
            &|s| settled_sound(s) && s.requested_output_revision > before.requested_output_revision,
            300,
        );
        rows.push(
            json!({"event":"today_target_edit","switch":"off","target":target,
            "settled_sound_s":start.elapsed().as_secs_f64()}),
        );
    }

    // The switch turns on: Measuring at once, then the resolution.
    settings.advanced.lufs_offset_db = Some(-9.0);
    settings.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
        enabled: true,
        priority: LoudnessPriority::Clean,
    });
    let mut readouts = Vec::new();
    for (event, target, priority) in [
        ("switch_on", -9.0, LoudnessPriority::Clean),
        ("target_edit", -14.0, LoudnessPriority::Clean),
        ("target_edit", -11.0, LoudnessPriority::Clean),
        ("priority_edit", -11.0, LoudnessPriority::ReachTarget),
    ] {
        settings.advanced.lufs_offset_db = Some(target);
        settings.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
            enabled: true,
            priority,
        });
        let start = Instant::now();
        let before = player.snapshot().unwrap();
        player.update_chain(settings.clone(), true, false).unwrap();
        let first = wait(
            &|s| {
                s.requested_output_revision > before.requested_output_revision || s.landing_pending
            },
            10,
        );
        // Slice 8 (F2): the estimate playing, meaning its line is up and the
        // output has emitted the coefficients that carry it.
        let estimate = wait(
            &|s| {
                matches!(
                    s.auto_gain_staging,
                    Some(AutoGainStagingReadout::Estimated { .. })
                        | Some(AutoGainStagingReadout::Settled { .. })
                ) && s.requested_output_revision > before.requested_output_revision
                    && s.applied_output_revision == s.requested_output_revision
            },
            600,
        );
        let estimate_s = start.elapsed().as_secs_f64();
        let settled = wait(&|s| gain_settled(s) && settled_sound(s), 600);
        let seconds = start.elapsed().as_secs_f64();
        readouts.push(settled.auto_gain_staging);
        rows.push(
            json!({"event":event,"switch":"on","target":target,"priority":format!("{priority:?}"),
            "first_readout":format!("{:?}",first.auto_gain_staging),
            "estimate_playing_s":estimate_s,
            "estimate_readout":format!("{:?}",estimate.auto_gain_staging),
            "settled_sound_s":seconds,"readout":format!("{:?}",settled.auto_gain_staging)}),
        );
    }

    // Back to a resolution made before: the cache settles it at once.
    settings.advanced.lufs_offset_db = Some(-9.0);
    settings.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
        enabled: true,
        priority: LoudnessPriority::Clean,
    });
    let start = Instant::now();
    let before = player.snapshot().unwrap();
    player.update_chain(settings.clone(), true, false).unwrap();
    let settled = wait(
        &|s| {
            gain_settled(s)
                && settled_sound(s)
                && s.requested_output_revision > before.requested_output_revision
        },
        600,
    );
    assert_eq!(
        settled.auto_gain_staging, readouts[0],
        "the same settings, the same line"
    );
    rows.push(json!({"event":"revisit_cached","settled_sound_s":start.elapsed().as_secs_f64()}));

    // Original/Mastered keeps the playhead, and Mastered returns settled.
    for mastered in [false, true, false, true] {
        let before = player.snapshot().unwrap();
        let start = Instant::now();
        if mastered {
            player
                .play_master(
                    track.clone(),
                    &source,
                    settings.clone(),
                    before.position_sec,
                    true,
                    false,
                )
                .unwrap();
        } else {
            player
                .play_track(track.clone(), &source, before.position_sec)
                .unwrap();
        }
        let after = wait(
            &|s| s.play_generation > before.play_generation && s.is_playing,
            10,
        );
        assert!(
            after.position_sec >= before.position_sec - 0.01,
            "{before:?} {after:?}"
        );
        if mastered {
            let settled = wait(&|s| gain_settled(s) && settled_sound(s), 600);
            assert_eq!(settled.auto_gain_staging, readouts[0]);
        } else {
            assert_eq!(after.auto_gain_staging, None, "Original has no line");
        }
        rows.push(
            json!({"event":"ab","mastered":mastered,"observed_s":start.elapsed().as_secs_f64(),
            "before":before.position_sec,"after":after.position_sec}),
        );
    }

    // Volume Match with the switch on (Volume Match and the export-loudness
    // preview are exclusive in the app).
    settings.volume_match = true;
    settings.source_lufs_integrated = Some(analysis.lufs_integrated);
    let start = Instant::now();
    let before = player.snapshot().unwrap();
    player.update_chain(settings.clone(), false, false).unwrap();
    let settled = wait(
        &|s| {
            gain_settled(s)
                && settled_sound(s)
                && s.requested_output_revision > before.requested_output_revision
        },
        600,
    );
    assert_eq!(settled.auto_gain_staging, readouts[0]);
    rows.push(json!({"event":"volume_match_on","settled_sound_s":start.elapsed().as_secs_f64()}));

    player.stop();
    wait(&|s| !s.is_loaded || s.track_id.is_none(), 10);
    std::fs::write(
        &output,
        serde_json::to_vec_pretty(&json!({"status":"complete",
            "scope":"muted production AudioPlayer on this PC's default output; settled = no landing pending and the emitted output revision equals the requested one; not DAC/speaker latency or listening",
            "source":source.file_name().map(|n| n.to_string_lossy().to_string()),"rows":rows}))
        .unwrap(),
    )
    .unwrap();
}

#[test]
#[ignore = "diagnose native default/fallback configuration without changing device preferences; YES_MASTER_DEVICE_OPEN_REPORT"]
fn mastering_quality_device_open_matrix() {
    let path = PathBuf::from(std::env::var("YES_MASTER_DEVICE_OPEN_REPORT").unwrap());
    assert!(!path.exists());
    let host = cpal::default_host();
    let default_name = host.default_output_device().unwrap().name().unwrap();
    let mut rows = Vec::new();
    for device in host.output_devices().unwrap() {
        let name = device.name().unwrap();
        let advertised = device.default_output_config().map(|c| format!("{c:?}"));
        let opened = output_route::open_device(&device);
        let result = match opened {
            Ok(output) => json!({"opened":true,"actual":format!("{:?}",output.config)}),
            Err(error) => json!({"opened":false,"error":error.to_string()}),
        };
        rows.push(json!({"device":name,"is_default":name==default_name,
            "advertised":format!("{advertised:?}"),"result":result}));
    }
    std::fs::write(path, serde_json::to_vec_pretty(&json!({"status":"complete",
        "scope":"empty production mixer opens and closes each route; no preference changes or listening proof",
        "rows":rows})).unwrap()).unwrap();
}

#[test]
#[ignore = "muted production Mastered cascade, playing/paused rate edits and A/B over restored source"]
fn mastering_quality_mastered_rate_lifecycle() {
    use sha2::Digest;
    assert!(std::env::var_os("YES_MASTER_BENCH_MUTE").is_some());
    let source = PathBuf::from(std::env::var("YES_MASTER_BENCH_FILE").unwrap());
    let output = PathBuf::from(std::env::var("YES_MASTER_LIFECYCLE_REPORT").unwrap());
    assert!(!output.exists());
    let player = AudioPlayer::new();
    let track = TrackId("native-mastered-conversion".into());
    let wait = |check: &dyn Fn(&PlaybackSnapshot) -> bool, seconds| {
        let start = Instant::now();
        loop {
            let snapshot = player.snapshot().unwrap();
            assert!(
                snapshot.playback_error.is_none() && !snapshot.device_lost,
                "{snapshot:?}"
            );
            if check(&snapshot) {
                return snapshot;
            }
            assert!(
                start.elapsed() < Duration::from_secs(seconds),
                "{snapshot:?}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let mut rows = Vec::new();
    let mut settings = tests::settings_with_intensity(0.75);
    settings.delivery_profile = DeliveryProfile::Custom;
    settings.advanced.target_sample_rate = Some(96000);
    settings.advanced.lufs_offset_db = Some(-14.);
    settings.advanced.bit_depth = Some(32);
    let start = Instant::now();
    player
        .play_master(track.clone(), &source, settings.clone(), 30., false, false)
        .unwrap();
    let accepted = start.elapsed().as_secs_f64();
    wait(
        &|s| s.is_playing && s.position_sec > 30.03 && s.peak_dbfs > SILENCE_DBFS,
        3,
    );
    rows.push(json!({"event":"cold_mastered_without_landing","accepted_s":accepted,"first_meter_s":start.elapsed().as_secs_f64()}));
    for paused in [false, true] {
        if paused {
            player.pause();
            wait(&|s| !s.is_playing, 3);
        }
        for file_rate in [44100, 48000, 96000] {
            let before = player.snapshot().unwrap();
            settings.advanced.target_sample_rate = Some(file_rate);
            let start = Instant::now();
            player.update_chain(settings.clone(), false, false).unwrap();
            let after = wait(
                &|s| s.play_generation > before.play_generation && s.is_playing != paused,
                3,
            );
            assert!(after.position_sec >= before.position_sec - 0.01);
            if paused {
                assert!((after.position_sec - before.position_sec).abs() < 0.01);
                std::thread::sleep(Duration::from_millis(100));
                assert!(!player.snapshot().unwrap().is_playing);
            }
            rows.push(json!({"event":"rate_edit","rate":file_rate,"paused":paused,"observed_s":start.elapsed().as_secs_f64(),
                "before":before.position_sec,"after":after.position_sec}));
        }
    }
    player.seek(90.).unwrap();
    wait(&|s| !s.is_playing && (s.position_sec - 90.).abs() < 0.01, 3);
    let start = Instant::now();
    player.resume();
    wait(
        &|s| s.is_playing && s.position_sec > 90.03 && s.peak_dbfs > SILENCE_DBFS,
        3,
    );
    rows.push(json!({"event":"paused_seek_resume","observed_s":start.elapsed().as_secs_f64()}));
    for mastered in [false, true, false, true] {
        let before = player.snapshot().unwrap();
        let start = Instant::now();
        if mastered {
            player
                .play_master(
                    track.clone(),
                    &source,
                    settings.clone(),
                    before.position_sec,
                    false,
                    false,
                )
                .unwrap();
        } else {
            player
                .play_track(track.clone(), &source, before.position_sec)
                .unwrap();
        }
        let after = wait(
            &|s| s.play_generation > before.play_generation && s.is_playing,
            3,
        );
        assert!(after.position_sec >= before.position_sec - 0.01);
        rows.push(
            json!({"event":"ab","mastered":mastered,"observed_s":start.elapsed().as_secs_f64(),
            "before":before.position_sec,"after":after.position_sec}),
        );
    }
    let start = Instant::now();
    player.update_chain(settings.clone(), true, false).unwrap();
    wait(&|s| s.landing_pending, 3);
    let first_pending = start.elapsed().as_secs_f64();
    wait(&|s| !s.landing_pending && s.is_playing, 180);
    let prepared_s = start.elapsed().as_secs_f64();
    let applied = wait(
        &|s| {
            !s.landing_pending
                && s.requested_output_revision != 0
                && s.applied_output_revision == s.requested_output_revision
        },
        3,
    );
    rows.push(json!({"event":"first_landing_preparation","first_pending_s":first_pending,"settled_snapshot_s":prepared_s,
        "output_applied_s":start.elapsed().as_secs_f64(),"revision":applied.applied_output_revision}));
    for target in [-23., -14.] {
        settings.advanced.lufs_offset_db = Some(target);
        let start = Instant::now();
        let before = player.snapshot().unwrap().position_sec;
        player.update_chain(settings.clone(), true, false).unwrap();
        std::thread::sleep(Duration::from_millis(75));
        wait(
            &|s| !s.landing_pending && s.is_playing && s.position_sec > before,
            180,
        );
        let prepared_s = start.elapsed().as_secs_f64();
        let applied = wait(
            &|s| !s.landing_pending && s.applied_output_revision == s.requested_output_revision,
            3,
        );
        rows.push(json!({"event":"target_edit","target":target,"settled_snapshot_s":prepared_s,
            "output_applied_s":start.elapsed().as_secs_f64(),"revision":applied.applied_output_revision}));
    }
    player.pause();
    let before = wait(&|s| !s.is_playing, 3);
    settings.advanced.lufs_offset_db = Some(-23.);
    player.update_chain(settings.clone(), true, false).unwrap();
    let paused = wait(
        &|s| {
            !s.is_playing
                && !s.landing_pending
                && s.requested_output_revision > before.requested_output_revision
        },
        3,
    );
    std::thread::sleep(Duration::from_millis(100));
    assert_ne!(
        paused.requested_output_revision, paused.applied_output_revision,
        "a paused cache hit must not claim its samples have been emitted"
    );
    let start = Instant::now();
    player.resume();
    let applied = wait(
        &|s| s.is_playing && s.applied_output_revision == paused.requested_output_revision,
        3,
    );
    rows.push(json!({"event":"paused_cached_target_resume","paused_requested_revision":paused.requested_output_revision,
        "paused_applied_revision":paused.applied_output_revision,"output_applied_s":start.elapsed().as_secs_f64(),"revision":applied.applied_output_revision}));
    player.stop();
    wait(&|s| !s.is_loaded, 3);
    std::fs::write(output,serde_json::to_vec_pretty(&json!({"status":"complete",
        "scope":"muted actual Mastered production rate route; separate measurement/output-revision snapshots under research load; application output, not DAC latency; no device-cap/installed/listening claim",
        "source_sha256":format!("{:x}",sha2::Sha256::digest(std::fs::read(source).unwrap())),"rows":rows})).unwrap()).unwrap();
}

#[test]
#[ignore = "muted production Original playback, seek and device changes over a restored source"]
fn mastering_quality_original_native_lifecycle() {
    use sha2::Digest;
    assert!(std::env::var_os("YES_MASTER_BENCH_MUTE").is_some());
    let source = PathBuf::from(std::env::var("YES_MASTER_BENCH_FILE").unwrap());
    let output = PathBuf::from(std::env::var("YES_MASTER_LIFECYCLE_REPORT").unwrap());
    assert!(!output.exists());
    let player = AudioPlayer::new();
    let track = TrackId("native-original-conversion".into());
    let wait = |check: &dyn Fn(&PlaybackSnapshot) -> bool| {
        let start = Instant::now();
        loop {
            let snapshot = player.snapshot().unwrap();
            assert!(
                snapshot.playback_error.is_none() && !snapshot.device_lost,
                "{snapshot:?}"
            );
            if check(&snapshot) {
                return snapshot;
            }
            assert!(start.elapsed() < Duration::from_secs(3), "{snapshot:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let mut rows = Vec::new();
    let start = Instant::now();
    player.play_track(track.clone(), &source, 30.).unwrap();
    let accepted = start.elapsed().as_secs_f64();
    wait(&|s| s.is_playing && s.position_sec > 30.03 && s.peak_dbfs > SILENCE_DBFS);
    rows.push(json!({"event":"cold_original_and_meter","accepted_s":accepted,"observed_s":start.elapsed().as_secs_f64()}));
    let start = Instant::now();
    player.seek(65.).unwrap();
    wait(&|s| s.is_playing && s.position_sec > 65.03 && s.peak_dbfs > SILENCE_DBFS);
    rows.push(json!({"event":"playing_seek","observed_s":start.elapsed().as_secs_f64()}));
    player.pause();
    wait(&|s| !s.is_playing);
    player.seek(90.).unwrap();
    wait(&|s| !s.is_playing && (s.position_sec - 90.).abs() < 0.05);
    let start = Instant::now();
    player.resume();
    wait(&|s| s.is_playing && s.position_sec > 90.03);
    rows.push(json!({"event":"paused_seek_resume","observed_s":start.elapsed().as_secs_f64()}));
    let before = player.snapshot().unwrap();
    let start = Instant::now();
    player
        .play_track(track.clone(), &source, before.position_sec)
        .unwrap();
    let after = wait(&|s| s.play_generation > before.play_generation && s.is_playing);
    assert!(after.position_sec >= before.position_sec - 0.05);
    rows.push(
        json!({"event":"same_source_swap","observed_s":start.elapsed().as_secs_f64(),
        "before":before.position_sec,"after":after.position_sec}),
    );
    let device = player
        .list_output_devices()
        .unwrap()
        .into_iter()
        .find(|d| d.is_default)
        .unwrap();
    for selection in [Some(device.id), None] {
        let start = Instant::now();
        player.set_output_device(selection.clone()).unwrap();
        wait(&|s| !s.is_loaded && !s.is_playing);
        rows.push(json!({"event":"device_reopen","selection":selection,"observed_s":start.elapsed().as_secs_f64()}));
        player.play_track(track.clone(), &source, 30.).unwrap();
        wait(&|s| {
            s.is_loaded && s.is_playing && s.position_sec > 30.03 && s.peak_dbfs > SILENCE_DBFS
        });
    }
    player.stop();
    wait(&|s| !s.is_loaded);
    std::fs::write(output, serde_json::to_vec_pretty(&json!({"status":"complete",
        "scope":"muted actual AudioPlayer Original route; snapshot-observed timings under research load; no Mastered/installed/listening proof",
        "source_sha256":format!("{:x}", sha2::Sha256::digest(std::fs::read(source).unwrap())),"rows":rows})).unwrap()).unwrap();
}

#[test]
#[ignore = "muted native AudioPlayer lifecycle diagnostic over two restored sources"]
fn mastering_quality_native_lifecycle_bench() {
    assert!(
        std::env::var_os("YES_MASTER_BENCH_MUTE").is_some(),
        "set the test-only sink mute"
    );
    let source = PathBuf::from(std::env::var("YES_MASTER_BENCH_FILE").unwrap());
    let other = PathBuf::from(std::env::var("YES_MASTER_BENCH_OTHER_FILE").unwrap());
    let output = PathBuf::from(std::env::var("YES_MASTER_LIFECYCLE_REPORT").unwrap());
    assert!(!output.exists());
    let saved: serde_json::Value = serde_json::from_slice(
        &std::fs::read(std::env::var("YES_MASTER_BENCH_PREPARATION").unwrap()).unwrap(),
    )
    .unwrap();
    let settings: MasteringSettings = serde_json::from_value(saved["settings"].clone()).unwrap();
    let mut rows = Vec::new();
    let mut record = |row| {
        rows.push(row);
        std::fs::write(
            &output,
            serde_json::to_vec_pretty(&json!({
                "status":"in_progress","source_sha256":saved["source_sha256"],"rows":rows,
            }))
            .unwrap(),
        )
        .unwrap();
    };
    let player = AudioPlayer::new();
    let track = TrackId("native-lifecycle-a".into());
    let wait = |check: &dyn Fn(&PlaybackSnapshot) -> bool| {
        let start = Instant::now();
        loop {
            let s = player.snapshot().unwrap();
            if check(&s) {
                return s;
            }
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "native snapshot did not settle: {s:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let start = Instant::now();
    player.play_track(track.clone(), &source, 30.0).unwrap();
    wait(&|s| s.is_playing && s.position_sec > 30.0 && s.peak_dbfs > SILENCE_DBFS);
    record(
        json!({"event":"cold_original_and_first_meter","seconds":start.elapsed().as_secs_f64()}),
    );
    let start = Instant::now();
    let before_snapshot = player.snapshot().unwrap();
    let before = before_snapshot.position_sec;
    player
        .play_master(
            track.clone(),
            &source,
            settings.clone(),
            before,
            true,
            false,
        )
        .unwrap();
    let accepted = start.elapsed().as_secs_f64();
    let after = wait(&|s| {
        s.play_generation > before_snapshot.play_generation && s.is_playing && !s.landing_pending
    });
    record(
        json!({"event":"first_master","accept_s":accepted,"settle_s":start.elapsed().as_secs_f64(),
        "before_position":before,"after_position":after.position_sec,"device_lost":after.device_lost}),
    );
    let mut edits = Vec::new();
    let mut s = settings.clone();
    s.advanced.lufs_offset_db = Some(-14.0);
    edits.push(("target", s));
    let mut s = settings.clone();
    s.intensity = 0.5;
    edits.push(("intensity", s));
    let mut s = settings.clone();
    s.eq_high_db = 1.0;
    edits.push(("eq", s));
    let mut s = settings.clone();
    s.advanced.compression_density = Some(0.2);
    edits.push(("density", s));
    let mut s = settings.clone();
    s.advanced.adaptive_strength = Some(1.0);
    edits.push(("adapt", s));
    let mut s = settings.clone();
    s.preset = Preset::Loud;
    edits.push(("preset", s));
    edits.push(("return_initial", settings.clone()));
    for (event, s) in edits {
        let start = Instant::now();
        let before = player.snapshot().unwrap().position_sec;
        player.update_chain(s, true, false).unwrap();
        // Snapshot cadence bounds fast hits; do not call this an exact worker timestamp.
        std::thread::sleep(Duration::from_millis(60));
        let pending_observed = player.snapshot().unwrap().landing_pending;
        // A fast cache hit can precede the next 50 ms transport snapshot.
        // Require observed playback progress as well as level readiness.
        let after = wait(&|s| !s.landing_pending && s.position_sec > before);
        assert!(after.is_playing && !after.device_lost && after.position_sec > before);
        record(
            json!({"event":event,"observed_settle_s":start.elapsed().as_secs_f64(),
            "pending_observed":pending_observed,"position_advanced_s":after.position_sec-before}),
        );
    }
    let start = Instant::now();
    for i in 0..30 {
        let mut s = settings.clone();
        s.eq_high_db = i as f32 * 0.1;
        player.update_chain(s, true, false).unwrap();
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(60));
    wait(&|s| !s.landing_pending);
    record(json!({"event":"rapid_30_edits","settle_s":start.elapsed().as_secs_f64()}));
    for kind in ["original", "mastered"] {
        let before_snapshot = player.snapshot().unwrap();
        let before = before_snapshot.position_sec;
        let start = Instant::now();
        if kind == "original" {
            player.play_track(track.clone(), &source, before).unwrap();
        } else {
            player
                .play_master(
                    track.clone(),
                    &source,
                    settings.clone(),
                    before,
                    true,
                    false,
                )
                .unwrap();
        }
        let after = wait(&|s| {
            s.play_generation > before_snapshot.play_generation
                && s.is_playing
                && !s.landing_pending
        });
        assert!(after.position_sec >= before - 0.05 && !after.device_lost);
        record(
            json!({"event":kind,"seconds":start.elapsed().as_secs_f64(),"before":before,"after":after.position_sec}),
        );
    }
    let device = player
        .list_output_devices()
        .unwrap()
        .into_iter()
        .find(|d| d.is_default)
        .unwrap();
    for id in [Some(device.id), None] {
        let start = Instant::now();
        player.set_output_device(id.clone()).unwrap();
        // Existing device-selection contract closes current playback and opens
        // an unloaded stream for the next audition (APP_BEHAVIOR.md).
        let snapshot = wait(&|s| !s.is_loaded && !s.is_playing && !s.device_lost);
        record(
            json!({"event":"device_route_reopen","selection":id,"seconds":start.elapsed().as_secs_f64(),"playing":snapshot.is_playing}),
        );
    }
    let start = Instant::now();
    let other_id = TrackId("native-lifecycle-b".into());
    player.play_track(other_id.clone(), &other, 30.0).unwrap();
    wait(&|s| s.track_id.as_ref() == Some(&other_id) && s.is_playing && s.position_sec > 30.0);
    record(json!({"event":"source_switch","seconds":start.elapsed().as_secs_f64()}));
    player
        .play_master(track, &source, settings.clone(), 30.0, true, false)
        .unwrap();
    let mut s = settings;
    s.eq_high_db = 4.1;
    player.update_chain(s, true, false).unwrap();
    std::thread::sleep(Duration::from_millis(60));
    let pending = player.snapshot().unwrap().landing_pending;
    let start = Instant::now();
    player.stop();
    wait(&|s| !s.is_playing && !s.landing_pending);
    record(
        json!({"event":"stop_pending_preparation","pending_observed":pending,"seconds":start.elapsed().as_secs_f64()}),
    );
    std::fs::write(output,serde_json::to_vec_pretty(&json!({"scope":"muted real AudioPlayer API, native output; snapshot-observed settling, no installed UI or listening claim",
        "source_sha256":saved["source_sha256"],"rows":rows})).unwrap()).unwrap();
}

#[test]
#[ignore = "requires local output device and restored private source; writes timing JSON only"]
fn mastering_quality_native_callback_bench() {
    callback_bench(false, false);
}

#[test]
#[ignore = "muted native streaming SRC candidate; requires restored private source and output device"]
fn mastering_quality_streaming_callback_bench() {
    callback_bench(true, false);
}

#[test]
#[ignore = "muted native interrupted gain ramps; requires restored private source and output device"]
fn mastering_quality_gain_transition_callback_bench() {
    callback_bench(true, true);
}

fn callback_bench(streaming_src: bool, gain_edits: bool) {
    let path = std::env::var("YES_MASTER_BENCH_FILE").expect("source path");
    let out = PathBuf::from(std::env::var("YES_MASTER_CALLBACK_REPORT").expect("fresh JSON path"));
    assert!(!out.exists());
    let prepare = Instant::now();
    let pcm = decode_full(Path::new(&path)).unwrap();
    let decode_s = prepare.elapsed().as_secs_f64();
    let host = cpal::default_host();
    let device = match std::env::var("YES_MASTER_CALLBACK_DEVICE") {
        Ok(name) => host
            .output_devices()
            .unwrap()
            .find(|device| device.name().ok().as_deref() == Some(name.as_str()))
            .expect("explicit callback probe device"),
        Err(_) => host.default_output_device().expect("native output device"),
    };
    let default = device.default_output_config().unwrap();
    assert_eq!(
        default.sample_format(),
        cpal::SampleFormat::F32,
        "this probe currently requires float32 native output"
    );
    assert_eq!(
        default.channels(),
        pcm.channels,
        "do not silently introduce channel conversion"
    );
    let mut config: cpal::StreamConfig = default.into();
    // Keep the requested-256 probe distinct. Some drivers reject that request
    // while the production default-buffer route works. An explicitly selected
    // default-buffer run records its own scope; it cannot earn a fixed-256 pass.
    let default_buffer =
        std::env::var("YES_MASTER_CALLBACK_DEFAULT_BUFFER").is_ok_and(|value| value == "1");
    config.buffer_size = if default_buffer {
        cpal::BufferSize::Default
    } else {
        cpal::BufferSize::Fixed(256)
    };
    let rate = config.sample_rate.0;
    let start = Instant::now();
    let playback = Arc::new(if streaming_src {
        pcm.samples.clone()
    } else {
        crate::sample_rate::convert_interleaved(&pcm.samples, pcm.sample_rate, rate, pcm.channels)
            .unwrap()
    });
    let chain_rate = if streaming_src { pcm.sample_rate } else { rate };
    let playback_src_s = start.elapsed().as_secs_f64();
    let mut settings = tests::settings_with_intensity(0.75);
    settings.advanced = AdvancedSettings::default();
    settings.delivery_profile = DeliveryProfile::Custom;
    settings.advanced.lufs_offset_db = Some(-9.0);
    // The background preparation must measure the same delivery rate as the
    // live route. Previously the override changed only the callback's SRC,
    // leaving its concurrent preparation at 48 kHz even in a 96 kHz probe.
    settings.advanced.target_sample_rate = Some(
        std::env::var("YES_MASTER_CALLBACK_FILE_RATE")
            .ok()
            .map(|rate| rate.parse().unwrap())
            .unwrap_or(48_000),
    );
    settings.advanced.ceiling_dbtp = Some(-1.0);
    // Auto gain staging (plan Slice 5): the switch on, with resolved gains in
    // the chain; the concurrent worker runs the resolution itself, and every
    // coefficient edit moves the limiter drive through the crossfade.
    let gain_staging =
        std::env::var("YES_MASTER_CALLBACK_AUTO_GAIN_STAGING").is_ok_and(|value| value == "1");
    if gain_staging {
        settings.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
            enabled: true,
            priority: LoudnessPriority::Clean,
        });
        settings.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
            level_in_db: -1.5,
            limiter_drive_db: 3.0,
            ..Default::default()
        });
    }
    let initial_settings = settings.clone();
    let peak = Arc::new(AtomicU32::new(0));
    let lufs = Arc::new(AtomicI32::new(i32::MIN));
    let integrated = Arc::new(AtomicI32::new(i32::MIN));
    let ring = Arc::new(SpectrumRing::new());
    let (tx, rx) = mpsc::channel();
    let source = MasteringSource::new(
        playback,
        pcm.channels,
        chain_rate,
        crate::dsp::MasteringChain::new(chain_rate, pcm.channels as usize, &settings),
        rx,
        peak.clone(),
        Arc::new(AtomicU32::new(0)),
        Arc::new(AtomicU32::new(0)),
        lufs.clone(),
        integrated,
        ring.clone(),
    );
    let source = source.with_initial_revision(1);
    let gains = gain_stage::GainMailbox::new(gain_stage::GainPlan {
        revision: 1,
        raw_revision: 1,
        landing: 1.,
        volume_match: 1.,
    });
    let construct_start = Instant::now();
    let (mut source, stream_error): (Box<dyn Iterator<Item = f32> + Send>, _) = if streaming_src {
        let file_rate = settings.effective_sample_rate(pcm.sample_rate);
        let (metered, slot) = output_route::mastered_source(
            source,
            file_rate,
            rate,
            crate::sources::FadeEnvelope::inactive(),
            gains.clone(),
        )
        .unwrap();
        (Box::new(metered), Some(slot))
    } else {
        (Box::new(source), None)
    };
    let streaming_construction_s = construct_start.elapsed().as_secs_f64();
    // Fixed allocation before the callback; atomic slots avoid callback locks.
    let slots: Arc<Vec<[AtomicU64; 3]>> = Arc::new(
        (0..16_384)
            .map(|_| std::array::from_fn(|_| AtomicU64::new(0)))
            .collect(),
    );
    let count = Arc::new(AtomicU64::new(0));
    let errors = Arc::new(AtomicU64::new(0));
    let exhausted = Arc::new(AtomicU64::new(0));
    let epoch = Instant::now();
    let (callback_slots, callback_count, callback_errors, callback_exhausted) = (
        slots.clone(),
        count.clone(),
        errors.clone(),
        exhausted.clone(),
    );
    let channels = usize::from(pcm.channels);
    let stream = device
        .build_output_stream(
            &config,
            move |data: &mut [f32], _| {
                let start = Instant::now();
                for sample in data.iter_mut() {
                    if let Some(processed) = source.next() {
                        std::hint::black_box(processed);
                    } else {
                        callback_exhausted.fetch_add(1, Ordering::Relaxed);
                    }
                    // Mute AFTER production processing and meters; no listening claim.
                    *sample = 0.0;
                }
                let ns = start.elapsed().as_nanos() as u64;
                let index = callback_count.fetch_add(1, Ordering::Relaxed) as usize;
                if let Some(slot) = callback_slots.get(index) {
                    slot[0].store(ns, Ordering::Relaxed);
                    slot[1].store((data.len() / channels) as u64, Ordering::Relaxed);
                    slot[2].store(
                        start.duration_since(epoch).as_nanos() as u64,
                        Ordering::Relaxed,
                    );
                }
            },
            move |_| {
                callback_errors.fetch_add(1, Ordering::Relaxed);
            },
            None,
        )
        .unwrap();
    stream.play().unwrap();
    let meter_start = Instant::now();
    while peak.load(Ordering::Relaxed) == 0 && meter_start.elapsed() < Duration::from_secs(3) {
        std::thread::sleep(Duration::from_millis(10));
    }
    let first_meter_s = meter_start.elapsed().as_secs_f64();
    let (done_tx, done_rx) = mpsc::channel();
    let worker_pcm = pcm.clone();
    let mut worker_settings = settings.clone();
    let cancel = Arc::new(AtomicBool::new(false));
    let worker_cancel = cancel.clone();
    let worker = std::thread::spawn(move || {
        let mut rows = Vec::new();
        for target in [-14.0, -9.0, -12.0] {
            worker_settings.advanced.lufs_offset_db = Some(target);
            let start = Instant::now();
            let result = if gain_staging {
                // Slice 8: the audition worker's order, the parallel fast
                // estimate (on the shared thread budget) and then the exact
                // resolution, both while the callback runs.
                crate::gain_staging::estimate_preview(
                    &worker_pcm.samples,
                    worker_pcm.sample_rate,
                    worker_pcm.channels,
                    &worker_settings,
                    None,
                    Some(&worker_cancel),
                )
                .and_then(|_| {
                    crate::gain_staging::resolve_preview(
                        &worker_pcm.samples,
                        worker_pcm.sample_rate,
                        worker_pcm.channels,
                        &worker_settings,
                        None,
                        Some(&worker_cancel),
                    )
                })
                .and_then(|resolution| {
                    let mut resolved = worker_settings.clone();
                    resolved.advanced.gain_staging_resolved = resolution.map(|r| r.gains);
                    crate::engine::preview_landing_with_cancel(
                        &worker_pcm.samples,
                        worker_pcm.sample_rate,
                        worker_pcm.channels,
                        &resolved,
                        Some(&worker_cancel),
                    )
                })
            } else {
                crate::engine::preview_landing_with_cancel(
                    &worker_pcm.samples,
                    worker_pcm.sample_rate,
                    worker_pcm.channels,
                    &worker_settings,
                    Some(&worker_cancel),
                )
            };
            rows.push(json!({"target":target,"file_rate":worker_settings.effective_sample_rate(worker_pcm.sample_rate),
                "seconds":start.elapsed().as_secs_f64(),"ok":result.is_ok(),
                "error":result.err().map(|e|e.to_string()),"cancel_requested":worker_cancel.load(Ordering::Relaxed)}));
            if worker_cancel.load(Ordering::Relaxed) {
                break;
            }
        }
        done_tx.send(rows).unwrap();
    });
    let mut spectrum = SpectrumAnalyzer::new(rate);
    let mut snapshots = 0;
    let mut lufs_updates = 0;
    let mut previous_lufs = i32::MIN;
    let edit_start = Instant::now();
    let edits = if gain_edits { 1200 } else { 120 };
    for generation in 1..=edits {
        settings.eq_high_db = if generation % 2 == 0 { 1.0 } else { -1.0 };
        if gain_staging {
            settings.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
                level_in_db: -1.5,
                limiter_drive_db: if generation % 2 == 0 { 3.0 } else { 5.5 },
                ..Default::default()
            });
        }
        gains.publish(gain_stage::GainPlan {
            revision: generation + 1,
            raw_revision: if gain_edits { 1 } else { generation + 1 },
            landing: if gain_edits && generation % 2 == 0 {
                0.5
            } else {
                1.
            },
            volume_match: if gain_edits && generation % 2 != 0 {
                0.5
            } else {
                1.
            },
        });
        if !gain_edits {
            tx.send(LiveCoeffUpdate {
                generation: generation + 1,
                coeffs: crate::dsp::ChainCoeffs::from_settings(chain_rate, &settings),
            })
            .unwrap();
        }
        std::hint::black_box(spectrum.compute(&ring));
        snapshots += 1;
        let current = lufs.load(Ordering::Relaxed);
        if current != previous_lufs {
            lufs_updates += 1;
            previous_lufs = current;
        }
        std::thread::sleep(Duration::from_millis(if gain_edits { 5 } else { 50 }));
    }
    cancel.store(true, Ordering::SeqCst);
    let cancel_start = Instant::now();
    let worker_rows = done_rx.recv_timeout(Duration::from_secs(30)).unwrap();
    let join_after_cancel_s = cancel_start.elapsed().as_secs_f64();
    worker.join().unwrap();
    drop(stream);
    let count = count.load(Ordering::Relaxed) as usize;
    let rows: Vec<_> = slots
        .iter()
        .take(count.min(slots.len()))
        .map(|slot| std::array::from_fn::<_, 3, _>(|i| slot[i].load(Ordering::Relaxed)))
        .collect();
    let deadline_misses = rows
        .iter()
        .filter(|r| r[0] as f64 > r[1] as f64 / rate as f64 * 1e9)
        .count();
    let report = json!({"scope":"muted MasteringSource on CPAL callback, concurrent preview landing and coefficient edits; production file/device streaming SRC when enabled; not installed UI/lifecycle proof",
        "streaming_src_candidate":streaming_src,"source_rate":pcm.sample_rate,"chain_rate":chain_rate,
        "auto_gain_staging":gain_staging,
        "file_rate_override":std::env::var("YES_MASTER_CALLBACK_FILE_RATE").ok(),
        "streaming_construction_s":streaming_construction_s,"streaming_error_code":stream_error.as_ref().map(|slot|slot.load(Ordering::Acquire)),
        "initial_settings":initial_settings,"coefficient_edits":if gain_edits { 0 } else { edits },
        "combined_gain_edits":if gain_edits { edits } else { 0 },
        "gain_edit_interval_ms":if gain_edits { Some(5) } else { None },
        "device":device.name().unwrap_or_default(),"sample_rate":rate,"channels":channels,
        "requested_buffer_policy":if default_buffer { "device_default" } else { "fixed" },
        "requested_frames":if default_buffer { None } else { Some(256) },
        "granted_frames_min":rows.iter().map(|r|r[1]).min(),"granted_frames_max":rows.iter().map(|r|r[1]).max(),
        "decode_s":decode_s,"playback_src_s":playback_src_s,"first_peak_meter_s":first_meter_s,
        "duration_s":edit_start.elapsed().as_secs_f64(),"snapshots":snapshots,"lufs_updates":lufs_updates,
        "worker":worker_rows,"join_after_cancel_s":join_after_cancel_s,"callbacks":count,
        "deadline_misses":deadline_misses,"device_errors":errors.load(Ordering::Relaxed),
        "exhausted_samples":exhausted.load(Ordering::Relaxed),"callback_rows_ns_frames_start_ns":rows});
    std::fs::write(&out, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    assert!(count > 0 && count <= slots.len());
    assert_eq!(errors.load(Ordering::Relaxed), 0);
    assert_eq!(exhausted.load(Ordering::Relaxed), 0);
    assert!(stream_error
        .as_ref()
        .is_none_or(|slot| slot.load(Ordering::Acquire) == 0));
    // Retain timing misses, rather than converting a noisy machine into a fake
    // invariant test failure or silently claiming the requested block was granted.
    println!("native callback report: {}", out.display());
}

/// Owner report, 2026-12-07: with Preview LUFS on, every adjustment took a
/// long time to reach playback. Muted actual `AudioPlayer` and output device,
/// the owner's usual delivery (Streaming Universal, Universal preset): play
/// with the landing requested, then make Intensity edits and record when the
/// whole-song measurement settles and when the emitted output carries it.
/// Application output timing, not DAC latency or a listening check.
#[test]
#[ignore = "muted Preview LUFS edit wait; YES_MASTER_BENCH_MUTE, YES_MASTER_BENCH_FILE, YES_MASTER_LANDING_WAIT_REPORT"]
fn mastering_quality_preview_lufs_edit_wait() {
    use sha2::Digest;
    assert!(std::env::var_os("YES_MASTER_BENCH_MUTE").is_some());
    let source = PathBuf::from(std::env::var("YES_MASTER_BENCH_FILE").unwrap());
    let output = PathBuf::from(std::env::var("YES_MASTER_LANDING_WAIT_REPORT").unwrap());
    assert!(!output.exists());
    let player = AudioPlayer::new();
    let track = TrackId("native-preview-lufs-wait".into());
    let wait = |check: &dyn Fn(&PlaybackSnapshot) -> bool, seconds| {
        let start = Instant::now();
        loop {
            let snapshot = player.snapshot().unwrap();
            assert!(
                snapshot.playback_error.is_none() && !snapshot.device_lost,
                "{snapshot:?}"
            );
            if check(&snapshot) {
                return snapshot;
            }
            assert!(
                start.elapsed() < Duration::from_secs(seconds),
                "{snapshot:?}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let mut settings = tests::settings_with_intensity(0.5);
    settings.advanced.compression_density = None;
    settings.delivery_profile = DeliveryProfile::StreamingUniversal;
    let mut rows = Vec::new();
    let start = Instant::now();
    player
        .play_master(track.clone(), &source, settings.clone(), 20., true, false)
        .unwrap();
    wait(&|s| s.is_playing && s.position_sec > 20.03, 10);
    wait(&|s| !s.landing_pending && s.is_playing, 300);
    let settled = start.elapsed().as_secs_f64();
    let applied = wait(
        &|s| {
            !s.landing_pending
                && s.requested_output_revision != 0
                && s.applied_output_revision == s.requested_output_revision
        },
        3,
    );
    rows.push(json!({"event":"first_landing","intensity":settings.intensity,"settled_snapshot_s":settled,
        "output_applied_s":start.elapsed().as_secs_f64(),"revision":applied.applied_output_revision}));
    for edit in 1..=4 {
        settings.intensity = 0.5 + 0.05 * edit as f32;
        let before = player.snapshot().unwrap();
        let start = Instant::now();
        player.update_chain(settings.clone(), true, false).unwrap();
        wait(&|s| s.landing_pending, 3);
        wait(&|s| !s.landing_pending && s.is_playing, 300);
        let settled = start.elapsed().as_secs_f64();
        let applied = wait(
            &|s| {
                !s.landing_pending
                    && s.requested_output_revision > before.requested_output_revision
                    && s.applied_output_revision == s.requested_output_revision
            },
            3,
        );
        rows.push(json!({"event":"intensity_edit","intensity":settings.intensity,"settled_snapshot_s":settled,
            "output_applied_s":start.elapsed().as_secs_f64(),"revision":applied.applied_output_revision,
            "position_s":applied.position_sec}));
    }
    player.stop();
    wait(&|s| !s.is_loaded, 3);
    std::fs::write(output,serde_json::to_vec_pretty(&json!({"status":"complete",
        "scope":"muted actual Mastered playback with Preview LUFS; intensity edits under the owner's usual delivery; measurement-settled and emitted-output revision times; application output, not DAC latency; no UI, installed or listening claim",
        "source_sha256":format!("{:x}",sha2::Sha256::digest(std::fs::read(source).unwrap())),"rows":rows})).unwrap()).unwrap();
}
