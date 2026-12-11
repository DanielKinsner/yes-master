//! A new bounce written over the same file while the project is open.
//!
//! An analysis is filed under the track's ID. Before this fix nothing recorded
//! which version of the file it had measured, so after a bounce over the same
//! name the old mix's loudness, peak and tone profile kept being applied to
//! the new mix until the user re-analysed by hand: Auto gain staging's level
//! in (and its "no usable loudness" for a song first analysed while silent),
//! and the tone profile Adapt and Smart Match read at export.
//!
//! These tests write a real file, analyse it through the desktop analysis
//! path, write a different mix over it, and check that the engine notices.
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use yes_master_lib::engine::{
    analysis_store_for_render, analyze_tracks_core_with_progress_sync, analyze_tracks_into_store,
    AnalyzeRequest,
};
use yes_master_lib::gain_staging::level_in_for;
use yes_master_lib::profile_store::{apply_resolved_profile, SourceProfileStore, SourceStamp};
use yes_master_lib::smart_match::decide_for_settings;
use yes_master_lib::types::{
    SmartMatchReference, SmartMatchSettings, SourceProfile, SpectralBalance6, TrackId,
};

mod common;
use common::default_master_settings;

const RATE: u32 = 48_000;
const SECONDS: usize = 6;

/// Six seconds of stereo: two tones at the given peak levels.
fn write_mix(path: &Path, low_amp: f32, high_amp: f32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for n in 0..RATE as usize * SECONDS {
        let t = n as f32 / RATE as f32;
        let s = low_amp * (std::f32::consts::TAU * 110.0 * t).sin()
            + high_amp * (std::f32::consts::TAU * 6_000.0 * t).sin();
        for _ in 0..2 {
            w.write_sample((s * 8_388_607.0) as i32).unwrap();
        }
    }
    w.finalize().unwrap();
}

/// Date the file two minutes back, so the next write over it has a later
/// modification time on any filesystem, however coarse its clock.
fn age(path: &Path) {
    let earlier = SystemTime::now() - Duration::from_secs(120);
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(earlier)
        .unwrap();
}

fn request(id: &TrackId, path: &Path) -> Vec<AnalyzeRequest> {
    vec![AnalyzeRequest {
        id: id.clone(),
        path: path.to_string_lossy().into_owned(),
    }]
}

fn analyse(store: &SourceProfileStore, id: &TrackId, path: &Path) {
    analyze_tracks_into_store(store, request(id, path), |_, _, _, _, _| {}, |_| {})
        .expect("analysis");
}

#[test]
fn a_bounce_over_the_same_file_is_found_and_its_old_level_is_not_applied() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("song.wav");
    let id = TrackId("song".into());
    let store = SourceProfileStore::default();

    // The first mix: quiet.
    write_mix(&path, 0.03, 0.01);
    age(&path);
    analyse(&store, &id, &path);
    let first = SourceStamp::of(&path);
    let quiet = store.get_level(&id).expect("the first mix has a level");
    assert_eq!(store.source(&id), Some(first.clone()));
    assert!(
        !store.source_changed(&id, &path),
        "an untouched file is the analysed one"
    );
    assert_eq!(
        store.get_level_of(&id, &first.path, first.mtime),
        Some(quiet),
        "the analysed level applies to the version it measured"
    );

    // The fixed mix, bounced over the same name: about 24 dB louder.
    write_mix(&path, 0.5, 0.15);
    let second = SourceStamp::of(&path);
    assert_ne!(first, second);
    assert!(
        store.source_changed(&id, &path),
        "a bounce over the same name must be found"
    );
    assert_eq!(
        store.get_level_of(&id, &second.path, second.mtime),
        None,
        "the quiet mix's level must not be applied to the loud one"
    );

    // Analysed again (what the app does on its own once it finds the change).
    analyse(&store, &id, &path);
    assert!(!store.source_changed(&id, &path));
    let loud = store
        .get_level_of(&id, &second.path, second.mtime)
        .expect("the new mix has a level");
    assert!(
        loud.lufs_integrated > quiet.lufs_integrated + 20.0,
        "the level is the new mix's: {} LUFS, was {} LUFS",
        loud.lufs_integrated,
        quiet.lufs_integrated
    );
}

/// The case a review bot raised on the release pull request, and the 2026-12-01
/// audit measured: a song analysed while silent has no usable loudness, and
/// that verdict was kept after an audible bounce replaced the file.
#[test]
fn a_song_analysed_while_silent_is_usable_after_an_audible_bounce() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("song.wav");
    let id = TrackId("song".into());
    let store = SourceProfileStore::default();

    write_mix(&path, 0.0, 0.0);
    age(&path);
    analyse(&store, &id, &path);
    let silent = store.get_level(&id).expect("silence still has a level");
    assert_eq!(
        level_in_for(&silent),
        None,
        "silence has no usable loudness"
    );

    write_mix(&path, 0.4, 0.1);
    let now = SourceStamp::of(&path);
    assert_eq!(
        store.get_level_of(&id, &now.path, now.mtime),
        None,
        "the silent file's verdict must not veto the audible one"
    );

    analyse(&store, &id, &path);
    let audible = store
        .get_level_of(&id, &now.path, now.mtime)
        .expect("the audible bounce has a level");
    assert!(
        level_in_for(&audible).is_some(),
        "the audible bounce is usable: {audible:?}"
    );
}

/// The export's own lock. Adapt and Smart Match read the track's tone profile
/// from the analysis; a render of a file that changed since its analysis must
/// use a profile of the file it renders.
#[test]
fn a_render_never_applies_the_old_mix_tone_profile() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("song.wav");
    let id = TrackId("song".into());
    let store = Arc::new(SourceProfileStore::default());

    // A dark mix, analysed.
    write_mix(&path, 0.4, 0.004);
    age(&path);
    analyse(&store, &id, &path);
    let dark = store.get(&id).expect("the dark mix has a profile");

    // Unchanged: the render reads the shared store itself.
    let same = analysis_store_for_render(&store, &id, &path).unwrap();
    assert!(Arc::ptr_eq(&same, &store));

    // A bright mix bounced over it.
    write_mix(&path, 0.004, 0.4);
    let expected = {
        let results =
            analyze_tracks_core_with_progress_sync(request(&id, &path), |_, _| {}).unwrap();
        SourceProfile::from_analysis(&results[0]).expect("the bright mix has a profile")
    };
    assert_ne!(expected.spectral_6, dark.spectral_6);

    let for_render = analysis_store_for_render(&store, &id, &path).unwrap();
    assert_eq!(
        for_render.get(&id),
        Some(expected),
        "the render must use the profile of the file it renders"
    );
    assert!(for_render.get_level(&id).is_some());

    // The shared store is left for the app to refresh: it still holds the
    // old analysis and still reports the change, so the numbers on screen
    // are brought up to date too.
    assert_eq!(store.get(&id), Some(dark));
    assert!(store.source_changed(&id, &path));
}

/// The review's `dsp-1`, on the export's side of Smart Match: the moves an
/// export applies are computed from the file it renders. `render_track_master`
/// resolves its analysis through `analysis_store_for_render` and hands the
/// profile to the chain, where Smart Match reads it (`decide_for_settings`
/// is the decision the chain build uses). Before the fix the export read the
/// shared store, so after a bounce over the same file it applied the moves
/// the old mix needed.
#[test]
fn an_export_with_smart_match_matches_the_new_mix_not_the_old_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("song.wav");
    let id = TrackId("song".into());
    let store = Arc::new(SourceProfileStore::default());

    // A song with a Smart Match reference, switched on at half strength.
    let mut settings = default_master_settings();
    settings.advanced.smart_match = Some(SmartMatchSettings {
        reference: Some(SmartMatchReference {
            name: "Reference".into(),
            spectral_6: SpectralBalance6 {
                sub: 0.05,
                low: 0.2,
                low_mid: 0.25,
                mid: 0.25,
                presence: 0.15,
                air: 0.1,
            },
            loudness_lufs: None,
        }),
        enabled: true,
        amount: 0.5,
    });
    // What the export command does with the store it was given.
    let moves = |from: &SourceProfileStore| {
        let mut s = settings.clone();
        apply_resolved_profile(&mut s, from.get(&id), false);
        decide_for_settings(&s)
    };

    // The old mix: dark. Analysed while the project is open.
    write_mix(&path, 0.4, 0.004);
    age(&path);
    analyse(&store, &id, &path);
    let for_the_old_mix = moves(&store);
    assert!(
        for_the_old_mix.changes_anything(),
        "the old mix needs moves"
    );

    // The fixed mix, bright, bounced over the same file.
    write_mix(&path, 0.004, 0.4);
    let fresh = SourceProfileStore::default();
    let results = analyze_tracks_core_with_progress_sync(request(&id, &path), |_, _| {}).unwrap();
    yes_master_lib::engine::populate_profile_store(&fresh, &results);
    let for_the_new_mix = moves(&fresh);
    assert_ne!(
        for_the_new_mix.correction_db, for_the_old_mix.correction_db,
        "the two mixes need different moves"
    );

    // The shared store still holds the old mix's analysis: reading it, as
    // the export did before the fix, gives the old mix's moves.
    assert_eq!(moves(&store), for_the_old_mix);
    // The store the export now reads gives the new mix's, exactly.
    let for_render = analysis_store_for_render(&store, &id, &path).unwrap();
    assert_eq!(moves(&for_render), for_the_new_mix);
}

/// A bounce still being written cannot be decoded. The attempt is remembered,
/// so the file is not analysed again on every check, only once it changes.
#[test]
fn a_failed_analysis_is_tried_again_when_the_file_next_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("song.wav");
    let id = TrackId("song".into());
    let store = SourceProfileStore::default();

    write_mix(&path, 0.3, 0.05);
    age(&path);
    analyse(&store, &id, &path);
    assert!(store.get(&id).is_some());

    // Half-written: not decodable.
    std::fs::write(&path, b"RIFF....WAVEfmt ").unwrap();
    age(&path);
    assert!(store.source_changed(&id, &path));
    let failed = analyze_tracks_into_store(&store, request(&id, &path), |_, _, _, _, _| {}, |_| {});
    assert!(failed.is_err(), "a half-written file cannot be analysed");
    assert_eq!(store.get(&id), None, "the old mix's profile is dropped");
    assert_eq!(store.get_level(&id), None);
    assert!(
        !store.source_changed(&id, &path),
        "the same unreadable version is not tried again on every check"
    );

    // The bounce finishes.
    write_mix(&path, 0.3, 0.05);
    assert!(store.source_changed(&id, &path));
    analyse(&store, &id, &path);
    assert!(store.get(&id).is_some());
    assert!(!store.source_changed(&id, &path));
}

/// A track nobody recorded a version for (the mobile bridges and older test
/// paths fill the store directly) behaves as it did before versions existed.
#[test]
fn a_track_with_no_recorded_version_is_taken_as_current() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("song.wav");
    let id = TrackId("song".into());
    let store = Arc::new(SourceProfileStore::default());

    write_mix(&path, 0.3, 0.05);
    let results = analyze_tracks_core_with_progress_sync(request(&id, &path), |_, _| {}).unwrap();
    yes_master_lib::engine::populate_profile_store(&store, &results);
    let stamp = SourceStamp::of(&path);

    assert_eq!(store.source(&id), None);
    assert!(!store.source_changed(&id, &path));
    assert!(store.get_level_of(&id, &stamp.path, stamp.mtime).is_some());
    assert!(Arc::ptr_eq(
        &analysis_store_for_render(&store, &id, &path).unwrap(),
        &store
    ));
}
