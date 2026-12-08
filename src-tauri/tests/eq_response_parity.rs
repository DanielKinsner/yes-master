//! Beta-fix S12: the Visual EQ curve is the engine's real filter response.
//!
//! Writes `src/eq-response-parity.json`: the magnitude response, in dB, of the
//! user EQ's seven bands as the engine actually builds them
//! (`ChainCoeffs::from_settings` with the neutral Custom preset, whose own EQ
//! baseline is zero, so the bands are exactly the user's), cascaded, at shared
//! anchor frequencies and sample rates. The frontend test
//! (`src/lib/eq-response.test.ts`) holds the drawn curve to these values
//! within 0.1 dB.
//!
//! After an intentional filter change, regenerate and commit:
//!   $env:YES_MASTER_UPDATE_GOLDEN = "1"; cargo test --test eq_response_parity

use std::path::Path;

use yes_master_lib::dsp::{BiquadCoeffs, ChainCoeffs};
use yes_master_lib::types::{EqBandFrequencies, Preset};

mod common;

const ANCHORS_HZ: [f64; 24] = [
    20.0, 30.0, 50.0, 80.0, 100.0, 150.0, 200.0, 300.0, 400.0, 600.0, 1_000.0, 1_500.0, 2_000.0,
    3_000.0, 3_500.0, 5_000.0, 6_000.0, 8_000.0, 10_000.0, 12_000.0, 14_000.0, 16_000.0, 18_000.0,
    20_000.0,
];
const BAND_NAMES: [&str; 7] = [
    "sub", "low", "low-mid", "mid", "high-mid", "high", "sparkle",
];

struct Case {
    name: String,
    sample_rate: u32,
    gains_db: [f32; 7],
    bands_hz: [f32; 7],
}

fn default_bands() -> [f32; 7] {
    let d = EqBandFrequencies::DEFAULT;
    [
        d.sub_hz,
        d.low_hz,
        d.low_mid_hz,
        d.mid_hz,
        d.high_mid_hz,
        d.high_hz,
        d.sparkle_hz,
    ]
}

fn cases() -> Vec<Case> {
    let mut out = vec![Case {
        name: "audit example: mid +6 dB at 1.5 kHz".into(),
        sample_rate: 48_000,
        gains_db: [0.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.0],
        bands_hz: default_bands(),
    }];
    for (band, name) in BAND_NAMES.iter().enumerate() {
        for (rate, gain) in [(48_000, 6.0), (44_100, -6.0), (96_000, 12.0)] {
            let mut gains_db = [0.0; 7];
            gains_db[band] = gain;
            out.push(Case {
                name: format!("{name} {gain:+} dB alone"),
                sample_rate: rate,
                gains_db,
                bands_hz: default_bands(),
            });
        }
    }
    for rate in [44_100, 48_000, 96_000] {
        out.push(Case {
            name: "every band, moved".into(),
            sample_rate: rate,
            gains_db: [3.0, -4.0, 2.5, -5.0, 4.0, -3.0, 6.0],
            bands_hz: [60.0, 250.0, 500.0, 2_000.0, 4_000.0, 8_000.0, 15_000.0],
        });
    }
    // Range edges, extremes, and frequencies the engine clamps into range.
    out.push(Case {
        name: "extremes at the range edges".into(),
        sample_rate: 44_100,
        gains_db: [12.0, -12.0, 12.0, -12.0, 12.0, -12.0, 12.0],
        bands_hz: [30.0, 350.0, 250.0, 3_000.0, 2_000.0, 10_000.0, 16_000.0],
    });
    out.push(Case {
        name: "out-of-range frequencies clamp".into(),
        sample_rate: 48_000,
        gains_db: [6.0, 6.0, 0.0, 0.0, 0.0, 6.0, 6.0],
        bands_hz: [5.0, 1_000.0, 400.0, 1_500.0, 3_500.0, 30_000.0, 1_000.0],
    });
    out
}

fn magnitude_db(c: &BiquadCoeffs, hz: f64, sample_rate: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * hz / sample_rate;
    let (b0, b1, b2, a1, a2) = (
        f64::from(c.b0),
        f64::from(c.b1),
        f64::from(c.b2),
        f64::from(c.a1),
        f64::from(c.a2),
    );
    let nr = b0 + b1 * w.cos() + b2 * (2.0 * w).cos();
    let ni = -(b1 * w.sin() + b2 * (2.0 * w).sin());
    let dr = 1.0 + a1 * w.cos() + a2 * (2.0 * w).cos();
    let di = -(a1 * w.sin() + a2 * (2.0 * w).sin());
    10.0 * ((nr * nr + ni * ni) / (dr * dr + di * di)).log10()
}

fn engine_response(case: &Case) -> Vec<f64> {
    let mut settings = common::default_master_settings();
    settings.preset = Preset::Custom {
        id: "eq-parity".into(),
    };
    let [sub, low, low_mid, mid, high_mid, high, sparkle] = case.gains_db;
    settings.eq_sub_db = sub;
    settings.eq_low_db = low;
    settings.eq_low_mid_db = low_mid;
    settings.eq_mid_db = mid;
    settings.eq_high_mid_db = high_mid;
    settings.eq_high_db = high;
    settings.eq_sparkle_db = sparkle;
    let b = case.bands_hz;
    settings.eq_bands = EqBandFrequencies {
        sub_hz: b[0],
        low_hz: b[1],
        low_mid_hz: b[2],
        mid_hz: b[3],
        high_mid_hz: b[4],
        high_hz: b[5],
        sparkle_hz: b[6],
    };
    let chain = ChainCoeffs::from_settings(case.sample_rate, &settings);
    let bands = [
        chain.sub,
        chain.low,
        chain.low_mid,
        chain.mid,
        chain.high_mid,
        chain.high,
        chain.sparkle,
    ];
    let rate = f64::from(case.sample_rate);
    ANCHORS_HZ
        .iter()
        .map(|&hz| {
            let total: f64 = bands.iter().map(|c| magnitude_db(c, hz, rate)).sum();
            (total * 1e4).round() / 1e4
        })
        .collect()
}

fn parity_json() -> serde_json::Value {
    let cases: Vec<serde_json::Value> = cases()
        .iter()
        .map(|case| {
            let gains: serde_json::Map<String, serde_json::Value> = BAND_NAMES
                .iter()
                .zip(case.gains_db)
                .map(|(n, g)| (n.to_string(), serde_json::json!(g)))
                .collect();
            let bands: serde_json::Map<String, serde_json::Value> = BAND_NAMES
                .iter()
                .zip(case.bands_hz)
                .map(|(n, hz)| (n.to_string(), serde_json::json!(hz)))
                .collect();
            serde_json::json!({
                "name": case.name,
                "sample_rate": case.sample_rate,
                "gains_db": gains,
                "bands_hz": bands,
                "response_db": engine_response(case),
            })
        })
        .collect();
    serde_json::json!({
        "_readme": "Generated by src-tauri/tests/eq_response_parity.rs from the engine's own EQ \
                    filters (ChainCoeffs::from_settings, neutral Custom preset). Do not edit by \
                    hand. Regenerate after an intentional filter change with \
                    YES_MASTER_UPDATE_GOLDEN=1 cargo test --test eq_response_parity, then make \
                    npm test (src/lib/eq-response.test.ts) green.",
        "anchors_hz": ANCHORS_HZ,
        "cases": cases,
    })
}

#[test]
fn the_audit_example_is_the_engine_response() {
    // +6 dB at 1.5 kHz (Q 0.8) at 48 kHz: the audit measured +4.11 dB at 1 kHz
    // and +2.43 dB at 3 kHz from the real filter.
    let case = &cases()[0];
    let response = engine_response(case);
    let at = |hz: f64| response[ANCHORS_HZ.iter().position(|&a| a == hz).unwrap()];
    assert!((at(1_500.0) - 6.0).abs() < 0.01, "{}", at(1_500.0));
    assert!((at(1_000.0) - 4.11).abs() < 0.01, "{}", at(1_000.0));
    assert!((at(3_000.0) - 2.43).abs() < 0.01, "{}", at(3_000.0));
}

#[test]
fn eq_response_parity_json_is_current() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/eq-response-parity.json");
    let actual = parity_json();
    if std::env::var("YES_MASTER_UPDATE_GOLDEN").as_deref() == Ok("1") {
        let mut text = serde_json::to_string_pretty(&actual).unwrap();
        text.push('\n');
        std::fs::write(&path, text).unwrap();
        return;
    }
    let expected: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect(
            "src/eq-response-parity.json missing: regenerate with YES_MASTER_UPDATE_GOLDEN=1",
        ))
        .unwrap();
    // Compare within 1e-3 dB: platform maths may differ in the last digits.
    let (a_cases, e_cases) = (
        actual["cases"].as_array().unwrap(),
        expected["cases"].as_array().unwrap(),
    );
    assert_eq!(
        a_cases.len(),
        e_cases.len(),
        "case list changed: regenerate"
    );
    for (a, e) in a_cases.iter().zip(e_cases) {
        assert_eq!(a["name"], e["name"]);
        assert_eq!(a["sample_rate"], e["sample_rate"]);
        assert_eq!(a["gains_db"], e["gains_db"]);
        assert_eq!(a["bands_hz"], e["bands_hz"]);
        for (x, y) in a["response_db"]
            .as_array()
            .unwrap()
            .iter()
            .zip(e["response_db"].as_array().unwrap())
        {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!(
                (x - y).abs() < 1e-3,
                "{}: engine response {x} vs committed {y}; the engine's EQ changed",
                a["name"]
            );
        }
    }
}
