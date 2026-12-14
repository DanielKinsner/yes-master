//! Diagnostic of cached, compensating gain edits through the actual live chain.
use super::*;
use crate::{
    dsp::{ChainCoeffs, MasteringChain},
    quality_source::QualitySource,
    sources::FadeEnvelope,
};
use serde_json::json;

fn make_source(
    samples: &[f32],
    rate: u32,
    settings: &MasteringSettings,
    coeffs: ChainCoeffs,
) -> (MasteringSource, Sender<LiveCoeffUpdate>) {
    let (tx, rx) = mpsc::channel();
    let mut chain = MasteringChain::new(rate, 2, settings);
    chain.coeffs = coeffs;
    let source = MasteringSource::new(
        samples.to_vec(),
        2,
        rate,
        chain,
        rx,
        Arc::new(AtomicU32::new(0)),
        Arc::new(AtomicU32::new(0)),
        Arc::new(AtomicU32::new(0)),
        Arc::new(AtomicI32::new(i32::MIN)),
        Arc::new(AtomicI32::new(i32::MIN)),
        Arc::new(SpectrumRing::new()),
    )
    .with_initial_revision(1);
    (source, tx)
}

#[test]
fn mastering_quality_compensating_gain_transitions() {
    let path = std::env::var("YES_MASTER_GAIN_TRANSITION_REPORT")
        .ok()
        .map(PathBuf::from);
    assert!(path.as_ref().is_none_or(|path| !path.exists()));
    let mut rows = Vec::new();
    for (rate, file, device) in [
        (44100, 44100, 44100),
        (44100, 96000, 48000),
        (48000, 48000, 44100),
        (96000, 44100, 48000),
    ] {
        let samples: Vec<f32> = (0..rate * 4)
            .flat_map(|i| {
                let x = 0.05 * (i as f32 * std::f32::consts::TAU * 997. / rate as f32).sin();
                [x, x]
            })
            .collect();
        let settings = tests::settings_with_intensity(0.75);
        let mut initial = ChainCoeffs::from_settings(rate, &settings);
        initial.export_landing_gain_lin = 1.;
        initial.volume_match_gain_lin = 1.;
        for output_db in [-12., 12.] {
            let mut edited = settings.clone();
            edited.output_gain_db = output_db;
            let mut next = ChainCoeffs::from_settings(rate, &edited);
            next.export_landing_gain_lin = 1.;
            next.volume_match_gain_lin = 1.;
            let landing = 0.5 * initial.user_output_gain_lin / next.user_output_gain_lin;
            let mut compensated = initial;
            compensated.export_landing_gain_lin = 0.5;
            let (source, tx) = make_source(&samples, rate, &settings, compensated);
            let mailbox = gain_stage::GainMailbox::new(gain_stage::GainPlan {
                revision: 1,
                raw_revision: 1,
                landing: 1.,
                volume_match: 1.,
            });
            let (mut current, failure) = output_route::mastered_source(
                source,
                file,
                device,
                FadeEnvelope::inactive(),
                mailbox.clone(),
            )
            .unwrap();
            for _ in 0..device * 2 {
                current.next().unwrap();
            }
            mailbox.publish(gain_stage::GainPlan {
                revision: 2,
                raw_revision: 2,
                landing: 1.,
                volume_match: 1.,
            });
            let mut compensated = next;
            compensated.export_landing_gain_lin = landing;
            tx.send(LiveCoeffUpdate {
                generation: 2,
                coeffs: compensated,
            })
            .unwrap();
            let actual: Vec<f32> = current.take(device as usize * 2).collect();
            assert_eq!(failure.load(Ordering::Acquire), 0);
            // Prior route mixed the already compensated masters before SRC.
            // Keep this reference local to the experiment, with the same DSP,
            // converters, finite alignment and exact update point.
            let mut before = initial;
            before.export_landing_gain_lin = 0.5;
            let (source, tx) = make_source(&samples, rate, &settings, before);
            let mut control = QualitySource::new(
                QualitySource::new(source.with_render_alignment(), file).unwrap(),
                device,
            )
            .unwrap();
            for _ in 0..device * 2 {
                control.next().unwrap();
            }
            let mut after = next;
            after.export_landing_gain_lin = landing;
            tx.send(LiveCoeffUpdate {
                generation: 2,
                coeffs: after,
            })
            .unwrap();
            let reference: Vec<f32> = control.take(device as usize * 2).collect();
            assert_eq!(actual.len(), reference.len());
            let window = device as usize / 200 * 2;
            let stride = device as usize / 1000 * 2;
            let mut windows = Vec::new();
            for start in (0..device as usize / 5 * 2).step_by(stride) {
                let rms = |x: &[f32]| x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>();
                let delta = 10.
                    * (rms(&actual[start..start + window])
                        / rms(&reference[start..start + window]))
                    .log10();
                windows
                    .push(json!({"start_ms":start as f64/2./device as f64*1000.,"delta_db":delta}));
            }
            rows.push(json!({"source_rate":rate,"file_rate":file,"device_rate":device,"output_gain_db":output_db,
                "initial_landing":0.5,"new_landing":landing,
                "min_window_delta_db":windows.iter().map(|x|x["delta_db"].as_f64().unwrap()).fold(f64::INFINITY,f64::min),
                "max_window_delta_db":windows.iter().map(|x|x["delta_db"].as_f64().unwrap()).fold(f64::NEG_INFINITY,f64::max),
                "windows":windows}));
        }
    }
    let report = json!({"status":"complete","rows":rows,"maximum_allowed_window_delta_db":0.01,
        "scope":"5ms windows of actual production gain/SRC transitions versus prior compensated-master crossfade; steady endpoints have equal intended gain; no listening verdict"});
    if let Some(path) = path {
        std::fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).unwrap();
    }
    for row in report["rows"].as_array().unwrap() {
        assert!(
            row["min_window_delta_db"].as_f64().unwrap() >= -0.01
                && row["max_window_delta_db"].as_f64().unwrap() <= 0.01,
            "compensating edit changed intended level: {row}"
        );
    }
}

/// One second of lead-in, the edit (if any), then half a second more: the
/// production Mastered route's interleaved stereo output at `rate`.
fn route_with_edit(
    samples: &[f32],
    rate: u32,
    start: &(MasteringSettings, ChainCoeffs),
    edits: &[(usize, ChainCoeffs)],
) -> Vec<f32> {
    let (source, tx) = make_source(samples, rate, &start.0, start.1);
    let plan = |revision| gain_stage::GainPlan {
        revision,
        raw_revision: revision,
        landing: 1.,
        volume_match: 1.,
    };
    let mailbox = gain_stage::GainMailbox::new(plan(1));
    let (mut stream, failure) = output_route::mastered_source(
        source,
        rate,
        rate,
        FadeEnvelope::inactive(),
        mailbox.clone(),
    )
    .unwrap();
    let lead = rate as usize * 2;
    let mut out: Vec<f32> = stream.by_ref().take(lead).collect();
    let mut generation = 1;
    for &(frames_later, coeffs) in edits {
        out.extend(stream.by_ref().take(frames_later * 2));
        generation += 1;
        mailbox.publish(plan(generation));
        tx.send(LiveCoeffUpdate { generation, coeffs }).unwrap();
    }
    out.extend(stream.take(lead + lead / 2 - out.len()));
    assert_eq!(failure.load(Ordering::Acquire), 0);
    assert_eq!(out.len(), lead + lead / 2);
    out
}

/// Codex review 2026-12-11, finding 1. An edit that trades gain ahead of the
/// limiter for gain after it (auto gain staging switched from a cached
/// result, an input gain step, each with `Preview LUFS` holding the level)
/// must not send audio that entered the chain at the old level out through
/// the new landing gain. Two stores of such audio exist: the limiter's
/// lookahead, and the memory of the stages ahead of it (filter states, the
/// crossover's group delay, envelope followers). Before the fix this test
/// measured up to +25 dB over the steady level, with samples above full
/// scale.
///
/// Through the production Mastered route, for every edit below:
/// - the quarter second after the edit never peaks above the loudest moment
///   of the two steady renders of the same audio (0.1 dB allowed);
/// - each millisecond stays within the louder steady render of that same
///   millisecond: 0.25 dB on the tone, and 2 dB on the music-like signal,
///   where the inherited limiter has not yet built the gain reduction the
///   steady render carries from earlier hits (measured: 1.3 dB, under the
///   ceiling).
#[test]
fn a_gain_trade_across_the_limiter_stays_within_the_steady_levels() {
    let peak = |x: &[f32]| x.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
    let db = |ratio: f32| 20.0 * ratio.log10();
    for rate in [44_100_u32, 48_000, 96_000] {
        let frames = rate as usize * 2;
        let tone: Vec<f32> = (0..frames)
            .flat_map(|i| {
                let x = 0.15 * (i as f32 * std::f32::consts::TAU * 997. / rate as f32).sin();
                [x, x]
            })
            .collect();
        // Low and mid tones with a decaying noise hit every 250 ms.
        let mut seed = 0x5EED_u64;
        let music_like: Vec<f32> = (0..frames)
            .flat_map(|i| {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let noise = ((seed >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0;
                let t = i as f32 / rate as f32;
                let hit = (-(t % 0.25) * 40.0).exp();
                let x = 0.2 * (t * std::f32::consts::TAU * 55.).sin()
                    + 0.08 * (t * std::f32::consts::TAU * 997.).sin()
                    + 0.25 * hit * noise;
                [x, 0.9 * x]
            })
            .collect();
        for (name, samples, millisecond_limit_db) in
            [("tone", &tone, 0.25_f32), ("music-like", &music_like, 2.0)]
        {
            // The default chain (the preset's compressor engaged), level held
            // at -14 dBFS peak by a landing gain measured on each steady render.
            let state = |input_gain_db: f32| {
                let mut settings = tests::settings_with_intensity(0.5);
                settings.advanced.compression_density = None;
                settings.input_gain_db = input_gain_db;
                let mut coeffs = ChainCoeffs::from_settings(rate, &settings);
                coeffs.volume_match_gain_lin = 1.;
                coeffs.export_landing_gain_lin = 1.;
                let mut chain = MasteringChain::new(rate, 2, &settings);
                chain.coeffs = coeffs;
                let mut steady = samples.to_vec();
                chain.process_interleaved(&mut steady, 2);
                coeffs.export_landing_gain_lin = 0.2 / peak(&steady[steady.len() / 2..]);
                (settings, coeffs)
            };
            for (from_db, to_db) in [(0.0, -24.0), (-24.0, 0.0), (12.0, 0.0), (0.0, 12.0)] {
                let (from, to) = (state(from_db), state(to_db));
                let before = route_with_edit(samples, rate, &from, &[]);
                let after = route_with_edit(samples, rate, &to, &[]);
                // One edit, and three in quick succession (each arrives while
                // the one before is still inside the lookahead).
                for (label, edits) in [
                    ("one edit", vec![(0, to.1)]),
                    ("three edits", vec![(0, to.1), (64, from.1), (64, to.1)]),
                ] {
                    let edited = route_with_edit(samples, rate, &from, &edits);
                    let lead = rate as usize * 2;
                    let window = (rate as usize / 1000) * 2;
                    let mut worst = 0.0_f32;
                    for start in (lead..lead + lead / 4).step_by(window) {
                        let w = start..start + window;
                        let steady = peak(&before[w.clone()]).max(peak(&after[w.clone()]));
                        worst = worst.max(peak(&edited[w]) / steady.max(1.0e-4));
                    }
                    let whole = peak(&edited[lead..lead + lead / 4])
                        / peak(&before[lead / 2..]).max(peak(&after[lead / 2..]));
                    let case = format!(
                        "{rate} Hz {name} input {from_db:+} -> {to_db:+} dB, {label} (landing {:.3} -> {:.3})",
                        from.1.export_landing_gain_lin, to.1.export_landing_gain_lin
                    );
                    eprintln!(
                        "{case}: peak {:+.2} dB, worst millisecond {:+.2} dB over the steady renders",
                        db(whole),
                        db(worst)
                    );
                    assert!(db(whole) <= 0.1, "{case}: peak {:+.2} dB", db(whole));
                    assert!(
                        db(worst) <= millisecond_limit_db,
                        "{case}: worst millisecond {:+.2} dB",
                        db(worst)
                    );
                }
            }
        }
    }
}
