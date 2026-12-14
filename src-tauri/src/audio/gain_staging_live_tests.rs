//! Slice 5 regressions for auto gain staging during audition.
use super::*;
use crate::audio::tests::settings_with_intensity;
use crate::audio::{
    apply_preview_volume_match_gain_cached, play_master_preview_landing_plan,
    try_spawn_lufs_preview_worker, update_chain_preview_landing_plan, worker_readout, AudioCommand,
    DecodedCacheEntry, GainStagingOutcome, GainStagingWork, PreviewWorkRequest, PreviewWorkerGate,
    ProvisionalLanding, SongMemory,
};
use crate::decode::DecodedPcm;
use crate::export_format::ExportEncoding;
use crate::types::{AutoGainStagingSettings, LoudnessPriority, Preset};
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};

/// A song a −9 target has to limit: noise bursts over a low tone, six
/// seconds of 48 kHz stereo.
fn song() -> PlaybackPcm {
    let rate = 48_000_u32;
    let frames = rate as usize * 6;
    let mut seed = 0x2545_f491_u32;
    let mut samples = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
        let t = i as f32 / rate as f32;
        let burst = if (i / 6_000) % 4 == 0 { 0.35 } else { 0.04 };
        let tone = 0.05 * (std::f32::consts::TAU * 110.0 * t).sin();
        samples.push(burst * noise + tone);
        samples.push(burst * noise * 0.8 + tone);
    }
    DecodedPcm {
        samples,
        sample_rate: rate,
        channels: 2,
    }
    .into()
}

/// Band-limited, music-like content for the estimate: low-passed noise
/// bursts (a one-pole at about 3 kHz) over two tones. White noise is not
/// used here: its energy up to Nyquist is exactly where the estimate's
/// low-pass peak reading is known to read low (see the Slice 8 note).
fn music_like() -> PlaybackPcm {
    let rate = 48_000_u32;
    let frames = rate as usize * 6;
    let mut seed = 0x1234_5679_u32;
    let a = (-std::f32::consts::TAU * 3_000.0 / rate as f32).exp();
    let (mut l, mut r) = (0.0_f32, 0.0_f32);
    let mut samples = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
        l = a * l + (1.0 - a) * noise;
        r = a * r + (1.0 - a) * noise * 0.9;
        let t = i as f32 / rate as f32;
        let burst = if (i / 6_000) % 4 == 0 { 2.2 } else { 0.3 };
        let tones = 0.08 * (std::f32::consts::TAU * 110.0 * t).sin()
            + 0.05 * (std::f32::consts::TAU * 440.0 * t).sin();
        samples.push(burst * l + tones);
        samples.push(burst * r + tones);
    }
    DecodedPcm {
        samples,
        sample_rate: rate,
        channels: 2,
    }
    .into()
}

fn switched_on(target: f32, priority: LoudnessPriority) -> MasteringSettings {
    let mut s = settings_with_intensity(0.5);
    s.preset = Preset::Universal;
    s.advanced.lufs_offset_db = Some(target);
    s.advanced.ceiling_dbtp = Some(-1.0);
    s.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
        enabled: true,
        priority,
    });
    crate::audio::output_route::preview_settings(&s, 48_000, ExportEncoding::default())
}

fn analysis() -> SourceLevel {
    SourceLevel {
        lufs_integrated: -20.0,
        lra: 8.0,
        true_peak_dbtp: -6.0,
    }
}

/// A bounce over the same file (2026-12-08): the track analysis's level, and
/// its "no usable loudness", count only for the file version the analysis
/// measured. For another version audition plans as it does while no analysis
/// has arrived: pending, to be measured from the loaded audio itself.
#[test]
fn the_analysed_level_is_not_applied_to_a_new_bounce_of_the_file() {
    use crate::profile_store::{SourceProfileStore, SourceStamp};
    use crate::types::TrackId;
    use std::time::Duration;

    let on = switched_on(-9.0, LoudnessPriority::Clean);
    let path = PathBuf::from("/virtual/auto-gain-staging/rebounce.wav");
    let old = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000));
    let new = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(2_000));
    let id = TrackId("rebounce".into());
    let store = SourceProfileStore::default();
    let silent = SourceLevel {
        lufs_integrated: -70.0,
        lra: 0.0,
        true_peak_dbtp: -120.0,
    };
    assert_eq!(crate::gain_staging::level_in_for(&silent), None);
    store.set_level(id.clone(), Some(silent));
    store.set_source(
        id.clone(),
        Some(SourceStamp {
            path: path.clone(),
            mtime: old,
        }),
    );

    // The version the analysis measured: unusable, as before.
    let analysed = crate::audio::analysed_level(&store, &id, Some((path.as_path(), old)));
    assert_eq!(analysed, Some(silent));
    assert_eq!(
        plan(&on, false, analysed, Some((path.as_path(), old)), None),
        LivePlan::Inert(Some(AutoGainStagingReadout::Unusable))
    );

    // An audible bounce over it: the silent verdict must not veto it.
    let analysed = crate::audio::analysed_level(&store, &id, Some((path.as_path(), new)));
    assert_eq!(analysed, None, "the old level must not reach the new file");
    let rebounced = plan(&on, false, analysed, Some((path.as_path(), new)), None);
    assert_eq!(
        rebounced.key(),
        Some(Key::new(&path, new, &on).unwrap()),
        "the new file is resolved from its own audio, not held unusable: {rebounced:?}"
    );

    // A louder mix over a usable one: its level in must not be the old one.
    // (Since the pending rule holds every gain, this holds for any pending
    // plan; the veto above is the part only the file version decides.)
    let quiet = analysis();
    store.set_level(id.clone(), Some(quiet));
    let quiet_in = crate::gain_staging::level_in_for(&quiet).unwrap();
    assert_ne!(quiet_in, 0.0);
    let held = ResolvedGainStaging::default();
    let LivePlan::Pending { pending, .. } = plan(
        &on,
        false,
        crate::audio::analysed_level(&store, &id, Some((path.as_path(), new))),
        Some((path.as_path(), new)),
        Some(held),
    ) else {
        panic!("a new bounce is pending until it is measured");
    };
    assert_eq!(
        pending.level_in_db, held.level_in_db,
        "the old mix's level in ({quiet_in} dB) must not be applied to the new mix"
    );

    // Nothing is loaded yet (no file version to compare): the level as stored.
    assert_eq!(crate::audio::analysed_level(&store, &id, None), Some(quiet));
}

fn source(name: &str) -> (PathBuf, Option<SystemTime>) {
    (
        PathBuf::from(format!("/virtual/auto-gain-staging/{name}.wav")),
        None,
    )
}

#[test]
fn off_and_inert_settings_apply_nothing() {
    let (path, mtime) = source("inert");
    let src = Some((path.as_path(), mtime));
    let mut off = switched_on(-9.0, LoudnessPriority::Clean);
    off.advanced.auto_gain_staging = None;
    assert_eq!(
        plan(&off, false, Some(analysis()), src, None),
        LivePlan::Inert(None)
    );
    off.advanced.auto_gain_staging = Some(AutoGainStagingSettings::default());
    assert_eq!(
        plan(&off, false, Some(analysis()), src, None),
        LivePlan::Inert(None)
    );

    let on = switched_on(-9.0, LoudnessPriority::Clean);
    assert_eq!(
        plan(&on, true, Some(analysis()), src, None),
        LivePlan::Inert(Some(AutoGainStagingReadout::Album))
    );
    let mut no_target = on.clone();
    no_target.advanced.lufs_offset_db = None;
    no_target.delivery_profile = crate::types::DeliveryProfile::Custom;
    assert_eq!(
        plan(&no_target, false, Some(analysis()), src, None),
        LivePlan::Inert(Some(AutoGainStagingReadout::NoTarget))
    );
    let silent = SourceLevel {
        lufs_integrated: -90.0,
        lra: 0.0,
        true_peak_dbtp: -90.0,
    };
    assert_eq!(
        plan(&on, false, Some(silent), src, None),
        LivePlan::Inert(Some(AutoGainStagingReadout::Unusable))
    );
    let mut chained = on.clone();
    chained.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
        level_in_db: 5.0,
        limiter_drive_db: 5.0,
        ..Default::default()
    });
    assert_eq!(apply(&LivePlan::Inert(None), &mut chained), None);
    assert_eq!(chained.advanced.gain_staging_resolved, None);
}

/// Contract rule 8 as amended 2026-12-08: while pending, the chain keeps the
/// gains it applies now, level in and drive alike, nothing rises on an
/// unverified value, and the state is never settled.
/// For both priorities. Reach target has no fast estimate (Slice 8), so it
/// stays here until the exact result lands.
#[test]
fn pending_holds_the_gains_that_play_and_never_raises_the_drive() {
    for priority in [LoudnessPriority::Clean, LoudnessPriority::ReachTarget] {
        pending_holds_for(priority);
    }
}

fn pending_holds_for(priority: LoudnessPriority) {
    let (path, mtime) = source("pending");
    let src = Some((path.as_path(), mtime));
    let on = switched_on(-9.0, priority);
    let analysed_level_in = crate::gain_staging::level_in_for(&analysis()).unwrap();
    assert_ne!(analysed_level_in, 1.25, "the analysis would say otherwise");
    assert_ne!(analysed_level_in, 0.0);
    for held_drive in [-6.0_f32, -0.5, 0.0, 0.7, 3.0, 9.5] {
        let held = ResolvedGainStaging {
            level_in_db: 1.25,
            limiter_drive_db: held_drive,
            limiter_load_db: 4.0,
            stopped_at_clean_limit: true,
            stopped_by_peak_check: false,
        };
        let LivePlan::Pending { key, pending } =
            plan(&on, false, Some(analysis()), src, Some(held))
        else {
            panic!("no resolution exists yet");
        };
        assert_eq!(key, Key::new(&path, mtime, &on).unwrap());
        assert_eq!(pending.level_in_db, 1.25, "level in holds");
        assert_eq!(pending.limiter_drive_db, held_drive, "the drive holds");
        assert!(!pending.stopped_at_clean_limit && !pending.stopped_by_peak_check);
        let mut chained = on.clone();
        let readout = apply(&LivePlan::Pending { key, pending }, &mut chained);
        assert_eq!(readout, Some(AutoGainStagingReadout::Measuring));
        assert_eq!(chained.active_gain_staging(), Some(pending));
        // The same with no analysis yet.
        let LivePlan::Pending { pending, .. } = plan(&on, false, None, src, Some(held)) else {
            panic!("pending");
        };
        assert_eq!(pending.level_in_db, 1.25);
        assert_eq!(pending.limiter_drive_db, held_drive);
    }
    // Nothing held (the switch was off, or a new song): nothing applies yet.
    // Level in alone, before its drive, was the first switch-on's level step.
    let LivePlan::Pending { pending, .. } = plan(&on, false, Some(analysis()), src, None) else {
        panic!("pending");
    };
    assert_eq!(pending, ResolvedGainStaging::default());
}

/// A song the analysis gives a level in well away from 0: the music-like
/// signal, 12 dB down.
fn quiet_music() -> PlaybackPcm {
    let loud = music_like();
    DecodedPcm {
        samples: loud.samples.iter().map(|s| s * 0.25).collect(),
        sample_rate: loud.sample_rate,
        channels: loud.channels,
    }
    .into()
}

/// What is heard around the first switch-on of auto gain staging, as the
/// chain's own loudness plus its landing and device correction, in LUFS.
struct SwitchOn {
    level_in_db: f32,
    /// The switch-off chain, settled, with `Preview LUFS` on and off.
    before_landed: f64,
    before_raw: f64,
    /// The chain the switch-on plays while nothing is resolved.
    pending_landed: f64,
    pending_raw: f64,
    /// What the rule before 2026-12-08 played in that moment: level in at
    /// once, no drive, and no landing boost.
    old_landed: f64,
    old_raw: f64,
}

/// Switch auto gain staging on for `pcm` from a settled switch-off chain, by
/// the steps the audio thread takes (`UpdateChain`, then a play), and report
/// the levels. Asserts what must hold on any song: the pending chain is the
/// chain that was playing, with its measured landing, device correction and
/// Volume Match, boost included.
fn first_switch_on(pcm: &PlaybackPcm, on: &MasteringSettings, name: &str) -> SwitchOn {
    let ch = usize::from(pcm.channels);
    let db = |gain: f32| f64::from(20.0 * gain.log10());
    let raw = |s: &MasteringSettings| {
        let mut s = s.clone();
        s.volume_match = false;
        let mut chain = crate::dsp::MasteringChain::new(pcm.sample_rate, ch, &s);
        let mut out = pcm.samples.to_vec();
        chain.process_interleaved(&mut out, ch);
        chain.flush_render_tail(&mut out, ch);
        f64::from(
            crate::engine::measure_integrated_lufs(&out, pcm.sample_rate, pcm.channels).unwrap(),
        )
    };
    let coeffs = |s: &MasteringSettings| crate::dsp::ChainCoeffs::from_settings(pcm.sample_rate, s);
    let device_rate = 48_000;
    let level =
        crate::analysis::measure_source_level(&pcm.samples, pcm.sample_rate, pcm.channels).unwrap();
    let level_in_db = crate::gain_staging::level_in_for(&level).expect("a usable song");
    let priority = on.advanced.auto_gain_staging.unwrap().priority;

    // The switch-off chain, settled: what the audio thread has measured.
    let mut off = on.clone();
    off.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
        enabled: false,
        priority,
    });
    let cancel = AtomicBool::new(false);
    let measured =
        crate::audio::preparation_cache::measure_for_device(pcm, &off, device_rate, &cancel)
            .unwrap();
    let vm_boost = 1.4_f32;
    let mut song = SongMemory::new();
    song.landing_gain_cache.insert(&off, measured.file_gain);
    song.device_gain_cache.insert(&off, measured.device_gain);
    song.vm_gain_cache.insert(&off, vm_boost);
    let before_raw = raw(&off);
    let before_landed = before_raw + db(measured.file_gain * measured.device_gain);

    // Switch on: nothing is resolved for this song, and nothing staged plays.
    let (path, mtime) = source(name);
    let src = Some((path.as_path(), mtime));
    let gain_plan = plan(on, false, Some(level), src, None);
    assert!(gain_plan.key().is_some(), "{name}: the worker resolves it");
    let mut playing = on.clone();
    assert_eq!(
        apply(&gain_plan, &mut playing),
        Some(AutoGainStagingReadout::Measuring)
    );
    // The chain that plays is the chain that was playing, to the coefficient:
    // the audio thread sends no coefficient update at all.
    assert_eq!(coeffs(&playing), coeffs(&off), "{name}: the same chain");
    // So its measurements are the ones already made, boost included, on a
    // live edit and on a play alike.
    let landing = update_chain_preview_landing_plan(
        &song.landing_gain_cache,
        &playing,
        true,
        measured.file_gain,
        None,
    );
    let device = update_chain_preview_landing_plan(
        &song.device_gain_cache,
        &playing,
        true,
        measured.device_gain,
        None,
    );
    assert_eq!(
        (landing.coeff_gain, device.coeff_gain),
        (measured.file_gain, measured.device_gain),
        "{name}: the landing that was playing"
    );
    assert!(!landing.needs_measurement && !device.needs_measurement);
    let at_play = play_master_preview_landing_plan(&song.landing_gain_cache, &playing, true);
    assert_eq!(
        at_play.initial_gain, measured.file_gain,
        "{name}: at a play"
    );
    let mut vm_on = playing.clone();
    vm_on.volume_match = true;
    let (mut vm_coeffs, mut remembered) = (coeffs(&vm_on), vm_boost);
    apply_preview_volume_match_gain_cached(
        &mut vm_coeffs,
        &song.vm_gain_cache,
        &vm_on,
        &mut remembered,
    );
    assert_eq!(
        vm_coeffs.volume_match_gain_lin, vm_boost,
        "{name}: Volume Match"
    );
    let pending_raw = raw(&playing);
    let pending_landed = pending_raw + db(landing.coeff_gain * device.coeff_gain);

    // The rule before 2026-12-08, for the record: level in at once with no
    // drive, and only the attenuating part of the landing.
    let mut old = on.clone();
    old.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
        level_in_db,
        ..Default::default()
    });
    let old_raw = raw(&old);
    let old_landed = old_raw + db(measured.file_gain.min(1.0) * measured.device_gain.min(1.0));
    SwitchOn {
        level_in_db,
        before_landed,
        before_raw,
        pending_landed,
        pending_raw,
        old_landed,
        old_raw,
    }
}

/// The review's `dsp-2` (owner-approved for 0.9.5, 2026-12-08). The first
/// time auto gain staging is switched on for a song, nothing may be heard to
/// change until a verified result arrives. It did: level in applied at once
/// with no drive, and the landing boost of the chain that was playing was
/// dropped, on every song whose level in is not 0. The reference song's is 0
/// by design, so its switch-on test could not see it.
#[test]
fn the_first_switch_on_changes_nothing_until_a_verified_result() {
    let pcm = quiet_music();
    for priority in [LoudnessPriority::Clean, LoudnessPriority::ReachTarget] {
        let on = switched_on(-9.0, priority);
        let heard = first_switch_on(&pcm, &on, &format!("first-switch-on-{priority:?}"));
        eprintln!(
            "synthetic, {priority:?}: level in {:+.2} dB | Preview LUFS on: before {:.2}, pending {:.2} (old rule {:.2}, a step of {:+.2} dB) | Preview LUFS off: before {:.2}, pending {:.2} (old rule {:.2}, a step of {:+.2} dB)",
            heard.level_in_db,
            heard.before_landed,
            heard.pending_landed,
            heard.old_landed,
            heard.old_landed - heard.before_landed,
            heard.before_raw,
            heard.pending_raw,
            heard.old_raw,
            heard.old_raw - heard.before_raw,
        );
        assert!(
            heard.level_in_db.abs() > 1.0,
            "a song whose level in is not 0: {}",
            heard.level_in_db
        );
        assert_eq!(heard.pending_raw, heard.before_raw, "Preview LUFS off");
        assert_eq!(heard.pending_landed, heard.before_landed, "Preview LUFS on");
        // The old rule stepped here, so this song would have shown it.
        assert!((heard.old_raw - heard.before_raw).abs() > 0.5);
        assert!((heard.old_landed - heard.before_landed).abs() > 0.5);
    }
}

/// The same on a real song, in the slow fixture lane (`AMS_RUN_REAL_FIXTURE`
/// with `AMS_REAL_FIXTURE_PATH`): Universal, Intensity 0.75, Custom, ceiling
/// -1, Clean, at -9 and -14 (the pending moment does not depend on the
/// priority; the synthetic test above runs both). Prints the level step the
/// old rule made and the one that remains (none), so the size is a measured
/// number. On the reference song level in is 0 and only the landing part
/// can show.
#[test]
fn a_real_song_switches_on_without_a_level_step() {
    let enabled = std::env::var("AMS_RUN_REAL_FIXTURE").is_ok_and(|v| !v.is_empty());
    let Some(path) = std::env::var_os("AMS_REAL_FIXTURE_PATH").map(PathBuf::from) else {
        eprintln!("skipping: set AMS_RUN_REAL_FIXTURE and AMS_REAL_FIXTURE_PATH");
        return;
    };
    if !enabled {
        eprintln!("skipping: set AMS_RUN_REAL_FIXTURE");
        return;
    }
    let pcm: PlaybackPcm = crate::decode::decode_full(&path).unwrap().into();
    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
    for target in [-9.0_f32, -14.0] {
        let priority = LoudnessPriority::Clean;
        let mut base = settings_with_intensity(0.75);
        base.advanced.compression_density = None;
        base.advanced.lufs_offset_db = Some(target);
        base.advanced.ceiling_dbtp = Some(-1.0);
        base.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
            enabled: true,
            priority,
        });
        let on =
            crate::audio::output_route::preview_settings(&base, 48_000, ExportEncoding::default());
        let heard = first_switch_on(&pcm, &on, &format!("real-switch-on-{target}-{priority:?}"));
        eprintln!(
            "first switch-on, {name}, target {target}, {priority:?}: level in {:+.2} dB | Preview LUFS on: old rule stepped {:+.2} dB, now {:+.2} dB | Preview LUFS off: old rule stepped {:+.2} dB, now {:+.2} dB",
            heard.level_in_db,
            heard.old_landed - heard.before_landed,
            heard.pending_landed - heard.before_landed,
            heard.old_raw - heard.before_raw,
            heard.pending_raw - heard.before_raw,
        );
        assert_eq!(heard.pending_raw, heard.before_raw, "{target} {priority:?}");
        assert_eq!(
            heard.pending_landed, heard.before_landed,
            "{target} {priority:?}"
        );
    }
}

/// F13: a song switch through Original never hands the next song the
/// previous song's gains. Mastered A, then Original B, then Mastered B with
/// B unresolved: B starts from nothing held, exactly as on a direct switch
/// from Mastered A, so its drive and its level in are 0 until its own first
/// verified result, and A's work still in flight can no longer report into B.
/// Each step is the one the handlers take: `enter` for the track change,
/// then `plan` with what the song memory holds.
#[test]
fn a_song_switch_through_original_forgets_the_previous_songs_gains() {
    let on = switched_on(-9.0, LoudnessPriority::Clean);
    let (a, a_mtime) = source("f13-song-a");
    let (b, b_mtime) = source("f13-song-b");
    let loaded = |path: &PathBuf, mtime: Option<SystemTime>| DecodedCacheEntry {
        canonical_path: path.clone(),
        mtime,
        pcm: DecodedPcm {
            samples: vec![],
            sample_rate: 48_000,
            channels: 2,
        }
        .into(),
    };
    let a_gains = ResolvedGainStaging {
        level_in_db: -3.5,
        limiter_drive_db: 6.5,
        limiter_load_db: 4.0,
        stopped_at_clean_limit: true,
        stopped_by_peak_check: false,
    };

    // Mastered A: A's result applies, and its measurements are cached.
    let mut song = SongMemory::new();
    let mut work = PreviewWorkerGate::default();
    assert!(song.enter(&mut work, None, &a, a_mtime));
    song.live_gain_staging_applied = Some(a_gains);
    song.live_gain_staging_readout = Some(AutoGainStagingReadout::Measuring);
    song.landing_gain_cache.insert(&on, 0.5);
    song.device_gain_cache.insert(&on, 0.9);
    song.vm_gain_cache.insert(&on, 0.7);
    song.live_vm_gain_lin = 0.7;
    song.provisional_landing = ProvisionalLanding::new(&on, 0.5);
    assert!(song.provisional_landing.is_some());
    assert_eq!(
        song.landing_gain_cache.get(&on),
        Some(0.5),
        "the key caches"
    );
    let mut decoded = Some(loaded(&a, a_mtime));
    let (a_epoch, a_cancel) = (work.epoch, work.cancelled.clone());

    // Original B (`handle_play`): another song, so everything about A goes.
    assert!(
        song.enter(&mut work, decoded.as_ref(), &b, b_mtime),
        "B is another song"
    );
    decoded = Some(loaded(&b, b_mtime));
    assert_ne!(work.epoch, a_epoch, "A's late results are dropped");
    assert!(a_cancel.load(Ordering::Relaxed), "A's work is cancelled");
    assert_eq!(song.live_gain_staging_applied, None, "A's gains are gone");
    assert_eq!(song.live_gain_staging_readout, None);
    assert_eq!(song.landing_gain_cache.get(&on), None);
    assert_eq!(song.device_gain_cache.get(&on), None);
    assert_eq!(song.vm_gain_cache.get(&on), None);
    assert_eq!(song.live_vm_gain_lin, 1.0);
    assert_eq!(song.provisional_landing, None);

    // Mastered B (`handle_play_master`): B is already loaded, so its own
    // step changes nothing, and the plan holds only what B has (nothing).
    let b_epoch = work.epoch;
    assert!(!song.enter(&mut work, decoded.as_ref(), &b, b_mtime));
    assert_eq!(work.epoch, b_epoch, "B's own work carries on");
    let src_b = Some((b.as_path(), b_mtime));
    for level in [None, Some(analysis())] {
        let LivePlan::Pending { pending, .. } =
            plan(&on, false, level, src_b, song.live_gain_staging_applied)
        else {
            panic!("B has no resolution yet");
        };
        let direct = plan(&on, false, level, src_b, None);
        assert_eq!(
            pending.limiter_drive_db, 0.0,
            "A's limiter drive must not reach B"
        );
        // B's own level in comes with B's first verified result.
        assert_eq!(pending.level_in_db, 0.0, "A's level in neither");
        assert_eq!(
            direct,
            LivePlan::Pending {
                key: Key::new(&b, b_mtime, &on).unwrap(),
                pending
            },
            "the same as a direct switch from Mastered A"
        );
    }

    // The same song's Original/Mastered toggle keeps its gains (rule 8).
    let b_gains = ResolvedGainStaging {
        level_in_db: 2.0,
        limiter_drive_db: 3.0,
        ..Default::default()
    };
    song.live_gain_staging_applied = Some(b_gains);
    for step in ["Original B", "Mastered B"] {
        assert!(
            !song.enter(&mut work, decoded.as_ref(), &b, b_mtime),
            "{step}"
        );
    }
    assert_eq!(work.epoch, b_epoch);
    let LivePlan::Pending { pending, .. } =
        plan(&on, false, None, src_b, song.live_gain_staging_applied)
    else {
        panic!("B has no resolution yet");
    };
    assert_eq!(pending.limiter_drive_db, 3.0, "the drive holds on one song");
    assert_eq!(pending.level_in_db, 2.0);

    // The same file re-saved is another source: its old gains go too.
    let resaved = Some(SystemTime::UNIX_EPOCH);
    assert!(song.enter(&mut work, decoded.as_ref(), &b, resaved));
    assert_ne!(work.epoch, b_epoch);
    assert_eq!(song.live_gain_staging_applied, None);
}

/// Audition resolves exactly what the export resolves (A9): the same gains,
/// bit for bit, and the same delivered loudness.
#[test]
fn audition_resolves_exactly_what_the_export_resolves() {
    let pcm = song();
    for (name, target, priority) in [
        ("export-clean-9", -9.0, LoudnessPriority::Clean),
        ("export-reach-9", -9.0, LoudnessPriority::ReachTarget),
        ("export-clean-14", -14.0, LoudnessPriority::Clean),
    ] {
        let (path, mtime) = source(name);
        let settings = switched_on(target, priority);
        let key = Key::new(&path, mtime, &settings).unwrap();
        let cancel = AtomicBool::new(false);
        let entry = resolve_cached(&key, &pcm, &settings, None, &cancel)
            .unwrap()
            .expect("active");
        assert_eq!(
            entry.audition, entry.exact.gains,
            "no estimate: the exact gains"
        );
        let live = entry.exact;

        // The export's own path, as `mastering_render_format_with_cancel`
        // calls it for the default WAV encoding.
        let encoding = ExportEncoding::default();
        let mut export = settings.clone();
        export.volume_match = false;
        let rate = encoding.delivery_rate(export.effective_sample_rate(pcm.sample_rate));
        let bits = encoding.delivery_bits(export.effective_bit_depth());
        let outcome = crate::gain_staging::render_export(
            &pcm.samples,
            pcm.sample_rate,
            pcm.channels,
            &mut export,
            rate,
            bits,
            None,
            &|_| {},
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            export.advanced.gain_staging_resolved,
            Some(live.gains),
            "{name}"
        );
        assert_eq!(outcome.measured.lufs, live.delivered_lufs, "{name}");
        assert_eq!(live.target_lufs, target);
        assert!(
            live.gains.limiter_drive_db != 0.0,
            "{name}: the song needs drive"
        );
        // Reused, not re-resolved, and settled for the live chain.
        assert_eq!(lookup(&key), Some(entry));
        let src = Some((path.as_path(), mtime));
        assert_eq!(
            plan(&settings, false, Some(analysis()), src, None),
            LivePlan::Settled(entry)
        );
        let mut toggled = settings.clone();
        toggled.volume_match = !toggled.volume_match;
        assert_eq!(
            plan(&toggled, false, Some(analysis()), src, None),
            LivePlan::Settled(entry),
            "Volume Match does not change the resolution"
        );
        let mut louder = settings.clone();
        louder.advanced.lufs_offset_db = Some(target + 1.0);
        assert!(matches!(
            plan(&louder, false, Some(analysis()), src, None),
            LivePlan::Pending { .. }
        ));
        let resaved = Some((path.as_path(), Some(SystemTime::UNIX_EPOCH)));
        assert!(matches!(
            plan(&settings, false, Some(analysis()), resaved, None),
            LivePlan::Pending { .. }
        ));
    }
}

/// Wait for a worker's resolution to reach the shared cache (it is stored
/// before any message is sent).
fn wait_for_resolution(key: &Key) -> LiveEntry {
    let start = std::time::Instant::now();
    loop {
        if let Some(hit) = lookup(key) {
            return hit;
        }
        assert!(start.elapsed().as_secs() < 120, "no resolution");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// The worker plays a fast estimate first (Slice 8), then resolves exactly;
/// Volume Match and the landing then measure the chain audition plays, so
/// Volume Match still compares at matched loudness.
///
/// V2 (2026-11-30 verification): the estimate arrives with Volume Match
/// measured for its own chain and, with the landing on, the landing it
/// predicts; its chain's real landing follows before the exact result. When
/// the exact result keeps the estimate's gains, settle measures exactly that
/// chain again: the same landing and Volume Match, so nothing steps.
#[test]
fn the_worker_resolves_first_and_measures_the_resolved_chain() {
    let pcm = song();
    let (path, mtime) = source("worker");
    let mut settings = switched_on(-9.0, LoudnessPriority::Clean);
    settings.volume_match = true;
    let source_lufs =
        crate::engine::measure_integrated_lufs(&pcm.samples, pcm.sample_rate, pcm.channels)
            .unwrap();
    settings.source_lufs_integrated = Some(source_lufs);
    let key = Key::new(&path, mtime, &settings).unwrap();
    let entry = DecodedCacheEntry {
        canonical_path: path.clone(),
        mtime,
        pcm: pcm.clone(),
    };
    let (tx, rx) = mpsc::channel::<AudioCommand>();
    let mut pending = settings.clone();
    pending.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
        level_in_db: 1.0,
        ..Default::default()
    });
    assert!(try_spawn_lufs_preview_worker(
        Some(&entry),
        PreviewWorkRequest {
            settings: pending,
            generation: 5,
            track_epoch: 3,
            landing_enabled: true,
            device_rate: 48_000,
            gain_staging: Some(GainStagingWork {
                key: key.clone(),
                analysis: None,
            }),
        },
        &tx,
        &Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    ));
    // First, the estimate: played at once with Volume Match for its own
    // chain and the landing it predicts, never finished.
    let (estimate, playing, predicted) = match rx
        .recv_timeout(std::time::Duration::from_secs(120))
        .unwrap()
    {
        AudioCommand::PreviewLandingReady {
            settings: playing,
            gain,
            device_gain,
            vm_gain,
            finished,
            gain_staging: Some(GainStagingOutcome::Estimated(estimate, predicted)),
            ..
        } => {
            assert!(!finished && gain.is_none() && device_gain.is_none());
            assert_eq!(playing.advanced.gain_staging_resolved, Some(estimate.gains));
            let own_vm = crate::engine::preview_volume_match_gain(
                &pcm.samples,
                pcm.sample_rate,
                pcm.channels,
                &playing,
            )
            .unwrap();
            assert_eq!(
                vm_gain,
                Some(own_vm),
                "Volume Match for the estimate's chain"
            );
            let predicted = predicted.expect("the landing is on");
            assert!(predicted.is_finite() && predicted > 0.0);
            (estimate, playing, predicted)
        }
        _ => panic!("the estimate comes first"),
    };
    // Then its chain's real landing, before the exact result.
    let real_landing = match rx
        .recv_timeout(std::time::Duration::from_secs(120))
        .unwrap()
    {
        AudioCommand::PreviewLandingReady {
            settings: measured,
            gain,
            device_gain,
            vm_gain,
            finished,
            gain_staging,
            error,
            ..
        } => {
            assert_eq!(
                measured.advanced.gain_staging_resolved,
                playing.advanced.gain_staging_resolved
            );
            assert!(!finished && vm_gain.is_none() && gain_staging.is_none());
            assert!(error.is_none() && device_gain.is_some());
            gain.expect("the estimate chain's real landing")
        }
        _ => panic!("the estimate chain's landing comes before the exact result"),
    };
    // The prediction never boosts, and it reads the lowpass half of the same
    // peak meter, so it is never meaningfully below the real landing's
    // attenuation.
    let (predicted_db, real_db) = (20.0 * predicted.log10(), 20.0 * real_landing.log10());
    assert!(predicted <= 1.0, "a predicted boost: {predicted_db} dB");
    assert!(
        predicted_db >= real_db.min(0.0) - 0.05,
        "{predicted_db} against {real_db}"
    );
    let expected = wait_for_resolution(&key);
    assert_eq!(
        expected.audition,
        audition_gains(&expected.exact, Some(&estimate)),
        "audition keeps the estimate's drive only within the threshold"
    );
    let mut resolved = settings.clone();
    resolved.advanced.gain_staging_resolved = Some(expected.audition);
    let mut vm = None;
    for stage in 0..2 {
        match rx
            .recv_timeout(std::time::Duration::from_secs(120))
            .unwrap()
        {
            AudioCommand::PreviewLandingReady {
                settings: measured,
                vm_gain,
                gain,
                finished,
                gain_staging,
                generation,
                track_epoch,
                ..
            } => {
                assert_eq!((track_epoch, generation), (3, 5));
                assert_eq!(gain_staging, Some(GainStagingOutcome::Resolved(expected)));
                assert_eq!(
                    measured.advanced.gain_staging_resolved,
                    Some(expected.audition)
                );
                assert_eq!(finished, stage == 1);
                if stage == 0 {
                    vm = vm_gain;
                } else {
                    assert!(gain.is_some_and(|g| g.is_finite() && g > 0.0));
                    if expected.audition == estimate.gains {
                        assert_eq!(gain, Some(real_landing), "no step at settle");
                    }
                }
            }
            _ => panic!("unexpected command"),
        }
    }
    let vm = vm.expect("Volume Match first");
    let expected_vm = crate::engine::preview_volume_match_gain(
        &pcm.samples,
        pcm.sample_rate,
        pcm.channels,
        &resolved,
    )
    .unwrap();
    assert_eq!(vm, expected_vm, "Volume Match measures the resolved chain");
    if expected.audition == estimate.gains {
        let own_vm = crate::engine::preview_volume_match_gain(
            &pcm.samples,
            pcm.sample_rate,
            pcm.channels,
            &playing,
        )
        .unwrap();
        assert_eq!(vm, own_vm, "no Volume Match step at settle");
    }
    let mut chain = crate::dsp::MasteringChain::new(pcm.sample_rate, 2, &resolved);
    chain.coeffs.volume_match_gain_lin = vm;
    let mut rendered = pcm.samples.to_vec();
    chain.process_interleaved(&mut rendered, 2);
    let matched =
        crate::engine::measure_integrated_lufs(&rendered, pcm.sample_rate, pcm.channels).unwrap();
    assert!(
        (matched - source_lufs).abs() <= 1.0,
        "matched {matched:.2} LUFS against the source's {source_lufs:.2}"
    );
}

/// V2 on the reference song, in the slow fixture lane (`AMS_RUN_REAL_FIXTURE`
/// with `AMS_REAL_FIXTURE_PATH` naming the owner's reference song): Universal,
/// Intensity 0.75, Custom, ceiling -1, Clean, at -9 and -11, switching on
/// from a settled switch-off chain, through the worker itself. The played
/// level, as the chain's own loudness plus its landing and Volume Match:
///
/// - with `Preview LUFS` on, within 0.3 dB of the settled level from the
///   moment the estimate chain's real landing arrives;
/// - with Volume Match on, within 0.3 dB from the estimate's first moment;
/// - no step at all at settle when the exact result keeps the estimate's
///   gains (deviation 53's case).
///
/// The verification measured a 2.05 dB (-9) and 4.05 dB (-11) step here.
#[test]
fn the_reference_song_switches_on_without_a_level_step() {
    let enabled = std::env::var("AMS_RUN_REAL_FIXTURE").is_ok_and(|v| !v.is_empty());
    let Some(path) = std::env::var_os("AMS_REAL_FIXTURE_PATH").map(PathBuf::from) else {
        eprintln!("skipping: set AMS_RUN_REAL_FIXTURE and AMS_REAL_FIXTURE_PATH");
        return;
    };
    let is_reference = path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n == "It\u{2019}s a coat-original-test.wav");
    if !enabled || !is_reference {
        eprintln!("skipping: the fixture is not the reference song");
        return;
    }
    let pcm: PlaybackPcm = crate::decode::decode_full(&path).unwrap().into();
    let ch = usize::from(pcm.channels);
    let db = |gain: f32| 20.0 * gain.log10();
    // What the chain plays before any landing or Volume Match.
    let raw = |s: &MasteringSettings| {
        let mut s = s.clone();
        s.volume_match = false;
        let mut chain = crate::dsp::MasteringChain::new(pcm.sample_rate, ch, &s);
        let mut out = pcm.samples.to_vec();
        chain.process_interleaved(&mut out, ch);
        chain.flush_render_tail(&mut out, ch);
        crate::engine::measure_integrated_lufs(&out, pcm.sample_rate, pcm.channels).unwrap()
    };
    let source_lufs =
        crate::engine::measure_integrated_lufs(&pcm.samples, pcm.sample_rate, pcm.channels)
            .unwrap();
    let device_rate = 48_000;
    for target in [-9.0_f32, -11.0] {
        let mut base = settings_with_intensity(0.75);
        base.advanced.compression_density = None;
        base.advanced.lufs_offset_db = Some(target);
        base.advanced.ceiling_dbtp = Some(-1.0);
        base.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
            enabled: true,
            priority: LoudnessPriority::Clean,
        });
        base.volume_match = true;
        base.source_lufs_integrated = Some(source_lufs);
        let settings = crate::audio::output_route::preview_settings(
            &base,
            device_rate,
            ExportEncoding::default(),
        );
        let mut off = settings.clone();
        off.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
            enabled: false,
            priority: LoudnessPriority::Clean,
        });
        let cancel = AtomicBool::new(false);
        let off_landing =
            crate::audio::preparation_cache::measure_for_device(&pcm, &off, device_rate, &cancel)
                .unwrap();
        let before = raw(&off) + db(off_landing.file_gain * off_landing.device_gain);

        let (key_path, mtime) = source(&format!("reference-switch-on{target}"));
        let key = Key::new(&key_path, mtime, &settings).unwrap();
        let entry = DecodedCacheEntry {
            canonical_path: key_path.clone(),
            mtime,
            pcm: pcm.clone(),
        };
        let (tx, rx) = mpsc::channel::<AudioCommand>();
        let mut pending = settings.clone();
        pending.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
            level_in_db: 0.0,
            ..Default::default()
        });
        let started = std::time::Instant::now();
        assert!(try_spawn_lufs_preview_worker(
            Some(&entry),
            PreviewWorkRequest {
                settings: pending,
                generation: 1,
                track_epoch: 1,
                landing_enabled: true,
                device_rate,
                gain_staging: Some(GainStagingWork {
                    key: key.clone(),
                    analysis: None,
                }),
            },
            &tx,
            &Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        ));
        let mut messages = Vec::new();
        let mut arrived = Vec::new();
        loop {
            let message = rx
                .recv_timeout(std::time::Duration::from_secs(300))
                .unwrap();
            let AudioCommand::PreviewLandingReady {
                settings,
                gain,
                device_gain,
                vm_gain,
                finished,
                gain_staging,
                error,
                ..
            } = message
            else {
                panic!("unexpected command");
            };
            assert!(error.is_none(), "{error:?}");
            arrived.push(started.elapsed().as_secs_f64());
            messages.push((settings, gain, device_gain, vm_gain, gain_staging));
            if finished {
                break;
            }
        }
        assert_eq!(
            messages.len(),
            4,
            "estimate, its landing, exact + VM, exact + landing"
        );
        eprintln!(
            "reference {target}: the worker's messages at {:.2} s (estimate), {:.2} s (its real              landing), {:.2} s (exact), {:.2} s (settled landing)",
            arrived[0], arrived[1], arrived[2], arrived[3]
        );
        let (playing, _, _, est_vm, est) = &messages[0];
        let Some(GainStagingOutcome::Estimated(est, Some(predicted))) = est else {
            panic!("the estimate comes first, with its predicted landing");
        };
        let (_, real_file, real_device, _, _) = &messages[1];
        let (real_file, real_device) = (real_file.unwrap(), real_device.unwrap());
        let (settled, _, _, settled_vm, resolved) = &messages[2];
        let Some(GainStagingOutcome::Resolved(resolved)) = resolved else {
            panic!("then the exact result");
        };
        let (_, final_file, final_device, _, _) = &messages[3];
        let (final_file, final_device) = (final_file.unwrap(), final_device.unwrap());
        let (est_vm, settled_vm) = (est_vm.unwrap(), settled_vm.unwrap());

        let est_raw = raw(playing);
        let settled_raw = raw(settled);
        let predicted_level = est_raw + db(*predicted);
        let real_level = est_raw + db(real_file * real_device);
        let settled_level = settled_raw + db(final_file * final_device);
        let est_vm_level = est_raw + db(est_vm);
        let settled_vm_level = settled_raw + db(settled_vm);
        eprintln!(
            "reference {target}: before {before:.2} | estimate drive {:+.3} (exact {:+.3}) | \
             Preview LUFS on: predicted {predicted_level:.2}, real landing {real_level:.2}, \
             settled {settled_level:.2}, step at settle {:+.3} dB | \
             Preview LUFS off: estimate {est_raw:.2}, settled {settled_raw:.2} | \
             Volume Match on: estimate {est_vm_level:.2}, settled {settled_vm_level:.2} | \
             predicted landing {:+.3} dB against real {:+.3} dB",
            est.gains.limiter_drive_db,
            resolved.exact.gains.limiter_drive_db,
            settled_level - real_level,
            db(*predicted),
            db(real_file * real_device),
        );
        assert!((real_level - settled_level).abs() < 0.3, "{target}");
        assert!((est_vm_level - settled_vm_level).abs() < 0.3, "{target}");
        if resolved.audition == est.gains {
            assert_eq!(
                (final_file, final_device, settled_vm),
                (real_file, real_device, est_vm),
                "{target}: no step at settle"
            );
            assert_eq!(settled_raw, est_raw, "{target}: the same chain");
        }
        // The reference song is not bright: even the prediction is close.
        assert!((predicted_level - settled_level).abs() < 0.3, "{target}");
    }
}

/// V2 research, opt-in (condition 2): what measuring the estimate chain's
/// real landing costs, alone and alongside the exact search, on one file
/// (`YES_MASTER_BENCH_FILE`; Universal 0.75, Custom, ceiling -1, Clean,
/// around -9). Each measurement uses settings no earlier one has cached.
#[test]
#[ignore = "timing research; YES_MASTER_BENCH_FILE"]
fn v2_real_landing_alongside_the_exact_search() {
    use std::time::Instant;
    let path =
        PathBuf::from(std::env::var_os("YES_MASTER_BENCH_FILE").expect("YES_MASTER_BENCH_FILE"));
    let pcm: PlaybackPcm = crate::decode::decode_full(&path).unwrap().into();
    let level =
        crate::analysis::measure_source_level(&pcm.samples, pcm.sample_rate, pcm.channels).unwrap();
    let device_rate = 48_000;
    let mut variant = 0;
    let mut next = || {
        variant += 1;
        let mut s = settings_with_intensity(0.75);
        s.advanced.compression_density = None;
        s.advanced.lufs_offset_db = Some(-9.0 - 0.01 * variant as f32);
        s.advanced.ceiling_dbtp = Some(-1.0);
        s.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
            enabled: true,
            priority: LoudnessPriority::Clean,
        });
        let s = crate::audio::output_route::preview_settings(
            &s,
            device_rate,
            ExportEncoding::default(),
        );
        let est = crate::gain_staging::estimate_preview(
            &pcm.samples,
            pcm.sample_rate,
            pcm.channels,
            &s,
            Some(&level),
            None,
        )
        .unwrap()
        .unwrap();
        let mut playing = s.clone();
        playing.advanced.gain_staging_resolved = Some(est.resolution.gains);
        (s, playing)
    };
    let exact = |s: &MasteringSettings| {
        let t = Instant::now();
        crate::gain_staging::resolve_preview(
            &pcm.samples,
            pcm.sample_rate,
            pcm.channels,
            s,
            Some(&level),
            None,
        )
        .unwrap()
        .unwrap();
        t.elapsed().as_secs_f64()
    };
    let landing = |s: &MasteringSettings| {
        let t = Instant::now();
        crate::audio::preparation_cache::measure_for_device(
            &pcm,
            s,
            device_rate,
            &AtomicBool::new(false),
        )
        .unwrap();
        t.elapsed().as_secs_f64()
    };
    for round in 1..=3 {
        let (a, _) = next();
        let exact_alone = exact(&a);
        let (_, b) = next();
        let landing_alone = landing(&b);
        let (c, d) = next();
        let t = Instant::now();
        let (exact_with, landing_with) = std::thread::scope(|scope| {
            let side = scope.spawn(|| landing(&d));
            let e = exact(&c);
            (e, side.join().unwrap())
        });
        let together = t.elapsed().as_secs_f64();
        eprintln!(
            "round {round}: exact alone {exact_alone:.2} s, landing alone {landing_alone:.2} s,              sequential {:.2} s | alongside: exact {exact_with:.2} s, landing {landing_with:.2} s,              both done {together:.2} s",
            exact_alone + landing_alone
        );
    }
}

/// A superseded resolution is cancelled, never stored, and never changes
/// what the line shows.
#[test]
fn a_superseded_resolution_is_discarded() {
    let pcm = song();
    let (path, mtime) = source("superseded");
    let first = switched_on(-9.0, LoudnessPriority::Clean);
    let second = switched_on(-11.0, LoudnessPriority::Clean);
    let first_key = Key::new(&path, mtime, &first).unwrap();
    let second_key = Key::new(&path, mtime, &second).unwrap();
    assert_ne!(first_key, second_key);

    let active = |gate: &PreviewWorkerGate| PreviewWorkRequest {
        settings: first.clone(),
        generation: 1,
        track_epoch: gate.epoch,
        landing_enabled: true,
        device_rate: 48_000,
        gain_staging: Some(GainStagingWork {
            key: first_key.clone(),
            analysis: None,
        }),
    };
    let mut gate = PreviewWorkerGate::default();
    gate.active = Some(active(&gate));
    gate.cancel_superseded_gain_staging(Some(&first_key));
    assert!(
        !gate.cancelled.load(Ordering::Relaxed),
        "the same settings keep it"
    );
    gate.cancel_superseded_gain_staging(Some(&second_key));
    assert!(
        gate.cancelled.load(Ordering::Relaxed),
        "new settings cancel it"
    );
    let mut gate = PreviewWorkerGate::default();
    gate.active = Some(active(&gate));
    gate.cancel_superseded_gain_staging(None);
    assert!(
        gate.cancelled.load(Ordering::Relaxed),
        "switching off cancels it"
    );

    // A cancelled resolution stores nothing.
    let cancel = AtomicBool::new(true);
    assert!(resolve_cached(&first_key, &pcm, &first, None, &cancel).is_err());
    assert_eq!(lookup(&first_key), None);

    // A result for an older generation never changes the line; the live
    // generation's does.
    let measuring = Some(AutoGainStagingReadout::Measuring);
    let resolution = Resolution {
        gains: ResolvedGainStaging {
            level_in_db: 2.0,
            limiter_drive_db: 3.0,
            limiter_load_db: 1.5,
            ..Default::default()
        },
        delivered_lufs: -9.1,
        target_lufs: -9.0,
    };
    let entry = LiveEntry {
        exact: resolution,
        audition: resolution.gains,
    };
    let outcome = Some(GainStagingOutcome::Resolved(entry));
    assert_eq!(worker_readout(measuring, 4, 5, outcome), measuring);
    assert_eq!(
        worker_readout(measuring, 5, 5, outcome),
        Some(resolution.readout())
    );
    // Slice 8: the estimate's line, only for the live generation.
    let estimated = Some(GainStagingOutcome::Estimated(resolution, None));
    assert_eq!(worker_readout(measuring, 4, 5, estimated), measuring);
    assert_eq!(
        worker_readout(measuring, 5, 5, estimated),
        Some(resolution.estimated_readout())
    );
    assert_eq!(
        worker_readout(measuring, 5, 5, Some(GainStagingOutcome::Inert)),
        Some(AutoGainStagingReadout::Unusable)
    );
    assert_eq!(worker_readout(measuring, 5, 5, None), measuring);
}

/// Slice 8, F3: the exact result replaces the estimate audition plays only
/// when their drives differ by the threshold or more; below it the chain's
/// coefficients stay exactly as they are, so nothing changes at all.
#[test]
fn refining_changes_nothing_below_the_threshold() {
    let exact = Resolution {
        gains: ResolvedGainStaging {
            level_in_db: 1.5,
            limiter_drive_db: 2.0,
            limiter_load_db: 3.0,
            stopped_at_clean_limit: false,
            stopped_by_peak_check: false,
        },
        delivered_lufs: -9.05,
        target_lufs: -9.0,
    };
    let near = |drive: f32| Resolution {
        gains: ResolvedGainStaging {
            limiter_drive_db: drive,
            limiter_load_db: 2.8,
            ..exact.gains
        },
        delivered_lufs: -9.1,
        target_lufs: -9.0,
    };
    let settings = switched_on(-9.0, LoudnessPriority::Clean);
    let coeffs = |gains: ResolvedGainStaging| {
        let mut s = settings.clone();
        s.advanced.gain_staging_resolved = Some(gains);
        crate::dsp::ChainCoeffs::from_settings(48_000, &s)
    };
    for drive in [1.71, 1.9, 2.0, 2.1, 2.29] {
        let estimate = near(drive);
        let audition = audition_gains(&exact, Some(&estimate));
        assert_eq!(audition.limiter_drive_db, drive, "kept: {drive}");
        assert_eq!(audition.level_in_db, exact.gains.level_in_db);
        assert_eq!(
            coeffs(audition),
            coeffs(estimate.gains),
            "the chain does not change: {drive}"
        );
    }
    for drive in [1.69, 1.0, 2.31, 4.0] {
        let audition = audition_gains(&exact, Some(&near(drive)));
        assert_eq!(audition, exact.gains, "replaced: {drive}");
        assert_ne!(coeffs(audition), coeffs(near(drive).gains));
    }
    assert_eq!(audition_gains(&exact, None), exact.gains);
    let other_level = Resolution {
        gains: ResolvedGainStaging {
            level_in_db: 1.0,
            ..near(2.0).gains
        },
        ..near(2.0)
    };
    assert_eq!(audition_gains(&exact, Some(&other_level)), exact.gains);
}

/// Slice 8: the Clean estimate follows the export's search to within F1's
/// 0.5 dB, and exports never use it (their resolution is the exact one,
/// pinned above). Where the export stops at the clean limit, the estimate
/// stops there too and never passes it: its search caps every drive at the
/// clean limit (pinned on the search itself in `gain_staging`).
#[test]
fn the_estimate_lands_near_the_exact_drive() {
    let pcm = music_like();
    let mut at_the_limit = 0;
    for (name, target) in [
        ("estimate-clean-5", -5.0),
        ("estimate-clean-9", -9.0),
        ("estimate-clean-11", -11.0),
        ("estimate-clean-14", -14.0),
    ] {
        let (path, mtime) = source(name);
        let settings = switched_on(target, LoudnessPriority::Clean);
        let key = Key::new(&path, mtime, &settings).unwrap();
        let cancel = AtomicBool::new(false);
        let est = estimate(&key, &pcm, &settings, None, &cancel)
            .unwrap()
            .expect("active")
            .resolution;
        let exact = resolve_cached(&key, &pcm, &settings, Some(&est), &cancel)
            .unwrap()
            .expect("active");
        let gap = est.gains.limiter_drive_db - exact.exact.gains.limiter_drive_db;
        assert_eq!(
            est.gains.level_in_db, exact.exact.gains.level_in_db,
            "{name}"
        );
        assert!(gap.abs() <= 0.5, "{name}: estimate {gap:+.3} dB from exact");
        assert!(gap <= 1.5, "{name}");
        if exact.exact.gains.stopped_at_clean_limit {
            at_the_limit += 1;
            assert!(est.gains.stopped_at_clean_limit, "{name}");
            assert!(gap <= 0.01, "{name}: {gap:+.4} dB past the clean limit");
        }
        // A cancelled estimate is an error, never a result.
        assert!(estimate(&key, &pcm, &settings, None, &AtomicBool::new(true)).is_err());
    }
    assert!(
        at_the_limit > 0,
        "the clean limit binds on at least one case"
    );
}

/// Slice 8, why Reach target has no fast estimate, restated after V1
/// (2026-11-30). On this bright signal the export's final check reads a
/// higher peak (the qualified meter's finite-sinc half) than any cheap
/// reading, so the research readings miss the exact drive by far. At -6 the
/// search stops by the peak check, past the clean limit, and the lowpass
/// reading lands more than 1.5 dB above it. At -9 the search now reaches the
/// target (before V1 its peak check fired at a dip below the clean cap and
/// the line blamed the song's peaks), and the lowpass reading lands more
/// than 1.5 dB below it. Only the qualified reading on every pass, at close
/// to the export's cost, follows it. The shipped behaviour: no estimate, so
/// audition waits for the exact result.
///
/// The once-verified reading (research only, never in a release build) is
/// no fast estimate either. It checks its stopping pass once with the
/// qualified reading, against a 0.05 LU tolerance, and when that check fails
/// it searches again with the qualified reading on every pass, at the
/// qualified reading's cost. At -6 the check fails. At -9 the lowpass search
/// stops 1.75 dB short at a pass where the check passes, so the reading
/// keeps its lowpass search and misses with it. Neither check is a close
/// call: the two landings it compares differ by 0.68 LU or more, or are
/// equal.
///
/// Each reading is one number on every machine (F09, fixed 2026-12-08).
/// Until then the estimate split its passes into as many chunks as it had
/// worker threads at that moment, so a reading followed the machine's core
/// count and whatever else borrowed from the shared budget: on one worker
/// (two or three logical cores, as on GitHub's macOS arm64 runner, where the
/// first run of this test failed) the lowpass search at -9 stopped 12.4 dB
/// short and the once-verified reading searched again; on GitHub's four-core
/// Windows runner a third outcome, 1.41 dB short, appeared when another test
/// held the one spare worker. The estimate now always splits a song the way
/// a machine with the full budget does (this six-second signal: in two), and
/// the budget only decides how many chunks run at once. The readings are
/// taken at three pinned budgets and must be identical.
#[test]
fn reach_target_on_bright_material_has_no_estimate() {
    use crate::gain_staging::{
        estimate_preview_with, EstimatePeak, CLEAN_LIMIT_DB, TARGET_TOLERANCE_LU,
    };
    let pcm = music_like();
    for (target, name) in [(-6.0, "estimate-reach-6"), (-9.0, "estimate-reach-9")] {
        let settings = switched_on(target, LoudnessPriority::ReachTarget);
        let (path, mtime) = source(name);
        let key = Key::new(&path, mtime, &settings).unwrap();
        let cancel = AtomicBool::new(false);
        assert!(estimate(&key, &pcm, &settings, None, &cancel)
            .unwrap()
            .is_none());
        let exact = resolve_cached(&key, &pcm, &settings, None, &cancel)
            .unwrap()
            .expect("active")
            .exact;
        if exact.gains.stopped_by_peak_check {
            assert_eq!(target, -6.0, "{exact:?}");
            assert!(exact.gains.limiter_load_db > CLEAN_LIMIT_DB, "{exact:?}");
        } else {
            assert_eq!(target, -9.0, "{exact:?}");
            assert!(
                exact.delivered_lufs >= target - TARGET_TOLERANCE_LU,
                "{exact:?}"
            );
        }
        // The reading's drive against the exact one on a machine with this
        // worker budget, and whether the reading ran its search again with
        // the qualified reading on every pass (only the once-verified reading
        // ever does).
        let drive = |budget: usize, peak: EstimatePeak| {
            let _pinned = crate::peak_meter::PinnedRangeBudget::pin(budget);
            let (est, searched_again) = estimate_preview_with(
                &pcm.samples,
                pcm.sample_rate,
                pcm.channels,
                &settings,
                None,
                peak,
                0.0,
                None,
            )
            .unwrap()
            .expect("active");
            let gap = est.gains.limiter_drive_db - exact.gains.limiter_drive_db;
            eprintln!(
                "{target}, budget {budget}: {peak:?} {gap:+.3} dB, searched again: {searched_again}"
            );
            (gap, searched_again)
        };
        let mut readings = Vec::new();
        for budget in [1, 2, 5] {
            let (qualified, _) = drive(budget, EstimatePeak::Qualified);
            assert!(
                qualified.abs() <= 0.5,
                "{target}, budget {budget}: qualified {qualified:+.3} dB"
            );
            let (lowpass, searched_again) = drive(budget, EstimatePeak::Lowpass);
            assert!(!searched_again, "the lowpass reading never searches again");
            let (verified, searched_again) = drive(budget, EstimatePeak::Verified);
            // The once-verified reading either paid for the qualified search
            // and follows the exact result as the qualified reading does, or
            // kept its lowpass search and misses with it.
            let follows_at_full_cost = searched_again && verified.abs() <= 0.5;
            if exact.gains.stopped_by_peak_check {
                assert!(
                    lowpass > 1.5,
                    "budget {budget}: lowpass {lowpass:+.3} dB: the recorded overshoot"
                );
                assert!(
                    follows_at_full_cost,
                    "{target}, budget {budget}: verified {verified:+.3} dB, searched again: {searched_again}"
                );
            } else {
                assert!(
                    lowpass < -1.5,
                    "budget {budget}: lowpass {lowpass:+.3} dB: the recorded miss"
                );
                assert!(!searched_again, "budget {budget}: the check passes");
                assert!(
                    verified < -1.5,
                    "budget {budget}: verified {verified:+.3} dB: the recorded miss"
                );
            }
            readings.push((
                qualified.to_bits(),
                lowpass.to_bits(),
                verified.to_bits(),
                searched_again,
            ));
        }
        assert!(
            readings.windows(2).all(|pair| pair[0] == pair[1]),
            "{target}: a reading differs with the worker budget: {readings:?}"
        );
    }
}

/// F09. Audition's fast estimate is the same on every machine: it splits a
/// song into chunks the same way whatever the worker budget (the budget only
/// decides how many chunks run at once), so its gains and the landing it
/// predicts do not depend on the core count, or on what else is using the
/// budget at that moment. Before, the number of chunks was the number of
/// worker threads available.
#[test]
fn the_estimate_is_the_same_at_every_worker_budget() {
    use crate::gain_staging::estimate_preview;
    // Long enough to split into four chunks, so the budgets below really
    // run a different number at once.
    let short = music_like();
    let pcm: PlaybackPcm = DecodedPcm {
        samples: short
            .samples
            .iter()
            .copied()
            .cycle()
            .take(short.samples.len() * 2)
            .collect(),
        sample_rate: short.sample_rate,
        channels: short.channels,
    }
    .into();
    assert!(pcm.samples.len() / usize::from(pcm.channels) >= 4 * (1 << 17));
    for target in [-9.0, -14.0] {
        let settings = switched_on(target, LoudnessPriority::Clean);
        let at = |budget: usize| {
            let _pinned = crate::peak_meter::PinnedRangeBudget::pin(budget);
            estimate_preview(
                &pcm.samples,
                pcm.sample_rate,
                pcm.channels,
                &settings,
                None,
                None,
            )
            .unwrap()
            .expect("Clean has an estimate")
        };
        let one = at(1);
        for budget in [2, 3, 4, 16] {
            let other = at(budget);
            assert_eq!(
                (
                    other.resolution.gains.level_in_db.to_bits(),
                    other.resolution.gains.limiter_drive_db.to_bits(),
                    other.resolution.gains.limiter_load_db.to_bits(),
                    other.resolution.delivered_lufs.to_bits(),
                    other.landing_gain_lin.to_bits(),
                ),
                (
                    one.resolution.gains.level_in_db.to_bits(),
                    one.resolution.gains.limiter_drive_db.to_bits(),
                    one.resolution.gains.limiter_load_db.to_bits(),
                    one.resolution.delivered_lufs.to_bits(),
                    one.landing_gain_lin.to_bits(),
                ),
                "{target}: budget {budget} against one worker: {other:?} vs {one:?}"
            );
        }
    }
}

/// V1 (2026-11-30 verification): on Reach target's peak-check stop the
/// export delivers its best pass (the loudest, or the lightest within
/// 0.1 LU of it), never the pass that tripped the stop. The gains, load and
/// loudness it reports describe that pass, its audio is exactly the chain
/// built from those gains (rule 9), and audition resolves the same gains
/// without rendering the pass again.
///
/// `perf-4` (2026-12-08): the export delivers that pass from the buffers it
/// was rendered into, kept while the search went on, instead of rendering it
/// a second time. A delivery too large to keep is still rendered again.
/// Both ways give the same audio, measurements, history and gains, and both
/// equal the rule 9 chain.
#[test]
fn a_peak_check_stop_delivers_its_best_pass() {
    use crate::gain_staging::{render_export, render_keeping, DriveStop, NO_PROGRESS_LOUDNESS_LU};
    let pcm = music_like();
    let target = -6.0;
    let settings = switched_on(target, LoudnessPriority::ReachTarget);
    let encoding = ExportEncoding::default();
    let mut export = settings.clone();
    export.volume_match = false;
    let rate = encoding.delivery_rate(export.effective_sample_rate(pcm.sample_rate));
    let bits = encoding.delivery_bits(export.effective_bit_depth());

    // The same export with nothing kept: the delivered pass is rendered
    // once more, as every one was before `perf-4`.
    let mut export_twice = export.clone();
    let trace_twice = std::cell::RefCell::new(Vec::new());
    let rendered_twice = render_keeping(
        &pcm.samples,
        pcm.sample_rate,
        pcm.channels,
        &mut export_twice,
        None,
        rate,
        bits,
        0,
        None,
        &|f| trace_twice.borrow_mut().push(f),
    )
    .unwrap()
    .expect("active");

    let trace = std::cell::RefCell::new(Vec::new());
    let outcome = render_export(
        &pcm.samples,
        pcm.sample_rate,
        pcm.channels,
        &mut export,
        rate,
        bits,
        None,
        &|f| trace.borrow_mut().push(f),
    )
    .unwrap()
    .expect("active");
    assert_eq!(outcome.stop, DriveStop::PeakCheck);
    // Kept or rendered again: the same file, numbers and search.
    assert_eq!(rendered_twice.samples.len(), outcome.samples.len());
    assert!(rendered_twice
        .samples
        .iter()
        .zip(&outcome.samples)
        .all(|(a, b)| a.to_bits() == b.to_bits()));
    let facts = |m: &crate::output_protection::ProtectedPcm| {
        (
            m.gain_lin.to_bits(),
            m.lufs.to_bits(),
            m.lra.to_bits(),
            m.true_peak_dbtp.to_bits(),
            m.peak_upper.to_bits(),
            m.interval_db.to_bits(),
            m.used_fresh_meter,
        )
    };
    assert_eq!(facts(&rendered_twice.measured), facts(&outcome.measured));
    assert_eq!(rendered_twice.history, outcome.history);
    assert_eq!(
        (rendered_twice.stop, rendered_twice.delivered_pass),
        (outcome.stop, outcome.delivered_pass)
    );
    assert_eq!(
        export_twice.advanced.gain_staging_resolved,
        export.advanced.gain_staging_resolved
    );
    // The bar never goes back and ends at 100%. With the pass kept nothing
    // is rendered after the search, so the bar goes straight to the end;
    // rendered again, the bar keeps moving through that render.
    let searched = 0.4 + 0.6 / 9.0 * outcome.passes as f32;
    let after_the_search = |trace: &[f32]| trace.iter().any(|&f| f > searched + 1e-4 && f < 1.0);
    let trace = trace.into_inner();
    assert!(trace.windows(2).all(|w| w[1] >= w[0]), "monotonic");
    assert_eq!(trace.last(), Some(&1.0));
    assert!(!after_the_search(&trace), "nothing is rendered again");
    let trace_twice = trace_twice.into_inner();
    assert!(trace_twice.windows(2).all(|w| w[1] >= w[0]), "monotonic");
    assert_eq!(trace_twice.last(), Some(&1.0));
    assert!(
        after_the_search(&trace_twice),
        "the extra render moves the bar"
    );
    let passes = &outcome.history;
    let k = outcome.delivered_pass;
    assert_eq!(passes.len(), outcome.passes);
    assert!(
        k + 1 < passes.len(),
        "not the pass that tripped the stop: {passes:?}"
    );
    let loudest = passes
        .iter()
        .map(|p| p.delivered_lufs)
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        loudest - passes[k].delivered_lufs < NO_PROGRESS_LOUDNESS_LU,
        "{passes:?}"
    );
    for p in passes {
        assert!(
            loudest - p.delivered_lufs >= NO_PROGRESS_LOUDNESS_LU
                || p.drive_db >= passes[k].drive_db,
            "a lighter pass was as loud: {passes:?}"
        );
    }
    let gains = export.advanced.gain_staging_resolved.expect("resolved");
    assert_eq!(gains.limiter_drive_db, passes[k].drive_db);
    assert_eq!(gains.limiter_load_db, passes[k].load_db);
    assert!(gains.stopped_by_peak_check && !gains.stopped_at_clean_limit);
    assert_eq!(outcome.measured.lufs, passes[k].delivered_lufs);
    let last = passes[passes.len() - 1];
    assert!(last.load_db > gains.limiter_load_db, "{passes:?}");

    // Rule 9: the chain built from the reported gains, through the export's
    // own conversion and finalizer.
    let mut built = export.clone();
    built.advanced.gain_staging_resolved = Some(gains);
    let ch = usize::from(pcm.channels);
    let mut chain = crate::dsp::MasteringChain::new(pcm.sample_rate, ch, &built);
    let mut rendered = pcm.samples.to_vec();
    chain.process_interleaved(&mut rendered, ch);
    chain.flush_render_tail(&mut rendered, ch);
    let mut expected = if rate != pcm.sample_rate {
        crate::sample_rate::convert_interleaved(&rendered, pcm.sample_rate, rate, pcm.channels)
            .unwrap()
    } else {
        rendered
    };
    let measured = crate::output_protection::finalize(
        &mut expected,
        rate,
        pcm.channels,
        bits,
        Some(target),
        export.effective_ceiling_dbtp(),
        None,
    )
    .unwrap();
    assert_eq!(expected.len(), outcome.samples.len());
    assert!(expected
        .iter()
        .zip(&outcome.samples)
        .all(|(a, b)| a.to_bits() == b.to_bits()));
    assert_eq!(measured.lufs, outcome.measured.lufs);

    // Audition resolves the same pass.
    let (path, mtime) = source("peak-check-best-pass");
    let key = Key::new(&path, mtime, &settings).unwrap();
    let live = resolve_cached(&key, &pcm, &settings, None, &AtomicBool::new(false))
        .unwrap()
        .expect("active");
    assert_eq!(live.exact.gains, gains);
    assert_eq!(live.exact.delivered_lufs, outcome.measured.lufs);
}

/// Slice 8: Reach target never produces an estimate. The worker sends no
/// estimated message: its first message carries the exact resolution, and
/// audition plays exactly that (until then the chain held its drive, pinned
/// by the pending test above).
#[test]
fn reach_target_never_produces_an_estimate() {
    let pcm = song();
    let (path, mtime) = source("reach-no-estimate");
    let settings = switched_on(-9.0, LoudnessPriority::ReachTarget);
    let key = Key::new(&path, mtime, &settings).unwrap();
    let cancel = AtomicBool::new(false);
    assert!(!crate::gain_staging::has_estimate(&settings));
    assert!(estimate(&key, &pcm, &settings, Some(analysis()), &cancel)
        .unwrap()
        .is_none());
    let entry = DecodedCacheEntry {
        canonical_path: path.clone(),
        mtime,
        pcm: pcm.clone(),
    };
    let (tx, rx) = mpsc::channel::<AudioCommand>();
    let mut pending = settings.clone();
    pending.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
        level_in_db: 1.0,
        limiter_drive_db: 2.0,
        ..Default::default()
    });
    assert!(try_spawn_lufs_preview_worker(
        Some(&entry),
        PreviewWorkRequest {
            settings: pending,
            generation: 7,
            track_epoch: 2,
            landing_enabled: false,
            device_rate: 48_000,
            gain_staging: Some(GainStagingWork {
                key: key.clone(),
                analysis: Some(analysis()),
            }),
        },
        &tx,
        &Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    ));
    match rx
        .recv_timeout(std::time::Duration::from_secs(120))
        .unwrap()
    {
        AudioCommand::PreviewLandingReady {
            settings: playing,
            gain_staging: Some(GainStagingOutcome::Resolved(found)),
            finished,
            ..
        } => {
            assert!(finished);
            assert_eq!(found.audition, found.exact.gains, "no estimate to keep");
            assert_eq!(
                playing.advanced.gain_staging_resolved,
                Some(found.exact.gains)
            );
            assert_eq!(lookup(&key), Some(found));
        }
        _ => panic!("the exact result comes first, with no estimate before it"),
    }
}

/// With `Preview LUFS` on, an exact result that no estimate has been playing
/// reaches the audio thread in one message, together with its own measured
/// level (and its Volume Match): Reach target, which has no estimate, and
/// Clean when the resolution was already in the cache. Before 2026-12-08
/// the result went out first and its level seconds later, so the new gains
/// played meanwhile with only the attenuating part of the previous chain's
/// level, and the sound changed twice. Until the one message audition keeps
/// the chain it was playing (rule 8, pinned by the pending tests above).
/// With the preview level off there is no level to wait for, and the result
/// goes out at once as before
/// (`reach_target_never_produces_an_estimate`).
#[test]
fn an_exact_result_nothing_played_arrives_with_its_level() {
    let pcm = song();
    let source_lufs =
        crate::engine::measure_integrated_lufs(&pcm.samples, pcm.sample_rate, pcm.channels)
            .unwrap();
    for (priority, name, already_resolved) in [
        (LoudnessPriority::ReachTarget, "held-reach", false),
        (LoudnessPriority::Clean, "held-clean-from-the-cache", true),
    ] {
        let (path, mtime) = source(name);
        let mut settings = switched_on(-9.0, priority);
        settings.volume_match = true;
        settings.source_lufs_integrated = Some(source_lufs);
        let key = Key::new(&path, mtime, &settings).unwrap();
        if already_resolved {
            resolve_cached(&key, &pcm, &settings, None, &AtomicBool::new(false))
                .unwrap()
                .expect("active");
        }
        let entry = DecodedCacheEntry {
            canonical_path: path.clone(),
            mtime,
            pcm: pcm.clone(),
        };
        let (tx, rx) = mpsc::channel::<AudioCommand>();
        let mut pending = settings.clone();
        pending.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
            level_in_db: 1.0,
            limiter_drive_db: 2.0,
            ..Default::default()
        });
        assert!(try_spawn_lufs_preview_worker(
            Some(&entry),
            PreviewWorkRequest {
                settings: pending,
                generation: 11,
                track_epoch: 4,
                landing_enabled: true,
                device_rate: 48_000,
                gain_staging: Some(GainStagingWork {
                    key: key.clone(),
                    analysis: Some(analysis()),
                }),
            },
            &tx,
            &Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        ));
        let mut messages = Vec::new();
        loop {
            let message = rx
                .recv_timeout(std::time::Duration::from_secs(120))
                .unwrap();
            let finished = matches!(
                message,
                AudioCommand::PreviewLandingReady { finished: true, .. }
            );
            messages.push(message);
            if finished {
                break;
            }
        }
        assert_eq!(
            messages.len(),
            1,
            "{name}: the result and its level arrive in one message"
        );
        match &messages[0] {
            AudioCommand::PreviewLandingReady {
                settings: playing,
                gain: Some(gain),
                device_gain: Some(device_gain),
                vm_gain: Some(vm_gain),
                error: None,
                finished: true,
                gain_staging: Some(GainStagingOutcome::Resolved(found)),
                ..
            } => {
                assert!(gain.is_finite() && *gain > 0.0, "{name}");
                assert!(device_gain.is_finite() && *device_gain > 0.0, "{name}");
                assert!(vm_gain.is_finite() && *vm_gain > 0.0, "{name}");
                assert_eq!(
                    playing.advanced.gain_staging_resolved,
                    Some(found.audition),
                    "{name}"
                );
                assert_eq!(
                    found.audition, found.exact.gains,
                    "{name}: no estimate to keep"
                );
                assert_eq!(lookup(&key), Some(*found), "{name}");
            }
            _ => panic!("{name}: not the result with its level, in one message"),
        }
    }
}

/// V2 research, opt-in: when the worker's messages arrive after a Clean
/// switch-on on one file (`YES_MASTER_BENCH_FILE`; Universal 0.75, Custom,
/// ceiling -1, around -9), with the preview level on and off and Volume
/// Match on and off. Written so it also runs on the code before V2, for the
/// before-and-after comparison. Each run uses its own settings, so no
/// result or measurement is reused.
#[test]
#[ignore = "timing research; YES_MASTER_BENCH_FILE"]
fn v2_worker_timeline() {
    let path =
        PathBuf::from(std::env::var_os("YES_MASTER_BENCH_FILE").expect("YES_MASTER_BENCH_FILE"));
    let pcm: PlaybackPcm = crate::decode::decode_full(&path).unwrap().into();
    let device_rate = 48_000;
    let mut run = 0;
    for (landing, volume_match) in [(true, false), (false, false), (false, true)] {
        run += 1;
        let mut s = settings_with_intensity(0.75);
        s.advanced.compression_density = None;
        s.advanced.lufs_offset_db = Some(-9.0 - 0.01 * run as f32);
        s.advanced.ceiling_dbtp = Some(-1.0);
        s.advanced.auto_gain_staging = Some(AutoGainStagingSettings {
            enabled: true,
            priority: LoudnessPriority::Clean,
        });
        s.volume_match = volume_match;
        let settings = crate::audio::output_route::preview_settings(
            &s,
            device_rate,
            ExportEncoding::default(),
        );
        let (key_path, mtime) = source(&format!("timeline-{run}-{}", std::process::id()));
        let key = Key::new(&key_path, mtime, &settings).unwrap();
        let entry = DecodedCacheEntry {
            canonical_path: key_path.clone(),
            mtime,
            pcm: pcm.clone(),
        };
        let (tx, rx) = mpsc::channel::<AudioCommand>();
        let mut pending = settings.clone();
        pending.advanced.gain_staging_resolved = Some(ResolvedGainStaging::default());
        let started = std::time::Instant::now();
        assert!(try_spawn_lufs_preview_worker(
            Some(&entry),
            PreviewWorkRequest {
                settings: pending,
                generation: 1,
                track_epoch: 1,
                landing_enabled: landing,
                device_rate,
                gain_staging: Some(GainStagingWork {
                    key: key.clone(),
                    analysis: None,
                }),
            },
            &tx,
            &Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        ));
        let mut line = Vec::new();
        loop {
            let AudioCommand::PreviewLandingReady {
                gain,
                finished,
                gain_staging,
                ..
            } = rx
                .recv_timeout(std::time::Duration::from_secs(600))
                .unwrap()
            else {
                panic!("unexpected command");
            };
            let what = match (&gain_staging, gain.is_some(), finished) {
                (Some(GainStagingOutcome::Estimated(..)), _, _) => "estimate playing",
                (None, true, false) => "real level applied",
                (Some(GainStagingOutcome::Resolved(..)), false, false) => "exact numbers",
                (Some(GainStagingOutcome::Resolved(..)), _, true) => "settled",
                _ => "other",
            };
            line.push(format!("{what} {:.2} s", started.elapsed().as_secs_f64()));
            if finished {
                break;
            }
        }
        eprintln!(
            "timeline, preview level {}, Volume Match {}: {}",
            if landing { "on" } else { "off" },
            if volume_match { "on" } else { "off" },
            line.join(", ")
        );
    }
}

// ---------------------------------------------------------------------------
// Speed set, part 1 (2026-12-08 review, `perf-1` and `perf-2`): work the app
// has already done is not done again. Every test here is about the answer
// staying the same.
// ---------------------------------------------------------------------------

/// The music-like song as a 32-bit float file on disk, for the tests that
/// export it.
fn song_on_disk(dir: &std::path::Path) -> PathBuf {
    let path = dir.join("song.wav");
    write_song(&path, &music_like());
    path
}

fn write_song(path: &std::path::Path, pcm: &PlaybackPcm) {
    let spec = hound::WavSpec {
        channels: pcm.channels,
        sample_rate: pcm.sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(path, spec).unwrap();
    for sample in pcm.samples.iter() {
        writer.write_sample(*sample).unwrap();
    }
    writer.finalize().unwrap();
}

fn set_modified(path: &std::path::Path, time: SystemTime) {
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(time)
        .unwrap();
}

/// Other audio written over a file, with the file's modification time put
/// back: the path and the time still name the old mix.
fn replace_keeping_the_timestamp(path: &std::path::Path, pcm: &PlaybackPcm) {
    let stamp = std::fs::metadata(path).unwrap().modified().unwrap();
    write_song(path, pcm);
    set_modified(path, stamp);
    assert_eq!(std::fs::metadata(path).unwrap().modified().unwrap(), stamp);
}

/// What an export delivers when nothing is resolved for the file: its
/// modification time is moved first, so no earlier answer has its name.
fn cold_export(
    source: &std::path::Path,
    settings: &MasteringSettings,
    out: &std::path::Path,
) -> (Vec<u8>, crate::types::RenderedMeasurements) {
    set_modified(
        source,
        SystemTime::now() - std::time::Duration::from_secs(300),
    );
    let (bytes, measured, stages) = export_bytes(source, settings, out);
    assert!(
        !stages.contains(&crate::engine::RenderStage::Verify),
        "a cold export searches: {stages:?}"
    );
    (bytes, measured)
}

/// One Track export: the delivered file's bytes, its measurements and the
/// stages the render went through.
fn export_bytes(
    source: &std::path::Path,
    settings: &MasteringSettings,
    out: &std::path::Path,
) -> (
    Vec<u8>,
    crate::types::RenderedMeasurements,
    Vec<crate::engine::RenderStage>,
) {
    std::fs::create_dir_all(out).unwrap();
    let stages = std::cell::RefCell::new(Vec::new());
    let job = crate::engine::mastering_render_format_staged(
        crate::types::TrackId("export".into()),
        source,
        settings,
        out,
        crate::types::RenderKind::Master,
        crate::engine::RenderJobOptions::default(),
        ExportEncoding::Wav,
        &|stage| stages.borrow_mut().push(stage),
    )
    .unwrap();
    assert!(
        matches!(job.status, crate::types::JobStatus::Done),
        "{:?}",
        job.status
    );
    let bytes = std::fs::read(&job.output_paths[0]).unwrap();
    (
        bytes,
        job.measurements.expect("measured"),
        stages.into_inner(),
    )
}

/// `perf-1`. An export whose settings audition has already resolved for the
/// same file version takes those gains and the plain renderer, and writes
/// exactly the file the export writes when it resolves for itself: the same
/// bytes, the same measurements, the same receipt line. Clean, Reach target,
/// and a delivery at another sample rate.
#[test]
fn an_export_reuses_auditions_resolution_and_writes_the_same_file() {
    use crate::engine::RenderStage;
    let cases: [(LoudnessPriority, f32, Option<u32>); 3] = [
        (LoudnessPriority::Clean, -9.0, None),
        (LoudnessPriority::ReachTarget, -8.5, None),
        (LoudnessPriority::Clean, -11.0, Some(44_100)),
    ];
    for (index, (priority, target, delivery_rate)) in cases.into_iter().enumerate() {
        let dir = tempfile::tempdir().unwrap();
        let source = song_on_disk(dir.path());
        let mut settings = switched_on(target, priority);
        settings.advanced.target_sample_rate = delivery_rate;
        let label = format!("case {index}: {priority:?} {target} {delivery_rate:?}");

        // Nothing resolved: the export searches for itself. That render is
        // its own stage, so the plain render's stages never fire.
        let (own_bytes, own_measured, own_stages) =
            export_bytes(&source, &settings, &dir.path().join("own"));
        assert!(!own_stages.contains(&RenderStage::Verify), "{label}");
        assert!(
            own_measured.auto_gain_staging_digest.is_some(),
            "{label}: the export used the feature"
        );

        // Audition resolves the same settings (the Advanced line shows its
        // numbers), then the same export runs again.
        let song = crate::audio::BenchSong::load(&source);
        let gains = song.resolve_exact(&settings, ExportEncoding::Wav);
        let (reused_bytes, reused_measured, reused_stages) =
            export_bytes(&source, &settings, &dir.path().join("reused"));
        assert!(
            reused_stages.contains(&RenderStage::Verify)
                && reused_stages.contains(&RenderStage::Tail),
            "{label}: the export took the plain render: {reused_stages:?}"
        );
        assert_eq!(reused_measured, own_measured, "{label}");
        assert!(
            reused_bytes == own_bytes,
            "{label}: the delivered file differs"
        );
        // The gains it reused are the ones its own search found.
        let digest = reused_measured.auto_gain_staging_digest.unwrap();
        let mut with_gains = settings.clone();
        with_gains.advanced.gain_staging_resolved = Some(gains);
        assert_eq!(
            Some(digest),
            crate::gain_staging::receipt_digest(&with_gains),
            "{label}"
        );
    }
}

/// `perf-1`, the lock on it: audition's resolution is taken only for the
/// file version it was made for and for the same settings. A new bounce over
/// the file, another target or another priority, and the export resolves
/// for itself.
#[test]
fn an_export_resolves_for_itself_when_the_file_or_the_settings_differ() {
    use crate::engine::RenderStage;
    let dir = tempfile::tempdir().unwrap();
    let source = song_on_disk(dir.path());
    let settings = switched_on(-9.3, LoudnessPriority::Clean);
    let song = crate::audio::BenchSong::load(&source);
    song.resolve_exact(&settings, ExportEncoding::Wav);
    let searched = |stages: &[RenderStage]| !stages.contains(&RenderStage::Verify);

    // The settings audition resolved: reused.
    let (_, _, stages) = export_bytes(&source, &settings, &dir.path().join("same"));
    assert!(!searched(&stages), "{stages:?}");

    // Other settings: not reused.
    for (name, other) in [
        ("target", switched_on(-9.4, LoudnessPriority::Clean)),
        ("priority", switched_on(-9.3, LoudnessPriority::ReachTarget)),
    ] {
        let (_, _, stages) = export_bytes(&source, &other, &dir.path().join(name));
        assert!(searched(&stages), "{name}: {stages:?}");
    }

    // The same audio written again (another modification time): another
    // file version, so not reused, and the file is the same as before.
    let (before, _, _) = export_bytes(&source, &settings, &dir.path().join("before"));
    set_modified(
        &source,
        SystemTime::now() - std::time::Duration::from_secs(300),
    );
    let (after, _, stages) = export_bytes(&source, &settings, &dir.path().join("after"));
    assert!(searched(&stages), "a new file version: {stages:?}");
    assert!(after == before);
}

/// What the export's content check rests on: the fingerprint is the same for
/// the same decoded audio wherever it sits in memory, and different for one
/// bit of one sample anywhere, for two samples changing places, for a sample
/// more or fewer, for another rate or channel count, and for `-0.0` in the
/// place of `0.0`.
#[test]
fn the_audio_fingerprint_tells_decoded_audio_apart_bit_for_bit() {
    let audio = music_like();
    let of = |samples: &[f32]| AudioFingerprint::of(samples, 48_000, 2);
    let same = of(&audio.samples);
    assert_eq!(same, of(&audio.samples.to_vec()));

    let last = audio.samples.len() - 1;
    for index in [0, 1, last / 2, last / 2 + 1, last - 1, last] {
        let mut other = audio.samples.to_vec();
        other[index] = f32::from_bits(other[index].to_bits() ^ 1);
        assert_ne!(same, of(&other), "one bit of sample {index}");
    }
    let mut swapped = audio.samples.to_vec();
    swapped.swap(1_000, 1_001);
    assert_ne!(audio.samples[1_000], audio.samples[1_001]);
    assert_ne!(same, of(&swapped), "left and right of one frame exchanged");
    // An odd number of samples: the last one counts too.
    let odd = &audio.samples[..last];
    assert_ne!(same, of(odd));
    let mut odd_changed = odd.to_vec();
    odd_changed[last - 1] = f32::from_bits(odd_changed[last - 1].to_bits() ^ 1);
    assert_ne!(of(odd), of(&odd_changed), "the last of an odd number");
    let mut longer = audio.samples.to_vec();
    longer.push(0.0);
    assert_ne!(same, of(&longer));

    assert_ne!(same, AudioFingerprint::of(&audio.samples, 44_100, 2));
    assert_ne!(same, AudioFingerprint::of(&audio.samples, 48_000, 1));
    assert_ne!(of(&[0.0, 0.5]), of(&[-0.0, 0.5]));
    assert_ne!(of(&[]), of(&[0.0]));
}

/// Review finding on `perf-1` (2026-12-14; Codex's finding 6). A new mix
/// written over the file with the old modification time kept has the name
/// audition's resolution is stored under and none of its audio. The export
/// must not deliver the new mix with the old mix's level in and drive: it
/// resolves for itself and writes what a cold export of the new mix writes.
#[test]
fn an_export_resolves_for_itself_when_a_replacement_keeps_the_timestamp() {
    use crate::engine::RenderStage;
    let dir = tempfile::tempdir().unwrap();
    let source = song_on_disk(dir.path());
    let settings = switched_on(-9.2, LoudnessPriority::Clean);
    let old_gains =
        crate::audio::BenchSong::load(&source).resolve_exact(&settings, ExportEncoding::Wav);

    // The same song 12 dB down, over the same file, same modification time.
    replace_keeping_the_timestamp(&source, &quiet_music());

    let (replaced, replaced_measured, stages) =
        export_bytes(&source, &settings, &dir.path().join("replaced"));
    assert!(
        !stages.contains(&RenderStage::Verify),
        "the export took gains resolved on other audio: {stages:?}"
    );
    let (cold, cold_measured) = cold_export(&source, &settings, &dir.path().join("cold"));
    assert_eq!(replaced_measured, cold_measured);
    assert!(
        replaced == cold,
        "the delivered file differs from a cold export's"
    );
    // The case is a real one: the old mix's gains are not the new mix's.
    let mut with_old_gains = settings.clone();
    with_old_gains.advanced.gain_staging_resolved = Some(old_gains);
    assert_ne!(
        replaced_measured.auto_gain_staging_digest,
        crate::gain_staging::receipt_digest(&with_old_gains)
    );
}

/// The same replacement once audition has decoded the new mix (the song was
/// loaded again) and resolved it: that answer is for the new mix throughout,
/// its source level included, so the export takes it, and writes what a cold
/// export writes. The level remembered for the old mix under the same path
/// and time is not used for it.
#[test]
fn auditions_resolution_of_a_replacement_uses_the_replacements_own_level() {
    use crate::engine::RenderStage;
    let dir = tempfile::tempdir().unwrap();
    let source = song_on_disk(dir.path());
    let first = switched_on(-9.2, LoudnessPriority::Clean);
    crate::audio::BenchSong::load(&source).resolve_exact(&first, ExportEncoding::Wav);

    replace_keeping_the_timestamp(&source, &quiet_music());
    let second = switched_on(-10.0, LoudnessPriority::Clean);
    crate::audio::BenchSong::load(&source).resolve_exact(&second, ExportEncoding::Wav);

    let (reused, reused_measured, stages) =
        export_bytes(&source, &second, &dir.path().join("reused"));
    assert!(
        stages.contains(&RenderStage::Verify),
        "resolved on this very audio, so reused: {stages:?}"
    );
    let (cold, cold_measured) = cold_export(&source, &second, &dir.path().join("cold"));
    assert_eq!(reused_measured, cold_measured);
    assert!(
        reused == cold,
        "the delivered file differs from a cold export's"
    );
}

/// `perf-2`. The prepare job's "already done?" check with auto gain staging
/// on. The level held was measured with the resolved gains; the settings
/// that arrive never carry any. Once the gains are in the shared cache the
/// check must see they are the same chain, and it must still miss for
/// another file version, other settings, or nothing resolved.
#[test]
fn the_prepare_job_sees_a_level_already_measured_with_the_switch_on() {
    use crate::audio::prepared_result_matches;
    let on = switched_on(-9.6, LoudnessPriority::Clean);
    let (path, mtime) = source("prepare-already-done");
    let key = Key::new(&path, mtime, &on).unwrap();
    let exact = Resolution {
        gains: ResolvedGainStaging {
            level_in_db: 1.5,
            limiter_drive_db: 4.25,
            limiter_load_db: 2.0,
            ..Default::default()
        },
        delivered_lufs: -9.6,
        target_lufs: -9.6,
    };
    // What the audition worker leaves: the level of the chain it plays.
    let mut measured_with = on.clone();
    measured_with.advanced.gain_staging_resolved = Some(exact.gains);
    let held = Some((path.clone(), mtime, measured_with, 0.93_f32, 48_000_u32));
    let check = |settings: &MasteringSettings, path: &std::path::Path, mtime| {
        prepared_result_matches(
            &held,
            path,
            mtime,
            settings,
            false,
            ExportEncoding::default(),
        )
    };

    // Nothing resolved for these settings yet: not done.
    assert!(!check(&on, &path, mtime));

    super::insert(
        key,
        LiveEntry {
            exact,
            audition: exact.gains,
        },
        AudioFingerprint::of(&[], 48_000, 2),
    );
    // The same settings, as the frontend sends them (no gains): done.
    assert!(check(&on, &path, mtime), "the level is already measured");
    // Volume Match is not part of the level.
    let mut with_vm = on.clone();
    with_vm.volume_match = true;
    assert!(check(&with_vm, &path, mtime));

    // Another file version, other settings, the switch off, Album: not done.
    let later = Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(9));
    assert!(!check(&on, &path, later));
    assert!(!check(
        &switched_on(-9.7, LoudnessPriority::Clean),
        &path,
        mtime
    ));
    let mut off = on.clone();
    off.advanced.auto_gain_staging = None;
    assert!(!check(&off, &path, mtime));
    assert!(!prepared_result_matches(
        &held,
        &path,
        mtime,
        &on,
        true,
        ExportEncoding::default()
    ));
    assert!(!prepared_result_matches(
        &None,
        &path,
        mtime,
        &on,
        false,
        ExportEncoding::default()
    ));

    // With the switch off the check is the plain comparison it always was.
    let held_off = Some((path.clone(), mtime, off.clone(), 0.8_f32, 48_000_u32));
    assert!(prepared_result_matches(
        &held_off,
        &path,
        mtime,
        &off,
        false,
        ExportEncoding::default()
    ));
}

/// `perf-2`. The worker reuses the landing it measured for the estimate's
/// chain only when the settled settings build that very chain.
#[test]
fn the_worker_reuses_the_estimates_landing_only_for_the_same_chain() {
    use crate::audio::landing_measured_for;
    let on = switched_on(-9.8, LoudnessPriority::Clean);
    let with = |level_in_db: f32, limiter_drive_db: f32, load: f32| {
        let mut s = on.clone();
        s.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
            level_in_db,
            limiter_drive_db,
            limiter_load_db: load,
            ..Default::default()
        });
        s
    };
    let estimate = with(1.5, 4.0, 2.0);
    let landing = (0.91_f32, 1.02_f32);
    let measured = || Some((estimate.clone(), landing));

    // The exact result kept the estimate's gains (its own load reading may
    // differ: the load does not change the chain).
    assert_eq!(
        landing_measured_for(measured(), &with(1.5, 4.0, 2.3)),
        Some(landing)
    );
    // The exact result replaced the drive, or the level in: measure again.
    assert_eq!(landing_measured_for(measured(), &with(1.5, 4.4, 2.0)), None);
    assert_eq!(landing_measured_for(measured(), &with(1.4, 4.0, 2.0)), None);
    // Other settings, or no estimate landing at all.
    let mut other = with(1.5, 4.0, 2.0);
    other.intensity = 0.6;
    assert_eq!(landing_measured_for(measured(), &other), None);
    assert_eq!(landing_measured_for(None, &estimate), None);
}

/// `perf-5`. The Advanced line's request reads an answer that is already
/// resolved without the one preview-worker permit, so it answers while
/// another job holds the permit. A request that needs a search still waits
/// its turn.
#[test]
fn the_advanced_line_reads_a_resolved_answer_while_the_permit_is_held() {
    use crate::audio::{preview_worker_budget, PreviewWorkerPermit};
    use crate::types::AutoGainStagingReadout;
    use std::time::Duration;
    let dir = tempfile::tempdir().unwrap();
    let source = song_on_disk(dir.path());
    let song = Arc::new(crate::audio::BenchSong::load(&source));
    let resolved = switched_on(-9.3, LoudnessPriority::Clean);
    let unresolved = switched_on(-10.7, LoudnessPriority::Clean);
    let gains = song.resolve_exact(&resolved, ExportEncoding::Wav);
    let ask = |settings: &MasteringSettings| {
        let (song, settings) = (song.clone(), settings.clone());
        let (tx, rx) = mpsc::channel();
        let asking = std::thread::spawn(move || {
            let _ = tx.send(song.advanced_line(&settings, ExportEncoding::Wav));
        });
        (rx, asking)
    };

    // Another job holds the permit, as the audition worker does while it
    // measures an edit's level.
    let budget = preview_worker_budget();
    let permit = loop {
        if let Some(permit) = PreviewWorkerPermit::acquire(&budget) {
            break permit;
        }
        std::thread::sleep(Duration::from_millis(1));
    };

    let (answer, asking) = ask(&resolved);
    let line = answer
        .recv_timeout(Duration::from_secs(10))
        .expect("a resolved answer is read without the permit");
    match line {
        Some(AutoGainStagingReadout::Settled {
            level_in_db,
            limiter_drive_db,
            ..
        }) => assert_eq!(
            (level_in_db, limiter_drive_db),
            (gains.level_in_db, gains.limiter_drive_db)
        ),
        other => panic!("not the resolved answer: {other:?}"),
    }
    asking.join().unwrap();

    // Just after the song is selected its audio is not prewarmed yet. The
    // answer is still read at once: the cache remembers the rate of a file
    // version it has resolved, so nothing is decoded to find it.
    *song.prewarm.lock().unwrap() = None;
    assert_eq!(
        super::source_rate(&song.canonical, song.mtime),
        Some(song.pcm.sample_rate)
    );
    let (answer, asking) = ask(&resolved);
    assert_eq!(
        answer
            .recv_timeout(Duration::from_secs(10))
            .expect("read without the permit and without the prewarmed audio"),
        line
    );
    asking.join().unwrap();
    // Another version of the file (a new bounce) is not that file.
    let later = song.mtime.map(|t| t + Duration::from_secs(60));
    assert_eq!(super::source_rate(&song.canonical, later), None);

    // Not resolved: that is a search, and the search waits for the permit.
    let (answer, asking) = ask(&unresolved);
    assert!(
        answer.recv_timeout(Duration::from_millis(400)).is_err(),
        "a search does not start while another job holds the permit"
    );
    drop(permit);
    let line = answer.recv_timeout(Duration::from_secs(120)).unwrap();
    assert!(
        matches!(line, Some(AutoGainStagingReadout::Settled { .. })),
        "{line:?}"
    );
    asking.join().unwrap();
}

/// F11. On a lossy export the encoder moves the loudness, and the receipt
/// reports the delivered file. Whether the receipt carries the target
/// ("Reached ... LUFS of ...") is judged on that delivered loudness, as the
/// export's "target not reached" check is, so the two always agree. Before,
/// it was judged on the loudness before encoding.
///
/// The song is a quiet tone under a loud band above 17 kHz, which an MP3 at
/// 128 kbps removes: the search reaches the target before encoding, and the
/// delivered file is well short of it.
#[test]
fn a_lossy_exports_receipt_is_judged_on_the_delivered_loudness() {
    use crate::exports::TARGET_NOT_REACHED_LU;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("bright.wav");
    let rate = 44_100_u32;
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(&source, spec).unwrap();
    for i in 0..rate as usize * 8 {
        let t = i as f32 / rate as f32;
        // Four close tones between 18 and 19.5 kHz, and a quiet 440 Hz.
        let high: f32 = [18_000.0_f32, 18_500.0, 19_000.0, 19_500.0]
            .iter()
            .map(|f| (std::f32::consts::TAU * f * t).sin())
            .sum();
        let sample = 0.08 * high + 0.02 * (std::f32::consts::TAU * 440.0 * t).sin();
        writer.write_sample(sample).unwrap();
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();

    let target = -24.0;
    let settings = switched_on(target, LoudnessPriority::ReachTarget);
    let export = |encoding: ExportEncoding, out: &str| {
        let out = dir.path().join(out);
        std::fs::create_dir_all(&out).unwrap();
        let job = crate::engine::mastering_render_format_staged(
            crate::types::TrackId("export".into()),
            &source,
            &settings,
            &out,
            crate::types::RenderKind::Master,
            crate::engine::RenderJobOptions::default(),
            encoding,
            &|_| {},
        )
        .unwrap();
        assert!(matches!(job.status, crate::types::JobStatus::Done));
        job.measurements.expect("measured")
    };

    // The WAV: the search reached the target, so the receipt has no
    // "Reached ... of ..." line.
    let wav = export(ExportEncoding::Wav, "wav");
    let digest = wav
        .auto_gain_staging_digest
        .clone()
        .expect("the feature ran");
    assert!(!digest.contains("stopped"), "{digest}");
    assert!(
        target - wav.lufs_integrated <= TARGET_NOT_REACHED_LU,
        "the WAV reached the target: {} of {target}",
        wav.lufs_integrated
    );
    assert_eq!(wav.auto_gain_staging_target_lufs, None);

    // The MP3 of the same render: the encoder took the loud band away, the
    // delivered file is short of the target, and the receipt says so.
    let mp3 = export(ExportEncoding::Mp3 { bitrate_kbps: 128 }, "mp3");
    assert_eq!(mp3.auto_gain_staging_digest, Some(digest));
    assert!(
        target - mp3.lufs_integrated > TARGET_NOT_REACHED_LU,
        "the test needs an encoder that moves the loudness past the threshold: {} of {target}",
        mp3.lufs_integrated
    );
    assert_eq!(mp3.auto_gain_staging_target_lufs, Some(target));
}
