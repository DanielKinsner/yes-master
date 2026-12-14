//! Smart Match plan, Slice 5: the readout and the receipt.
//!
//! The readout's state, bands, amount and partial flag, and the receipt's
//! locked wording, all come from the decision the chain uses (contract rules
//! 10 and 11, plan M17).

use yes_master_lib::guardrails::{readout_for, readout_for_surface};
use yes_master_lib::smart_match::{
    decide_for_settings, readout_for_settings, receipt_digest, SmartMatchState, TYPICAL_SHAPE_DB,
};
use yes_master_lib::{
    AdvancedSettings, DeliveryProfile, EqBandFrequencies, MasteringSettings, Preset,
    SmartMatchReference, SmartMatchSettings, SourceProfile, SpectralBalance6,
};

fn shares_from_db(levels: [f64; 6]) -> SpectralBalance6 {
    let lin = levels.map(|d| 10f64.powf(d / 10.0));
    let total: f64 = lin.iter().sum();
    let s = lin.map(|v| (v / total) as f32);
    SpectralBalance6 {
        sub: s[0],
        low: s[1],
        low_mid: s[2],
        mid: s[3],
        presence: s[4],
        air: s[5],
    }
}

fn with_offsets(offsets: [f64; 6]) -> SpectralBalance6 {
    let mut levels = TYPICAL_SHAPE_DB;
    for (l, o) in levels.iter_mut().zip(offsets) {
        *l += o;
    }
    shares_from_db(levels)
}

fn settings(
    track: Option<SpectralBalance6>,
    state: Option<SmartMatchSettings>,
) -> MasteringSettings {
    MasteringSettings {
        preset: Preset::Universal,
        intensity: 0.5,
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
        delivery_profile: DeliveryProfile::Custom,
        album: None,
        advanced: AdvancedSettings {
            source_profile: track.map(|spectral_6| SourceProfile {
                spectral_6,
                dynamic_range_p95_p10_db: 12.0,
                dynamic_range_lu: 6.0,
                stereo_correlation: Some(0.6),
                stereo_width: 0.3,
            }),
            smart_match: state,
            ..Default::default()
        },
    }
}

fn state(
    reference: Option<SpectralBalance6>,
    enabled: bool,
    amount: f32,
) -> Option<SmartMatchSettings> {
    Some(SmartMatchSettings {
        reference: reference.map(|spectral_6| SmartMatchReference {
            name: "LANDR-It’s a coat-original-test-Warm-High".into(),
            spectral_6,
            loudness_lufs: None,
        }),
        enabled,
        amount,
    })
}

#[test]
fn each_copy_table_state_comes_from_the_decision() {
    let track = with_offsets([0.0; 6]);
    let darker = with_offsets([0.0, 0.0, -2.4, 0.0, 0.0, 1.6]);
    let cases: Vec<(MasteringSettings, bool, Option<SmartMatchState>)> = vec![
        (settings(Some(track), None), false, None),
        (
            settings(Some(track), state(None, true, 0.5)),
            false,
            Some(SmartMatchState::NoReference),
        ),
        (
            settings(None, state(Some(darker), true, 0.5)),
            false,
            Some(SmartMatchState::TrackNotReady),
        ),
        (
            settings(Some(track), state(Some(darker), true, 0.5)),
            false,
            Some(SmartMatchState::Applied),
        ),
        (
            settings(Some(track), state(Some(track), true, 0.5)),
            false,
            Some(SmartMatchState::NothingToChange),
        ),
        (
            settings(Some(track), state(Some(darker), false, 0.5)),
            false,
            Some(SmartMatchState::SwitchedOff),
        ),
        (
            settings(Some(track), state(Some(darker), true, 0.0)),
            false,
            Some(SmartMatchState::ZeroAmount),
        ),
        (
            settings(Some(track), state(Some(darker), true, 0.5)),
            true,
            Some(SmartMatchState::AlbumDisabled),
        ),
    ];
    for (s, album, expected) in cases {
        let readout = readout_for_settings(&s, album);
        assert_eq!(readout.map(|r| r.state), expected, "album {album}");
        assert_eq!(readout_for_surface(&s, album).smart_match, readout);
    }
}

#[test]
fn readout_numbers_are_the_chains_numbers() {
    let track = with_offsets([0.0; 6]);
    let reference = with_offsets([3.0, -9.0, 0.0, 0.0, 0.0, 2.0]);
    let s = settings(Some(track), state(Some(reference), true, 0.5));
    let decision = decide_for_settings(&s);
    let readout = readout_for(&s).smart_match.expect("a readout");
    assert_eq!(readout.amount, decision.amount);
    assert_eq!(readout.partial, decision.partial);
    assert!(
        readout.partial,
        "a 9 dB bass gap at 50% hits the 4 dB cut cap"
    );
    for b in 0..6 {
        assert_eq!(readout.bands[b].correction_db, decision.correction_db[b]);
        assert_eq!(readout.bands[b].capped, decision.capped[b]);
        assert_eq!(readout.bands[b].gap_db, decision.gap_db.map(|g| g[b]));
    }
    // Switched off, the readout still shows how far apart the songs are.
    let off = settings(Some(track), state(Some(reference), false, 0.5));
    let r = readout_for(&off).smart_match.unwrap();
    assert!(r
        .bands
        .iter()
        .all(|b| b.gap_db.is_some() && b.correction_db == 0.0));
}

#[test]
fn the_receipt_line_uses_the_locked_wording() {
    let track = with_offsets([0.0; 6]);
    // No reference stored: no line at all.
    assert_eq!(receipt_digest(&settings(Some(track), None)), None);
    assert_eq!(
        receipt_digest(&settings(Some(track), state(None, true, 0.5))),
        None
    );
    // Stored but off, at zero, or the track not analysed: off.
    let r = with_offsets([0.0, 0.0, -2.4, 0.0, 0.0, 1.6]);
    for s in [
        settings(Some(track), state(Some(r), false, 0.5)),
        settings(Some(track), state(Some(r), true, 0.0)),
        settings(None, state(Some(r), true, 0.5)),
    ] {
        assert_eq!(receipt_digest(&s).as_deref(), Some("Smart Match: off"));
    }
    // Already close.
    assert_eq!(
        receipt_digest(&settings(Some(track), state(Some(track), true, 0.5))).as_deref(),
        Some("Smart Match: \"LANDR-It’s a coat-original-test-Warm-High\" at 50% · already close")
    );
    // The plan's example: cleared 1.2 dB mud, added 0.8 dB air.
    assert_eq!(
        receipt_digest(&settings(Some(track), state(Some(r), true, 0.5))).as_deref(),
        Some(
            "Smart Match: \"LANDR-It’s a coat-original-test-Warm-High\" at 50% · cleared 1.2 dB mud, added 0.8 dB air"
        )
    );
}

#[test]
fn the_receipt_names_the_three_largest_moves_in_both_directions() {
    let track = with_offsets([0.0; 6]);
    // Gaps (median 0): sub −5, bass +3, low mids 0, mids 0, presence −2, air +4.
    let r = with_offsets([-5.0, 3.0, 0.0, 0.0, -2.0, 4.0]);
    // At 70%: sub −3.5, air +2.8, bass +2.1, presence −1.4 (the fourth, unnamed).
    let line = receipt_digest(&settings(Some(track), state(Some(r), true, 0.7))).unwrap();
    assert_eq!(
        line,
        "Smart Match: \"LANDR-It’s a coat-original-test-Warm-High\" at 70% · tamed 3.5 dB sub rumble, added 2.8 dB air, added 2.1 dB bass"
    );
    // Every cut and boost phrase.
    let phrases = [
        ("tamed", "sub rumble", "added", "deep bass"),
        ("tamed", "boom", "added", "bass"),
        ("cleared", "mud", "added", "warmth"),
        ("eased", "midrange", "added", "midrange"),
        ("softened", "harshness", "added", "presence"),
        ("softened", "brightness", "added", "air"),
    ];
    for (b, (cut_verb, cut_noun, boost_verb, boost_noun)) in phrases.iter().enumerate() {
        for (sign, verb, noun) in [(-1.0, cut_verb, cut_noun), (1.0, boost_verb, boost_noun)] {
            let mut offsets = [0.0; 6];
            offsets[b] = 2.0 * sign;
            let line = receipt_digest(&settings(
                Some(track),
                state(Some(with_offsets(offsets)), true, 0.5),
            ))
            .unwrap();
            assert!(
                line.ends_with(&format!("· {verb} 1.0 dB {noun}")),
                "band {b} sign {sign}: {line}"
            );
        }
    }
}

#[test]
fn a_render_with_an_active_match_carries_the_receipt_line() {
    let dir = std::env::temp_dir().join(format!("ym-sm-receipt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let source = yes_master_lib::demo::prepare_demo_track_in(&dir).unwrap();
    let pcm = yes_master_lib::decode::decode_full(&source).unwrap();
    let track =
        yes_master_lib::smart_match::measure_shares(&pcm.samples, pcm.sample_rate, 2).unwrap();
    let mut levels = yes_master_lib::smart_match::shares_to_db(
        &yes_master_lib::smart_match::shares_array(&track),
    );
    levels[2] -= 3.0;
    levels[5] += 2.0;
    let s = settings(Some(track), state(Some(shares_from_db(levels)), true, 0.5));
    let expected = receipt_digest(&s).unwrap();
    assert!(expected.contains("mud"), "{expected}");
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let job = yes_master_lib::engine::mastering_render(
        yes_master_lib::TrackId("receipt".into()),
        &source,
        &s,
        &out,
        yes_master_lib::RenderKind::Master,
    )
    .unwrap();
    let m = job.measurements.expect("rendered measurements");
    assert_eq!(m.smart_match_digest.as_deref(), Some(expected.as_str()));
    // A render that never used Smart Match writes no such key.
    let plain = settings(Some(track), None);
    let job = yes_master_lib::engine::mastering_render(
        yes_master_lib::TrackId("receipt-plain".into()),
        &source,
        &plain,
        &out,
        yes_master_lib::RenderKind::Master,
    )
    .unwrap();
    let json = serde_json::to_string(&job).unwrap();
    assert!(!json.contains("smart_match_digest"), "{json}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Checkpoint B fix: the signal chain shows Warmth and Air only for the user's
/// own controls, even when Smart Match borrows their idle slot, and counts any
/// Smart Match change as EQ.
#[test]
fn the_signal_chain_never_shows_a_borrowed_slot_as_the_users_control() {
    let track = with_offsets([0.0; 6]);
    let reference = with_offsets([2.0, -2.0, 0.0, 0.0, 0.0, 1.5]);
    // (warmth slider, air slider, expected warmth, expected air)
    let cases = [
        (None, None, false, false),
        (Some(0.5), None, true, false),
        (Some(0.5), Some(0.25), true, true),
    ];
    for (warmth, air, want_warmth, want_air) in cases {
        let mut s = settings(Some(track), state(Some(reference), true, 0.5));
        s.advanced.warmth = warmth;
        s.advanced.presence_air = air;
        let chain = readout_for(&s).signal_chain.expect("signal chain");
        assert_eq!(
            chain.warmth_active, want_warmth,
            "warmth {warmth:?} air {air:?}"
        );
        assert_eq!(chain.air_active, want_air, "warmth {warmth:?} air {air:?}");
        assert!(chain.eq_active);
        // Without the match the flags are the same: they follow the user.
        let mut plain = s.clone();
        plain.advanced.smart_match = None;
        let off = readout_for(&plain).signal_chain.unwrap();
        assert_eq!((off.warmth_active, off.air_active), (want_warmth, want_air));
    }
    // A flat Style: EQ reads flat with no match and active with one.
    let mut flat = settings(Some(track), state(Some(reference), true, 0.5));
    flat.preset = Preset::Custom { id: "flat".into() };
    flat.advanced.adaptive_strength = Some(0.0);
    let mut flat_plain = flat.clone();
    flat_plain.advanced.smart_match = None;
    assert!(!readout_for(&flat_plain).signal_chain.unwrap().eq_active);
    let matched = readout_for(&flat).signal_chain.unwrap();
    assert!(matched.eq_active);
    assert!(!matched.warmth_active && !matched.air_active);
}

/// The EQ cascade the chain runs for these settings at the reporting rate.
fn eq_cascade(s: &MasteringSettings) -> Vec<yes_master_lib::dsp::BiquadCoeffs> {
    let c = yes_master_lib::dsp::ChainCoeffs::from_settings(
        yes_master_lib::smart_match::REPORT_SAMPLE_RATE,
        s,
    );
    vec![
        c.sub_highpass,
        c.sub_highpass,
        c.sub,
        c.low,
        c.low_mid,
        c.mid,
        c.high_mid,
        c.high,
        c.sparkle,
        c.warmth,
        c.presence_air,
        c.smart_match_bass,
    ]
}

/// What the EQ delivers for these settings, measured apart from the
/// reporting code: the meter's power change between the chain's EQ with the
/// match and without it, on a much finer grid.
fn delivered_db(s: &MasteringSettings) -> [f64; 6] {
    let mut plain = s.clone();
    plain.advanced.smart_match = None;
    yes_master_lib::smart_match::band_power_change_db(
        yes_master_lib::smart_match::REPORT_SAMPLE_RATE,
        &eq_cascade(&plain),
        &eq_cascade(s),
        384,
    )
}

/// V4 (2026-12-11). With two EQ bands dragged onto each other the EQ cannot
/// deliver the decided move, and the line and the receipt used to name the
/// decided number all the same (4.0 dB where the EQ delivered about half).
/// They now report the move the EQ made. With the bands where the Style puts
/// them, nothing changes: the reported numbers are the decided ones.
#[test]
fn the_line_and_the_receipt_report_the_move_the_eq_made() {
    use yes_master_lib::smart_match::{reported_correction_db, REPORT_TOLERANCE_DB};
    let track = with_offsets([0.0; 6]);
    // A reference with much less midrange: at 50% the decision is the 4 dB
    // cut cap in the mids band (800 Hz to 2.5 kHz).
    let reference = with_offsets([0.0, 0.0, 0.0, -12.0, 0.0, 0.0]);
    let mut s = settings(Some(track), state(Some(reference), true, 0.5));
    let decided = decide_for_settings(&s).correction_db;
    assert_eq!(decided[3], -4.0);

    // The Style's band positions: the EQ delivers what was decided, and the
    // decided numbers are reported unchanged, to the bit.
    let delivered = delivered_db(&s);
    for b in 0..6 {
        assert!(
            (delivered[b] as f32 - decided[b]).abs() <= REPORT_TOLERANCE_DB,
            "band {b}: decided {} delivered {}",
            decided[b],
            delivered[b]
        );
    }
    assert_eq!(reported_correction_db(&s), decided);
    assert!(receipt_digest(&s)
        .unwrap()
        .contains("eased 4.0 dB midrange"));

    // Mid dragged up to 3 kHz, High-mid down to 2 kHz, and both: the
    // decision is the same (it never looks at the EQ), the EQ delivers less.
    for (mid_hz, high_mid_hz) in [
        (3_000.0_f32, 3_500.0_f32),
        (1_500.0, 2_000.0),
        (3_000.0, 2_000.0),
    ] {
        s.eq_bands.mid_hz = mid_hz;
        s.eq_bands.high_mid_hz = high_mid_hz;
        let case = format!("mid {mid_hz} Hz, high-mid {high_mid_hz} Hz");
        assert_eq!(decide_for_settings(&s).correction_db, decided, "{case}");
        let delivered = delivered_db(&s);
        let reported = reported_correction_db(&s);
        eprintln!("{case}: decided {decided:?} delivered {delivered:.2?} reported {reported:.2?}");
        for b in 0..6 {
            let apart = (delivered[b] as f32 - decided[b]).abs();
            if apart > REPORT_TOLERANCE_DB + 0.02 {
                // The EQ could not deliver this one: its own move is reported.
                assert!(
                    (f64::from(reported[b]) - delivered[b]).abs() < 0.02,
                    "{case}, band {b}: reported {} delivered {}",
                    reported[b],
                    delivered[b]
                );
            } else if apart < REPORT_TOLERANCE_DB - 0.02 {
                assert_eq!(reported[b], decided[b], "{case}, band {b}");
            }
        }
        // The readout's bands and the receipt carry the reported numbers.
        let readout = readout_for(&s).smart_match.expect("a readout");
        for b in 0..6 {
            assert_eq!(readout.bands[b].correction_db, reported[b], "{case}");
        }
        let receipt = receipt_digest(&s).unwrap();
        for (_, value) in yes_master_lib::smart_match::named_moves(&reported) {
            assert!(
                receipt.contains(&format!("{:.1} dB", value.abs())),
                "{case}: {receipt} lacks {value}"
            );
        }
    }
    // With Mid at 3 kHz the mids cut is delivered only in part.
    s.eq_bands.mid_hz = 3_000.0;
    s.eq_bands.high_mid_hz = 3_500.0;
    let reported = reported_correction_db(&s);
    assert!(
        (reported[3] - decided[3]).abs() > 0.5 && reported[3].abs() < decided[3].abs(),
        "{reported:?}"
    );
    assert!(!receipt_digest(&s)
        .unwrap()
        .contains("eased 4.0 dB midrange"));
}

/// 2026-12-11 (review `product-5`). A band where a boost was wanted and the
/// missing-band rule held it back to nothing is marked, so the strip can
/// say why "Gap +6.0, Closed 0.0" closed nothing.
#[test]
fn a_withheld_boost_is_marked_in_the_readout() {
    // The track has almost nothing in its air band; the reference is typical.
    let reference = with_offsets([0.0; 6]);
    let track = with_offsets([0.0, 0.0, 0.0, 0.0, 0.0, -30.0]);
    let s = settings(Some(track), state(Some(reference), true, 0.5));
    let readout = readout_for(&s).smart_match.expect("a readout");
    let air = readout.bands[5];
    assert!(air.gap_db.unwrap() > 6.0, "{air:?}");
    assert_eq!(air.correction_db, 0.0);
    assert!(air.withheld, "{air:?}");
    assert!(!air.capped);
    assert!(
        readout.bands[..5].iter().all(|b| !b.withheld),
        "{readout:?}"
    );

    // A band the track does have, with the same wish: boosted, not marked.
    let track = with_offsets([0.0, 0.0, 0.0, 0.0, 0.0, -6.0]);
    let s = settings(Some(track), state(Some(reference), true, 0.5));
    let air = readout_for(&s).smart_match.unwrap().bands[5];
    assert!(air.correction_db > 0.0 && !air.withheld, "{air:?}");

    // A wish too small to name is not a withheld boost, and neither is a cut.
    for offsets in [
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.4],
        [0.0, 0.0, 0.0, 0.0, 0.0, -8.0],
    ] {
        let s = settings(
            Some(with_offsets([0.0; 6])),
            state(Some(with_offsets(offsets)), true, 0.5),
        );
        let readout = readout_for(&s).smart_match.unwrap();
        assert!(readout.bands.iter().all(|b| !b.withheld), "{readout:?}");
    }

    // Switched off and at 0 nothing is marked.
    let track = with_offsets([0.0, 0.0, 0.0, 0.0, 0.0, -30.0]);
    for (enabled, amount) in [(false, 0.5), (true, 0.0)] {
        let s = settings(Some(track), state(Some(reference), enabled, amount));
        let readout = readout_for(&s).smart_match.unwrap();
        assert!(readout.bands.iter().all(|b| !b.withheld), "{readout:?}");
    }
}

/// Codex's DSP review, finding 4 (2026-12-11). With Low Mid and Mid dragged
/// almost onto each other (750 and 800 Hz) and a reference that wants
/// opposite moves in neighbouring bands, the fitted EQ delivers a small cut
/// in the low mids where the decision was a 3 dB boost. Before the reporting
/// change (follow-ups 6f) the line and the receipt said the boost was made.
/// They now carry what the EQ did, with its sign: never a boost where it
/// cut. Whether to refuse or reduce such a move changes the sound in these
/// layouts and is an owner decision; nothing here decides it.
#[test]
fn a_move_the_fitted_eq_reverses_is_not_reported_as_made() {
    use yes_master_lib::smart_match::{reported_correction_db, REPORT_TOLERANCE_DB};
    let track = with_offsets([0.0; 6]);
    let reference = with_offsets([0.0, -12.0, 6.0, -12.0, 6.0, 0.0]);
    let mut s = settings(Some(track), state(Some(reference), true, 0.5));
    // The Style's positions first: the boost is decided and delivered.
    assert_eq!(decide_for_settings(&s).correction_db[2], 3.0);
    assert!((delivered_db(&s)[2] - 3.0).abs() < 0.05);
    assert!(receipt_digest(&s).unwrap().contains("warmth"));

    s.eq_bands.low_mid_hz = 750.0;
    s.eq_bands.mid_hz = 800.0;
    let decided = decide_for_settings(&s).correction_db;
    assert_eq!(decided[2], 3.0, "the decision never looks at the EQ");
    let delivered = delivered_db(&s);
    assert!(
        delivered[2] < 0.0,
        "the finding: the EQ cuts where a boost was decided ({delivered:.2?})"
    );
    let reported = reported_correction_db(&s);
    assert!((f64::from(reported[2]) - delivered[2]).abs() < 0.02);
    assert!(reported[2] <= 0.0, "{reported:?}");
    // In no band does the report name the opposite of what the EQ did.
    for b in 0..6 {
        let opposite = f64::from(reported[b]) * delivered[b] < 0.0;
        assert!(
            !opposite || delivered[b].abs() <= f64::from(REPORT_TOLERANCE_DB),
            "band {b}: reported {} delivered {}",
            reported[b],
            delivered[b]
        );
    }
    // The readout and the receipt carry it: no low-mid boost is claimed.
    let readout = readout_for(&s).smart_match.expect("a readout");
    assert_eq!(readout.bands[2].correction_db, reported[2]);
    let receipt = receipt_digest(&s).unwrap();
    assert!(!receipt.contains("warmth"), "{receipt}");
}
