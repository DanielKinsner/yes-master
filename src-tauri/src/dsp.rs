use crate::types::*;
use std::f32::consts::PI;

// ============================================================================
// Biquad — direct form II transposed
// Coefficients computed per RBJ Audio EQ Cookbook
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiquadCoeffs {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

impl BiquadCoeffs {
    pub fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }

    /// Sanitize a shelf/peaking gain before it drives `10^(gain_db / 40)`.
    ///
    /// Returns `None` (the caller substitutes an identity filter) for a
    /// non-finite gain or an effective no-op (`|gain_db| < 1e-4`); otherwise the
    /// gain clamped to ±48 dB. Rationale: the user EQ band dB values come
    /// straight off `MasteringSettings` with no serde range check (unlike
    /// input/output gain, which are clamped in `from_settings`), so a hand-built
    /// / stale / API payload can carry a non-finite or absurd value. Left
    /// unguarded, `10.0_f32.powf(1e30 / 40.0)` overflows to `+inf` and every
    /// downstream sample for that band becomes NaN — and a mastering chain must
    /// never emit NaN. Byte-identical for any in-range gain: the prior `< 1e-4`
    /// identity short-circuit is preserved and no realistic master pushes a
    /// single band past ±48 dB.
    #[inline]
    fn sanitize_shelf_gain_db(gain_db: f32) -> Option<f32> {
        if !gain_db.is_finite() {
            return None;
        }
        let gain_db = gain_db.clamp(-48.0, 48.0);
        if gain_db.abs() < 1.0e-4 {
            return None;
        }
        Some(gain_db)
    }

    #[inline]
    fn nyquist_safe_freq_hz(sample_rate: f32, freq_hz: f32) -> Option<f32> {
        if !sample_rate.is_finite() || sample_rate <= 0.0 || !freq_hz.is_finite() || freq_hz <= 0.0
        {
            return None;
        }
        // RBJ cookbook formulas require omega < pi. Clamp at 90% of Nyquist
        // in the constructors so every shelf/peak/Butterworth caller shares
        // the same low-sample-rate stability guard.
        Some(freq_hz.min(sample_rate * 0.45))
    }

    pub fn low_shelf(sample_rate: f32, freq_hz: f32, gain_db: f32, slope: f32) -> Self {
        let Some(gain_db) = Self::sanitize_shelf_gain_db(gain_db) else {
            return Self::identity();
        };
        let Some(freq_hz) = Self::nyquist_safe_freq_hz(sample_rate, freq_hz) else {
            return Self::identity();
        };
        let a = 10.0_f32.powf(gain_db / 40.0);
        let omega = 2.0 * PI * freq_hz / sample_rate;
        let cos_o = omega.cos();
        let sin_o = omega.sin();
        let alpha = sin_o / 2.0 * ((a + 1.0 / a) * (1.0 / slope - 1.0) + 2.0).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_o + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_o);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_o - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_o + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_o);
        let a2 = (a + 1.0) + (a - 1.0) * cos_o - two_sqrt_a_alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    pub fn high_shelf(sample_rate: f32, freq_hz: f32, gain_db: f32, slope: f32) -> Self {
        let Some(gain_db) = Self::sanitize_shelf_gain_db(gain_db) else {
            return Self::identity();
        };
        let Some(freq_hz) = Self::nyquist_safe_freq_hz(sample_rate, freq_hz) else {
            return Self::identity();
        };
        let a = 10.0_f32.powf(gain_db / 40.0);
        let omega = 2.0 * PI * freq_hz / sample_rate;
        let cos_o = omega.cos();
        let sin_o = omega.sin();
        let alpha = sin_o / 2.0 * ((a + 1.0 / a) * (1.0 / slope - 1.0) + 2.0).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_o + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_o);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_o - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_o + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_o);
        let a2 = (a + 1.0) - (a - 1.0) * cos_o - two_sqrt_a_alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    /// Butterworth low-pass (RBJ cookbook, Q=0.7071 for one stage). For an
    /// LR4 crossover (-24 dB/oct), cascade two of these at the same corner.
    pub fn butter_lp(sample_rate: f32, freq_hz: f32, q: f32) -> Self {
        let Some(freq_hz) = Self::nyquist_safe_freq_hz(sample_rate, freq_hz) else {
            return Self::identity();
        };
        let omega = 2.0 * PI * freq_hz / sample_rate;
        let cos_o = omega.cos();
        let sin_o = omega.sin();
        let alpha = sin_o / (2.0 * q);
        let b0 = (1.0 - cos_o) / 2.0;
        let b1 = 1.0 - cos_o;
        let b2 = (1.0 - cos_o) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_o;
        let a2 = 1.0 - alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    /// Butterworth high-pass (RBJ cookbook, Q=0.7071 for one stage). Cascade
    /// two of these for an LR4 -24 dB/oct slope.
    pub fn butter_hp(sample_rate: f32, freq_hz: f32, q: f32) -> Self {
        let Some(freq_hz) = Self::nyquist_safe_freq_hz(sample_rate, freq_hz) else {
            return Self::identity();
        };
        let omega = 2.0 * PI * freq_hz / sample_rate;
        let cos_o = omega.cos();
        let sin_o = omega.sin();
        let alpha = sin_o / (2.0 * q);
        let b0 = (1.0 + cos_o) / 2.0;
        let b1 = -(1.0 + cos_o);
        let b2 = (1.0 + cos_o) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_o;
        let a2 = 1.0 - alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    /// ITU-R BS.1770-4 K-weighting pre-filter, Stage 1.
    ///
    /// High-shelf with analog parameters f0 = 1681.9744509555319 Hz,
    /// G = 3.999843853973347 dB, Q = 0.7071752369554196. These are NOT
    /// freely chosen — they are the constants specified by the standard,
    /// and at 48 kHz they produce the published reference coefficients
    /// (BS.1770-4 Annex 1) which downstream loudness meters compare against
    /// for conformance.
    ///
    /// Computed in f64 then narrowed to f32 so the result matches the
    /// published reference at the standard sample rates to within f32
    /// epsilon (~1e-7).
    pub fn k_weighting_pre(sample_rate: u32) -> Self {
        let fs = sample_rate as f64;
        let f0 = 1_681.974_450_955_532_f64;
        let g = 3.999843853973347_f64;
        let q = 0.7071752369554196_f64;
        let k = (std::f64::consts::PI * f0 / fs).tan();
        let vh = 10.0_f64.powf(g / 20.0);
        let vb = vh.powf(0.4996667741545416);
        let denom = 1.0 + k / q + k * k;
        let b0 = (vh + vb * k / q + k * k) / denom;
        let b1 = 2.0 * (k * k - vh) / denom;
        let b2 = (vh - vb * k / q + k * k) / denom;
        let a1 = 2.0 * (k * k - 1.0) / denom;
        let a2 = (1.0 - k / q + k * k) / denom;
        Self {
            b0: b0 as f32,
            b1: b1 as f32,
            b2: b2 as f32,
            a1: a1 as f32,
            a2: a2 as f32,
        }
    }

    /// ITU-R BS.1770-4 K-weighting pre-filter, Stage 2 — the Revised
    /// Low-frequency B-curve (RLB) high-pass.
    ///
    /// Analog parameters f0 = 38.13547087602444 Hz, Q = 0.5003270373253953.
    /// The Q is NOT 0.7071 (the common mistake when implementing this
    /// filter); the BS.1770-specific Q gives the published response.
    ///
    /// Per the standard the b-coefficients are kept as the analog prototype
    /// (1, -2, 1) without being scaled by 1/a0 like the a-coefficients are.
    /// This introduces a ~+0.04 dB asymptotic gain at Nyquist relative to
    /// a naïvely-normalized RBJ HP, and is baked into the BS.1770 LUFS
    /// calibration offset of -0.691 dB. Reproducing the standard requires
    /// preserving this asymmetry.
    pub fn k_weighting_rlb(sample_rate: u32) -> Self {
        let fs = sample_rate as f64;
        let f0 = 38.13547087602444_f64;
        let q = 0.5003270373253953_f64;
        let k = (std::f64::consts::PI * f0 / fs).tan();
        let denom = 1.0 + k / q + k * k;
        // a coefficients are normalized (a0 implicit = 1); b coefficients
        // intentionally aren't — see doc comment above.
        let a1 = 2.0 * (k * k - 1.0) / denom;
        let a2 = (1.0 - k / q + k * k) / denom;
        Self {
            b0: 1.0,
            b1: -2.0,
            b2: 1.0,
            a1: a1 as f32,
            a2: a2 as f32,
        }
    }

    pub fn peaking(sample_rate: f32, freq_hz: f32, q: f32, gain_db: f32) -> Self {
        let Some(gain_db) = Self::sanitize_shelf_gain_db(gain_db) else {
            return Self::identity();
        };
        let Some(freq_hz) = Self::nyquist_safe_freq_hz(sample_rate, freq_hz) else {
            return Self::identity();
        };
        let a = 10.0_f32.powf(gain_db / 40.0);
        let omega = 2.0 * PI * freq_hz / sample_rate;
        let cos_o = omega.cos();
        let alpha = omega.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_o;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_o;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }
}

/// Flush a decaying state value to exact zero once it falls below any level
/// that can survive the f32 → 16/24-bit WAV path (2026-07-06 audit). On x86
/// without FTZ/DAZ (Rust never sets them), subnormal multiplies take a
/// microcoded assist tens of times slower than normal — and exponentially
/// decaying filter/envelope states settle into subnormal territory during
/// silence, spiking per-sample DSP cost exactly when the signal is quiet.
/// 1e-20 ≈ -400 dBFS: audibly and byte-wise nothing.
#[inline]
fn flush_denormal(x: f32) -> f32 {
    if x.abs() < 1.0e-20 {
        0.0
    } else {
        x
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BiquadState {
    z1: f64,
    z2: f64,
}

impl BiquadState {
    pub fn process(&mut self, c: &BiquadCoeffs, x: f32) -> f32 {
        // Low-frequency recursive filters amplify f32 feedback rounding.
        // Retain the designed f32 coefficients and f32 output at each stage;
        // only feedback arithmetic/state gets additional precision.
        let x = f64::from(x);
        let y = f64::from(c.b0) * x + self.z1;
        let z1 = f64::from(c.b1) * x - f64::from(c.a1) * y + self.z2;
        let z2 = f64::from(c.b2) * x - f64::from(c.a2) * y;
        // Preserve the existing floor, including its exact f32 value.
        self.z1 = if z1.abs() < f64::from(1.0e-20_f32) {
            0.0
        } else {
            z1
        };
        self.z2 = if z2.abs() < f64::from(1.0e-20_f32) {
            0.0
        } else {
            z2
        };
        y as f32
    }
}

// ============================================================================
// MasteringChain — gain → 3-band EQ → optional saturation → soft-clip ceiling
// Phase 4.1 only: no real compressor, no lookahead limiter, no true-peak.
// Those land in Phase 11 (DSP audit).
// ============================================================================

// ============================================================================
// Phase A2: per-preset calibration ported from Codex.
//
// Each preset carries the 13 listening-tested numbers from
// `../album-mastering-studio/src/album_mastering_studio/mastering.py`. The
// numerical values were dialed during ~36 hours of test runs on the Codex
// side; we adopt them wholesale. Mapping was chosen by character match
// (our preset names are character-oriented; Codex's are genre-oriented):
//
//   Universal  -> streaming
//   Clarity    -> bright-air
//   Tape       -> warm-glue
//   Spatial    -> album-cohesion-cinematic
//   Oomph      -> heavy-rock-metal
//   Warmth     -> dark-smooth
//   Punch      -> djent-modern-metal
//   Loud       -> loud-aggressive
//   Custom     -> neutral (no Codex source)
//
// User-facing EQ controls (`eq_sub_db`, `eq_low_db`, `eq_low_mid_db`,
// `eq_mid_db`, `eq_high_mid_db`, `eq_high_db`, `eq_sparkle_db`) add ON TOP of
// these preset baselines.
//
// Phase A4 (2026-05-14) — preset compressor identity is now APPLIED. Each
// preset's `compressor_threshold_dbfs` / `compressor_ratio` /
// `compressor_attack_ms` / `compressor_release_ms` shapes the multiband
// compressor by default; the user's `compression_density` macro scales
// the preset's baseline rather than replacing it (density 0 = bypass,
// density 0.5 = full preset character, density 1 = preset pushed
// further). The `Custom` preset stays at the Universal compressor
// identity but defaults to density 0 so a fresh-Custom session is still
// an identity chain.
//
// Still captured but not directly applied:
//   * target_lufs — preset loudness intent only. DeliveryProfile owns
//     actual LUFS landing through `effective_target_lufs()`, so this
//     must not grow a second measure-and-target path.
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct PresetCalibration {
    /// 80 Hz peaking baseline gain in dB. Drag-only on Visual EQ. Adds to
    /// `eq_sub_db`.
    pub sub_db: f32,
    /// 200 Hz low-shelf baseline gain in dB. Adds to `eq_low_db`.
    pub low_shelf_db: f32,
    /// 400 Hz peaking baseline gain in dB. NEW band in Phase A2. Heavy
    /// presets carry significant CUTS here (the "mud zone" between 250
    /// and 800 Hz that muddies dense arrangements). Adds to `eq_low_mid_db`.
    pub low_mid_db: f32,
    /// 1.5 kHz peaking baseline gain in dB (Codex `presence_db`). Adds
    /// to `eq_mid_db`.
    pub presence_db: f32,
    /// 3.5 kHz peaking baseline gain in dB. Drag-only on Visual EQ. Adds to
    /// `eq_high_mid_db`.
    pub high_mid_db: f32,
    /// 6 kHz high-shelf baseline gain in dB (Codex `air_db`). Adds to
    /// `eq_high_db`.
    pub air_db: f32,
    /// 12 kHz high-shelf baseline gain in dB. Distinct from `air_db` (6 kHz)
    /// and `AdvancedSettings::presence_air` (10 kHz). Adds to
    /// `eq_sparkle_db`.
    pub sparkle_db: f32,
    /// Saturation drive amount (Codex `warmth`, 0..1 unitless). Drives
    /// the post-EQ tanh stage.
    pub warmth: f32,
    /// Baseline M/S widener default (Codex `stereo_width`). 1.0 = neutral.
    /// Values above 1 widen; values below 1 narrow. The user's
    /// `advanced.width` slider takes precedence when set; this is what the
    /// preset uses out of the box.
    pub stereo_width: f32,
    /// Preset transient shaper intent. Positive values lift attacks;
    /// negative values soften them.
    pub transient_punch: f32,
    /// Per-preset subsonic high-pass cutoff in Hz. Applied as an LR4
    /// cascade before the musical EQ stages; 0.0 means identity.
    pub highpass_hz: f32,
    /// Captured target integrated LUFS. Preset intent only; actual
    /// render landing is owned by DeliveryProfile/effective_target_lufs().
    pub target_lufs: f32,
    /// Captured recommended true-peak ceiling. Not applied in A2 (would
    /// change the limiter's behavior on existing tests). Phase A3 wires
    /// this through the delivery-profile shadow.
    pub ceiling_dbfs: f32,
    /// Per-preset uniform multiband compressor threshold (dBFS), applied
    /// by default at `compression_density = 0.5`. The user's macro scales
    /// engagement (0 = bypass, 0.5 = full preset, 1.0 = preset + ~3 dB
    /// deeper drive).
    pub compressor_threshold_dbfs: f32,
    /// Per-preset uniform multiband compressor ratio, applied alongside
    /// `compressor_threshold_dbfs`. Scaled by the same engagement curve.
    pub compressor_ratio: f32,
    /// Compressor attack time constant (ms). Faster = grabs transients
    /// harder; slower = lets them through. Applied uniformly across the
    /// three bands so the preset has a single rhythmic character.
    pub compressor_attack_ms: f32,
    /// Compressor release time constant (ms). Slower = glue / density;
    /// faster = preserves movement between transients.
    pub compressor_release_ms: f32,
    /// Codex science note — terse rationale for the calibration.
    pub science_note: &'static str,
    /// Static input-gain push in dB. Codex doesn't have a direct
    /// equivalent (their reference chain carries preset loudness intent).
    /// DeliveryProfile owns LUFS landing; this remains a coarse preset
    /// gain push, not a substitute target loop.
    pub baseline_gain_push_db: f32,
}

// Rationale comments below encode listening intent inferred from the existing
// calibration table; the original Python reference repo wasn't accessible from
// this Mac. Cross-check against mastering.py when next on a machine that has it.
const PRESET_UNIVERSAL: PresetCalibration = PresetCalibration {
    // Cross-genre safe default. Private reference tuning (2026-05-26) kept the
    // air lift but backed off compression so already-mastered sources keep
    // closer movement against external Universal references.
    sub_db: 0.0,
    low_shelf_db: 0.72,
    low_mid_db: -0.1,
    presence_db: 0.34,
    high_mid_db: 0.0,
    air_db: 1.53,
    sparkle_db: 0.0,
    warmth: 0.055,
    stereo_width: 1.11,
    // Light lift keeps the safe default slightly alive without making transients a named feature.
    transient_punch: 0.04,
    // 24 Hz removes transport and room rumble while staying below useful lows on most material.
    highpass_hz: 24.0,
    target_lufs: -12.72,
    ceiling_dbfs: -1.0,
    compressor_threshold_dbfs: -12.5,
    compressor_ratio: 1.45,
    compressor_attack_ms: 15.0,
    compressor_release_ms: 250.0,
    science_note: "Light transparent program compression, gentle air lift, neutral mids.",
    baseline_gain_push_db: 1.2,
};

const PRESET_CLARITY: PresetCalibration = PresetCalibration {
    // Vocal / detail / definition. Private reference tuning (2026-05-26)
    // restored a little low support and backed off compression so the preset
    // reads polished instead of over-flattened on already-mastered material.
    sub_db: 0.0,
    low_shelf_db: 0.6,
    low_mid_db: -1.0,
    presence_db: 0.30,
    high_mid_db: 0.0,
    air_db: 2.29,
    sparkle_db: 0.0,
    warmth: 0.025,
    stereo_width: 1.09,
    // Small lift adds articulation to match the air shelf without turning Clarity into Punch.
    transient_punch: 0.05,
    // 28 Hz gives the vocal/detail preset a cleaner floor where sub weight is not the goal.
    highpass_hz: 28.0,
    target_lufs: -12.89,
    ceiling_dbfs: -1.0,
    compressor_threshold_dbfs: -12.5,
    compressor_ratio: 1.45,
    compressor_attack_ms: 12.0,
    compressor_release_ms: 150.0,
    science_note: "Lower mids tucked, air shelf forward; fast release keeps articulation \
         open between transients.",
    baseline_gain_push_db: 0.8,
};

const PRESET_TAPE: PresetCalibration = PresetCalibration {
    // Glue, softened top, fuller low body. Private reference tuning
    // (2026-05-26) softened the air push and reduced compression depth so Tape
    // stays textured without crushing more movement than the reference.
    sub_db: 0.0,
    low_shelf_db: 0.0,
    low_mid_db: 0.72,
    presence_db: -1.4,
    high_mid_db: 0.0,
    air_db: 0.71,
    sparkle_db: 0.0,
    warmth: 0.15,
    stereo_width: 0.93,
    // Negative punch rounds attacks so the tape-glue character reads softened, not snappy.
    transient_punch: -0.03,
    // 24 Hz preserves low-body warmth while clearing subsonic headroom waste.
    highpass_hz: 24.0,
    target_lufs: -13.8,
    ceiling_dbfs: -1.1,
    compressor_threshold_dbfs: -16.0,
    compressor_ratio: 1.65,
    compressor_attack_ms: 30.0,
    compressor_release_ms: 400.0,
    science_note: "Deeper saturation and slow program compression deliver glue and a \
         visibly reduced crest factor.",
    baseline_gain_push_db: 1.5,
};

const PRESET_SPATIAL: PresetCalibration = PresetCalibration {
    // Conservative target line 255. Wide, dimensional, transparent compression.
    sub_db: 0.0,
    low_shelf_db: 0.1,
    low_mid_db: -0.8,
    presence_db: -0.3,
    high_mid_db: 0.0,
    air_db: 1.3,
    sparkle_db: 0.0,
    warmth: 0.04,
    // 85% distinctiveness lean (owner-directed 2026-06-22): widened 1.16 -> 1.45 so Spatial
    // reads clearly as the wide preset. Measured L/R correlation change on the stereo_field
    // probe: -0.091 (1.16) -> -0.258 (1.40); 1.45 sits just past that. Pure M/S side-scale.
    stereo_width: 1.45,
    // Tiny lift keeps widened material from feeling smeared without pushing attacks forward.
    transient_punch: 0.03,
    // 24 Hz avoids low-image wobble while staying below audible bass weight.
    highpass_hz: 24.0,
    target_lufs: -13.1,
    ceiling_dbfs: -1.0,
    compressor_threshold_dbfs: -16.0,
    compressor_ratio: 1.8,
    compressor_attack_ms: 15.0,
    compressor_release_ms: 250.0,
    science_note: "Widest side image with a clean low-mid floor and transparent program \
         compression — width without pumping.",
    baseline_gain_push_db: 1.0,
};

const PRESET_OOMPH: PresetCalibration = PresetCalibration {
    // Sub/low lift + low-mid scoop. Private reference tuning (2026-05-26)
    // pushed low weight and reduced compression depth after Oomph measured too
    // mid-forward and too flattened against the external reference.
    sub_db: 0.0,
    low_shelf_db: 5.30,
    low_mid_db: -3.0,
    presence_db: -2.6,
    high_mid_db: 0.0,
    air_db: -2.05,
    sparkle_db: 0.0,
    warmth: 0.045,
    stereo_width: 0.84,
    // Moderate lift restores kick and bass impact after the deep low-mid scoop.
    transient_punch: 0.08,
    // 22 Hz keeps the lowest useful weight because Oomph is the sub-forward preset.
    highpass_hz: 22.0,
    target_lufs: -12.0,
    ceiling_dbfs: -0.9,
    compressor_threshold_dbfs: -15.5,
    compressor_ratio: 1.7,
    compressor_attack_ms: 25.0,
    compressor_release_ms: 280.0,
    science_note: "Strong sub lift with deep low-mid scoop; medium-rate compressor \
         keeps the weight controlled rather than muddy.",
    baseline_gain_push_db: 1.8,
};

const PRESET_WARMTH: PresetCalibration = PresetCalibration {
    // Conservative target line 257. Fuller body, softer top, soft glue.
    sub_db: 0.0,
    low_shelf_db: 1.52,
    low_mid_db: 1.21,
    presence_db: -1.8,
    high_mid_db: 0.0,
    air_db: -1.78,
    sparkle_db: 0.0,
    warmth: 0.13,
    stereo_width: 0.98,
    // Negative punch softens edges so the added body reads smooth rather than assertive.
    transient_punch: -0.05,
    // 24 Hz clears inaudible rumble while preserving the preset's warmth and body.
    highpass_hz: 24.0,
    target_lufs: -14.7,
    ceiling_dbfs: -1.2,
    compressor_threshold_dbfs: -19.0,
    compressor_ratio: 2.0,
    compressor_attack_ms: 20.0,
    compressor_release_ms: 280.0,
    science_note: "Softened presence/air with gentle saturation and soft glue \
         compression — smooth body, no edge.",
    baseline_gain_push_db: 1.0,
};

const PRESET_PUNCH: PresetCalibration = PresetCalibration {
    // Conservative target line 258. Faster attack/release, transient-forward.
    // Higher threshold + faster release = preserves more crest than Loud.
    sub_db: 0.0,
    low_shelf_db: 0.8,
    low_mid_db: -1.8,
    presence_db: 2.32,
    high_mid_db: 0.0,
    air_db: 0.8,
    sparkle_db: 0.0,
    warmth: 0.035,
    stereo_width: 1.04,
    // Largest lift because Punch's job is impact and forwardness, not density.
    transient_punch: 0.19,
    // 28 Hz tightens lows above the sub floor so punch reads controlled rather than bloated.
    highpass_hz: 28.0,
    target_lufs: -11.62,
    ceiling_dbfs: -0.8,
    compressor_threshold_dbfs: -20.0,
    compressor_ratio: 2.8,
    compressor_attack_ms: 10.0,
    compressor_release_ms: 100.0,
    science_note: "Tight lows, presence bite, fast attack/release keep impact and \
         forwardness without dragging into Loud territory.",
    baseline_gain_push_db: 1.6,
};

const PRESET_LOUD: PresetCalibration = PresetCalibration {
    // Conservative target line 259. Strongest density/limiting.
    // Lowest threshold, highest ratio, controlled time constants for density.
    sub_db: 0.0,
    low_shelf_db: 0.4,
    low_mid_db: -1.6,
    presence_db: 1.8,
    high_mid_db: 0.0,
    air_db: 1.2,
    sparkle_db: 0.0,
    warmth: 0.055,
    stereo_width: 1.03,
    // Strong lift preserves attack after dense compression without outrunning Punch.
    transient_punch: 0.12,
    // 30 Hz buys limiter headroom for the loudest preset where deep subs are least useful.
    highpass_hz: 30.0,
    target_lufs: -9.04,
    ceiling_dbfs: -0.8,
    compressor_threshold_dbfs: -23.0,
    compressor_ratio: 4.09,
    compressor_attack_ms: 15.0,
    compressor_release_ms: 180.0,
    science_note: "Strongest density and limiting; assertive but not smashed — \
         enough movement remains to read as a master, not a preview.",
    baseline_gain_push_db: 2.5,
};

const PRESET_CUSTOM_NEUTRAL: PresetCalibration = PresetCalibration {
    // No source. Neutral starting slate — user drives every parameter.
    // Compressor mirrors Universal's identity so the macro still does
    // something useful when the user dials it up, but default density
    // for Custom is 0 (see `from_settings`) so a fresh-Custom session
    // is an identity chain.
    sub_db: 0.0,
    low_shelf_db: 0.0,
    low_mid_db: 0.0,
    presence_db: 0.0,
    high_mid_db: 0.0,
    air_db: 0.0,
    sparkle_db: 0.0,
    warmth: 0.0,
    stereo_width: 1.0,
    // Zero keeps transient behavior user-driven for neutral Custom sessions.
    transient_punch: 0.0,
    // Zero keeps Custom an identity chain until the user chooses subsonic filtering.
    highpass_hz: 0.0,
    target_lufs: -14.0,
    ceiling_dbfs: -1.0,
    compressor_threshold_dbfs: -16.0,
    compressor_ratio: 1.8,
    compressor_attack_ms: 15.0,
    compressor_release_ms: 200.0,
    science_note: "Neutral starting slate — user drives the chain.",
    baseline_gain_push_db: 1.5,
};

pub fn preset_calibration(preset: &Preset) -> PresetCalibration {
    match preset {
        Preset::Universal => PRESET_UNIVERSAL,
        Preset::Clarity => PRESET_CLARITY,
        Preset::Tape => PRESET_TAPE,
        Preset::Spatial => PRESET_SPATIAL,
        Preset::Oomph => PRESET_OOMPH,
        Preset::Warmth => PRESET_WARMTH,
        Preset::Punch => PRESET_PUNCH,
        Preset::Loud => PRESET_LOUD,
        Preset::Custom { .. } => PRESET_CUSTOM_NEUTRAL,
    }
}

/// Where Smart Match's corrective filter runs. `Idle` means the decision
/// changes nothing. Displays read this so that a borrowed Warmth or
/// Presence/Air slot is never shown as the user's own control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SmartMatchSlot {
    #[default]
    Idle,
    /// In the Warmth shelf's slot (the user's Warmth was idle).
    Warmth,
    /// In the Presence/Air shelf's slot (Warmth in use, Air idle).
    PresenceAir,
    /// In its own stage (both Advanced shelves in use).
    OwnStage,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChainCoeffs {
    /// Per-preset LR4 subsonic high-pass. One Butterworth stage is stored
    /// here and run through two state stages for a 24 dB/oct slope.
    pub sub_highpass: BiquadCoeffs,
    /// 80 Hz peaking band. Drag-only on Visual EQ.
    pub sub: BiquadCoeffs,
    pub low: BiquadCoeffs,
    /// Phase A2: low-mid peaking @ 400 Hz, Q=0.9. Heavy presets cut this
    /// band to clean up the mud zone (250–800 Hz). Identity biquad when
    /// preset baseline + user offset = 0 dB, so the chain stays
    /// byte-equivalent to the pre-A2 output for any neutral configuration.
    pub low_mid: BiquadCoeffs,
    pub mid: BiquadCoeffs,
    /// 3.5 kHz peaking band. Drag-only on Visual EQ.
    pub high_mid: BiquadCoeffs,
    pub high: BiquadCoeffs,
    /// 12 kHz high-shelf band. Drag-only on Visual EQ.
    pub sparkle: BiquadCoeffs,
    /// Phase 12.2 — surgical low-mid warmth shelf, additive on top of the
    /// preset and the main Low band. Low-shelf @ 300 Hz, slope 0.7. Slider
    /// 0..1 in `AdvancedSettings::warmth` maps to 0..+4 dB; clamped on read.
    pub warmth: BiquadCoeffs,
    /// Phase 12.2 — surgical air shelf, additive on top of the preset and
    /// the main High band. High-shelf @ 10 kHz, slope 0.7. Slider 0..1 in
    /// `AdvancedSettings::presence_air` maps to 0..+4 dB; clamped on read.
    pub presence_air: BiquadCoeffs,
    /// Smart Match's corrective bass filter (peaking at
    /// `smart_match::BASS_FILTER_HZ`) when it needs a stage of its own.
    /// Usually it runs in the idle `warmth` or `presence_air` slot instead and
    /// this stays identity. Skipped unless `smart_match_active`.
    pub smart_match_bass: BiquadCoeffs,
    /// True only while Smart Match's own corrective stage is in use (a match
    /// is changing something AND both Advanced shelf slots are taken). False
    /// keeps the stage out of the per-sample path entirely, so an idle chain
    /// costs and sounds exactly as before (contract rules 8 and 9).
    pub smart_match_active: bool,
    /// Where the corrective filter runs, and whether Smart Match changes
    /// anything at all (`Idle` when it does not).
    pub smart_match_slot: SmartMatchSlot,
    /// Phase A5 — preset transient shaper amount. Positive values lift
    /// attacks; negative values soften them. Custom defaults to 0.0.
    pub transient_amount: f32,
    pub transient_fast_attack_alpha: f32,
    pub transient_fast_release_alpha: f32,
    pub transient_slow_attack_alpha: f32,
    pub transient_slow_release_alpha: f32,
    pub input_gain_lin: f32,
    pub saturation_amount: f32,
    pub ceiling_lin: f32,
    /// Phase 12.1 — user-controllable output trim, applied AFTER the limiter
    /// and the volume-match scalar. 1.0 = no change. Boosting above 1.0 can
    /// reintroduce peaks above the ceiling (intentional — user choice; the
    /// export check will flag it).
    pub user_output_gain_lin: f32,
    /// Post-chain output gain used to align mastered playback loudness with
    /// the unprocessed source. 1.0 = no adjustment (Volume Match off).
    /// When on, set to the inverse of the input gain stage so the master
    /// comes back down to roughly the source's level for fair A/B. Approximate
    /// — doesn't account for EQ/saturation contributions, but close enough
    /// for tone judgment. Tooltip in the UI is honest about this.
    pub volume_match_gain_lin: f32,
    /// Live-preview export landing gain. Offline export applies a final LUFS
    /// landing trim after rendering (downward, or upward when ceiling headroom
    /// allows — B6 retired refuse-upward); Mastered playback receives the
    /// same gain from the audio thread so audition level matches export level.
    /// Defaults to 1.0 in render/export paths.
    pub export_landing_gain_lin: f32,
    /// Auto gain staging: the limiter drive, a gain immediately before the
    /// limiter (plan contract rule 3). 1.0 when idle.
    pub limiter_drive_lin: f32,
    /// True only while a resolved limiter drive is not exactly 0 dB. False
    /// keeps the drive stage out of the per-sample path, so an idle or switched
    /// off chain costs and sounds exactly as before (contract rule 7).
    pub limiter_drive_active: bool,
    /// Phase 12.2 — stereo width via M/S processing. Scales the side
    /// component between EQ and saturation; 0 = mono (collapse side to zero),
    /// 1 = neutral (no-op), > 1 widens. Only consulted when the chain is
    /// running on a stereo frame. Clamped to [0.0, 2.0] in `from_settings`
    /// so an out-of-range user value can't flip phase or destabilize gain.
    pub width_side_scale: f32,
    // ----- Phase 12.2: multiband compressor coefficients -----
    /// Whether the compressor is active. `false` triggers the identity early-
    /// return in `process_frame_inplace` — byte-equivalent to the pre-slice
    /// chain output. `true` when ANY of: macro density > 1e-4, any per-band
    /// override is `Some(_)`, or link_stereo is `Some(false)`.
    pub compression_active: bool,
    pub comp_low_lp: BiquadCoeffs,
    pub comp_mid_hp: BiquadCoeffs,
    pub comp_mid_lp: BiquadCoeffs,
    pub comp_high_hp: BiquadCoeffs,
    pub comp_low_threshold_db: f32,
    pub comp_low_ratio: f32,
    pub comp_low_attack_alpha: f32,
    pub comp_low_release_alpha: f32,
    pub comp_low_makeup_db: f32,
    pub comp_low_makeup_lin: f32,
    pub comp_mid_threshold_db: f32,
    pub comp_mid_ratio: f32,
    pub comp_mid_attack_alpha: f32,
    pub comp_mid_release_alpha: f32,
    pub comp_mid_makeup_db: f32,
    pub comp_mid_makeup_lin: f32,
    pub comp_high_threshold_db: f32,
    pub comp_high_ratio: f32,
    pub comp_high_attack_alpha: f32,
    pub comp_high_release_alpha: f32,
    pub comp_high_makeup_db: f32,
    pub comp_high_makeup_lin: f32,
    /// Soft-knee width in dB (fixed at 6 dB per the design — not user-tunable
    /// in v1). Stored on the coeffs so the gain-stage code reads one source
    /// of truth.
    pub comp_knee_db: f32,
    /// Linked-stereo behavior. `true` = max(|L|,|R|) drives a shared
    /// envelope; `false` = independent per-channel envelopes per band.
    pub comp_link_stereo: bool,
    /// Per band (low, mid, high): below this envelope the band provably
    /// applies no gain reduction, so the per-sample logarithm can be skipped
    /// (speed hunt 2026-12-08). Each entry carries the bits of the
    /// `threshold - knee / 2` it was derived from and is used only while that
    /// still matches; see `compressor_quiet_envelope`.
    pub comp_quiet_env: [(u32, f32); 3],
    /// `(saturation_amount bits, tanh(drive).max(1e-3))`: the saturation
    /// divisor, evaluated once per coefficient set instead of once per frame,
    /// with the same expression. Used only while the amount still matches.
    pub saturation_denom_cache: (u32, f32),
}

/// The envelope below which `apply_multiband_compressor` provably computes
/// zero gain reduction for a band whose `threshold_db - knee_db * 0.5` is
/// `floor_db`: any envelope `env` with `1e-7 < env < quiet` gives
/// `20 * env.log10() < floor_db` in f32, which is the "below the knee" branch.
///
/// `quiet` sits 0.0087 dB (a factor of 1 - 1e-3) under the exact crossing,
/// several hundred times the largest error of the f32 evaluation (log10
/// within a few ulps of a value no larger than 7 in magnitude, times 20,
/// rounded: under 3e-5 dB). Envelopes at or above `quiet` take the original
/// path, so a band near its knee is computed exactly as before. The test
/// `compressor_quiet_envelope_is_below_the_knee_for_every_f32` checks every
/// f32 envelope in the margin for a range of floors.
fn compressor_quiet_envelope(floor_db: f32) -> (u32, f32) {
    let crossing = 10_f64.powf(f64::from(floor_db) / 20.0);
    let quiet = (crossing * (1.0 - 1.0e-3)) as f32;
    let quiet = if quiet.is_finite() && quiet > 0.0 {
        quiet
    } else {
        0.0
    };
    (floor_db.to_bits(), quiet)
}

/// `tanh(drive).max(1e-3)` for `saturation_amount`, as `dynamics_frame`
/// computes it, keyed by the amount's bits.
fn saturation_denom(saturation_amount: f32) -> (u32, f32) {
    let drive = 1.0 + saturation_amount * 2.0;
    (saturation_amount.to_bits(), drive.tanh().max(1.0e-3))
}

/// Clamp `value` into `[lo, hi]`, falling back to `default` when `value` is not
/// finite (NaN/Inf). For any finite input this is identical to
/// `value.clamp(lo, hi)`, so it changes no rendered audio — it only stops a NaN
/// setting (which `f32::clamp` passes straight through) from poisoning the gain
/// math and turning every output sample into NaN.
#[inline]
fn clamp_finite_or(value: f32, default: f32, lo: f32, hi: f32) -> f32 {
    if value.is_finite() {
        value.clamp(lo, hi)
    } else {
        default.clamp(lo, hi)
    }
}

// ---------------------------------------------------------------------------
// U13 — manual compressor override bounds.
//
// These mirror the CURRENT UI ranges in `AdvancedPanel.tsx` exactly:
//   Threshold -60..0 dB · Ratio 1..20 · Attack 0.5..200 ms · Release 5..2000 ms
//
// `finite_or` already neutralizes NaN/Inf, but an enormous FINITE value is a
// valid f32 and reached the coefficients untouched — a hand-edited or
// sync-corrupted `.ams.json` carrying a 1e12 ratio produced non-finite audio
// from the first sample (pinned by `tests/project_hostile.rs`).
//
// These bound ONLY the manual-override branch. The preset branch is deliberately
// left alone so preset calibration cannot be altered by a clamp — and
// `preset_compressor_values_sit_inside_the_manual_override_bounds` proves every
// factory preset already sits inside these ranges anyway, so a manual session
// that falls back to a preset value is unaffected too.
//
// Compatibility: preserved in file, clamped at execution. Loading does not
// rewrite the stored value and does not reject the file.
const MANUAL_COMP_THRESHOLD_DB_MIN: f32 = -60.0;
const MANUAL_COMP_THRESHOLD_DB_MAX: f32 = 0.0;
const MANUAL_COMP_RATIO_MIN: f32 = 1.0;
const MANUAL_COMP_RATIO_MAX: f32 = 20.0;
const MANUAL_COMP_ATTACK_MS_MIN: f32 = 0.5;
const MANUAL_COMP_ATTACK_MS_MAX: f32 = 200.0;
const MANUAL_COMP_RELEASE_MS_MIN: f32 = 5.0;
const MANUAL_COMP_RELEASE_MS_MAX: f32 = 2000.0;

#[inline]
fn manual_threshold_db(value: Option<f32>, fallback: f32) -> f32 {
    clamp_finite_or(
        value.unwrap_or(fallback),
        fallback,
        MANUAL_COMP_THRESHOLD_DB_MIN,
        MANUAL_COMP_THRESHOLD_DB_MAX,
    )
}

#[inline]
fn manual_ratio(value: Option<f32>, fallback: f32) -> f32 {
    clamp_finite_or(
        value.unwrap_or(fallback),
        fallback,
        MANUAL_COMP_RATIO_MIN,
        MANUAL_COMP_RATIO_MAX,
    )
}

#[inline]
fn manual_attack_ms(value: Option<f32>, fallback: f32) -> f32 {
    clamp_finite_or(
        value.unwrap_or(fallback),
        fallback,
        MANUAL_COMP_ATTACK_MS_MIN,
        MANUAL_COMP_ATTACK_MS_MAX,
    )
}

#[inline]
fn manual_release_ms(value: Option<f32>, fallback: f32) -> f32 {
    clamp_finite_or(
        value.unwrap_or(fallback),
        fallback,
        MANUAL_COMP_RELEASE_MS_MIN,
        MANUAL_COMP_RELEASE_MS_MAX,
    )
}

/// One of the chain's seven EQ bands at `gain_db`, in chain order: 0 sub
/// peak, 1 low shelf, 2 low-mid peak, 3 mid peak, 4 high-mid peak, 5 high
/// shelf, 6 sparkle shelf (any index above 6). `bands` must already be
/// clamped. The single definition of each band's shape: `from_settings` and
/// Smart Match's realization both build bands here, so the solver models
/// exactly the filters the chain runs.
pub fn eq_band_coeffs(
    sr: f32,
    bands: &EqBandFrequencies,
    index: usize,
    gain_db: f32,
) -> BiquadCoeffs {
    match index {
        0 => BiquadCoeffs::peaking(sr, bands.sub_hz, 0.8, gain_db),
        1 => BiquadCoeffs::low_shelf(sr, bands.low_hz, gain_db, 0.7),
        2 => BiquadCoeffs::peaking(sr, bands.low_mid_hz, 0.9, gain_db),
        3 => BiquadCoeffs::peaking(sr, bands.mid_hz, 0.8, gain_db),
        4 => BiquadCoeffs::peaking(sr, bands.high_mid_hz, 0.9, gain_db),
        5 => BiquadCoeffs::high_shelf(sr, bands.high_hz, gain_db, 0.7),
        _ => BiquadCoeffs::high_shelf(sr, bands.sparkle_hz, gain_db, 0.7),
    }
}

#[inline]
fn finite_or(value: f32, default: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        default
    }
}

impl ChainCoeffs {
    pub fn from_settings(sample_rate: u32, settings: &MasteringSettings) -> Self {
        let sr = sample_rate as f32;
        let intensity = clamp_finite_or(settings.intensity, 0.5, 0.0, 1.0);

        // Per-PRODUCT.md, Intensity is a macro that "should change how hard the
        // preset works across multiple parameters" — not a volume knob. So each
        // preset gets a baseline EQ curve, saturation amount, and gain push,
        // and Intensity scales the whole preset character. At intensity = 0.5
        // (the default), the preset is at full character; below 0.5 it
        // softens toward neutral, above 0.5 it pushes harder.
        //
        //   preset_scale(intensity) = 0.4 + 1.2 * intensity
        //     intensity 0.0  -> 0.40 (preset audible but subtle)
        //     intensity 0.5  -> 1.00 (full preset character — the default)
        //     intensity 1.0  -> 1.60 (preset pushed past full)
        //
        // The user's manual Low/Mid/High EQ adds ON TOP of the preset
        // baseline, so dialing in a custom tweak doesn't erase the preset's
        // signature sound. Numbers below were tuned conservatively for a
        // first pass — Phase 12.1 listening on real material will calibrate.
        let preset_scale = 0.4 + 1.2 * intensity;

        // Phase B.1: per-preset baselines come from the PresetCalibration
        // table. EQ map:
        //   preset.sub_db        → 80 Hz peaking
        //   preset.low_shelf_db  → 200 Hz low-shelf
        //   preset.low_mid_db    → 400 Hz peaking
        //   preset.presence_db   → 1.5 kHz peaking (our "mid")
        //   preset.high_mid_db   → 3.5 kHz peaking
        //   preset.air_db        → 6 kHz high-shelf (our "high")
        //   preset.sparkle_db    → 12 kHz high-shelf
        // The user's eq_*_db controls add ON TOP of the scaled preset values.
        let preset = preset_calibration(&settings.preset);

        // ----- Tier-1 adaptive guardrails -----
        // When the source already has a quality, trim the matching PRESET move
        // toward neutral (never the user's manual eq_*_db offsets). `None` here
        // means inert: the closures below are the identity and the chain output
        // is byte-identical to the non-adaptive path, which is what keeps the
        // `preset_byte_identity` snapshots stable.
        // See docs/plans/2026-06-02-001-adaptive-dsp-tier1-guardrails.md.
        let effective_adaptive_strength = clamp_finite_or(
            settings
                .advanced
                .adaptive_strength
                .unwrap_or(crate::guardrails::ADAPTIVE_STRENGTH_DEFAULT),
            crate::guardrails::ADAPTIVE_STRENGTH_DEFAULT,
            0.0,
            1.0,
        );
        // Tier-2 Phase B: per-axis confidence gates each trim (reduce-only). `None`
        // (no DeepAnalysis: short clip / mobile / FE settings) => full => byte-identical.
        let source_confidence = settings.advanced.source_confidence.unwrap_or_default();
        let guardrails = settings
            .advanced
            .source_profile
            .as_ref()
            .filter(|_| effective_adaptive_strength > 0.0)
            .map(|p| {
                crate::guardrails::SourceGuardrails::compute_with_confidence(
                    p,
                    effective_adaptive_strength,
                    &source_confidence,
                )
            });
        let trim_bright = |db: f32| guardrails.as_ref().map_or(db, |g| g.trim_bright_db(db));
        let trim_low = |db: f32| guardrails.as_ref().map_or(db, |g| g.trim_low_db(db));

        let effective_sub_db = trim_low(preset.sub_db * preset_scale) + settings.eq_sub_db;
        let effective_low_db = trim_low(preset.low_shelf_db * preset_scale) + settings.eq_low_db;
        let effective_low_mid_db = preset.low_mid_db * preset_scale + settings.eq_low_mid_db;
        let effective_mid_db = preset.presence_db * preset_scale + settings.eq_mid_db;
        let effective_high_mid_db =
            trim_bright(preset.high_mid_db * preset_scale) + settings.eq_high_mid_db;
        let effective_high_db = trim_bright(preset.air_db * preset_scale) + settings.eq_high_db;
        let effective_sparkle_db =
            trim_bright(preset.sparkle_db * preset_scale) + settings.eq_sparkle_db;

        // Intentionally a cascaded 2-biquad Butterworth (4-pole / 24 dB per
        // octave), even though standalone HPF does not need LR4 sum-flat
        // crossover behavior. The goal here is mastering-grade subsonic
        // cleanup: firm rumble removal below the cutoff while leaving the
        // audible low band essentially intact.
        let sub_highpass = if preset.highpass_hz > 0.0 {
            BiquadCoeffs::butter_hp(sr, preset.highpass_hz.clamp(20.0, 40.0), BUTTERWORTH_Q)
        } else {
            BiquadCoeffs::identity()
        };
        // Band frequencies come from settings (2026-08-18); the defaults are the
        // constants that lived here before (80/200/400/1500/3500/6000/12000),
        // so untouched settings produce identical coefficients. Clamped here
        // so the engine — not the UI — owns the guarantee that bands cannot
        // cross or leave their range. Q / shelf slope stay fixed.
        let bands = settings.eq_bands.clamped();

        // Phase 12.2 — Advanced warmth (low-shelf @ 300 Hz). Slider value clamped
        // into [0, 1] then scaled to a 0..+4 dB lift. When the slider is None or
        // zero, `BiquadCoeffs::low_shelf` returns identity via its built-in
        // early-return at `gain_db < 1e-4`.
        let warmth_db =
            clamp_finite_or(settings.advanced.warmth.unwrap_or(0.0), 0.0, 0.0, 1.0) * 4.0;
        let mut warmth = BiquadCoeffs::low_shelf(sr, 300.0, warmth_db, 0.7);

        // Phase 12.2 — Advanced presence/air (high-shelf @ 10 kHz). Same clamp +
        // scale pattern as warmth. Sits above the main High band (6 kHz) so the
        // two controls shape distinct perceptual regions.
        let presence_air_db =
            clamp_finite_or(settings.advanced.presence_air.unwrap_or(0.0), 0.0, 0.0, 1.0) * 4.0;
        let mut presence_air = BiquadCoeffs::high_shelf(sr, 10_000.0, presence_air_db, 0.7);

        // ----- Smart Match (Smart Match plan, contract rules 7–9) -----
        // The decision reads only the two songs' shares, the switch and the
        // amount (M14). When it changes nothing, the seven gains below are the
        // untouched effective values and the corrective filter is skipped, so
        // the chain is bit-identical to a build without Smart Match (rule 9).
        let mut band_gains_db = [
            effective_sub_db,
            effective_low_db,
            effective_low_mid_db,
            effective_mid_db,
            effective_high_mid_db,
            effective_high_db,
            effective_sparkle_db,
        ];
        let smart_match = crate::smart_match::decide_for_settings(settings);
        let mut smart_match_bass = BiquadCoeffs::identity();
        let mut smart_match_slot = SmartMatchSlot::Idle;
        if smart_match.changes_anything() {
            let realization = crate::smart_match::realize(
                sample_rate,
                &bands,
                &band_gains_db,
                &[sub_highpass, sub_highpass, warmth, presence_air],
                &smart_match.correction_db,
            );
            for (gain, delta) in band_gains_db.iter_mut().zip(realization.band_deltas_db) {
                *gain += delta;
            }
            let corrective = BiquadCoeffs::peaking(
                sr,
                crate::smart_match::BASS_FILTER_HZ,
                crate::smart_match::BASS_FILTER_Q,
                realization.bass_filter_db,
            );
            // The corrective filter runs in whichever Advanced shelf slot is
            // idle (an identity biquad the chain processes anyway), so the
            // usual case adds no per-sample work. Only when the user has both
            // the Warmth and the Presence/Air sliders in use does it need its
            // own stage. The cascade, and so the response, is the same either
            // way: the solver already modelled those slots as identity.
            if warmth == BiquadCoeffs::identity() {
                warmth = corrective;
                smart_match_slot = SmartMatchSlot::Warmth;
            } else if presence_air == BiquadCoeffs::identity() {
                presence_air = corrective;
                smart_match_slot = SmartMatchSlot::PresenceAir;
            } else {
                smart_match_bass = corrective;
                smart_match_slot = SmartMatchSlot::OwnStage;
            }
        }
        let smart_match_active = smart_match_bass != BiquadCoeffs::identity();
        let sub = eq_band_coeffs(sr, &bands, 0, band_gains_db[0]);
        let low = eq_band_coeffs(sr, &bands, 1, band_gains_db[1]);
        let low_mid = eq_band_coeffs(sr, &bands, 2, band_gains_db[2]);
        let mid = eq_band_coeffs(sr, &bands, 3, band_gains_db[3]);
        let high_mid = eq_band_coeffs(sr, &bands, 4, band_gains_db[4]);
        let high = eq_band_coeffs(sr, &bands, 5, band_gains_db[5]);
        let sparkle = eq_band_coeffs(sr, &bands, 6, band_gains_db[6]);

        // Compatibility shims for the rest of from_settings, which expects
        // legacy names. preset_gain_db / preset_sat / preset_width map to
        // PresetCalibration fields directly.
        let preset_gain_db = preset.baseline_gain_push_db;
        let preset_sat = preset.warmth;
        let preset_width = preset.stereo_width;
        let transient_amount = (preset.transient_punch * preset_scale).clamp(-0.25, 0.25);
        let transient_fast_attack_alpha = alpha_from_time_ms(sr, 1.0);
        let transient_fast_release_alpha = alpha_from_time_ms(sr, 35.0);
        let transient_slow_attack_alpha = alpha_from_time_ms(sr, 15.0);
        let transient_slow_release_alpha = alpha_from_time_ms(sr, 140.0);

        // Input gain = scaled preset gain push + user input gain. User input
        // gain is the standard mastering "back off the source" knob — useful
        // when an already-mastered track would otherwise clip after the
        // preset's baseline gain push lands on top of it.
        let user_input_gain_db = clamp_finite_or(settings.input_gain_db, 0.0, -24.0, 24.0);
        let input_gain_db = preset_gain_db * preset_scale + user_input_gain_db;
        // Auto gain staging: level in adds to the Style push and the user's
        // input gain, and the limiter drive sits just before the limiter.
        // Inert (switch off, no target, Album, nothing resolved) adds nothing,
        // not even a +0.0, so the coefficients stay bit-identical.
        let gain_staging = settings.active_gain_staging();
        let input_gain_db = match gain_staging {
            Some(g) if g.level_in_db != 0.0 => {
                input_gain_db
                    + g.level_in_db.clamp(
                        -crate::types::GAIN_STAGING_RANGE_DB,
                        crate::types::GAIN_STAGING_RANGE_DB,
                    )
            }
            _ => input_gain_db,
        };
        let input_gain_lin = 10.0_f32.powf(input_gain_db / 20.0);
        let (limiter_drive_lin, limiter_drive_active) = match gain_staging {
            Some(g) if g.limiter_drive_db != 0.0 => {
                let drive_db = g.limiter_drive_db.clamp(
                    -crate::types::GAIN_STAGING_RANGE_DB,
                    crate::types::GAIN_STAGING_RANGE_DB,
                );
                (10.0_f32.powf(drive_db / 20.0), true)
            }
            _ => (1.0, false),
        };

        let saturation_amount = preset_sat * preset_scale;

        // Phase A3 — effective ceiling: delivery profile shadows the user's
        // explicit advanced.ceiling_dbtp when the profile is non-Custom.
        let ceiling_db = clamp_finite_or(settings.effective_ceiling_dbtp(), -1.0, -6.0, 0.0);
        let ceiling_lin = 10.0_f32.powf(ceiling_db / 20.0);

        // Post-limiter user-trim. Clamped to the same ±24 dB range as input
        // gain for symmetric extremes; default 0 dB.
        let user_output_gain_db = clamp_finite_or(settings.output_gain_db, 0.0, -24.0, 24.0);
        let user_output_gain_lin = 10.0_f32.powf(user_output_gain_db / 20.0);

        // Volume Match attenuation is computed AFTER the compressor block
        // below. We bind `volume_match_gain_lin` from a closure here so the
        // ChainCoeffs initializer at the bottom can use it without
        // forward-referencing.
        //
        // The previous formulation tried `attenuation = source_lufs -
        // preset.target_lufs`, but preset `target_lufs` is intent only;
        // DeliveryProfile owns actual LUFS landing. Measured
        // chain output sat up to ~4 dB above target on heavy presets
        // (Tape -9.5 vs target -13.8; Loud -7.3 vs target -10.4), which
        // left VM noticeably under-compensated and reading as "doesn't
        // really work" during listening passes.
        //
        // The new approach estimates the chain's loudness push above the
        // source from the actual deterministic gain stages — input gain,
        // average compressor makeup, a small saturation correction, and
        // the user's output trim — and attenuates by that estimate.
        // For normal settings the estimate is independent of source LUFS:
        // if estimated_push ≈ actual push, (mastered − estimated_push) ≈
        // source regardless of source level. Empirically lands within
        // ~1 dB of true source loudness across all eight presets (vs the
        // old `source_lufs - target_lufs` approach's 0.5–4.3 dB error).
        //
        // A LATER REFINEMENT (the VM cap) DOES consult
        // source_lufs_integrated — see the comment block immediately
        // before the volume_match_gain_lin computation below. The cap
        // bounds the estimate by what the limiter could plausibly let
        // through, which requires knowing the source LUFS. Without
        // source_lufs_integrated the cap can't fire and the raw
        // estimate is used unbounded. Dan reported the un-capped
        // estimate over-attenuating by 11 dB on aggressive settings
        // (Tape Intensity 100% + +13 dB input gain); the cap fixes
        // that. Most everyday settings stay below the cap threshold
        // and behave identically to the source-LUFS-independent
        // formulation.

        // Width: None means "neutral" (1.0 = leave the stereo image alone).
        // Clamp to [0, 2] so a stray slider value can't invert phase or push
        // the side past 2× — typical mastering plugins cap M/S widening here.
        // Tier-1 guardrail pulls the preset's width baseline toward neutral on
        // already-wide / low-correlation sources. Only the preset fallback is
        // guarded; an explicit user `advanced.width` is left exactly as set.
        let guarded_preset_width = guardrails
            .as_ref()
            .map_or(preset_width, |g| g.trim_width(preset_width));
        let width_side_scale = clamp_finite_or(
            settings.advanced.width.unwrap_or(guarded_preset_width),
            guarded_preset_width,
            0.0,
            2.0,
        );

        // ----- Phase A4: preset-driven multiband compressor -----
        //
        // The user's `compression_density` macro is preset-relative:
        //
        //   density 0.0  → bypass (effective threshold = 0 dBFS, ratio = 1)
        //   density 0.5  → preset baseline at full character (the default
        //                   for non-Custom presets when the user hasn't
        //                   touched the macro)
        //   density 1.0  → preset baseline pushed an extra ~3 dB harder
        //                   and +0.5 ratio (still bounded by the preset's
        //                   intent — not a slam-everything mode)
        //
        // Custom defaults to density 0.0 so a fresh Custom session is an
        // identity chain. All other presets default to density 0.5 so
        // their compressor identity audibly engages without any user
        // fiddling — that's the whole point of P1.
        //
        // In Manual mode, per-band overrides on
        // `MasteringSettings.advanced.compression_*` take precedence and
        // replace the per-preset value for that band/parameter. In Preset
        // mode they are ignored so stale manual values cannot secretly drive
        // the chain. Off bypasses the creative compressor entirely.
        let compression_mode = settings.advanced.compression_mode;
        let compression_off = matches!(compression_mode, CompressionMode::Off);
        let manual_compression = matches!(compression_mode, CompressionMode::Manual);
        let default_density_for_preset = if matches!(settings.preset, Preset::Custom { .. }) {
            0.0
        } else {
            0.5
        };
        let density = if compression_off {
            0.0
        } else {
            let base = clamp_finite_or(
                settings
                    .advanced
                    .compression_density
                    .unwrap_or(default_density_for_preset),
                default_density_for_preset,
                0.0,
                1.0,
            );
            // Tier-1 guardrail softens compression on already-dense sources, but
            // only in Preset mode — Manual per-band values are explicit user
            // overrides and must not be second-guessed.
            if manual_compression {
                base
            } else {
                guardrails.as_ref().map_or(base, |g| g.scale_density(base))
            }
        };

        let preset_engagement = (density * 2.0).min(1.0); // 0..1, full at density >= 0.5
        let overdrive = (density * 2.0 - 1.0).max(0.0); // 0 below 0.5, up to 1.0 at density=1
        const OVERDRIVE_THRESHOLD_DB: f32 = -3.0;
        const OVERDRIVE_RATIO: f32 = 0.5;

        let preset_threshold_db = preset.compressor_threshold_dbfs * preset_engagement
            + OVERDRIVE_THRESHOLD_DB * overdrive;
        let preset_ratio = (1.0
            + (preset.compressor_ratio - 1.0) * preset_engagement
            + OVERDRIVE_RATIO * overdrive)
            .max(1.0);

        let compression_shape = |density: f32| -> (f32, f32) {
            let density = clamp_finite_or(density, 0.0, 0.0, 1.0);
            let engagement = (density * 2.0).min(1.0);
            let overdrive = (density * 2.0 - 1.0).max(0.0);
            let threshold =
                preset.compressor_threshold_dbfs * engagement + OVERDRIVE_THRESHOLD_DB * overdrive;
            let ratio =
                (1.0 + (preset.compressor_ratio - 1.0) * engagement + OVERDRIVE_RATIO * overdrive)
                    .max(1.0);
            (threshold, ratio)
        };
        let adaptive_compression_guards = settings
            .advanced
            .compression_guards
            .as_ref()
            .filter(|_| matches!(compression_mode, CompressionMode::Preset))
            .filter(|_| crate::guardrails::is_adaptive_compression_enabled());
        let guarded_preset_shape =
            |guard: Option<&crate::guardrails::BandCompressionGuard>| -> (f32, f32) {
                let Some(guard) = guard else {
                    return (preset_threshold_db, preset_ratio);
                };
                let density_mult = clamp_finite_or(guard.density_mult, 1.0, 0.0, 1.0);
                let threshold_lift_db = finite_or(guard.threshold_lift_db, 0.0).max(0.0);
                let ratio_mult = finite_or(guard.ratio_mult, 1.0).max(0.0);
                let (threshold, ratio) = compression_shape(density * density_mult);
                (
                    (threshold + threshold_lift_db).min(0.0),
                    (ratio * ratio_mult).max(1.0),
                )
            };
        let (preset_low_threshold_db, preset_low_ratio) =
            guarded_preset_shape(adaptive_compression_guards.map(|g| &g.low));
        let (preset_mid_threshold_db, preset_mid_ratio) =
            guarded_preset_shape(adaptive_compression_guards.map(|g| &g.mid));
        let (preset_high_threshold_db, preset_high_ratio) =
            guarded_preset_shape(adaptive_compression_guards.map(|g| &g.high));

        let comp_low_threshold_db = if manual_compression {
            manual_threshold_db(
                settings.advanced.compression_low_threshold_db,
                preset_threshold_db,
            )
        } else {
            preset_low_threshold_db
        };
        let comp_mid_threshold_db = if manual_compression {
            manual_threshold_db(
                settings.advanced.compression_mid_threshold_db,
                preset_threshold_db,
            )
        } else {
            preset_mid_threshold_db
        };
        let comp_high_threshold_db = if manual_compression {
            manual_threshold_db(
                settings.advanced.compression_high_threshold_db,
                preset_threshold_db,
            )
        } else {
            preset_high_threshold_db
        };

        let comp_low_ratio = if manual_compression {
            manual_ratio(settings.advanced.compression_low_ratio, preset_ratio)
        } else {
            preset_low_ratio
        }
        .max(1.0);
        let comp_mid_ratio = if manual_compression {
            manual_ratio(settings.advanced.compression_mid_ratio, preset_ratio)
        } else {
            preset_mid_ratio
        }
        .max(1.0);
        let comp_high_ratio = if manual_compression {
            manual_ratio(settings.advanced.compression_high_ratio, preset_ratio)
        } else {
            preset_high_ratio
        }
        .max(1.0);

        let low_attack_ms = if manual_compression {
            manual_attack_ms(
                settings.advanced.compression_low_attack_ms,
                preset.compressor_attack_ms,
            )
        } else {
            preset.compressor_attack_ms
        }
        .max(0.1);
        let low_release_ms = if manual_compression {
            manual_release_ms(
                settings.advanced.compression_low_release_ms,
                preset.compressor_release_ms,
            )
        } else {
            preset.compressor_release_ms
        }
        .max(0.1);
        let mid_attack_ms = if manual_compression {
            manual_attack_ms(
                settings.advanced.compression_mid_attack_ms,
                preset.compressor_attack_ms,
            )
        } else {
            preset.compressor_attack_ms
        }
        .max(0.1);
        let mid_release_ms = if manual_compression {
            manual_release_ms(
                settings.advanced.compression_mid_release_ms,
                preset.compressor_release_ms,
            )
        } else {
            preset.compressor_release_ms
        }
        .max(0.1);
        let high_attack_ms = if manual_compression {
            manual_attack_ms(
                settings.advanced.compression_high_attack_ms,
                preset.compressor_attack_ms,
            )
        } else {
            preset.compressor_attack_ms
        }
        .max(0.1);
        let high_release_ms = if manual_compression {
            manual_release_ms(
                settings.advanced.compression_high_release_ms,
                preset.compressor_release_ms,
            )
        } else {
            preset.compressor_release_ms
        }
        .max(0.1);

        let comp_low_attack_alpha = alpha_from_time_ms(sr, low_attack_ms);
        let comp_low_release_alpha = alpha_from_time_ms(sr, low_release_ms);
        let comp_mid_attack_alpha = alpha_from_time_ms(sr, mid_attack_ms);
        let comp_mid_release_alpha = alpha_from_time_ms(sr, mid_release_ms);
        let comp_high_attack_alpha = alpha_from_time_ms(sr, high_attack_ms);
        let comp_high_release_alpha = alpha_from_time_ms(sr, high_release_ms);

        // Auto makeup: half-compensation of the threshold drop scaled by
        // (1 - 1/ratio). Splitting the compensation in half (the `/ 2.0`)
        // keeps the chain conservative — full compensation would push the
        // limiter harder on every density tweak.
        let makeup_db = |threshold_db: f32, ratio: f32| -> f32 {
            let threshold_drop_db = (-threshold_db).max(0.0);
            threshold_drop_db * (1.0 - 1.0 / ratio) / 2.0
        };
        let comp_low_makeup_db = makeup_db(comp_low_threshold_db, comp_low_ratio);
        let comp_mid_makeup_db = makeup_db(comp_mid_threshold_db, comp_mid_ratio);
        let comp_high_makeup_db = makeup_db(comp_high_threshold_db, comp_high_ratio);
        let comp_low_makeup_lin = 10.0_f32.powf(comp_low_makeup_db / 20.0);
        let comp_mid_makeup_lin = 10.0_f32.powf(comp_mid_makeup_db / 20.0);
        let comp_high_makeup_lin = 10.0_f32.powf(comp_high_makeup_db / 20.0);

        // Volume Match: estimate the chain's loudness push above the
        // source from deterministic gain stages, then attenuate by it.
        //
        //   raw_push_db ≈ input_gain
        //               + average compressor band makeup
        //               + small saturation correction (~5 × drive)
        //               + user output trim
        //
        // EQ tilt is signal-dependent (pink-noise-shaped material vs a
        // dense vocal-forward mix lands differently), so it's not in the
        // estimate. For normal settings the remaining error sits within
        // ~1 dB of true source loudness — comfortably under the
        // perceptual threshold for fair tone comparison.
        //
        // The raw estimate breaks down on extreme settings (e.g. +13 dB
        // input + +12 dB EQ + Tape Intensity 100%): the chain wants to
        // push ~20 dB, but the limiter caps actual chain LUFS at
        // roughly (ceiling - typical_crest), so real push is much less.
        // Pre-fix, VM would apply the over-estimated 20 dB attenuation
        // and drop playback 10+ dB below source (Dan: -24.9 LUFS vs
        // -13.4 source on aggressive Tape settings).
        //
        // Fix: cap the effective push at what the limiter could possibly
        // let through. (ceiling - typical_crest) is the LUFS ceiling of
        // the chain output; (chain_ceiling - source_lufs) is the maximum
        // real push. Uses 6 dB as a conservative crest-factor estimate
        // (real mastered material lands 6-12 dB peak-to-LUFS; 6 picks
        // the dense-rock end so the cap is wide enough not to fight
        // legitimate pushes).
        let volume_match_gain_lin = if settings.volume_match {
            let avg_makeup_db =
                (comp_low_makeup_db + comp_mid_makeup_db + comp_high_makeup_db) / 3.0;
            let saturation_correction_db = 5.0 * saturation_amount.max(0.0);
            let raw_push_db =
                input_gain_db + avg_makeup_db + saturation_correction_db + user_output_gain_db;
            const TYPICAL_CREST_DB: f32 = 6.0;
            let effective_push_db = if let Some(source_lufs) =
                settings.source_lufs_integrated.filter(|v| v.is_finite())
            {
                let max_real_push_db = (ceiling_db - TYPICAL_CREST_DB - source_lufs).max(0.0);
                raw_push_db.min(max_real_push_db)
            } else {
                // No source LUFS available — fall back to raw estimate.
                // Hits when the playback driver hasn't injected the
                // current track's analysis yet (rare; the chain rebuilds
                // a moment later once analysis lands).
                raw_push_db
            };
            let attenuation_db = clamp_finite_or(-effective_push_db, 0.0, -24.0, 0.0);
            10.0_f32.powf(attenuation_db / 20.0)
        } else {
            1.0
        };

        let comp_low_lp = BiquadCoeffs::butter_lp(sr, LR4_CROSSOVER_LOW_HZ, BUTTERWORTH_Q);
        let comp_mid_hp = BiquadCoeffs::butter_hp(sr, LR4_CROSSOVER_LOW_HZ, BUTTERWORTH_Q);
        let comp_mid_lp = BiquadCoeffs::butter_lp(sr, LR4_CROSSOVER_HIGH_HZ, BUTTERWORTH_Q);
        let comp_high_hp = BiquadCoeffs::butter_hp(sr, LR4_CROSSOVER_HIGH_HZ, BUTTERWORTH_Q);

        let comp_link_stereo = if manual_compression {
            settings.advanced.compression_link_stereo.unwrap_or(true)
        } else {
            true
        };

        // The chain skips the compressor stage entirely when no band is
        // doing anything: effective preset threshold is at the ceiling
        // (≈ 0 dBFS, i.e. density was scaled to bypass), no per-band
        // override is set, and link_stereo is at its default. This keeps
        // the "fresh Custom" identity property and the parity tests that
        // rely on it.
        let preset_compressor_inactive = preset_threshold_db > -1.0e-3;
        let comp_no_overrides = settings.advanced.compression_low_threshold_db.is_none()
            && settings.advanced.compression_low_ratio.is_none()
            && settings.advanced.compression_low_attack_ms.is_none()
            && settings.advanced.compression_low_release_ms.is_none()
            && settings.advanced.compression_mid_threshold_db.is_none()
            && settings.advanced.compression_mid_ratio.is_none()
            && settings.advanced.compression_mid_attack_ms.is_none()
            && settings.advanced.compression_mid_release_ms.is_none()
            && settings.advanced.compression_high_threshold_db.is_none()
            && settings.advanced.compression_high_ratio.is_none()
            && settings.advanced.compression_high_attack_ms.is_none()
            && settings.advanced.compression_high_release_ms.is_none();
        let comp_link_unset = !matches!(settings.advanced.compression_link_stereo, Some(false));
        let compression_active = match compression_mode {
            CompressionMode::Off => false,
            CompressionMode::Preset => !preset_compressor_inactive,
            CompressionMode::Manual => {
                !(preset_compressor_inactive && comp_no_overrides && comp_link_unset)
            }
        };

        let comp_knee_db = 6.0_f32;
        let half_knee = comp_knee_db * 0.5;
        let comp_quiet_env = [
            compressor_quiet_envelope(comp_low_threshold_db - half_knee),
            compressor_quiet_envelope(comp_mid_threshold_db - half_knee),
            compressor_quiet_envelope(comp_high_threshold_db - half_knee),
        ];
        let saturation_denom_cache = saturation_denom(saturation_amount);

        Self {
            sub_highpass,
            sub,
            low,
            low_mid,
            mid,
            high_mid,
            high,
            sparkle,
            warmth,
            presence_air,
            smart_match_bass,
            smart_match_active,
            smart_match_slot,
            transient_amount,
            transient_fast_attack_alpha,
            transient_fast_release_alpha,
            transient_slow_attack_alpha,
            transient_slow_release_alpha,
            input_gain_lin,
            saturation_amount,
            ceiling_lin,
            user_output_gain_lin,
            volume_match_gain_lin,
            export_landing_gain_lin: 1.0,
            limiter_drive_lin,
            limiter_drive_active,
            width_side_scale,
            compression_active,
            comp_low_lp,
            comp_mid_hp,
            comp_mid_lp,
            comp_high_hp,
            comp_low_threshold_db,
            comp_low_ratio,
            comp_low_attack_alpha,
            comp_low_release_alpha,
            comp_low_makeup_db,
            comp_low_makeup_lin,
            comp_mid_threshold_db,
            comp_mid_ratio,
            comp_mid_attack_alpha,
            comp_mid_release_alpha,
            comp_mid_makeup_db,
            comp_mid_makeup_lin,
            comp_high_threshold_db,
            comp_high_ratio,
            comp_high_attack_alpha,
            comp_high_release_alpha,
            comp_high_makeup_db,
            comp_high_makeup_lin,
            comp_knee_db,
            comp_link_stereo,
            comp_quiet_env,
            saturation_denom_cache,
        }
    }
}

/// While Smart Match's corrective filter is idle it is skipped, so its state
/// would otherwise hold whatever it last had. Zero it on every coefficient
/// install that leaves it idle: an identity biquad's state is always zero, so
/// a later activation starts exactly as if the filter had run as identity.
/// Allocation-free; part of the existing coefficient-update path.
fn clear_idle_smart_match_state(states: &mut [ChannelState], coeffs: &ChainCoeffs) {
    if !coeffs.smart_match_active {
        for state in states {
            state.eq.smart_match_bass = BiquadState::default();
        }
    }
}

/// Apply an in-place M/S width transform to a stereo frame. `frame` must be
/// at least length 2; channels beyond index 1 are untouched. `side_scale`
/// scales the L-R component (0 collapses to mono, 1 is a no-op, > 1 widens).
///
/// Energy budgeting: this is the textbook lossless M/S decode/encode pair, so
/// `side_scale = 1` is exactly identity, and other scales redistribute energy
/// between mid and side without introducing gain on the post-transform signal
/// when summed across both channels. The limiter downstream catches any peak
/// excursions that widening introduces on individual channels.
#[inline]
pub(crate) fn apply_width_stereo(frame: &mut [f32], side_scale: f32) {
    if frame.len() < 2 {
        return;
    }
    let l = frame[0];
    let r = frame[1];
    let mid = 0.5 * (l + r);
    let side = 0.5 * (l - r) * side_scale;
    frame[0] = mid + side;
    frame[1] = mid - side;
}

/// Per-channel filter and follower memory. The EQ part and the dynamics part
/// are separate so an offline render can hand each to its own thread.
#[derive(Debug, Clone, Default)]
pub struct ChannelState {
    eq: EqChannelState,
    dynamics: DynamicsChannelState,
}

impl ChannelState {
    /// Multiply every memory that is proportional to the signal level by
    /// `ratio`: the EQ and crossover filter states, and the compressor's and
    /// transient shaper's envelope followers (one-pole followers of `|x|`,
    /// so a level change scales them exactly). After an input gain change by
    /// `ratio` this is the memory the stages would hold had the new gain
    /// always applied. The transient shaper follows the compressor's output,
    /// which does not scale exactly; its gain reads only the ratio of its two
    /// followers, which this keeps.
    fn scale_level(&mut self, ratio: f32) {
        let k = f64::from(ratio);
        let eq = &mut self.eq;
        let split = &mut self.dynamics.comp_split;
        for state in [
            &mut eq.sub_hp1,
            &mut eq.sub_hp2,
            &mut eq.sub,
            &mut eq.low,
            &mut eq.low_mid,
            &mut eq.mid,
            &mut eq.high_mid,
            &mut eq.high,
            &mut eq.sparkle,
            &mut eq.warmth,
            &mut eq.presence_air,
            &mut eq.smart_match_bass,
            &mut split.low_lp1,
            &mut split.low_lp2,
            &mut split.mid_hp1,
            &mut split.mid_hp2,
            &mut split.mid_lp1,
            &mut split.mid_lp2,
            &mut split.high_hp1,
            &mut split.high_hp2,
        ] {
            state.z1 *= k;
            state.z2 *= k;
        }
        let dynamics = &mut self.dynamics;
        for follower in [
            &mut dynamics.comp_low_env,
            &mut dynamics.comp_mid_env,
            &mut dynamics.comp_high_env,
            &mut dynamics.transient_fast_env,
            &mut dynamics.transient_slow_env,
        ] {
            *follower *= ratio;
        }
    }
}

/// An inherited chain's level-proportional memory, moved to the new input
/// gain. The stages ahead of the limiter store audio (filter states, the
/// crossover's group delay, envelope followers); left at the prior level,
/// that audio reaches the output through the new post-limiter gains, which a
/// compensating edit has changed by the opposite amount. Allocation-free.
fn rescale_inherited_level(states: &mut [ChannelState], coeffs: &ChainCoeffs, prior: &ChainCoeffs) {
    let ratio = coeffs.input_gain_lin / prior.input_gain_lin;
    if ratio.is_finite() && ratio > 0.0 && (ratio - 1.0).abs() > 1.0e-6 {
        for state in states {
            state.scale_level(ratio);
        }
    }
}

/// Input-gain/EQ filter memory for one channel.
#[derive(Debug, Clone, Default)]
struct EqChannelState {
    sub_hp1: BiquadState,
    sub_hp2: BiquadState,
    sub: BiquadState,
    low: BiquadState,
    /// Phase A2: state for the 400 Hz peaking band.
    low_mid: BiquadState,
    mid: BiquadState,
    high_mid: BiquadState,
    high: BiquadState,
    sparkle: BiquadState,
    warmth: BiquadState,
    presence_air: BiquadState,
    /// Smart Match's own corrective stage (used only when both Advanced
    /// shelf slots are taken). Zeroed whenever the stage is idle, which is
    /// exactly the state an identity biquad keeps, so re-activation starts as
    /// if it had been running as identity all along.
    smart_match_bass: BiquadState,
}

/// Compressor and transient-shaper memory for one channel.
#[derive(Debug, Clone, Default)]
struct DynamicsChannelState {
    transient_fast_env: f32,
    transient_slow_env: f32,
    // Phase 12.2: multiband compressor — per-channel crossover network state.
    comp_split: LR4State,
    // Per-channel per-band envelope follower. Used directly when
    // `comp_link_stereo = false`; when linked, all channels' envelopes are
    // driven by the same max-of-channels detector input, but each channel
    // still keeps its own follower so the swap-on-toggle stays smooth.
    comp_low_env: f32,
    comp_mid_env: f32,
    comp_high_env: f32,
}

/// One stage's per-channel memory, borrowed either from the chain's own
/// `ChannelState`s (live playback: no allocation) or as separate references
/// (an offline render running stages on different threads).
trait StageStates<T> {
    fn count(&self) -> usize;
    fn at(&mut self, channel: usize) -> &mut T;
}

impl StageStates<EqChannelState> for [ChannelState] {
    fn count(&self) -> usize {
        self.len()
    }
    fn at(&mut self, channel: usize) -> &mut EqChannelState {
        &mut self[channel].eq
    }
}

impl StageStates<DynamicsChannelState> for [ChannelState] {
    fn count(&self) -> usize {
        self.len()
    }
    fn at(&mut self, channel: usize) -> &mut DynamicsChannelState {
        &mut self[channel].dynamics
    }
}

impl<T> StageStates<T> for [&mut T] {
    fn count(&self) -> usize {
        self.len()
    }
    fn at(&mut self, channel: usize) -> &mut T {
        &mut *self[channel]
    }
}

// ============================================================================
// Limiter — linked stereo, FIR intersample detection, lookahead gain ramps.
// The 48-tap Hann-windowed sinc reconstructs four phases per input sample.
// This is the same filter family used by ebur128's independent output meter;
// unlike four-point polynomial interpolation it captures near-Nyquist peaks.
// ============================================================================
const TRUE_PEAK_TAPS: usize = 12;

fn true_peak_filter() -> &'static [[f32; TRUE_PEAK_TAPS]; 4] {
    static FILTER: std::sync::OnceLock<[[f32; TRUE_PEAK_TAPS]; 4]> = std::sync::OnceLock::new();
    FILTER.get_or_init(|| {
        std::array::from_fn(|phase| {
            std::array::from_fn(|tap| {
                let j = (tap * 4 + phase) as f64;
                let window = 0.5 * (1.0 - (std::f64::consts::TAU * j / 48.0).cos());
                let x = std::f64::consts::PI * (j - 24.0) / 4.0;
                (window * if x.abs() < 1e-9 { 1.0 } else { x.sin() / x }) as f32
            })
        })
    })
}
#[derive(Debug, Clone)]
pub struct Limiter {
    channels: usize,
    ceiling_lin: f32,
    lookahead_frames: usize,
    release_coef: f32,
    /// Ring buffer of interleaved samples sized `lookahead_frames * channels`.
    buffer: Vec<f32>,
    required_gains: Vec<f32>,
    /// Number of non-unity constraints in the ring; avoids scanning clean audio.
    limited_frames: usize,
    /// Index of the next frame to overwrite (also the oldest frame in the buffer).
    head_frame: usize,
    /// How many frames have been written so far (capped at `lookahead_frames`).
    filled_frames: usize,
    /// Current linear gain reduction (1.0 = no reduction).
    gain: f32,
    /// Reusable scratch buffer for the oldest-frame read; preallocated to avoid
    /// per-frame allocations on the audio thread.
    oldest_frame_buf: Vec<f32>,
    /// Attack-ramp position by distance from the oldest queued frame:
    /// `((distance + 1) / ramp_frames).min(1)`, the exact f32 values the
    /// envelope scan used to divide out per visited frame.
    ramp_fractions: Vec<f32>,
}

/// Attack-ramp position for each lookahead distance, computed with exactly
/// the f32 expression the envelope scan evaluated per frame before 2026-12-07.
fn limiter_ramp_fractions(lookahead_frames: usize) -> Vec<f32> {
    let ramp_frames = (lookahead_frames - TRUE_PEAK_TAPS).max(1) as f32;
    (0..lookahead_frames)
        .map(|distance| ((distance + 1) as f32 / ramp_frames).min(1.0))
        .collect()
}

/// `min` for the envelope scan. Every value it sees is a positive finite
/// number (targets and fractions are positive, nothing produces NaN or a
/// signed zero), where this equals `f32::min` exactly; it compiles to a single
/// instruction instead of the NaN-handling sequence.
#[inline(always)]
fn positive_min(a: f32, b: f32) -> f32 {
    if b < a {
        b
    } else {
        a
    }
}

/// Lowest attack-ramp envelope over the queued constraints, oldest first.
///
/// Every queued frame supplies `target + (1 - target) * fraction`; the scan
/// stops at the first frame whose `fraction` exceeds the running envelope by
/// more than two ulps (farther ramps cannot be lower). That stop test only
/// ever turns from false to true along the queue: `fraction` never decreases
/// and the running envelope never increases. So a block of eight needs one
/// test, at its last frame, against the minimum of the block's other seven;
/// only the block where the scan stops is walked one frame at a time. The
/// result is bit-identical to the one-frame-at-a-time scan
/// (`reference_ramp_envelope`, kept for the equivalence tests).
fn ramp_envelope(mut envelope: f32, segments: [&[f32]; 2], fractions: &[f32]) -> f32 {
    const LANES: usize = 8;
    let slack = 2.0 * f32::EPSILON;
    let mut distance = 0;
    for targets in segments {
        let mut chunks = targets.chunks_exact(LANES);
        for chunk in &mut chunks {
            let target: &[f32; LANES] = chunk.try_into().expect("exact chunk");
            let fraction: &[f32; LANES] = fractions[distance..distance + LANES]
                .try_into()
                .expect("one fraction per queued frame");
            let mut ramp = [0.0_f32; LANES];
            for k in 0..LANES {
                ramp[k] = target[k] + (1.0 - target[k]) * fraction[k];
            }
            let first_seven = positive_min(
                positive_min(
                    positive_min(ramp[0], ramp[1]),
                    positive_min(ramp[2], ramp[3]),
                ),
                positive_min(positive_min(ramp[4], ramp[5]), ramp[6]),
            );
            if fraction[LANES - 1] > positive_min(envelope, first_seven) + slack {
                for k in 0..LANES {
                    if fraction[k] > envelope + slack {
                        return envelope;
                    }
                    envelope = positive_min(envelope, ramp[k]);
                }
                unreachable!("the last frame of this block stops the scan");
            }
            envelope = positive_min(envelope, positive_min(first_seven, ramp[LANES - 1]));
            distance += LANES;
        }
        for &target in chunks.remainder() {
            let fraction = fractions[distance];
            if fraction > envelope + slack {
                return envelope;
            }
            envelope = positive_min(envelope, target + (1.0 - target) * fraction);
            distance += 1;
        }
    }
    envelope
}

/// The pre-2026-12-07 one-frame-at-a-time envelope scan, verbatim apart from
/// its inputs. Tests hold `ramp_envelope` to this bit for bit.
#[cfg_attr(not(test), allow(dead_code))]
fn reference_ramp_envelope(
    outgoing_required: f32,
    limited_frames: usize,
    lookahead_frames: usize,
    after: &[f32],
    before: &[f32],
) -> f32 {
    let ramp_frames = (lookahead_frames - TRUE_PEAK_TAPS).max(1) as f32;
    let mut envelope = outgoing_required;
    for (distance, &target) in after.iter().chain(before).enumerate() {
        if limited_frames == 0 {
            break;
        }
        let fraction = ((distance + 1) as f32 / ramp_frames).min(1.0);
        if fraction > envelope + 2.0 * f32::EPSILON {
            break;
        }
        let ramp = target + (1.0 - target) * fraction;
        envelope = envelope.min(ramp);
    }
    envelope
}

impl Limiter {
    /// Current applied reduction for offline diagnostics. Reading this does
    /// not advance the limiter or change its envelope.
    pub fn gain_reduction_db(&self) -> f32 {
        -20.0 * self.gain.max(f32::MIN_POSITIVE).log10()
    }

    pub fn new(
        sample_rate: u32,
        channels: usize,
        ceiling_dbfs: f32,
        lookahead_ms: f32,
        release_ms: f32,
    ) -> Self {
        let ch = channels.max(1);
        let lookahead_frames = (((lookahead_ms / 1000.0) * sample_rate as f32).round() as usize)
            .max(TRUE_PEAK_TAPS + 1);
        let release_coef = if release_ms > 0.0 {
            (-1.0_f32 / (release_ms / 1000.0 * sample_rate as f32)).exp()
        } else {
            0.0
        };
        let ceiling_lin = 10.0_f32.powf(ceiling_dbfs / 20.0);
        let _ = true_peak_filter(); // initialize off the audio callback
        Self {
            channels: ch,
            ceiling_lin,
            lookahead_frames,
            release_coef,
            buffer: vec![0.0; lookahead_frames * ch],
            required_gains: vec![1.0; lookahead_frames],
            limited_frames: 0,
            head_frame: 0,
            filled_frames: 0,
            gain: 1.0,
            oldest_frame_buf: vec![0.0; ch],
            ramp_fractions: limiter_ramp_fractions(lookahead_frames),
        }
    }

    /// Process one frame in place. `frame.len()` must equal `self.channels`
    /// (smaller frames are zero-padded internally).
    pub fn process_frame_inplace(&mut self, frame: &mut [f32]) {
        self.process_frame_with_scan::<false>(frame);
    }

    /// The same frame step with the pre-2026-12-07 envelope scan, so tests can
    /// hold the whole limiter output and state to the original bit for bit.
    #[cfg(test)]
    fn process_frame_reference(&mut self, frame: &mut [f32]) {
        self.process_frame_with_scan::<true>(frame);
    }

    #[inline(always)]
    fn process_frame_with_scan<const REFERENCE_SCAN: bool>(&mut self, frame: &mut [f32]) {
        let ch = self.channels;
        if ch == 0 {
            return;
        }
        let head_base = self.head_frame * ch;
        let outgoing_required = self.required_gains[self.head_frame];
        if outgoing_required < 1.0 {
            self.limited_frames -= 1;
        }
        self.required_gains[self.head_frame] = 1.0;
        // Read the OLDEST frame from the ring before overwriting.
        for i in 0..ch {
            self.oldest_frame_buf[i] = self.buffer[head_base + i];
        }
        // Write the new frame into the ring.
        for i in 0..ch {
            let s = if i < frame.len() { frame[i] } else { 0.0 };
            self.buffer[head_base + i] = s;
            self.required_gains[self.head_frame] = self.required_gains[self.head_frame]
                .min((self.ceiling_lin / s.abs().max(1e-9)).min(1.0));
        }
        if self.required_gains[self.head_frame] < 1.0 {
            self.limited_frames += 1;
        }
        self.head_frame = (self.head_frame + 1) % self.lookahead_frames;
        if self.filled_frames < self.lookahead_frames {
            self.filled_frames += 1;
        }

        // Detect the newly completed FIR span once, not once per lookahead
        // sample. Constrain its entire support so all contributing samples
        // have reached the requested reduction before they leave the delay.
        let mut peak = 0.0_f32;
        let support: [usize; TRUE_PEAK_TAPS] = std::array::from_fn(|tap| {
            let offset = tap + 1;
            if self.head_frame >= offset {
                self.head_frame - offset
            } else {
                self.head_frame + self.lookahead_frames - offset
            }
        });
        for c in 0..ch {
            for weights in true_peak_filter() {
                let mut value = 0.0;
                for (tap, weight) in weights.iter().enumerate() {
                    value += self.buffer[support[tap] * ch + c] * weight;
                }
                peak = peak.max(value.abs());
            }
        }
        // Small reconstruction/envelope margin, applied only when limiting.
        let required = (self.ceiling_lin / (peak * 1.012).max(1e-9)).min(1.0);
        for index in support {
            if self.required_gains[index] == 1.0 && required < 1.0 {
                self.limited_frames += 1;
            }
            self.required_gains[index] = self.required_gains[index].min(required);
        }
        // Each future constraint supplies a linear attack ramp. Taking their
        // minimum honors all peaks, including a smaller nearer peak. The
        // release envelope can only retain MORE attenuation than these ramps.
        // For every target in [0,1], ramp >= fraction. Farther frames cannot
        // lower the envelope once this bound exceeds it; `ramp_envelope`
        // retains two ulps of slack for floating-point multiply/add rounding.
        let (before, after) = self.required_gains.split_at(self.head_frame);
        let envelope = if REFERENCE_SCAN {
            reference_ramp_envelope(
                outgoing_required,
                self.limited_frames,
                self.lookahead_frames,
                after,
                before,
            )
        } else if self.limited_frames == 0 {
            outgoing_required
        } else {
            ramp_envelope(outgoing_required, [after, before], &self.ramp_fractions)
        };
        if envelope < self.gain {
            self.gain = envelope;
        } else {
            self.gain = envelope - (envelope - self.gain) * self.release_coef;
        }
        // Output the OLDEST frame * current gain.
        for i in 0..frame.len().min(ch) {
            frame[i] = self.oldest_frame_buf[i] * self.gain;
        }
    }

    /// The level this limiter reacts to, linear, over a whole interleaved
    /// signal: the largest of every sample and 1.012 x every four-phase
    /// reconstructed peak, computed exactly as `process_frame_inplace` does.
    /// The limiter's load at a gain `g` is then
    /// `max(0, 20 log10(g * level / ceiling))`. Auto gain staging uses it to
    /// cap the limiter drive at the clean limit without trial renders.
    pub fn detector_level(samples: &[f32], channels: usize) -> f32 {
        let frames = samples.len() / channels.max(1);
        Self::detector_level_in(samples, channels, 0..frames)
    }

    /// [`Self::detector_level`] over the frames of `range` alone. Every frame
    /// still reads its own history from `samples`, exactly as the whole scan
    /// does, so the level of the whole signal is the largest of the levels of
    /// any ranges that cover it, whichever thread computes each: the split
    /// changes no arithmetic, only the order the maximum is taken in.
    // The website demo includes this file but never splits the scan.
    #[allow(dead_code)]
    pub(crate) fn detector_level_in(
        samples: &[f32],
        channels: usize,
        range: std::ops::Range<usize>,
    ) -> f32 {
        let ch = channels.max(1);
        let frames = samples.len() / ch;
        let filter = true_peak_filter();
        let mut level = 0.0_f32;
        for i in range.start.min(frames)..range.end.min(frames) {
            for c in 0..ch {
                level = level.max(samples[i * ch + c].abs());
            }
            let mut peak = 0.0_f32;
            for c in 0..ch {
                for weights in filter {
                    let mut value = 0.0;
                    for (tap, weight) in weights.iter().enumerate() {
                        let s = if i >= tap {
                            samples[(i - tap) * ch + c]
                        } else {
                            0.0
                        };
                        value += s * weight;
                    }
                    peak = peak.max(value.abs());
                }
            }
            level = level.max(peak * 1.012);
        }
        level
    }

    pub fn reset(&mut self) {
        for s in self.buffer.iter_mut() {
            *s = 0.0;
        }
        self.head_frame = 0;
        self.filled_frames = 0;
        self.gain = 1.0;
        self.required_gains.fill(1.0);
        self.limited_frames = 0;
    }

    fn copy_state_from(&mut self, prior: &Self) -> bool {
        if self.buffer.len() != prior.buffer.len()
            || self.oldest_frame_buf.len() != prior.oldest_frame_buf.len()
            || self.ramp_fractions.len() != prior.ramp_fractions.len()
        {
            return false;
        }
        self.channels = prior.channels;
        self.ceiling_lin = prior.ceiling_lin;
        self.lookahead_frames = prior.lookahead_frames;
        self.release_coef = prior.release_coef;
        self.buffer.copy_from_slice(&prior.buffer);
        self.required_gains.copy_from_slice(&prior.required_gains);
        self.limited_frames = prior.limited_frames;
        self.head_frame = prior.head_frame;
        self.filled_frames = prior.filled_frames;
        self.gain = prior.gain;
        self.oldest_frame_buf
            .copy_from_slice(&prior.oldest_frame_buf);
        self.ramp_fractions.copy_from_slice(&prior.ramp_fractions);
        true
    }

    /// Read the channel sample at logical frame offset `f` (0 = oldest sample
    /// still in the buffer, `filled_frames - 1` = most recently written).
    /// Anchored at the oldest WRITTEN frame: during warmup (`filled_frames <
    /// lookahead_frames`) the oldest written frame is NOT `head_frame` —
    /// writes start at slot 0 and `head_frame` points at the next unwritten
    /// slot — so anchoring at `head_frame` read unwritten zeros and left the
    /// inter-sample-peak scan inert for the first lookahead window of every
    /// stream (2026-07-06 audit). `head - filled (mod len)` is the oldest
    /// written slot in both warmup and steady state.
    #[cfg(test)]
    fn frame_sample(&self, f: usize, c: usize) -> f32 {
        let oldest =
            (self.head_frame + self.lookahead_frames - self.filled_frames) % self.lookahead_frames;
        let actual_frame = (oldest + f) % self.lookahead_frames;
        self.buffer[actual_frame * self.channels + c]
    }
}

// ============================================================================
// Phase 12.2 — LR4 crossover network for the multiband compressor. 3-way
// split via cascaded-Butterworth LP+LP (low) and HP+HP (high), with the mid
// band as the HP_120 → LP_4000 cascade. LR4 sums flat across all band edges
// (mathematical property of cascaded Butterworth at the same corner, no
// magnitude bump like LR2). All four cascade pairs hold their own state per
// channel — that's 8 biquads per channel for the split.
// ============================================================================

pub(crate) const LR4_CROSSOVER_LOW_HZ: f32 = 120.0;
pub(crate) const LR4_CROSSOVER_HIGH_HZ: f32 = 4000.0;
#[allow(clippy::approx_constant)]
const BUTTERWORTH_Q: f32 = 0.707_106_8; // sqrt(2)/2, pinned by preset byte snapshots

/// Per-channel filter memory for the LR4 split: two LP stages for the low
/// band, two HP stages and two LP stages for the mid band, two HP stages for
/// the high band. Default = all zero (no signal in history).
#[derive(Debug, Clone, Default)]
pub struct LR4State {
    pub low_lp1: BiquadState,
    pub low_lp2: BiquadState,
    pub mid_hp1: BiquadState,
    pub mid_hp2: BiquadState,
    pub mid_lp1: BiquadState,
    pub mid_lp2: BiquadState,
    pub high_hp1: BiquadState,
    pub high_hp2: BiquadState,
}

/// Test-only entry point: splits a single sample at sample_rate = 44_100 with
/// the LR4 crossovers fixed at 120 Hz and 4000 Hz. Production callers use
/// `MasteringChain::process_frame_inplace`, which fetches the coefficients
/// from `ChainCoeffs` (sample-rate-aware) and walks the same biquads in the
/// same order.
#[cfg(test)]
pub(crate) fn split_lr4_into_bands(x: f32, state: &mut LR4State) -> (f32, f32, f32) {
    let sr = 44_100.0f32;
    let low_lp_c = BiquadCoeffs::butter_lp(sr, LR4_CROSSOVER_LOW_HZ, BUTTERWORTH_Q);
    let mid_hp_c = BiquadCoeffs::butter_hp(sr, LR4_CROSSOVER_LOW_HZ, BUTTERWORTH_Q);
    let mid_lp_c = BiquadCoeffs::butter_lp(sr, LR4_CROSSOVER_HIGH_HZ, BUTTERWORTH_Q);
    let high_hp_c = BiquadCoeffs::butter_hp(sr, LR4_CROSSOVER_HIGH_HZ, BUTTERWORTH_Q);
    let low_a = state.low_lp1.process(&low_lp_c, x);
    let low = state.low_lp2.process(&low_lp_c, low_a);
    let mid_after_hp1 = state.mid_hp1.process(&mid_hp_c, x);
    let mid_after_hp2 = state.mid_hp2.process(&mid_hp_c, mid_after_hp1);
    let mid_after_lp1 = state.mid_lp1.process(&mid_lp_c, mid_after_hp2);
    let mid = state.mid_lp2.process(&mid_lp_c, mid_after_lp1);
    let high_a = state.high_hp1.process(&high_hp_c, x);
    let high = state.high_hp2.process(&high_hp_c, high_a);
    (low, mid, high)
}

#[inline]
fn alpha_from_time_ms(sample_rate: f32, time_ms: f32) -> f32 {
    if time_ms <= 0.0 || sample_rate <= 0.0 {
        return 0.0;
    }
    (-1.0_f32 / (time_ms * 0.001 * sample_rate)).exp()
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn process_transient_shaper_sample(
    x: f32,
    amount: f32,
    fast_env: &mut f32,
    slow_env: &mut f32,
    fast_attack_alpha: f32,
    fast_release_alpha: f32,
    slow_attack_alpha: f32,
    slow_release_alpha: f32,
) -> f32 {
    let detector = x.abs();
    let fast_alpha = if detector > *fast_env {
        fast_attack_alpha
    } else {
        fast_release_alpha
    };
    let slow_alpha = if detector > *slow_env {
        slow_attack_alpha
    } else {
        slow_release_alpha
    };
    *fast_env = flush_denormal(fast_alpha * *fast_env + (1.0 - fast_alpha) * detector);
    *slow_env = flush_denormal(slow_alpha * *slow_env + (1.0 - slow_alpha) * detector);

    let diff = (*fast_env - *slow_env) / ((*slow_env).max(1.0e-4));
    let gain = (1.0 + amount * diff.clamp(-1.0, 1.0)).clamp(0.75, 1.25);
    x * gain
}

// ============================================================================
// BS.1770-4 momentary LUFS meter — conformant.
//
// Two-stage K-weighting prefilter (exact ITU-R BS.1770-4 coefficients via
// BiquadCoeffs::k_weighting_pre / k_weighting_rlb) followed by a true
// rectangular 400 ms sliding mean-square window. Output is converted to
// LUFS via M = -0.691 + 10·log10(sum_of_channel_energies).
//
// Stereo channel weights are 1.0 / 1.0 (no surround compensation). Energy
// gating (-70 LUFS absolute / -10 LU relative) is skipped — that's defined
// only for INTEGRATED loudness, not the momentary readout which by definition
// shows whatever is playing right now.
//
// Phase A1 of the Codex port plan: this replaces the previous one-pole IIR
// approximation and the 1500 Hz / slope-0.4 / Q-0.7071 K-weighting with the
// BS.1770-4 reference filters and a literal ring-buffer window.
// ============================================================================

const LUFS_MOMENTARY_WINDOW_MS: f64 = 400.0;
const LUFS_BS1770_OFFSET: f32 = -0.691;

#[derive(Debug, Clone)]
pub struct MomentaryLufs {
    /// BS.1770-4 K-weighting prefilter: Stage 1 = high-shelf @ 1681.97 Hz
    /// (+4 dB, Q≈0.7071), Stage 2 = RLB high-pass @ 38.14 Hz (Q≈0.5003).
    hs_coeffs: BiquadCoeffs,
    hp_coeffs: BiquadCoeffs,
    hs_state: [BiquadState; 2],
    hp_state: [BiquadState; 2],
    /// Ring buffer of per-sample summed channel-energy (l_k² + r_k²) over
    /// the most recent 400 ms. Sized at construction to
    /// `400 ms × sample_rate`. Running sum is maintained incrementally
    /// (add new, subtract displaced) so the per-frame cost is O(1) rather
    /// than O(window_size).
    ring: Vec<f64>,
    ring_pos: usize,
    ring_sum: f64,
    /// `false` until the ring has wrapped once. Before that, the sum is
    /// over fewer than `ring.len()` samples and `lufs()` returns -120.0.
    ring_filled: bool,
}

impl MomentaryLufs {
    pub fn new(sample_rate: u32) -> Self {
        let window_samples =
            ((LUFS_MOMENTARY_WINDOW_MS * 0.001 * sample_rate as f64).round() as usize).max(1);
        Self {
            hs_coeffs: BiquadCoeffs::k_weighting_pre(sample_rate),
            hp_coeffs: BiquadCoeffs::k_weighting_rlb(sample_rate),
            hs_state: [BiquadState::default(); 2],
            hp_state: [BiquadState::default(); 2],
            ring: vec![0.0; window_samples],
            ring_pos: 0,
            ring_sum: 0.0,
            ring_filled: false,
        }
    }

    /// Feed one stereo frame (left, right) and return the current momentary
    /// LUFS readout. For TRUE mono loudness, feed mono as `(l, 0.0)` so the
    /// channel-energy sum equals a single channel. Feeding the same sample on
    /// both channels doubles the energy and reads +3.01 LU hot — the live
    /// meters route mono through `sources.rs::lufs_meter_input` to avoid that.
    #[inline]
    pub fn process_frame(&mut self, left: f32, right: f32) -> f32 {
        let l_hs = self.hs_state[0].process(&self.hs_coeffs, left);
        let l_hp = self.hp_state[0].process(&self.hp_coeffs, l_hs);
        let r_hs = self.hs_state[1].process(&self.hs_coeffs, right);
        let r_hp = self.hp_state[1].process(&self.hp_coeffs, r_hs);
        let energy = (l_hp as f64) * (l_hp as f64) + (r_hp as f64) * (r_hp as f64);
        // Sliding-sum bookkeeping: replace the oldest slot, fix up the
        // running sum, clamp negatives that arise from f64 cancellation
        // drift over very long sessions.
        let displaced = self.ring[self.ring_pos];
        self.ring[self.ring_pos] = energy;
        self.ring_sum = (self.ring_sum - displaced + energy).max(0.0);
        self.ring_pos += 1;
        if self.ring_pos >= self.ring.len() {
            self.ring_pos = 0;
            self.ring_filled = true;
        }
        self.lufs()
    }

    /// Current momentary LUFS readout. Returns `-120.0` until the 400 ms
    /// ring has filled (i.e. fewer than 400 ms of audio have been fed),
    /// so the UI doesn't flash a junk number at the start of playback.
    pub fn lufs(&self) -> f32 {
        if !self.ring_filled {
            return -120.0;
        }
        let n = self.ring.len() as f64;
        let mean = self.ring_sum / n;
        if mean <= 1.0e-12 {
            return -120.0;
        }
        (LUFS_BS1770_OFFSET as f64 + 10.0 * mean.log10()) as f32
    }

    pub fn reset(&mut self) {
        self.hs_state = [BiquadState::default(); 2];
        self.hp_state = [BiquadState::default(); 2];
        for v in self.ring.iter_mut() {
            *v = 0.0;
        }
        self.ring_pos = 0;
        self.ring_sum = 0.0;
        self.ring_filled = false;
    }
}

// ============================================================================
// Phase 12.2 P3+ — BS.1770-4 integrated LUFS meter.
//
// Where MomentaryLufs is a 400 ms sliding readout for "what's playing right
// now," IntegratedLufs aggregates over the whole listen-through per the
// BS.1770-4 algorithm:
//   1. K-weight each sample (shared prefilter shape with MomentaryLufs, but
//      separate filter state so the two integrators can be reset independently).
//   2. Compute mean-square energy over 400 ms rectangular blocks at 75 %
//      overlap — a new block is emitted every 100 ms.
//   3. Absolute gate: drop blocks below -70 LUFS.
//   4. Relative gate: drop blocks below (mean of absolute-gated blocks - 10 LU).
//   5. Integrated loudness = -0.691 + 10·log10(mean of remaining block energies).
//
// We cache the computed value at block-emit time (every 100 ms) instead of
// recomputing on every UI tick. Histogram history bounds memory and query work
// independently of listen-through length.
// ============================================================================

/// Bounded-memory live integrated meter. Histogram mode uses 0.1 LU bins;
/// export receipts continue using exact, non-histogram history. Small fixed
/// batches amortize library calls without filtering 100 ms in one callback.
#[derive(Debug)]
pub struct IntegratedLufs {
    meter: ebur128::EbuR128,
    pending: [f32; 128],
    pending_samples: usize,
    frames_since_readout: usize,
    readout_step: usize,
    cached_lufs: f32,
}

impl IntegratedLufs {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            meter: ebur128::EbuR128::new(
                2,
                sample_rate,
                ebur128::Mode::I | ebur128::Mode::HISTOGRAM,
            )
            .expect("validated playback sample rate"),
            pending: [0.0; 128],
            pending_samples: 0,
            frames_since_readout: 0,
            readout_step: (sample_rate as usize / 10).max(1),
            cached_lufs: -120.0,
        }
    }

    #[inline]
    pub fn process_frame(&mut self, left: f32, right: f32) -> f32 {
        self.pending[self.pending_samples] = left;
        self.pending[self.pending_samples + 1] = right;
        self.pending_samples += 2;
        if self.pending_samples == self.pending.len() {
            self.pending_samples = 0;
            let fed = self.meter.add_frames_f32(&self.pending).is_ok();
            self.frames_since_readout += self.pending.len() / 2;
            if self.frames_since_readout >= self.readout_step {
                self.frames_since_readout %= self.readout_step;
                self.cached_lufs = if fed {
                    self.meter
                        .loudness_global()
                        .ok()
                        .filter(|value| value.is_finite())
                        .map_or(-120.0, |value| value as f32)
                } else {
                    -120.0
                };
            }
        }
        self.cached_lufs
    }

    /// Cached live reading; -120 until a complete nonsilent block is available.
    pub fn lufs(&self) -> f32 {
        self.cached_lufs
    }

    pub fn reset(&mut self) {
        self.meter.reset();
        self.pending.fill(0.0);
        self.pending_samples = 0;
        self.frames_since_readout = 0;
        self.cached_lufs = -120.0;
    }
}

/// Phase 12.2 — per-band gain-reduction snapshots. `MasteringChain` writes
/// per-frame max-|reduction_db| into these atomics; the audio thread reads
/// via `swap` on the 50 ms snapshot cycle, mirroring the existing
/// `peak_linear` pattern. Integer storage (|reduction_db| * 100 as u32) avoids
/// the IEEE 754 sign-bit ordering edge case for negative dB values. 0 = no
/// reduction in the window.
#[derive(Debug, Default)]
pub struct GrSnapshotSlots {
    pub low: std::sync::Arc<std::sync::atomic::AtomicU32>,
    pub mid: std::sync::Arc<std::sync::atomic::AtomicU32>,
    pub high: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

impl Clone for GrSnapshotSlots {
    fn clone(&self) -> Self {
        Self {
            low: self.low.clone(),
            mid: self.mid.clone(),
            high: self.high.clone(),
        }
    }
}

/// The stages ahead of the limiter, borrowed apart from it (see
/// `MasteringChain::halves`). Offline renders may run this half on one thread
/// and `BackHalf` on another.
struct FrontHalf<'a> {
    coeffs: &'a ChainCoeffs,
    states: &'a mut Vec<ChannelState>,
    gr_snapshots: &'a GrSnapshotSlots,
}

impl FrontHalf<'_> {
    /// Gain, EQ, compressor, transient shaper, width and saturation.
    fn process_frame(&mut self, frame: &mut [f32]) {
        let channels = frame.len().min(self.states.len());
        if channels == 0 {
            return;
        }
        eq_frame(self.coeffs, &mut self.states[..], frame);
        dynamics_frame(self.coeffs, &mut self.states[..], self.gr_snapshots, frame);
    }
}

/// Input gain and EQ for one frame.
fn eq_frame<S: StageStates<EqChannelState> + ?Sized>(
    coeffs: &ChainCoeffs,
    states: &mut S,
    frame: &mut [f32],
) {
    let channels = frame.len().min(states.count());
    let smart_match_active = coeffs.smart_match_active;
    // Pass 1: per-channel input gain + 7-band EQ.
    // Phase A2: low-mid peaking band inserted between low and mid so the
    // mud-zone cleanup (250–800 Hz) sits in the natural frequency order.
    for (ch, sample) in frame.iter_mut().enumerate().take(channels) {
        let state = states.at(ch);
        let mut y = *sample * coeffs.input_gain_lin;
        let hp1 = state.sub_hp1.process(&coeffs.sub_highpass, y);
        y = state.sub_hp2.process(&coeffs.sub_highpass, hp1);
        y = state.sub.process(&coeffs.sub, y);
        y = state.low.process(&coeffs.low, y);
        y = state.low_mid.process(&coeffs.low_mid, y);
        y = state.mid.process(&coeffs.mid, y);
        y = state.high_mid.process(&coeffs.high_mid, y);
        y = state.high.process(&coeffs.high, y);
        y = state.sparkle.process(&coeffs.sparkle, y);
        y = state.warmth.process(&coeffs.warmth, y);
        y = state.presence_air.process(&coeffs.presence_air, y);
        if smart_match_active {
            y = state.smart_match_bass.process(&coeffs.smart_match_bass, y);
        }
        *sample = y;
    }
}

/// Compressor, transient shaper, width and saturation for one frame.
fn dynamics_frame<S: StageStates<DynamicsChannelState> + ?Sized>(
    coeffs: &ChainCoeffs,
    states: &mut S,
    gr_snapshots: &GrSnapshotSlots,
    frame: &mut [f32],
) {
    let channels = frame.len().min(states.count());
    if channels == 0 {
        return;
    }
    // Phase 12.2 — 3-band multiband downward compressor (LR4 split,
    // peak-detector envelope followers, soft 6 dB knee, auto makeup).
    // Position: between presence_air (end of EQ) and width (start of M/S
    // / saturation). Identity early-return when inactive — preserves
    // byte-equivalence with all existing real-fixture tests when the
    // slider is untouched.
    if coeffs.compression_active {
        apply_multiband_compressor(coeffs, states, gr_snapshots, frame, channels);
    }
    // Transient shaping sits after the multiband compressor so Punch/Loud
    // can add attack without immediately feeding that lift into compressor
    // gain reduction. Musical tuning is still per-preset, but the topology
    // keeps the shaper's mechanical effect predictable.
    for (ch, sample) in frame.iter_mut().enumerate().take(channels) {
        let state = states.at(ch);
        if coeffs.transient_amount.abs() > 1.0e-5 {
            *sample = process_transient_shaper_sample(
                *sample,
                coeffs.transient_amount,
                &mut state.transient_fast_env,
                &mut state.transient_slow_env,
                coeffs.transient_fast_attack_alpha,
                coeffs.transient_fast_release_alpha,
                coeffs.transient_slow_attack_alpha,
                coeffs.transient_slow_release_alpha,
            );
        }
    }
    // Width: only meaningful for stereo. The `≈ 1` guard skips the M/S
    // dance when the user hasn't touched the slider, keeping the
    // mono-summed signal mathematically identical to the pre-Phase-12.2
    // chain output for backward compatibility with existing tests.
    if channels == 2 && (coeffs.width_side_scale - 1.0).abs() > 1.0e-5 {
        apply_width_stereo(frame, coeffs.width_side_scale);
    }
    // Pass 2: per-channel saturation. Pulled out of pass 1 so width can
    // sit between EQ and the non-linear stage.
    if coeffs.saturation_amount > 0.0 {
        let drive = 1.0 + coeffs.saturation_amount * 2.0;
        let (amount_bits, cached_denom) = coeffs.saturation_denom_cache;
        let denom = if amount_bits == coeffs.saturation_amount.to_bits() {
            cached_denom
        } else {
            drive.tanh().max(1.0e-3)
        };
        for sample in frame.iter_mut().take(channels) {
            *sample = (*sample * drive).tanh() / denom;
        }
    }
}

fn apply_multiband_compressor<S: StageStates<DynamicsChannelState> + ?Sized>(
    coeffs: &ChainCoeffs,
    states: &mut S,
    gr_snapshots: &GrSnapshotSlots,
    frame: &mut [f32],
    channels: usize,
) {
    let mut bands: [[f32; 3]; 2] = [[0.0; 3]; 2];
    let ch_active = channels.min(2);
    for ch in 0..ch_active {
        let state = states.at(ch);
        let x = frame[ch];
        let low_a = state.comp_split.low_lp1.process(&coeffs.comp_low_lp, x);
        let low = state.comp_split.low_lp2.process(&coeffs.comp_low_lp, low_a);
        let m1 = state.comp_split.mid_hp1.process(&coeffs.comp_mid_hp, x);
        let m2 = state.comp_split.mid_hp2.process(&coeffs.comp_mid_hp, m1);
        let m3 = state.comp_split.mid_lp1.process(&coeffs.comp_mid_lp, m2);
        let mid = state.comp_split.mid_lp2.process(&coeffs.comp_mid_lp, m3);
        let h1 = state.comp_split.high_hp1.process(&coeffs.comp_high_hp, x);
        let high = state.comp_split.high_hp2.process(&coeffs.comp_high_hp, h1);
        bands[ch] = [low, mid, high];
    }

    let mut gain_lin: [[f32; 3]; 2] = [[1.0; 3]; 2];
    let mut max_gr_db_low: f32 = 0.0;
    let mut max_gr_db_mid: f32 = 0.0;
    let mut max_gr_db_high: f32 = 0.0;
    let knee = coeffs.comp_knee_db;
    let link = coeffs.comp_link_stereo;
    let band_params: [(f32, f32, f32, f32); 3] = [
        (
            coeffs.comp_low_threshold_db,
            coeffs.comp_low_ratio,
            coeffs.comp_low_attack_alpha,
            coeffs.comp_low_release_alpha,
        ),
        (
            coeffs.comp_mid_threshold_db,
            coeffs.comp_mid_ratio,
            coeffs.comp_mid_attack_alpha,
            coeffs.comp_mid_release_alpha,
        ),
        (
            coeffs.comp_high_threshold_db,
            coeffs.comp_high_ratio,
            coeffs.comp_high_attack_alpha,
            coeffs.comp_high_release_alpha,
        ),
    ];

    for b in 0..3 {
        let (thr_db, ratio, alpha_a, alpha_r) = band_params[b];
        let half_knee = knee * 0.5;
        let (quiet_key, quiet_env) = coeffs.comp_quiet_env[b];
        let quiet_env = if quiet_key == (thr_db - half_knee).to_bits() {
            quiet_env
        } else {
            0.0
        };
        let mut linked_x: f32 = 0.0;
        if link {
            for band in bands.iter().take(ch_active) {
                let a = band[b].abs();
                if a > linked_x {
                    linked_x = a;
                }
            }
        }
        for (ch, band) in bands.iter().enumerate().take(ch_active) {
            let detector = if link { linked_x } else { band[b].abs() };
            let env_ref = match b {
                0 => &mut states.at(ch).comp_low_env,
                1 => &mut states.at(ch).comp_mid_env,
                _ => &mut states.at(ch).comp_high_env,
            };
            let alpha = if detector > *env_ref {
                alpha_a
            } else {
                alpha_r
            };
            *env_ref = flush_denormal(alpha * (*env_ref) + (1.0 - alpha) * detector);
            let env = *env_ref;
            let gr_db = if env > 1.0e-7 && env < quiet_env {
                // Provably below the knee (`compressor_quiet_envelope`): the
                // branch below would compute an `env_db` under
                // `thr_db - half_knee` and return this same zero.
                0.0
            } else {
                let env_db = if env <= 1.0e-7 {
                    -140.0
                } else {
                    20.0 * env.log10()
                };
                if env_db < thr_db - half_knee {
                    0.0
                } else if env_db > thr_db + half_knee {
                    (env_db - thr_db) * (1.0 - 1.0 / ratio)
                } else {
                    let x = env_db - (thr_db - half_knee);
                    // Quadratic soft knee: joins unity and the hard-knee
                    // curve with continuous value and slope. Multiplying
                    // hard-knee GR by a fade can reverse the output slope.
                    (1.0 - 1.0 / ratio) * x * x / (2.0 * knee)
                }
            };
            let gr_abs = gr_db.max(0.0);
            // Phase A4 perf: skip the powf entirely when this band/
            // channel is sub-threshold (the dominant case on quiet
            // material — avoids ~6 powf calls per stereo frame at
            // 44.1k = ~265k powf/sec). When reduction IS happening,
            // use exp(g * LN10/20) instead of powf — exp is ~2× faster
            // than powf for non-trivial bases.
            let g_lin = if gr_abs <= 0.0 {
                1.0
            } else {
                const DB_TO_LIN: f32 = std::f32::consts::LN_10 / 20.0;
                (-gr_abs * DB_TO_LIN).exp()
            };
            gain_lin[ch][b] = g_lin;
            match b {
                0 => {
                    if gr_abs > max_gr_db_low {
                        max_gr_db_low = gr_abs;
                    }
                }
                1 => {
                    if gr_abs > max_gr_db_mid {
                        max_gr_db_mid = gr_abs;
                    }
                }
                _ => {
                    if gr_abs > max_gr_db_high {
                        max_gr_db_high = gr_abs;
                    }
                }
            }
        }
    }

    for ch in 0..ch_active {
        let [low, mid, high] = bands[ch];
        let y = low * gain_lin[ch][0] * coeffs.comp_low_makeup_lin
            + mid * gain_lin[ch][1] * coeffs.comp_mid_makeup_lin
            + high * gain_lin[ch][2] * coeffs.comp_high_makeup_lin;
        frame[ch] = y;
    }

    use std::sync::atomic::Ordering;
    let to_u = |db: f32| (db.max(0.0) * 100.0) as u32;
    // A maximum with zero never changes an unsigned slot, so skip the locked
    // read-modify-write while a band applies no reduction.
    for (slot, db) in [
        (&gr_snapshots.low, max_gr_db_low),
        (&gr_snapshots.mid, max_gr_db_mid),
        (&gr_snapshots.high, max_gr_db_high),
    ] {
        let value = to_u(db);
        if value != 0 {
            slot.fetch_max(value, Ordering::Relaxed);
        }
    }
}

/// The limiter drive, the limiter and the scalar gains after it.
struct BackHalf<'a> {
    coeffs: &'a ChainCoeffs,
    limiter: &'a mut Limiter,
    channels: usize,
    post_ring: &'a mut [PostGains],
    handover_frames: &'a mut usize,
}

impl BackHalf<'_> {
    /// Auto gain staging's limiter drive, the limiter, then Volume Match,
    /// output gain and the landing gain.
    fn process_frame(&mut self, frame: &mut [f32]) {
        if frame.len().min(self.channels) == 0 {
            return;
        }
        limiter_drive_frame(self.coeffs, frame);
        if *self.handover_frames == 0 {
            self.limiter.process_frame_inplace(frame);
            post_limiter_frame(self.coeffs, frame);
            return;
        }
        // A live edit's first lookahead of frames: the frame leaving the
        // limiter entered it under earlier coefficients, so it leaves with the
        // gains it entered under (see `MasteringChain::inherit_post_gains`).
        let slot = self.limiter.head_frame;
        let leaving = self.post_ring[slot];
        self.post_ring[slot] = PostGains::of(self.coeffs);
        self.limiter.process_frame_inplace(frame);
        leaving.apply(frame);
        *self.handover_frames -= 1;
    }
}

/// Auto gain staging's limiter drive, immediately before the limiter.
/// Skipped entirely while idle (contract rule 7).
#[inline(always)]
fn limiter_drive_frame(coeffs: &ChainCoeffs, frame: &mut [f32]) {
    if coeffs.limiter_drive_active {
        let gain = coeffs.limiter_drive_lin;
        for s in frame.iter_mut() {
            *s *= gain;
        }
    }
}

/// Every stage after the limiter: Volume Match, the user's output gain and
/// the live export-landing gain.
#[inline(always)]
fn post_limiter_frame(coeffs: &ChainCoeffs, frame: &mut [f32]) {
    // Volume Match: applied AFTER the limiter so the limiter still sees
    // the full post-gain peaks (and bounds them to the ceiling). The VM
    // scalar then attenuates the limited output down to source-matched
    // level for fair A/B comparison.
    if (coeffs.volume_match_gain_lin - 1.0).abs() > 1.0e-4 {
        for s in frame.iter_mut() {
            *s *= coeffs.volume_match_gain_lin;
        }
    }
    // User output gain — final trim. Applied last so it scales the
    // already-processed, already-limited signal. Boosting here CAN push
    // peaks above the ceiling (the user is asking for that level); the
    // export receipt's true-peak check catches it.
    if (coeffs.user_output_gain_lin - 1.0).abs() > 1.0e-4 {
        for s in frame.iter_mut() {
            *s *= coeffs.user_output_gain_lin;
        }
    }
    // Live export-preview gain: mirrors the offline render's final LUFS
    // landing trim (down, or up when ceiling headroom allows), after the chain.
    if (coeffs.export_landing_gain_lin - 1.0).abs() > 1.0e-4 {
        for s in frame.iter_mut() {
            *s *= coeffs.export_landing_gain_lin;
        }
    }
}

/// The three scalar gains of [`post_limiter_frame`], as one frame's worth.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PostGains {
    volume_match: f32,
    user_output: f32,
    landing: f32,
}

impl PostGains {
    fn of(coeffs: &ChainCoeffs) -> Self {
        Self {
            volume_match: coeffs.volume_match_gain_lin,
            user_output: coeffs.user_output_gain_lin,
            landing: coeffs.export_landing_gain_lin,
        }
    }

    /// Exactly [`post_limiter_frame`]'s arithmetic, with these gains.
    #[inline(always)]
    fn apply(self, frame: &mut [f32]) {
        if (self.volume_match - 1.0).abs() > 1.0e-4 {
            for s in frame.iter_mut() {
                *s *= self.volume_match;
            }
        }
        if (self.user_output - 1.0).abs() > 1.0e-4 {
            for s in frame.iter_mut() {
                *s *= self.user_output;
            }
        }
        if (self.landing - 1.0).abs() > 1.0e-4 {
            for s in frame.iter_mut() {
                *s *= self.landing;
            }
        }
    }
}

pub struct MasteringChain {
    pub coeffs: ChainCoeffs,
    pub states: Vec<ChannelState>,
    pub limiter: Limiter,
    pub gr_snapshots: GrSnapshotSlots,
    /// The post-limiter gains of the frames inside the limiter's lookahead,
    /// in the limiter's ring order. Read only while `handover_frames` is not
    /// zero; allocated on every chain so a live edit never allocates.
    post_ring: Vec<PostGains>,
    /// How many frames still inside the limiter entered it under earlier
    /// coefficients. Zero on a chain that never inherited another's state,
    /// so an offline render never takes the handover path.
    handover_frames: usize,
}

const LIMITER_LOOKAHEAD_MS: f32 = 3.0;
const LIMITER_RELEASE_MS: f32 = 50.0;

impl MasteringChain {
    pub fn new(sample_rate: u32, channels: usize, settings: &MasteringSettings) -> Self {
        let coeffs = ChainCoeffs::from_settings(sample_rate, settings);
        let states = (0..channels).map(|_| ChannelState::default()).collect();
        let ceiling_dbfs = clamp_finite_or(settings.effective_ceiling_dbtp(), -1.0, -6.0, 0.0);
        let limiter = Limiter::new(
            sample_rate,
            channels,
            ceiling_dbfs,
            LIMITER_LOOKAHEAD_MS,
            LIMITER_RELEASE_MS,
        );
        let post_ring = vec![PostGains::of(&coeffs); limiter.lookahead_frames];
        Self {
            coeffs,
            states,
            limiter,
            gr_snapshots: GrSnapshotSlots::default(),
            post_ring,
            handover_frames: 0,
        }
    }

    /// Construct a chain that writes gain-reduction snapshots into the
    /// provided shared atomic slots. Used by `MasteringSource` so the
    /// audio thread's `AudioThreadState` shares the same atomics with the
    /// chain inside the running source.
    pub fn new_with_gr_snapshots(
        sample_rate: u32,
        channels: usize,
        settings: &MasteringSettings,
        gr_snapshots: GrSnapshotSlots,
    ) -> Self {
        let mut chain = Self::new(sample_rate, channels, settings);
        chain.gr_snapshots = gr_snapshots;
        chain
    }

    /// Build a sibling chain that inherits the current filter + limiter state
    /// but uses fresh coefficients. Used by `MasteringSource` to crossfade
    /// between old and new coefficients without re-ringing the filters or
    /// dropping the limiter's gain envelope from zero state.
    pub fn with_coeffs_inheriting_state(coeffs: ChainCoeffs, prior: &Self) -> Self {
        let mut limiter = prior.limiter.clone();
        // §4 — carry the NEW effective ceiling so a live delivery-profile /
        // ceiling edit clamps to the new limit immediately (matching a fresh
        // `MasteringChain::new`), while preserving the limiter's envelope and
        // lookahead state for a click-free update. `coeffs.ceiling_lin` is
        // computed from the same clamped `effective_ceiling_dbtp()` the limiter
        // uses, so this is exactly the value a rebuilt limiter would hold.
        limiter.ceiling_lin = coeffs.ceiling_lin;
        let mut states = prior.states.clone();
        clear_idle_smart_match_state(&mut states, &coeffs);
        rescale_inherited_level(&mut states, &coeffs, &prior.coeffs);
        let mut chain = Self {
            coeffs,
            states,
            limiter,
            gr_snapshots: prior.gr_snapshots.clone(),
            post_ring: prior.post_ring.clone(),
            handover_frames: 0,
        };
        chain.inherit_post_gains(prior);
        chain
    }

    /// A chain that inherits another's limiter inherits the audio inside its
    /// lookahead, which went through the stages ahead of the limiter under
    /// the prior coefficients. Those frames leave with the post-limiter gains
    /// they entered under, and the new gains start with the first frame that
    /// entered under the new coefficients. Without this a cached edit that
    /// trades gain ahead of the limiter for gain after it (auto gain staging
    /// switched off with `Preview LUFS` on, a large input gain step) sent one
    /// lookahead of audio out at the old level times the new landing gain:
    /// measured above full scale (Codex review, 2026-12-11, finding 1).
    ///
    /// `self.post_ring` must already have the prior ring's length.
    fn inherit_post_gains(&mut self, prior: &Self) {
        if prior.handover_frames > 0 {
            self.post_ring.copy_from_slice(&prior.post_ring);
        } else {
            self.post_ring.fill(PostGains::of(&prior.coeffs));
        }
        self.handover_frames = self.post_ring.len();
    }

    /// Reuse this chain's allocations while installing fresh coefficients and
    /// inheriting the prior chain's state. This is the real-time-safe sibling of
    /// [`Self::with_coeffs_inheriting_state`]: it succeeds only when the
    /// preallocated target was built for the same channel/rate shape.
    pub fn overwrite_with_coeffs_inheriting_state(
        &mut self,
        coeffs: ChainCoeffs,
        prior: &Self,
    ) -> bool {
        if self.states.len() != prior.states.len()
            || self.post_ring.len() != prior.post_ring.len()
            || !self.limiter.copy_state_from(&prior.limiter)
        {
            return false;
        }
        self.inherit_post_gains(prior);
        // `copy_state_from` re-installed the PRIOR ceiling along with the
        // envelope; override it with the new coeffs' ceiling so a live ceiling
        // change actually takes effect (§4). Read before `coeffs` is moved below.
        self.limiter.ceiling_lin = coeffs.ceiling_lin;
        self.coeffs = coeffs;
        for (dst, src) in self.states.iter_mut().zip(prior.states.iter()) {
            dst.clone_from(src);
        }
        clear_idle_smart_match_state(&mut self.states, &self.coeffs);
        rescale_inherited_level(&mut self.states, &self.coeffs, &prior.coeffs);
        self.gr_snapshots = prior.gr_snapshots.clone();
        true
    }

    /// Process one interleaved frame in place. Runs gain → 7-band EQ →
    /// (optional stereo width) → saturation per channel, then the
    /// linked-stereo lookahead limiter across the frame. Width is inserted
    /// between EQ and saturation so the M/S decode sees the equalized signal
    /// but isn't fed through the non-linear stage twice; widening then
    /// saturating preserves the chosen stereo image instead of having the
    /// non-linearity smear it back toward mono.
    pub fn process_frame_inplace(&mut self, frame: &mut [f32]) {
        if frame.len().min(self.states.len()) == 0 {
            return;
        }
        self.process_frame_before_limiter(frame);
        self.process_frame_from_limiter(frame);
    }

    /// Every stage ahead of the limiter drive. Its state never depends on the
    /// limiter's, so a block may run through this half before the other.
    pub(crate) fn process_frame_before_limiter(&mut self, frame: &mut [f32]) {
        self.halves().0.process_frame(frame);
    }

    /// The limiter drive, the limiter and the scalar gains after it.
    pub(crate) fn process_frame_from_limiter(&mut self, frame: &mut [f32]) {
        self.halves().1.process_frame(frame);
    }

    /// Every stage before the limiter drive: input gain, EQ, compressor,
    /// transient shaper, width and saturation. Returns `false` (and does
    /// nothing) for an empty frame. Auto gain staging's export resolver runs
    /// this alone to capture the signal that reaches the limiter.
    #[inline(always)]
    pub fn process_stages_inplace(&mut self, frame: &mut [f32]) -> bool {
        if frame.len().min(self.states.len()) == 0 {
            return false;
        }
        self.process_frame_before_limiter(frame);
        true
    }

    /// Auto gain staging's limiter drive, immediately before the limiter.
    /// Skipped entirely while idle (contract rule 7).
    #[inline(always)]
    pub fn apply_limiter_drive(&self, frame: &mut [f32]) {
        limiter_drive_frame(&self.coeffs, frame);
    }

    /// Every stage after the limiter: Volume Match, the user's output gain and
    /// the live export-landing gain.
    #[inline(always)]
    pub fn apply_post_limiter(&self, frame: &mut [f32]) {
        post_limiter_frame(&self.coeffs, frame);
    }

    /// A limiter built exactly as `MasteringChain::new` builds this chain's,
    /// with no state: auto gain staging's export resolver runs one per
    /// limiter pass.
    pub fn fresh_limiter(
        sample_rate: u32,
        channels: usize,
        settings: &MasteringSettings,
    ) -> Limiter {
        let ceiling_dbfs = clamp_finite_or(settings.effective_ceiling_dbtp(), -1.0, -6.0, 0.0);
        Limiter::new(
            sample_rate,
            channels,
            ceiling_dbfs,
            LIMITER_LOOKAHEAD_MS,
            LIMITER_RELEASE_MS,
        )
    }

    /// The chain borrowed as two independent halves: the limiter keeps its own
    /// state and reads nothing the stages ahead of it write.
    fn halves(&mut self) -> (FrontHalf<'_>, BackHalf<'_>) {
        let channels = self.states.len();
        let Self {
            coeffs,
            states,
            limiter,
            gr_snapshots,
            post_ring,
            handover_frames,
        } = self;
        let coeffs: &ChainCoeffs = coeffs;
        (
            FrontHalf {
                coeffs,
                states,
                gr_snapshots,
            },
            BackHalf {
                coeffs,
                limiter,
                channels,
                post_ring,
                handover_frames,
            },
        )
    }

    pub fn process_interleaved(&mut self, samples: &mut [f32], channels: usize) {
        if channels == 0 || self.states.is_empty() {
            return;
        }
        for frame in samples.chunks_mut(channels) {
            self.process_frame_inplace(frame);
        }
    }

    /// Offline rendering: exactly `process_interleaved`, in blocks of
    /// `block_frames`, checking `cancelled` before each block (always on the
    /// calling thread, so it may also report progress). The caller
    /// passes how many spare threads its offline budget granted. With two, the
    /// EQ runs here while the dynamics stages and the limiter each run on their
    /// own helper thread, one block behind the stage before; with one, the
    /// limiter alone moves to the helper. The stages keep separate state and
    /// each sees the same frames in the same order, so every output sample and
    /// the final chain state are bit-identical to rendering on one thread,
    /// which is what happens with none. Returns `false` when cancelled; the
    /// partly processed buffer must then be discarded.
    // The website demo includes this file but renders on one thread.
    #[allow(dead_code)]
    pub(crate) fn process_interleaved_offline(
        &mut self,
        samples: &mut [f32],
        channels: usize,
        block_frames: usize,
        cancelled: &dyn Fn() -> bool,
        spare_threads: usize,
    ) -> bool {
        let block = block_frames.max(1) * channels.max(1);
        if channels > 0 && !self.states.is_empty() {
            if spare_threads >= 2 {
                if let Some(completed) =
                    self.render_three_stages(samples, channels, block, cancelled)
                {
                    return completed;
                }
            }
            if spare_threads >= 1 {
                if let Some(completed) = self.render_two_stages(samples, channels, block, cancelled)
                {
                    return completed;
                }
            }
        }
        for chunk in samples.chunks_mut(block) {
            if cancelled() {
                return false;
            }
            self.process_interleaved(chunk, channels);
        }
        true
    }

    /// Stages ahead of the limiter here, the limiter on a helper thread.
    /// `None` (nothing processed) when no thread could be started.
    fn render_two_stages(
        &mut self,
        samples: &mut [f32],
        channels: usize,
        block: usize,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<bool> {
        let (mut front, mut back) = self.halves();
        std::thread::scope(|scope| {
            let (to_back, from_front) = std::sync::mpsc::sync_channel::<&mut [f32]>(4);
            let back_stage = std::thread::Builder::new()
                .name("render-limiter".into())
                .spawn_scoped(scope, move || {
                    for chunk in from_front {
                        for frame in chunk.chunks_mut(channels) {
                            back.process_frame(frame);
                        }
                    }
                })
                .ok()?;
            let mut completed = true;
            for chunk in samples.chunks_mut(block) {
                if cancelled() {
                    completed = false;
                    break;
                }
                for frame in chunk.chunks_mut(channels) {
                    front.process_frame(frame);
                }
                if to_back.send(chunk).is_err() {
                    completed = false;
                    break;
                }
            }
            drop(to_back);
            if let Err(panic) = back_stage.join() {
                std::panic::resume_unwind(panic);
            }
            Some(completed)
        })
    }

    /// EQ here, the dynamics stages and the limiter on two helper threads.
    /// `None` (nothing processed) when either thread could not be started.
    fn render_three_stages(
        &mut self,
        samples: &mut [f32],
        channels: usize,
        block: usize,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<bool> {
        let state_count = self.states.len();
        let Self {
            coeffs,
            states,
            limiter,
            gr_snapshots,
            post_ring,
            handover_frames,
        } = self;
        let coeffs: &ChainCoeffs = coeffs;
        let gr_snapshots: &GrSnapshotSlots = gr_snapshots;
        let (mut eq, mut dynamics): (Vec<&mut EqChannelState>, Vec<&mut DynamicsChannelState>) =
            states
                .iter_mut()
                .map(|state| (&mut state.eq, &mut state.dynamics))
                .unzip();
        let mut back = BackHalf {
            coeffs,
            limiter,
            channels: state_count,
            post_ring,
            handover_frames,
        };
        std::thread::scope(|scope| {
            let (to_dynamics, from_eq) = std::sync::mpsc::sync_channel::<&mut [f32]>(4);
            let (to_back, from_dynamics) = std::sync::mpsc::sync_channel::<&mut [f32]>(4);
            let back_stage = std::thread::Builder::new()
                .name("render-limiter".into())
                .spawn_scoped(scope, move || {
                    for chunk in from_dynamics {
                        for frame in chunk.chunks_mut(channels) {
                            back.process_frame(frame);
                        }
                    }
                })
                .ok()?;
            // If this thread cannot start, `to_back` is dropped with it and the
            // limiter thread ends without having seen a frame.
            let dynamics_stage = std::thread::Builder::new()
                .name("render-dynamics".into())
                .spawn_scoped(scope, move || {
                    for chunk in from_eq {
                        for frame in chunk.chunks_mut(channels) {
                            dynamics_frame(coeffs, &mut dynamics[..], gr_snapshots, frame);
                        }
                        if to_back.send(chunk).is_err() {
                            break;
                        }
                    }
                })
                .ok()?;
            let mut completed = true;
            for chunk in samples.chunks_mut(block) {
                if cancelled() {
                    completed = false;
                    break;
                }
                for frame in chunk.chunks_mut(channels) {
                    eq_frame(coeffs, &mut eq[..], frame);
                }
                if to_dynamics.send(chunk).is_err() {
                    completed = false;
                    break;
                }
            }
            drop(to_dynamics);
            for stage in [dynamics_stage, back_stage] {
                if let Err(panic) = stage.join() {
                    std::panic::resume_unwind(panic);
                }
            }
            Some(completed)
        })
    }

    /// The stages ahead of the limiter over a whole buffer: exactly
    /// `process_stages_inplace` on every frame, in blocks of `block_frames`,
    /// checking `cancelled` before each block (always on the calling thread,
    /// so it may also report progress). With a spare thread the EQ runs here
    /// and the dynamics stages on a helper, one block behind. The two keep
    /// separate state and each sees the same frames in the same order, so
    /// every sample and the chain's state afterwards are bit-identical to
    /// one thread, which is what happens with none. The limiter is not
    /// touched. Returns `false` when cancelled; the partly processed buffer
    /// must then be discarded. Auto gain staging's resolver captures the
    /// signal that reaches the limiter with it.
    // The website demo includes this file but renders on one thread.
    #[allow(dead_code)]
    pub(crate) fn process_stages_offline(
        &mut self,
        samples: &mut [f32],
        channels: usize,
        block_frames: usize,
        cancelled: &dyn Fn() -> bool,
        spare_threads: usize,
    ) -> bool {
        if channels == 0 || self.states.is_empty() {
            return true;
        }
        let block = block_frames.max(1) * channels;
        if spare_threads >= 1 {
            if let Some(completed) = self.stages_on_two_threads(samples, channels, block, cancelled)
            {
                return completed;
            }
        }
        for chunk in samples.chunks_mut(block) {
            if cancelled() {
                return false;
            }
            for frame in chunk.chunks_mut(channels) {
                self.process_frame_before_limiter(frame);
            }
        }
        true
    }

    /// EQ here, the dynamics stages on a helper thread. `None` (nothing
    /// processed) when the thread could not be started.
    #[allow(dead_code)]
    fn stages_on_two_threads(
        &mut self,
        samples: &mut [f32],
        channels: usize,
        block: usize,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<bool> {
        let Self {
            coeffs,
            states,
            gr_snapshots,
            ..
        } = self;
        let coeffs: &ChainCoeffs = coeffs;
        let gr_snapshots: &GrSnapshotSlots = gr_snapshots;
        let (mut eq, mut dynamics): (Vec<&mut EqChannelState>, Vec<&mut DynamicsChannelState>) =
            states
                .iter_mut()
                .map(|state| (&mut state.eq, &mut state.dynamics))
                .unzip();
        std::thread::scope(|scope| {
            let (to_dynamics, from_eq) = std::sync::mpsc::sync_channel::<&mut [f32]>(4);
            let dynamics_stage = std::thread::Builder::new()
                .name("capture-dynamics".into())
                .spawn_scoped(scope, move || {
                    for chunk in from_eq {
                        for frame in chunk.chunks_mut(channels) {
                            dynamics_frame(coeffs, &mut dynamics[..], gr_snapshots, frame);
                        }
                    }
                })
                .ok()?;
            let mut completed = true;
            for chunk in samples.chunks_mut(block) {
                if cancelled() {
                    completed = false;
                    break;
                }
                for frame in chunk.chunks_mut(channels) {
                    eq_frame(coeffs, &mut eq[..], frame);
                }
                if to_dynamics.send(chunk).is_err() {
                    completed = false;
                    break;
                }
            }
            drop(to_dynamics);
            if let Err(panic) = dynamics_stage.join() {
                std::panic::resume_unwind(panic);
            }
            Some(completed)
        })
    }

    /// Bulk delay the chain introduces: the limiter's lookahead ring buffer.
    /// Every other stage (EQ biquads, multiband compressor, transient shaper,
    /// width, saturation) is minimum-phase with no delay line, so this is the
    /// whole chain latency.
    pub fn latency_frames(&self) -> usize {
        self.limiter.lookahead_frames
    }

    /// End-of-render flush (RS-09 fix, 2026-07-03). The limiter is a
    /// `lookahead_frames` delay line: after the final input frame, the last
    /// `lookahead_frames` frames of real audio are still inside its ring
    /// buffer, and the first `lookahead_frames` output frames were silence
    /// (the ring warming up). Pre-fix, every offline render silently dropped
    /// that ~3 ms tail and shipped the ~3 ms silent lead-in.
    ///
    /// This pumps `latency_frames()` frames of silence through the FULL
    /// chain (so EQ/compressor ring-out lands in the tail too), appends the
    /// drained audio, then removes the same number of frames from the front
    /// — the output keeps the source's length and is sample-aligned with it.
    ///
    /// Offline render paths only: the live audition path keeps its
    /// (inaudible) 3 ms lookahead latency, as any realtime processor must.
    pub fn flush_render_tail(&mut self, samples: &mut [f32], channels: usize) {
        if channels == 0 || self.states.is_empty() {
            return;
        }
        let tail_len = self.latency_frames() * channels;
        if tail_len == 0 {
            return;
        }
        let mut tail = vec![0.0_f32; tail_len];
        self.process_interleaved(&mut tail, channels);
        // Equivalent to append(tail), then drain(..tail_len), without an
        // allocation that can double the whole track's retained capacity.
        // Short files contain their complete aligned output in the tail.
        let len = samples.len();
        if len <= tail_len {
            samples.copy_from_slice(&tail[tail_len - len..]);
        } else {
            samples.copy_within(tail_len.., 0);
            samples[len - tail_len..].copy_from_slice(&tail);
        }
    }

    pub fn reset_states(&mut self) {
        for state in self.states.iter_mut() {
            *state = ChannelState::default();
        }
        self.limiter.reset();
        self.handover_frames = 0;
    }
}

#[cfg(test)]
impl MasteringChain {
    /// Seconds spent in the EQ, dynamics and limiter stages rendering
    /// `samples` one stage after another on this thread (speed bench only).
    pub(crate) fn bench_stage_seconds(&mut self, samples: &mut [f32], channels: usize) -> [f64; 3] {
        let state_count = self.states.len();
        let Self {
            coeffs,
            states,
            limiter,
            gr_snapshots,
            post_ring,
            handover_frames,
        } = self;
        let coeffs: &ChainCoeffs = coeffs;
        let (mut eq, mut dynamics): (Vec<&mut EqChannelState>, Vec<&mut DynamicsChannelState>) =
            states
                .iter_mut()
                .map(|state| (&mut state.eq, &mut state.dynamics))
                .unzip();
        let mut back = BackHalf {
            coeffs,
            limiter,
            channels: state_count,
            post_ring,
            handover_frames,
        };
        let t = std::time::Instant::now();
        for frame in samples.chunks_mut(channels) {
            eq_frame(coeffs, &mut eq[..], frame);
        }
        let eq_s = t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        for frame in samples.chunks_mut(channels) {
            dynamics_frame(coeffs, &mut dynamics[..], gr_snapshots, frame);
        }
        let dynamics_s = t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        for frame in samples.chunks_mut(channels) {
            back.process_frame(frame);
        }
        [eq_s, dynamics_s, t.elapsed().as_secs_f64()]
    }
}

#[cfg(test)]
impl MasteringChain {
    pub(crate) fn allocation_fingerprint(&self) -> (usize, usize, usize) {
        (
            self.states.as_ptr() as usize,
            self.limiter.buffer.as_ptr() as usize,
            self.limiter.oldest_frame_buf.as_ptr() as usize,
        )
    }
}

// ============================================================================
// Tests — Phase 12.2 stereo width / M-S processing.
// `apply_width_stereo` is tested directly so the M/S math is pinned without
// having to drive samples through the full limiter lookahead. A separate
// integration test exercises the wiring inside `process_frame_inplace`.
// ============================================================================

#[cfg(test)]
mod reference_dynamics {
    //! The dynamics stage as it stood before 2026-12-08 (a logarithm per band,
    //! channel and frame; the saturation divisor per frame; a meter update per
    //! band and frame), kept verbatim as the exactness reference.
    use super::*;

    pub(super) fn reference_dynamics_frame<S: StageStates<DynamicsChannelState> + ?Sized>(
        coeffs: &ChainCoeffs,
        states: &mut S,
        gr_snapshots: &GrSnapshotSlots,
        frame: &mut [f32],
    ) {
        let channels = frame.len().min(states.count());
        if channels == 0 {
            return;
        }
        // Phase 12.2 — 3-band multiband downward compressor (LR4 split,
        // peak-detector envelope followers, soft 6 dB knee, auto makeup).
        // Position: between presence_air (end of EQ) and width (start of M/S
        // / saturation). Identity early-return when inactive — preserves
        // byte-equivalence with all existing real-fixture tests when the
        // slider is untouched.
        if coeffs.compression_active {
            reference_apply_multiband_compressor(coeffs, states, gr_snapshots, frame, channels);
        }
        // Transient shaping sits after the multiband compressor so Punch/Loud
        // can add attack without immediately feeding that lift into compressor
        // gain reduction. Musical tuning is still per-preset, but the topology
        // keeps the shaper's mechanical effect predictable.
        for (ch, sample) in frame.iter_mut().enumerate().take(channels) {
            let state = states.at(ch);
            if coeffs.transient_amount.abs() > 1.0e-5 {
                *sample = process_transient_shaper_sample(
                    *sample,
                    coeffs.transient_amount,
                    &mut state.transient_fast_env,
                    &mut state.transient_slow_env,
                    coeffs.transient_fast_attack_alpha,
                    coeffs.transient_fast_release_alpha,
                    coeffs.transient_slow_attack_alpha,
                    coeffs.transient_slow_release_alpha,
                );
            }
        }
        // Width: only meaningful for stereo. The `≈ 1` guard skips the M/S
        // dance when the user hasn't touched the slider, keeping the
        // mono-summed signal mathematically identical to the pre-Phase-12.2
        // chain output for backward compatibility with existing tests.
        if channels == 2 && (coeffs.width_side_scale - 1.0).abs() > 1.0e-5 {
            apply_width_stereo(frame, coeffs.width_side_scale);
        }
        // Pass 2: per-channel saturation. Pulled out of pass 1 so width can
        // sit between EQ and the non-linear stage.
        if coeffs.saturation_amount > 0.0 {
            let drive = 1.0 + coeffs.saturation_amount * 2.0;
            let denom = drive.tanh().max(1.0e-3);
            for sample in frame.iter_mut().take(channels) {
                *sample = (*sample * drive).tanh() / denom;
            }
        }
    }

    fn reference_apply_multiband_compressor<S: StageStates<DynamicsChannelState> + ?Sized>(
        coeffs: &ChainCoeffs,
        states: &mut S,
        gr_snapshots: &GrSnapshotSlots,
        frame: &mut [f32],
        channels: usize,
    ) {
        let mut bands: [[f32; 3]; 2] = [[0.0; 3]; 2];
        let ch_active = channels.min(2);
        for ch in 0..ch_active {
            let state = states.at(ch);
            let x = frame[ch];
            let low_a = state.comp_split.low_lp1.process(&coeffs.comp_low_lp, x);
            let low = state.comp_split.low_lp2.process(&coeffs.comp_low_lp, low_a);
            let m1 = state.comp_split.mid_hp1.process(&coeffs.comp_mid_hp, x);
            let m2 = state.comp_split.mid_hp2.process(&coeffs.comp_mid_hp, m1);
            let m3 = state.comp_split.mid_lp1.process(&coeffs.comp_mid_lp, m2);
            let mid = state.comp_split.mid_lp2.process(&coeffs.comp_mid_lp, m3);
            let h1 = state.comp_split.high_hp1.process(&coeffs.comp_high_hp, x);
            let high = state.comp_split.high_hp2.process(&coeffs.comp_high_hp, h1);
            bands[ch] = [low, mid, high];
        }

        let mut gain_lin: [[f32; 3]; 2] = [[1.0; 3]; 2];
        let mut max_gr_db_low: f32 = 0.0;
        let mut max_gr_db_mid: f32 = 0.0;
        let mut max_gr_db_high: f32 = 0.0;
        let knee = coeffs.comp_knee_db;
        let link = coeffs.comp_link_stereo;
        let band_params: [(f32, f32, f32, f32); 3] = [
            (
                coeffs.comp_low_threshold_db,
                coeffs.comp_low_ratio,
                coeffs.comp_low_attack_alpha,
                coeffs.comp_low_release_alpha,
            ),
            (
                coeffs.comp_mid_threshold_db,
                coeffs.comp_mid_ratio,
                coeffs.comp_mid_attack_alpha,
                coeffs.comp_mid_release_alpha,
            ),
            (
                coeffs.comp_high_threshold_db,
                coeffs.comp_high_ratio,
                coeffs.comp_high_attack_alpha,
                coeffs.comp_high_release_alpha,
            ),
        ];

        for b in 0..3 {
            let (thr_db, ratio, alpha_a, alpha_r) = band_params[b];
            let mut linked_x: f32 = 0.0;
            if link {
                for band in bands.iter().take(ch_active) {
                    let a = band[b].abs();
                    if a > linked_x {
                        linked_x = a;
                    }
                }
            }
            for (ch, band) in bands.iter().enumerate().take(ch_active) {
                let detector = if link { linked_x } else { band[b].abs() };
                let env_ref = match b {
                    0 => &mut states.at(ch).comp_low_env,
                    1 => &mut states.at(ch).comp_mid_env,
                    _ => &mut states.at(ch).comp_high_env,
                };
                let alpha = if detector > *env_ref {
                    alpha_a
                } else {
                    alpha_r
                };
                *env_ref = flush_denormal(alpha * (*env_ref) + (1.0 - alpha) * detector);
                let env = *env_ref;
                let env_db = if env <= 1.0e-7 {
                    -140.0
                } else {
                    20.0 * env.log10()
                };
                let half_knee = knee * 0.5;
                let gr_db = if env_db < thr_db - half_knee {
                    0.0
                } else if env_db > thr_db + half_knee {
                    (env_db - thr_db) * (1.0 - 1.0 / ratio)
                } else {
                    let x = env_db - (thr_db - half_knee);
                    // Quadratic soft knee: joins unity and the hard-knee
                    // curve with continuous value and slope. Multiplying
                    // hard-knee GR by a fade can reverse the output slope.
                    (1.0 - 1.0 / ratio) * x * x / (2.0 * knee)
                };
                let gr_abs = gr_db.max(0.0);
                // Phase A4 perf: skip the powf entirely when this band/
                // channel is sub-threshold (the dominant case on quiet
                // material — avoids ~6 powf calls per stereo frame at
                // 44.1k = ~265k powf/sec). When reduction IS happening,
                // use exp(g * LN10/20) instead of powf — exp is ~2× faster
                // than powf for non-trivial bases.
                let g_lin = if gr_abs <= 0.0 {
                    1.0
                } else {
                    const DB_TO_LIN: f32 = std::f32::consts::LN_10 / 20.0;
                    (-gr_abs * DB_TO_LIN).exp()
                };
                gain_lin[ch][b] = g_lin;
                match b {
                    0 => {
                        if gr_abs > max_gr_db_low {
                            max_gr_db_low = gr_abs;
                        }
                    }
                    1 => {
                        if gr_abs > max_gr_db_mid {
                            max_gr_db_mid = gr_abs;
                        }
                    }
                    _ => {
                        if gr_abs > max_gr_db_high {
                            max_gr_db_high = gr_abs;
                        }
                    }
                }
            }
        }

        for ch in 0..ch_active {
            let [low, mid, high] = bands[ch];
            let y = low * gain_lin[ch][0] * coeffs.comp_low_makeup_lin
                + mid * gain_lin[ch][1] * coeffs.comp_mid_makeup_lin
                + high * gain_lin[ch][2] * coeffs.comp_high_makeup_lin;
            frame[ch] = y;
        }

        use std::sync::atomic::Ordering;
        let to_u = |db: f32| (db.max(0.0) * 100.0) as u32;
        gr_snapshots
            .low
            .fetch_max(to_u(max_gr_db_low), Ordering::Relaxed);
        gr_snapshots
            .mid
            .fetch_max(to_u(max_gr_db_mid), Ordering::Relaxed);
        gr_snapshots
            .high
            .fetch_max(to_u(max_gr_db_high), Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_place_tail_flush_matches_append_drain_without_growing_track_allocation() {
        let settings = flush_test_settings();
        for rate in [44100, 48000, 96000] {
            for channels in [1, 2] {
                let latency = MasteringChain::new(rate, channels, &settings).latency_frames();
                for frames in [0, 1, latency - 1, latency, latency + 1, 24001] {
                    let source: Vec<f32> = (0..frames * channels)
                        .map(|i| (i as f32 * 0.47).sin() * 0.9)
                        .collect();
                    let mut expected = source.clone();
                    let mut actual = source;
                    let mut old_chain = MasteringChain::new(rate, channels, &settings);
                    let mut new_chain = MasteringChain::new(rate, channels, &settings);
                    old_chain.process_interleaved(&mut expected, channels);
                    new_chain.process_interleaved(&mut actual, channels);
                    let pointer = actual.as_ptr();
                    let capacity = actual.capacity();
                    let mut tail = vec![0.; latency * channels];
                    old_chain.process_interleaved(&mut tail, channels);
                    expected.extend_from_slice(&tail);
                    expected.drain(..latency * channels);
                    new_chain.flush_render_tail(&mut actual, channels);
                    assert_eq!(
                        actual.iter().map(|s| s.to_bits()).collect::<Vec<_>>(),
                        expected.iter().map(|s| s.to_bits()).collect::<Vec<_>>()
                    );
                    assert_eq!(actual.capacity(), capacity);
                    assert_eq!(actual.as_ptr(), pointer);
                }
            }
        }
    }

    fn approx_eq(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    /// U13 — the manual-override clamps must be incapable of altering preset
    /// calibration.
    ///
    /// The clamps are applied only in the manual branch, so the preset branch
    /// is structurally safe. But a manual session that has NOT set a given
    /// band/parameter falls back to the preset's own value and that fallback
    /// does pass through the clamp. This test proves every factory preset
    /// already sits inside the bounds, so the fallback is a no-op today — and,
    /// more importantly, it turns any future retune that walks a preset outside
    /// the UI range into a loud failure here instead of a silent clamp.
    #[test]
    fn preset_compressor_values_sit_inside_the_manual_override_bounds() {
        let presets = [
            ("universal", Preset::Universal),
            ("clarity", Preset::Clarity),
            ("tape", Preset::Tape),
            ("spatial", Preset::Spatial),
            ("oomph", Preset::Oomph),
            ("warmth", Preset::Warmth),
            ("punch", Preset::Punch),
            ("loud", Preset::Loud),
        ];

        for (name, preset) in presets {
            let cal = preset_calibration(&preset);

            assert!(
                (MANUAL_COMP_THRESHOLD_DB_MIN..=MANUAL_COMP_THRESHOLD_DB_MAX)
                    .contains(&cal.compressor_threshold_dbfs),
                "preset {name} threshold {} is outside the manual bound \
                 [{MANUAL_COMP_THRESHOLD_DB_MIN}, {MANUAL_COMP_THRESHOLD_DB_MAX}] — a manual \
                 session falling back to it would be silently clamped",
                cal.compressor_threshold_dbfs,
            );
            assert!(
                (MANUAL_COMP_RATIO_MIN..=MANUAL_COMP_RATIO_MAX).contains(&cal.compressor_ratio),
                "preset {name} ratio {} is outside the manual bound \
                 [{MANUAL_COMP_RATIO_MIN}, {MANUAL_COMP_RATIO_MAX}]",
                cal.compressor_ratio,
            );
            assert!(
                (MANUAL_COMP_ATTACK_MS_MIN..=MANUAL_COMP_ATTACK_MS_MAX)
                    .contains(&cal.compressor_attack_ms),
                "preset {name} attack {} ms is outside the manual bound \
                 [{MANUAL_COMP_ATTACK_MS_MIN}, {MANUAL_COMP_ATTACK_MS_MAX}]",
                cal.compressor_attack_ms,
            );
            assert!(
                (MANUAL_COMP_RELEASE_MS_MIN..=MANUAL_COMP_RELEASE_MS_MAX)
                    .contains(&cal.compressor_release_ms),
                "preset {name} release {} ms is outside the manual bound \
                 [{MANUAL_COMP_RELEASE_MS_MIN}, {MANUAL_COMP_RELEASE_MS_MAX}]",
                cal.compressor_release_ms,
            );
        }
    }

    /// 2026-07-06 audit: during warmup the ring's oldest WRITTEN frame is
    /// slot 0, not `head_frame` (which points at the next unwritten slot) —
    /// the old anchoring read unwritten zeros and left the inter-sample-peak
    /// scan inert for the first lookahead window of every stream.
    #[test]
    fn limiter_frame_sample_reads_written_frames_during_warmup() {
        let mut lim = Limiter::new(48_000, 1, -1.0, 5.0, 50.0);
        assert!(
            lim.lookahead_frames > 8,
            "test needs a warmup window larger than the pushed frames"
        );
        let values = [0.1_f32, -0.2, 0.3, -0.4, 0.5];
        for &v in &values {
            let mut frame = [v];
            lim.process_frame_inplace(&mut frame);
        }
        assert_eq!(lim.filled_frames, values.len());
        for (f, &v) in values.iter().enumerate() {
            assert_eq!(
                lim.frame_sample(f, 0),
                v,
                "logical offset {f} must read the {f}-th written sample during warmup"
            );
        }
    }

    /// 2026-07-06 audit: exponentially decaying states settled into f32
    /// subnormals during silence (no FTZ in Rust), spiking per-sample cost on
    /// older x86 exactly when the signal is quiet. States must flush to EXACT
    /// zero once below any level that survives the WAV path.
    #[test]
    fn decaying_states_flush_to_exact_zero_instead_of_denormals() {
        assert_eq!(flush_denormal(1.0e-21), 0.0);
        assert_eq!(flush_denormal(-1.0e-21), 0.0);
        assert_eq!(flush_denormal(1.0e-19), 1.0e-19);
        assert_eq!(flush_denormal(-0.5), -0.5);

        // Behavioral: an impulse followed by silence must settle the biquad
        // state to exact zero, not an ever-decaying subnormal tail.
        let coeffs = BiquadCoeffs::peaking(44_100.0, 1_000.0, 1.0, 6.0);
        let mut st = BiquadState::default();
        st.process(&coeffs, 1.0);
        for _ in 0..200_000 {
            st.process(&coeffs, 0.0);
        }
        assert_eq!(st.z1, 0.0, "z1 must flush to exact zero during silence");
        assert_eq!(st.z2, 0.0, "z2 must flush to exact zero during silence");
    }

    fn push_biquad_bits(out: &mut Vec<u32>, c: &BiquadCoeffs) {
        out.extend([
            c.b0.to_bits(),
            c.b1.to_bits(),
            c.b2.to_bits(),
            c.a1.to_bits(),
            c.a2.to_bits(),
        ]);
    }

    fn chain_coeff_signature(c: &ChainCoeffs) -> Vec<u32> {
        let mut out = Vec::new();
        for b in [
            &c.sub_highpass,
            &c.sub,
            &c.low,
            &c.low_mid,
            &c.mid,
            &c.high_mid,
            &c.high,
            &c.sparkle,
            &c.warmth,
            &c.presence_air,
            &c.comp_low_lp,
            &c.comp_mid_hp,
            &c.comp_mid_lp,
            &c.comp_high_hp,
        ] {
            push_biquad_bits(&mut out, b);
        }
        out.extend([
            c.transient_amount.to_bits(),
            c.transient_fast_attack_alpha.to_bits(),
            c.transient_fast_release_alpha.to_bits(),
            c.transient_slow_attack_alpha.to_bits(),
            c.transient_slow_release_alpha.to_bits(),
            c.input_gain_lin.to_bits(),
            c.saturation_amount.to_bits(),
            c.ceiling_lin.to_bits(),
            c.user_output_gain_lin.to_bits(),
            c.volume_match_gain_lin.to_bits(),
            c.export_landing_gain_lin.to_bits(),
            c.width_side_scale.to_bits(),
            c.compression_active as u32,
            c.comp_low_threshold_db.to_bits(),
            c.comp_low_ratio.to_bits(),
            c.comp_low_attack_alpha.to_bits(),
            c.comp_low_release_alpha.to_bits(),
            c.comp_low_makeup_db.to_bits(),
            c.comp_low_makeup_lin.to_bits(),
            c.comp_mid_threshold_db.to_bits(),
            c.comp_mid_ratio.to_bits(),
            c.comp_mid_attack_alpha.to_bits(),
            c.comp_mid_release_alpha.to_bits(),
            c.comp_mid_makeup_db.to_bits(),
            c.comp_mid_makeup_lin.to_bits(),
            c.comp_high_threshold_db.to_bits(),
            c.comp_high_ratio.to_bits(),
            c.comp_high_attack_alpha.to_bits(),
            c.comp_high_release_alpha.to_bits(),
            c.comp_high_makeup_db.to_bits(),
            c.comp_high_makeup_lin.to_bits(),
            c.comp_knee_db.to_bits(),
            c.comp_link_stereo as u32,
        ]);
        out
    }

    struct AdaptiveGateReset(bool);

    impl Drop for AdaptiveGateReset {
        fn drop(&mut self) {
            crate::guardrails::set_adaptive_compression_enabled(self.0);
        }
    }

    fn adaptive_gate_for_test(enabled: bool) -> AdaptiveGateReset {
        let previous = crate::guardrails::set_adaptive_compression_enabled(enabled);
        AdaptiveGateReset(previous)
    }

    fn maximum_compression_guards() -> crate::guardrails::CompressionGuards {
        crate::guardrails::CompressionGuards {
            low: crate::guardrails::BandCompressionGuard {
                density_mult: 0.55,
                threshold_lift_db: 4.0,
                ratio_mult: 0.65,
            },
            mid: crate::guardrails::BandCompressionGuard {
                density_mult: 0.55,
                threshold_lift_db: 4.0,
                ratio_mult: 0.65,
            },
            high: crate::guardrails::BandCompressionGuard {
                density_mult: 0.55,
                threshold_lift_db: 4.0,
                ratio_mult: 0.65,
            },
            stand_down: 1.0,
            reasons: vec![crate::guardrails::GuardReason::AlreadyMastered],
        }
    }

    /// Magnitude (in dB) of a biquad's frequency response at a given Hz value.
    /// Evaluates the transfer function `H(z) = (b0 + b1*z^-1 + b2*z^-2) /
    /// (1 + a1*z^-1 + a2*z^-2)` at `z = e^(j*omega)` where `omega = 2*pi*f/sr`.
    /// Used to verify shelf gain at well-below-corner and well-above-corner
    /// frequencies without running audio through the chain.
    fn biquad_magnitude_db_at(c: &BiquadCoeffs, freq_hz: f32, sample_rate: f32) -> f32 {
        let omega = 2.0 * std::f32::consts::PI * freq_hz / sample_rate;
        let cos_o = omega.cos();
        let sin_o = omega.sin();
        let z1_re = cos_o;
        let z1_im = -sin_o;
        let z2_re = z1_re * z1_re - z1_im * z1_im;
        let z2_im = 2.0 * z1_re * z1_im;
        let num_re = c.b0 + c.b1 * z1_re + c.b2 * z2_re;
        let num_im = c.b1 * z1_im + c.b2 * z2_im;
        let den_re = 1.0 + c.a1 * z1_re + c.a2 * z2_re;
        let den_im = c.a1 * z1_im + c.a2 * z2_im;
        let num_mag = (num_re * num_re + num_im * num_im).sqrt();
        let den_mag = (den_re * den_re + den_im * den_im).sqrt();
        20.0 * (num_mag / den_mag).log10()
    }

    fn cascaded_magnitude_db_at(
        c: &BiquadCoeffs,
        stages: usize,
        freq_hz: f32,
        sample_rate: f32,
    ) -> f32 {
        biquad_magnitude_db_at(c, freq_hz, sample_rate) * stages as f32
    }

    #[test]
    fn preset_highpass_cutoffs_are_mastering_subsonic_or_neutral_custom() {
        let presets = [
            PRESET_UNIVERSAL,
            PRESET_CLARITY,
            PRESET_TAPE,
            PRESET_SPATIAL,
            PRESET_OOMPH,
            PRESET_WARMTH,
            PRESET_PUNCH,
            PRESET_LOUD,
        ];
        for preset in presets {
            assert!(
                (20.0..=40.0).contains(&preset.highpass_hz),
                "preset HPF must stay in the mastering subsonic range, got {}",
                preset.highpass_hz
            );
        }
        assert_eq!(PRESET_CUSTOM_NEUTRAL.highpass_hz, 0.0);
    }

    #[test]
    fn preset_highpass_is_lr4_subsonic_filter_before_eq() {
        let mut settings = default_master_settings();
        settings.preset = Preset::Universal;
        let coeffs = ChainCoeffs::from_settings(48_000, &settings);

        let sub_10_hz = cascaded_magnitude_db_at(&coeffs.sub_highpass, 2, 10.0, 48_000.0);
        let audible_100_hz = cascaded_magnitude_db_at(&coeffs.sub_highpass, 2, 100.0, 48_000.0);

        assert!(
            sub_10_hz < -25.0,
            "Universal HPF should strongly attenuate 10 Hz rumble, got {sub_10_hz:.2} dB"
        );
        assert!(
            audible_100_hz.abs() < 0.2,
            "Universal HPF should leave 100 Hz essentially intact, got {audible_100_hz:.2} dB"
        );
    }

    #[test]
    fn custom_highpass_is_identity() {
        let mut settings = default_master_settings();
        settings.preset = Preset::Custom {
            id: "neutral".into(),
        };
        let coeffs = ChainCoeffs::from_settings(48_000, &settings);
        assert!(approx_eq(coeffs.sub_highpass.b0, 1.0, 1e-6));
        assert!(approx_eq(coeffs.sub_highpass.b1, 0.0, 1e-6));
        assert!(approx_eq(coeffs.sub_highpass.b2, 0.0, 1e-6));
    }

    /// Regression (adversarial type review 2026-06-03): user EQ band dB values
    /// reach the biquad builders straight off `MasteringSettings` with no serde
    /// range check, so a hand-built / stale / API payload can carry a non-finite
    /// or absurd gain. `10.0_f32.powf(1e30 / 40.0)` overflows to `+inf`, which
    /// poisons the coefficients and turns every downstream sample into NaN. The
    /// builders must instead collapse a non-finite gain to identity and keep an
    /// absurd finite gain's coefficients finite.
    #[test]
    fn biquad_builders_reject_non_finite_and_absurd_gain() {
        let sr = 48_000.0;
        let is_identity = |c: &BiquadCoeffs| {
            approx_eq(c.b0, 1.0, 1e-6)
                && approx_eq(c.b1, 0.0, 1e-6)
                && approx_eq(c.b2, 0.0, 1e-6)
                && approx_eq(c.a1, 0.0, 1e-6)
                && approx_eq(c.a2, 0.0, 1e-6)
        };
        let all_finite = |c: &BiquadCoeffs| {
            c.b0.is_finite()
                && c.b1.is_finite()
                && c.b2.is_finite()
                && c.a1.is_finite()
                && c.a2.is_finite()
        };

        for &bad in &[f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(
                is_identity(&BiquadCoeffs::peaking(sr, 1_000.0, 0.9, bad)),
                "peaking must collapse a non-finite gain ({bad}) to identity"
            );
            assert!(
                is_identity(&BiquadCoeffs::low_shelf(sr, 120.0, bad, 0.7)),
                "low_shelf must collapse a non-finite gain ({bad}) to identity"
            );
            assert!(
                is_identity(&BiquadCoeffs::high_shelf(sr, 8_000.0, bad, 0.7)),
                "high_shelf must collapse a non-finite gain ({bad}) to identity"
            );
        }

        // An absurd finite gain (e.g. a malformed 1e30 dB payload) used to
        // overflow 10^(g/40) to +inf; it must now produce finite coefficients.
        for &huge in &[1.0e30_f32, -1.0e30_f32] {
            assert!(
                all_finite(&BiquadCoeffs::peaking(sr, 1_000.0, 0.9, huge)),
                "peaking coeffs must stay finite for an absurd gain ({huge})"
            );
            assert!(
                all_finite(&BiquadCoeffs::low_shelf(sr, 120.0, huge, 0.7)),
                "low_shelf coeffs must stay finite for an absurd gain ({huge})"
            );
            assert!(
                all_finite(&BiquadCoeffs::high_shelf(sr, 8_000.0, huge, 0.7)),
                "high_shelf coeffs must stay finite for an absurd gain ({huge})"
            );
        }

        // A normal in-range gain still builds a real (non-identity) filter.
        let normal = BiquadCoeffs::peaking(sr, 1_000.0, 0.9, 6.0);
        assert!(
            all_finite(&normal) && !is_identity(&normal),
            "a +6 dB peak must still produce a real filter"
        );
    }

    #[test]
    fn preset_transient_punch_wires_into_chain_coefficients() {
        let mut punch = default_master_settings();
        punch.preset = Preset::Punch;
        punch.intensity = 0.5;
        let punch_coeffs = ChainCoeffs::from_settings(48_000, &punch);

        let mut warmth = default_master_settings();
        warmth.preset = Preset::Warmth;
        warmth.intensity = 0.5;
        let warmth_coeffs = ChainCoeffs::from_settings(48_000, &warmth);

        let mut custom = default_master_settings();
        custom.preset = Preset::Custom {
            id: "neutral".into(),
        };
        let custom_coeffs = ChainCoeffs::from_settings(48_000, &custom);

        assert!(
            punch_coeffs.transient_amount > 0.1,
            "Punch should carry a positive transient amount, got {}",
            punch_coeffs.transient_amount
        );
        assert!(
            warmth_coeffs.transient_amount < -0.04,
            "Warmth should carry a softened transient amount, got {}",
            warmth_coeffs.transient_amount
        );
        assert!(approx_eq(custom_coeffs.transient_amount, 0.0, 1e-6));
    }

    #[test]
    fn transient_shaper_positive_amount_boosts_attack() {
        let mut fast = 0.0;
        let mut slow = 0.0;
        let fast_attack = alpha_from_time_ms(48_000.0, 1.0);
        let fast_release = alpha_from_time_ms(48_000.0, 35.0);
        let slow_attack = alpha_from_time_ms(48_000.0, 15.0);
        let slow_release = alpha_from_time_ms(48_000.0, 140.0);

        let out = process_transient_shaper_sample(
            0.5,
            0.2,
            &mut fast,
            &mut slow,
            fast_attack,
            fast_release,
            slow_attack,
            slow_release,
        );

        assert!(
            out > 0.5,
            "positive transient amount should boost an attack, got input 0.5 output {out}"
        );
    }

    #[test]
    fn transient_shaper_negative_amount_softens_attack() {
        let mut fast = 0.0;
        let mut slow = 0.0;
        let fast_attack = alpha_from_time_ms(48_000.0, 1.0);
        let fast_release = alpha_from_time_ms(48_000.0, 35.0);
        let slow_attack = alpha_from_time_ms(48_000.0, 15.0);
        let slow_release = alpha_from_time_ms(48_000.0, 140.0);

        let out = process_transient_shaper_sample(
            0.5,
            -0.2,
            &mut fast,
            &mut slow,
            fast_attack,
            fast_release,
            slow_attack,
            slow_release,
        );

        assert!(
            out < 0.5,
            "negative transient amount should soften an attack, got input 0.5 output {out}"
        );
    }

    /// Width 0 collapses the stereo image to mono. For an L = sine, R = -sine
    /// input (pure-side signal), this means both channels go to zero.
    #[test]
    fn apply_width_stereo_zero_collapses_to_mono() {
        let mut frame = [0.5f32, -0.5];
        apply_width_stereo(&mut frame, 0.0);
        assert!(
            approx_eq(frame[0], frame[1], 1e-6),
            "width=0 must produce L == R, got L={} R={}",
            frame[0],
            frame[1],
        );
        // Mid of (0.5, -0.5) is 0, so the mono signal is zero.
        assert!(
            frame[0].abs() < 1e-6,
            "L=-R input + width=0 should be silence, got {}",
            frame[0]
        );
    }

    /// Width 1.0 is exactly identity for any stereo input.
    #[test]
    fn apply_width_stereo_one_is_identity() {
        let mut frame = [0.3f32, -0.7];
        apply_width_stereo(&mut frame, 1.0);
        assert!(
            approx_eq(frame[0], 0.3, 1e-6),
            "L drift at width=1: got {}",
            frame[0]
        );
        assert!(
            approx_eq(frame[1], -0.7, 1e-6),
            "R drift at width=1: got {}",
            frame[1]
        );
    }

    /// Width 1.5 amplifies the side component. Hand-computed expected values
    /// pinned: L=0.3, R=-0.7 → mid=-0.2, side=0.5; after 1.5× → side=0.75 →
    /// L=0.55, R=-0.95.
    #[test]
    fn apply_width_stereo_one_point_five_amplifies_side() {
        let mut frame = [0.3f32, -0.7];
        apply_width_stereo(&mut frame, 1.5);
        assert!(
            approx_eq(frame[0], 0.55, 1e-6),
            "L at width=1.5: expected 0.55, got {}",
            frame[0]
        );
        assert!(
            approx_eq(frame[1], -0.95, 1e-6),
            "R at width=1.5: expected -0.95, got {}",
            frame[1]
        );
    }

    /// Mid-only signal (L = R) must be unchanged regardless of width.
    /// Confirms width adjusts only the side component.
    #[test]
    fn apply_width_stereo_does_not_touch_pure_mid_signal() {
        for &w in &[0.0_f32, 0.5, 1.0, 1.5, 2.0] {
            let mut frame = [0.42f32, 0.42];
            apply_width_stereo(&mut frame, w);
            assert!(
                approx_eq(frame[0], 0.42, 1e-6) && approx_eq(frame[1], 0.42, 1e-6),
                "pure-mid signal changed under width={}, got L={} R={}",
                w,
                frame[0],
                frame[1],
            );
        }
    }

    /// Mono frame (length 1) is a no-op — guard prevents indexing past the
    /// frame's length.
    #[test]
    fn apply_width_stereo_no_op_on_mono_frame() {
        let mut frame = [0.7f32];
        apply_width_stereo(&mut frame, 0.0);
        assert!(approx_eq(frame[0], 0.7, 1e-6));
    }

    /// ChainCoeffs maps `Advanced.width = None` to a neutral side scale of 1.0
    /// — the slider being untouched must never alter the stereo image.
    #[test]
    fn chain_coeffs_default_width_is_neutral() {
        let settings = MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings::default(),
        };
        let c = ChainCoeffs::from_settings(44_100, &settings);
        assert!(
            approx_eq(c.width_side_scale, 1.0, 1e-6),
            "untouched Advanced.width should map to 1.0, got {}",
            c.width_side_scale
        );
    }

    /// Out-of-range user width values are clamped, not honored — a 5.0 user
    /// value can't push the side past 2× (which is already the wide end of
    /// what mastering plugins typically expose).
    #[test]
    fn chain_coeffs_clamps_width_into_safe_range() {
        let base = MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings {
                width: Some(5.0),
                ..AdvancedSettings::default()
            },
        };
        let c = ChainCoeffs::from_settings(44_100, &base);
        assert!(
            approx_eq(c.width_side_scale, 2.0, 1e-6),
            "user width=5.0 should clamp to 2.0, got {}",
            c.width_side_scale
        );

        let mut neg = base.clone();
        neg.advanced.width = Some(-1.0);
        let c_neg = ChainCoeffs::from_settings(44_100, &neg);
        assert!(
            approx_eq(c_neg.width_side_scale, 0.0, 1e-6),
            "user width=-1.0 should clamp to 0.0, got {}",
            c_neg.width_side_scale
        );
    }

    /// Neutral-ish mono settings for the flush tests: Custom preset, zero
    /// EQ, zero intensity — the chain is near-transparent apart from the
    /// limiter's lookahead delay.
    fn flush_test_settings() -> MasteringSettings {
        MasteringSettings {
            preset: Preset::Custom {
                id: "flush".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings::default(),
        }
    }

    /// RS-09 proof: an impulse on the FINAL frame of a render must survive.
    /// Pre-fix, the last `lookahead_frames` (~3 ms) of every render stayed
    /// inside the limiter's ring buffer and were silently dropped — this
    /// impulse never appeared in the output at all.
    #[test]
    fn render_flush_recovers_the_final_three_milliseconds() {
        let settings = flush_test_settings();
        let mut chain = MasteringChain::new(48_000, 1, &settings);
        let n = 4_800;
        let mut samples = vec![0.0_f32; n];
        samples[n - 1] = 0.5;
        chain.process_interleaved(&mut samples, 1);
        let peak_before_flush = samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(
            peak_before_flush < 0.05,
            "precondition: without the flush the tail impulse is stuck in \
             the lookahead ring (found peak {peak_before_flush})",
        );
        chain.flush_render_tail(&mut samples, 1);
        assert_eq!(samples.len(), n, "flush must preserve render length");
        let peak = samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(
            peak > 0.25,
            "final-frame impulse must survive the render, got peak {peak}",
        );
    }

    /// RS-09 alignment proof: after the flush, output is sample-aligned
    /// with the source (no ~3 ms silent lead-in shifting everything late).
    #[test]
    fn render_flush_keeps_output_sample_aligned() {
        let settings = flush_test_settings();
        let mut chain = MasteringChain::new(48_000, 1, &settings);
        let n = 4_800;
        let k = 1_000;
        let mut samples = vec![0.0_f32; n];
        samples[k] = 0.5;
        chain.process_interleaved(&mut samples, 1);
        chain.flush_render_tail(&mut samples, 1);
        let argmax = samples
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .map(|(i, _)| i)
            .unwrap();
        assert!(
            (argmax as i64 - k as i64).abs() <= 4,
            "impulse should stay at frame {k} after the flush, found peak at {argmax}",
        );
    }

    /// A source SHORTER than the lookahead window must still come out with
    /// its own length and its real content (pre-fix it rendered as pure
    /// silence — every sample was still in the ring when the render ended).
    #[test]
    fn render_flush_handles_sources_shorter_than_the_lookahead() {
        let settings = flush_test_settings();
        let mut chain = MasteringChain::new(48_000, 1, &settings);
        // 50 frames ≪ 144-frame lookahead at 48 kHz.
        let n = 50;
        let mut samples = vec![0.3_f32; n];
        chain.process_interleaved(&mut samples, 1);
        chain.flush_render_tail(&mut samples, 1);
        assert_eq!(samples.len(), n);
        let peak = samples.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(
            peak > 0.1,
            "sub-lookahead source must not render as silence, got peak {peak}",
        );
    }

    /// End-to-end: drive a stereo (L=sine, R=-sine) signal through the chain
    /// with width=0, neutral preset, neutral EQ, no saturation. After the
    /// limiter lookahead, the output should be silent because the M/S
    /// transform collapsed the pure-side signal to mono and mid is zero.
    #[test]
    fn process_frame_applies_width_inside_full_chain() {
        let settings = MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings {
                width: Some(0.0),
                ..AdvancedSettings::default()
            },
        };
        let mut chain = MasteringChain::new(44_100, 2, &settings);
        let mut last = [0.0f32, 0.0];
        for n in 0..2_048 {
            // Pure-side signal: L = +sine, R = -sine.
            let s = 0.4 * (n as f32 * 2.0 * std::f32::consts::PI * 1000.0 / 44_100.0).sin();
            let mut frame = [s, -s];
            chain.process_frame_inplace(&mut frame);
            last = [frame[0], frame[1]];
        }
        // After the limiter's 3 ms lookahead (~132 frames) the chain's output
        // should reflect the M/S collapse: both channels at silence.
        assert!(
            last[0].abs() < 1e-3,
            "width=0 inside chain should silence pure-side signal, got L={}",
            last[0]
        );
        assert!(
            last[1].abs() < 1e-3,
            "width=0 inside chain should silence pure-side signal, got R={}",
            last[1]
        );
    }

    /// Companion: with width=1.0 the same pure-side signal must NOT be
    /// silenced — proves the silence in the prior test is from width=0, not
    /// some upstream bug.
    #[test]
    fn process_frame_with_neutral_width_preserves_side_signal() {
        let settings = MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings {
                width: Some(1.0),
                ..AdvancedSettings::default()
            },
        };
        let mut chain = MasteringChain::new(44_100, 2, &settings);
        let mut peak_l = 0.0f32;
        let mut peak_r = 0.0f32;
        for n in 0..2_048 {
            let s = 0.4 * (n as f32 * 2.0 * std::f32::consts::PI * 1000.0 / 44_100.0).sin();
            let mut frame = [s, -s];
            chain.process_frame_inplace(&mut frame);
            if frame[0].abs() > peak_l {
                peak_l = frame[0].abs();
            }
            if frame[1].abs() > peak_r {
                peak_r = frame[1].abs();
            }
        }
        assert!(
            peak_l > 0.1 && peak_r > 0.1,
            "width=1 must pass the side signal through, got peak L={} R={}",
            peak_l,
            peak_r
        );
    }

    /// Phase 12.2 — warmth control. When `Advanced.warmth = None`, the chain's
    /// warmth biquad must be identity (b0 = 1.0, all other coeffs ~0) so the
    /// untouched-slider path is byte-equivalent to the pre-slice chain output.
    #[test]
    fn warmth_default_is_identity() {
        let settings = MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings::default(),
        };
        let c = ChainCoeffs::from_settings(44_100, &settings);
        assert!(
            approx_eq(c.warmth.b0, 1.0, 1e-6),
            "warmth.b0 should be 1.0, got {}",
            c.warmth.b0
        );
        assert!(
            approx_eq(c.warmth.b1, 0.0, 1e-6),
            "warmth.b1 should be 0.0, got {}",
            c.warmth.b1
        );
        assert!(
            approx_eq(c.warmth.b2, 0.0, 1e-6),
            "warmth.b2 should be 0.0, got {}",
            c.warmth.b2
        );
        assert!(
            approx_eq(c.warmth.a1, 0.0, 1e-6),
            "warmth.a1 should be 0.0, got {}",
            c.warmth.a1
        );
        assert!(
            approx_eq(c.warmth.a2, 0.0, 1e-6),
            "warmth.a2 should be 0.0, got {}",
            c.warmth.a2
        );
    }

    /// Phase 12.2 — warmth control. Slider at 1.0 must lift the 300 Hz low
    /// frequencies by close to the design's max of +4 dB and leave the high
    /// frequencies near 0 dB. Pins both the magnitude AND the shelf shape.
    #[test]
    fn warmth_at_one_lifts_300hz_band() {
        let settings = MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings {
                warmth: Some(1.0),
                ..AdvancedSettings::default()
            },
        };
        let c = ChainCoeffs::from_settings(44_100, &settings);

        let gain_low = biquad_magnitude_db_at(&c.warmth, 100.0, 44_100.0);
        assert!(
            gain_low > 3.0,
            "warmth=1.0 should give >+3 dB at 100 Hz (below shelf corner), got {} dB",
            gain_low
        );

        let gain_high = biquad_magnitude_db_at(&c.warmth, 5_000.0, 44_100.0);
        assert!(
            gain_high.abs() < 0.5,
            "warmth=1.0 should leave 5 kHz near 0 dB, got {} dB",
            gain_high
        );
    }

    /// Phase 12.2 — warmth control clamping. Out-of-range slider values (5.0,
    /// -1.0) must clamp into [0, 1] before mapping to dB, so a runaway value
    /// can't push the shelf past +4 dB or invert gain.
    #[test]
    fn chain_coeffs_clamps_warmth_into_range() {
        let make = |w: f32| MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings {
                warmth: Some(w),
                ..AdvancedSettings::default()
            },
        };
        let c_high = ChainCoeffs::from_settings(44_100, &make(5.0));
        let c_max = ChainCoeffs::from_settings(44_100, &make(1.0));
        assert!(
            approx_eq(c_high.warmth.b0, c_max.warmth.b0, 1e-6),
            "warmth=5.0 should clamp to 1.0 (b0 mismatch: {} vs {})",
            c_high.warmth.b0,
            c_max.warmth.b0
        );

        let c_neg = ChainCoeffs::from_settings(44_100, &make(-1.0));
        let c_zero = ChainCoeffs::from_settings(44_100, &make(0.0));
        assert!(
            approx_eq(c_neg.warmth.b0, c_zero.warmth.b0, 1e-6),
            "warmth=-1.0 should clamp to 0.0 (b0 mismatch: {} vs {})",
            c_neg.warmth.b0,
            c_zero.warmth.b0
        );
    }

    /// Phase 12.2 — presence_air control. Default `None` must produce an
    /// identity biquad, matching the warmth default contract.
    #[test]
    fn presence_air_default_is_identity() {
        let settings = MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings::default(),
        };
        let c = ChainCoeffs::from_settings(44_100, &settings);
        assert!(
            approx_eq(c.presence_air.b0, 1.0, 1e-6),
            "presence_air.b0 should be 1.0, got {}",
            c.presence_air.b0
        );
        assert!(approx_eq(c.presence_air.b1, 0.0, 1e-6));
        assert!(approx_eq(c.presence_air.b2, 0.0, 1e-6));
        assert!(approx_eq(c.presence_air.a1, 0.0, 1e-6));
        assert!(approx_eq(c.presence_air.a2, 0.0, 1e-6));
    }

    /// Phase 12.2 — presence_air control. Slider at 1.0 must lift the 10 kHz
    /// high frequencies by close to +4 dB and leave the low frequencies near
    /// 0 dB. Mirror-image of the warmth test.
    #[test]
    fn presence_air_at_one_lifts_10khz_band() {
        let settings = MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings {
                presence_air: Some(1.0),
                ..AdvancedSettings::default()
            },
        };
        let c = ChainCoeffs::from_settings(44_100, &settings);

        let gain_high = biquad_magnitude_db_at(&c.presence_air, 18_000.0, 44_100.0);
        assert!(
            gain_high > 3.0,
            "presence_air=1.0 should give >+3 dB at 18 kHz (above shelf corner), got {} dB",
            gain_high
        );

        let gain_low = biquad_magnitude_db_at(&c.presence_air, 1_000.0, 44_100.0);
        assert!(
            gain_low.abs() < 0.5,
            "presence_air=1.0 should leave 1 kHz near 0 dB, got {} dB",
            gain_low
        );
    }

    // ====================================================================
    // Phase 12.2 — multiband compressor tests. Closed-form math where
    // possible; otherwise pin behavior by feeding known-amplitude steady
    // signals through `MasteringChain` and observing steady-state output.
    // ====================================================================

    fn default_master_settings() -> MasteringSettings {
        MasteringSettings {
            preset: Preset::Custom {
                id: "t".to_string(),
            },
            intensity: 0.0,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings::default(),
        }
    }

    #[test]
    fn live_coeff_update_applies_the_new_ceiling_to_the_audition_limiter() {
        // §4 — a live delivery-profile / ceiling change routes through the
        // inherit-state coeff-update paths (NOT a fresh MasteringChain::new), so
        // those paths must carry the new ceiling onto the limiter. Before the fix
        // they cloned the prior limiter verbatim and kept the OLD ceiling.
        let sr = 48_000u32;
        let ch = 2usize;
        let mut settings_a = default_master_settings();
        settings_a.input_gain_db = 12.0; // drive the signal hard into the limiter
        settings_a.advanced.ceiling_dbtp = Some(-1.0);
        let mut settings_b = settings_a.clone();
        settings_b.advanced.ceiling_dbtp = Some(-6.0);

        let ceiling_a = 10.0_f32.powf(-1.0 / 20.0); // ≈ 0.8913
        let ceiling_b = 10.0_f32.powf(-6.0 / 20.0); // ≈ 0.5012

        let prior = MasteringChain::new(sr, ch, &settings_a);
        assert!((prior.limiter.ceiling_lin - ceiling_a).abs() < 1.0e-6);

        // 1) allocating inherit path installs the new ceiling.
        let coeffs_b = ChainCoeffs::from_settings(sr, &settings_b);
        let mut live = MasteringChain::with_coeffs_inheriting_state(coeffs_b, &prior);
        assert!(
            (live.limiter.ceiling_lin - ceiling_b).abs() < 1.0e-6,
            "with_coeffs_inheriting_state kept the old ceiling: {}",
            live.limiter.ceiling_lin
        );

        // 2) real-time-safe overwrite path installs the new ceiling too. The
        //    preallocated target is built for settings_a, then inherits prior and
        //    is overwritten with settings_b coeffs — the result must clamp to B.
        let coeffs_b2 = ChainCoeffs::from_settings(sr, &settings_b);
        let mut target = MasteringChain::new(sr, ch, &settings_a);
        assert!(target.overwrite_with_coeffs_inheriting_state(coeffs_b2, &prior));
        assert!(
            (target.limiter.ceiling_lin - ceiling_b).abs() < 1.0e-6,
            "overwrite_with_coeffs_inheriting_state kept the old ceiling: {}",
            target.limiter.ceiling_lin
        );

        // 3) behavioral: a hot sine through the live chain must clamp to the NEW
        //    (lower) ceiling, demonstrably below the OLD one.
        let omega = 2.0 * std::f32::consts::PI * 1_000.0 / sr as f32;
        let mut peak = 0.0_f32;
        for i in 0..(sr as usize / 2) {
            let s = 0.98 * (omega * i as f32).sin();
            let mut frame = [s, s];
            live.process_frame_inplace(&mut frame);
            peak = peak.max(frame[0].abs()).max(frame[1].abs());
        }
        assert!(
            peak <= ceiling_b + 5.0e-3,
            "live output must clamp to the new ceiling {ceiling_b}, saw peak {peak}"
        );
        assert!(
            peak < ceiling_a - 1.0e-2,
            "live output peak {peak} must be well below the OLD ceiling {ceiling_a} \
             (proves the live ceiling change took effect)"
        );
    }

    #[test]
    fn non_finite_settings_do_not_poison_chain_gains() {
        let mut settings = default_master_settings();
        settings.intensity = f32::NAN;
        settings.input_gain_db = f32::INFINITY;
        settings.output_gain_db = f32::NAN;
        settings.volume_match = true;
        settings.source_lufs_integrated = Some(f32::NAN);
        settings.advanced.adaptive_strength = Some(f32::NAN);
        settings.advanced.ceiling_dbtp = Some(f32::NAN);
        settings.advanced.width = Some(f32::NAN);
        settings.advanced.warmth = Some(f32::INFINITY);
        settings.advanced.presence_air = Some(f32::NAN);
        settings.advanced.compression_mode = CompressionMode::Manual;
        settings.advanced.compression_density = Some(f32::NAN);
        settings.advanced.compression_low_threshold_db = Some(f32::NAN);
        settings.advanced.compression_low_ratio = Some(f32::NAN);
        settings.advanced.compression_low_attack_ms = Some(f32::NAN);
        settings.advanced.compression_low_release_ms = Some(f32::INFINITY);
        settings.advanced.compression_mid_threshold_db = Some(f32::INFINITY);
        settings.advanced.compression_mid_ratio = Some(f32::NAN);
        settings.advanced.compression_mid_attack_ms = Some(f32::NAN);
        settings.advanced.compression_mid_release_ms = Some(f32::NAN);
        settings.advanced.compression_high_threshold_db = Some(f32::NAN);
        settings.advanced.compression_high_ratio = Some(f32::INFINITY);
        settings.advanced.compression_high_attack_ms = Some(f32::NAN);
        settings.advanced.compression_high_release_ms = Some(f32::NAN);

        let mut chain = MasteringChain::new(48_000, 2, &settings);

        assert!(chain.coeffs.input_gain_lin.is_finite());
        assert!(chain.coeffs.user_output_gain_lin.is_finite());
        assert!(chain.coeffs.ceiling_lin.is_finite() && chain.coeffs.ceiling_lin > 0.0);
        assert!(chain.coeffs.width_side_scale.is_finite());
        assert!(chain.coeffs.volume_match_gain_lin.is_finite());
        assert!(chain.limiter.ceiling_lin.is_finite() && chain.limiter.ceiling_lin > 0.0);

        for n in 0..4_800 {
            let s = (2.0 * PI * 440.0 * n as f32 / 48_000.0).sin() * 0.3;
            let mut frame = [s, -s];
            chain.process_frame_inplace(&mut frame);
            assert!(
                frame.iter().all(|sample| sample.is_finite()),
                "non-finite settings must not emit non-finite samples: {frame:?}"
            );
        }
    }

    #[test]
    fn overwrite_with_coeffs_inheriting_state_reuses_allocations() {
        let mut prior_settings = default_master_settings();
        prior_settings.input_gain_db = -3.0;
        let mut prior = MasteringChain::new(48_000, 2, &prior_settings);
        for n in 0..256 {
            let s = (2.0 * PI * 440.0 * n as f32 / 48_000.0).sin() * 0.4;
            prior.process_frame_inplace(&mut [s, -s]);
        }

        let mut target_settings = default_master_settings();
        target_settings.input_gain_db = 3.0;
        let mut target = MasteringChain::new(48_000, 2, &target_settings);
        let states_ptr = target.states.as_ptr();
        let limiter_buffer_ptr = target.limiter.buffer.as_ptr();
        let limiter_oldest_ptr = target.limiter.oldest_frame_buf.as_ptr();
        let post_ring_ptr = target.post_ring.as_ptr();
        let coeffs = ChainCoeffs::from_settings(48_000, &target_settings);

        assert!(target.overwrite_with_coeffs_inheriting_state(coeffs, &prior));

        assert_eq!(target.states.as_ptr(), states_ptr);
        assert_eq!(target.limiter.buffer.as_ptr(), limiter_buffer_ptr);
        assert_eq!(target.limiter.oldest_frame_buf.as_ptr(), limiter_oldest_ptr);
        assert_eq!(target.post_ring.as_ptr(), post_ring_ptr);
        assert_eq!(target.limiter.head_frame, prior.limiter.head_frame);
        assert_eq!(target.limiter.filled_frames, prior.limiter.filled_frames);
        assert!((target.coeffs.input_gain_lin - coeffs.input_gain_lin).abs() < 1.0e-6);
    }

    /// The handover path applies the post-limiter gains from its ring. Its
    /// arithmetic must be `post_limiter_frame`'s to the bit, so a chain's
    /// output does not depend on which of the two paths a frame took.
    #[test]
    fn post_gains_apply_is_post_limiter_frame_to_the_bit() {
        let mut coeffs = ChainCoeffs::from_settings(48_000, &default_master_settings());
        for volume_match in [1.0_f32, 1.00005, 0.999, 0.5] {
            for user_output in [1.0_f32, 0.99995, 0.25, 3.98] {
                for landing in [1.0_f32, 1.0002, 0.665, 10.337] {
                    coeffs.volume_match_gain_lin = volume_match;
                    coeffs.user_output_gain_lin = user_output;
                    coeffs.export_landing_gain_lin = landing;
                    let mut direct = [0.8231_f32, -0.33331, 1.0e-7, 0.0];
                    let mut ring = direct;
                    post_limiter_frame(&coeffs, &mut direct);
                    PostGains::of(&coeffs).apply(&mut ring);
                    assert_eq!(direct.map(f32::to_bits), ring.map(f32::to_bits));
                }
            }
        }
    }

    /// Codex review 2026-12-11, finding 1, at the chain: after a live edit
    /// the frames still inside the limiter leave with the post-limiter gains
    /// they entered under, for exactly one lookahead, and a chain that never
    /// inherited takes the direct path.
    #[test]
    fn inherited_lookahead_frames_leave_with_the_gains_they_entered_under() {
        let settings = default_master_settings();
        let mut prior = MasteringChain::new(48_000, 2, &settings);
        assert_eq!(prior.handover_frames, 0);
        let tone = |n: usize| (2.0 * PI * 440.0 * n as f32 / 48_000.0).sin() * 0.4;
        for n in 0..4_800 {
            let s = tone(n);
            prior.process_frame_inplace(&mut [s, -s]);
        }
        assert_eq!(prior.handover_frames, 0);

        // The same coefficients, and the same with the output 6.02 dB lower
        // (a gain after the limiter only).
        let mut quieter = settings.clone();
        quieter.output_gain_db = 20.0 * 0.5_f32.log10();
        let mut unchanged = MasteringChain::with_coeffs_inheriting_state(prior.coeffs, &prior);
        let mut edited = MasteringChain::with_coeffs_inheriting_state(
            ChainCoeffs::from_settings(48_000, &quieter),
            &prior,
        );
        let lookahead = edited.latency_frames();
        assert_eq!(edited.handover_frames, lookahead);
        let ratio = edited.coeffs.user_output_gain_lin / prior.coeffs.user_output_gain_lin;
        assert!((ratio - 0.5).abs() < 1.0e-6, "{ratio}");
        for n in 0..lookahead + 480 {
            let s = tone(4_800 + n);
            let (mut a, mut b) = ([s, -s], [s, -s]);
            unchanged.process_frame_inplace(&mut a);
            edited.process_frame_inplace(&mut b);
            if n < lookahead {
                assert_eq!(a.map(f32::to_bits), b.map(f32::to_bits), "frame {n}");
            } else {
                for (x, y) in a.iter().zip(b.iter()) {
                    assert!((y - x * ratio).abs() <= 1.0e-6, "frame {n}: {x} {y}");
                }
            }
        }
        assert_eq!(edited.handover_frames, 0);

        // An edit that arrives while the one before is still inside the
        // lookahead inherits its ring, not one uniform set of gains.
        let mut first = MasteringChain::with_coeffs_inheriting_state(
            ChainCoeffs::from_settings(48_000, &quieter),
            &prior,
        );
        for n in 0..lookahead / 2 {
            let s = tone(4_800 + n);
            first.process_frame_inplace(&mut [s, -s]);
        }
        let second = MasteringChain::with_coeffs_inheriting_state(prior.coeffs, &first);
        let old = PostGains::of(&prior.coeffs);
        let new = PostGains::of(&first.coeffs);
        assert_eq!(
            second.post_ring.iter().filter(|g| **g == old).count(),
            lookahead - lookahead / 2
        );
        assert_eq!(
            second.post_ring.iter().filter(|g| **g == new).count(),
            lookahead / 2
        );
    }

    #[test]
    fn chain_is_finite_at_all_supported_rates() {
        let sample_rates = [8_000_u32, 11_025, 16_000, 22_050, 32_000, 44_100];
        let presets = [
            Preset::Universal,
            Preset::Clarity,
            Preset::Tape,
            Preset::Spatial,
            Preset::Oomph,
            Preset::Warmth,
            Preset::Punch,
            Preset::Loud,
            Preset::Custom {
                id: "finite-rate".to_string(),
            },
        ];
        let variants = ["base", "presence_air", "sparkle", "presence_air_sparkle"];

        for sr in sample_rates {
            for preset in &presets {
                for variant in variants {
                    let mut settings = default_master_settings();
                    settings.preset = preset.clone();
                    settings.intensity = 1.0;
                    if variant.contains("presence_air") {
                        settings.advanced.presence_air = Some(1.0);
                    }
                    if variant.contains("sparkle") {
                        settings.eq_sparkle_db = 3.0;
                    }

                    let mut chain = MasteringChain::new(sr, 2, &settings);
                    for n in 0..sr as usize {
                        let s = (2.0 * PI * 440.0 * n as f32 / sr as f32).sin() * 0.3;
                        let mut frame = [s, s];
                        chain.process_frame_inplace(&mut frame);
                        for sample in frame {
                            assert!(
                                sample.is_finite(),
                                "{preset:?} {variant} at {sr} Hz emitted non-finite sample"
                            );
                            assert!(
                                sample.abs() < 4.0,
                                "{preset:?} {variant} at {sr} Hz emitted runaway sample {sample}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn guardrails_trim_high_shelf_on_bright_source_without_touching_low() {
        use crate::types::{SourceProfile, SpectralBalance6};
        // Universal carries a positive air lift (air_db 1.1) plus a small low
        // lift. At intensity 0.5 the preset is at full character.
        let mut settings = default_master_settings();
        settings.preset = Preset::Universal;
        settings.intensity = 0.5;

        // Baseline: no source profile -> guardrails inert.
        let base = ChainCoeffs::from_settings(48_000, &settings);

        // Already-bright source: presence+air well past the deadband, while
        // lows / DR / correlation all sit in the neutral zone, so ONLY the
        // brightness guardrail fires.
        settings.advanced.source_profile = Some(SourceProfile {
            spectral_6: SpectralBalance6 {
                sub: 0.08,
                low: 0.22,
                low_mid: 0.20,
                mid: 0.20,
                presence: 0.20,
                air: 0.20,
            },
            dynamic_range_p95_p10_db: 10.0,
            dynamic_range_lu: 9.0,
            stereo_correlation: Some(0.8),
            stereo_width: 1.0,
        });
        settings.advanced.adaptive_strength = Some(1.0);
        let adapted = ChainCoeffs::from_settings(48_000, &settings);

        // High shelf changed (air lift trimmed); low band untouched (not bright).
        assert_ne!(
            adapted.high.b0, base.high.b0,
            "bright guardrail should trim the high shelf"
        );
        assert_eq!(
            adapted.low.b0, base.low.b0,
            "low band must be untouched by the bright guardrail"
        );
    }

    #[test]
    fn guardrails_soften_compression_and_width_on_dense_wide_source() {
        use crate::types::{SourceProfile, SpectralBalance6};
        let mut settings = default_master_settings();
        settings.preset = Preset::Universal; // compresses by default + widens (1.04)
        settings.intensity = 0.5;
        let base = ChainCoeffs::from_settings(48_000, &settings);

        // Dense + wide source, tonally neutral so only those two guardrails fire.
        settings.advanced.source_profile = Some(SourceProfile {
            spectral_6: SpectralBalance6 {
                sub: 0.08,
                low: 0.22,
                low_mid: 0.20,
                mid: 0.20,
                presence: 0.08,
                air: 0.05,
            },
            dynamic_range_p95_p10_db: 2.0, // very dense
            dynamic_range_lu: 2.0,
            stereo_correlation: Some(0.1), // very wide / phasey
            stereo_width: 1.0,
        });
        settings.advanced.adaptive_strength = Some(1.0);
        let adapted = ChainCoeffs::from_settings(48_000, &settings);

        // Softer compression => higher (less negative) threshold.
        assert!(
            adapted.comp_low_threshold_db > base.comp_low_threshold_db,
            "dense guardrail should raise the comp threshold: adapted={} base={}",
            adapted.comp_low_threshold_db,
            base.comp_low_threshold_db
        );
        // Less widening => side scale pulled toward neutral (1.0).
        assert!(
            adapted.width_side_scale < base.width_side_scale,
            "wide guardrail should pull width toward neutral: adapted={} base={}",
            adapted.width_side_scale,
            base.width_side_scale
        );
    }

    #[test]
    fn guardrails_reduce_output_high_share_on_bright_source() {
        use crate::analysis::compute_spectral_balance_6band;
        use crate::types::{SourceProfile, SpectralBalance6};

        let sr = 48_000u32;
        let channels = 2usize;
        let n = sr as usize; // 1 second

        // Quiet broadband noise: rich high content, low enough to keep the
        // limiter out of the comparison, so only the air-shelf trim moves the
        // output's presence+air share.
        let mut state = 0x1234_5678u32;
        let mut input = Vec::with_capacity(n * channels);
        for _ in 0..n {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let s = ((state >> 8) as f32 / 8_388_608.0 - 1.0) * 0.05;
            input.push(s);
            input.push(s);
        }

        let render = |profile: Option<SourceProfile>| -> Vec<f32> {
            let mut settings = default_master_settings();
            settings.preset = Preset::Universal;
            settings.intensity = 1.0; // exaggerate the preset's air lift
            settings.advanced.adaptive_strength = Some(1.0);
            settings.advanced.source_profile = profile;
            let mut chain = MasteringChain::new(sr, channels, &settings);
            let mut out = input.clone();
            for frame in out.chunks_mut(channels) {
                chain.process_frame_inplace(frame);
            }
            out
        };

        let baseline = render(None); // guardrails inert
        let bright = render(Some(SourceProfile {
            spectral_6: SpectralBalance6 {
                sub: 0.08,
                low: 0.22,
                low_mid: 0.20,
                mid: 0.20,
                presence: 0.25,
                air: 0.20,
            },
            dynamic_range_p95_p10_db: 10.0,
            dynamic_range_lu: 9.0,
            stereo_correlation: Some(0.8),
            stereo_width: 1.0,
        }));

        let base_bal =
            compute_spectral_balance_6band(&baseline, sr, channels).expect("baseline 6-band");
        let bright_bal =
            compute_spectral_balance_6band(&bright, sr, channels).expect("adapted 6-band");
        let base_high = base_bal.presence + base_bal.air;
        let bright_high = bright_bal.presence + bright_bal.air;
        assert!(
            bright_high < base_high,
            "adapted bright source should render less presence+air: adapted={bright_high} base={base_high}"
        );
    }

    #[test]
    fn pink_neutral_source_gets_no_bright_trim() {
        use crate::analysis::compute_spectral_balance_6band;
        use crate::guardrails::SourceGuardrails;
        use crate::types::SourceProfile;

        let sr = 48_000u32;
        let channels = 2usize;
        let n = sr as usize * 4; // 4 s
                                 // Paul Kellet pink filter on a deterministic LCG (mono, duplicated L/R).
        let mut state: u32 = 0x1234_5678;
        let (mut b0, mut b1, mut b2, mut b3, mut b4, mut b5) = (0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
        let mut samples = Vec::with_capacity(n * channels);
        for _ in 0..n {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let w = ((state >> 8) as f32 / 8_388_608.0) - 1.0;
            b0 = 0.99886 * b0 + w * 0.0555179;
            b1 = 0.99332 * b1 + w * 0.0750759;
            b2 = 0.96900 * b2 + w * 0.153_852;
            b3 = 0.86650 * b3 + w * 0.3104856;
            b4 = 0.55000 * b4 + w * 0.5329522;
            b5 = -0.7616 * b5 - w * 0.0168980;
            let p = (b0 + b1 + b2 + b3 + b4 + b5 + w * 0.5362 + w * 0.115926) * 0.05;
            samples.push(p);
            samples.push(p);
        }

        let bal = compute_spectral_balance_6band(&samples, sr, channels).expect("pink 6-band");
        let bright_share = bal.presence + bal.air;
        let profile = SourceProfile {
            spectral_6: bal,
            dynamic_range_p95_p10_db: 12.0,
            dynamic_range_lu: 9.0,
            stereo_correlation: Some(0.9),
            stereo_width: 1.0,
        };
        let g = SourceGuardrails::compute(&profile, 1.0);
        // A genuinely neutral (pink) master must NOT lose air at any strength.
        assert_eq!(
            g.trim_bright_db(3.0),
            3.0,
            "pink neutral (presence+air={bright_share}) must not trim with deadband 0.30"
        );
    }

    #[test]
    fn guardrails_strength_zero_is_inert_even_with_a_trigger_profile() {
        use crate::types::{SourceProfile, SpectralBalance6};
        let mut base = default_master_settings();
        base.preset = Preset::Universal;
        base.intensity = 0.5;
        let no_profile = ChainCoeffs::from_settings(48_000, &base);

        // A profile that WOULD trim every axis hard...
        let mut withp = base.clone();
        withp.advanced.source_profile = Some(SourceProfile {
            spectral_6: SpectralBalance6 {
                sub: 0.25,
                low: 0.30,
                low_mid: 0.10,
                mid: 0.10,
                presence: 0.20,
                air: 0.20,
            },
            dynamic_range_p95_p10_db: 2.0,
            dynamic_range_lu: 2.0,
            stereo_correlation: Some(0.1),
            stereo_width: 1.0,
        });
        // ...but at strength 0 the chain must be identical to the no-profile chain.
        withp.advanced.adaptive_strength = Some(0.0);
        let zero = ChainCoeffs::from_settings(48_000, &withp);

        assert_eq!(zero.high.b0, no_profile.high.b0);
        assert_eq!(zero.low.b0, no_profile.low.b0);
        assert_eq!(zero.width_side_scale, no_profile.width_side_scale);
        assert_eq!(zero.comp_low_threshold_db, no_profile.comp_low_threshold_db);
    }

    #[test]
    fn adaptive_compression_gate_off_keeps_coeffs_byte_identical_even_with_stale_guards() {
        let _lock = crate::guardrails::ADAPTIVE_COMPRESSION_GATE_TEST_LOCK
            .lock()
            .expect("adaptive gate lock");
        let _reset = adaptive_gate_for_test(false);

        let mut settings = default_master_settings();
        settings.preset = Preset::Loud;
        settings.intensity = 0.5;
        settings.advanced.compression_density = Some(0.75);
        let baseline = ChainCoeffs::from_settings(48_000, &settings);

        settings.advanced.compression_guards = Some(maximum_compression_guards());
        let stale_guarded = ChainCoeffs::from_settings(48_000, &settings);

        assert_eq!(
            chain_coeff_signature(&stale_guarded),
            chain_coeff_signature(&baseline),
            "AC gate OFF must ignore stale compressor guards byte-for-byte"
        );
    }

    #[test]
    fn adaptive_compression_gate_on_eases_preset_compressor_reduce_only() {
        let _lock = crate::guardrails::ADAPTIVE_COMPRESSION_GATE_TEST_LOCK
            .lock()
            .expect("adaptive gate lock");
        let _reset = adaptive_gate_for_test(true);

        let mut settings = default_master_settings();
        settings.preset = Preset::Loud;
        settings.intensity = 0.5;
        settings.advanced.compression_density = Some(0.75);
        let baseline = ChainCoeffs::from_settings(48_000, &settings);

        settings.advanced.compression_guards = Some(maximum_compression_guards());
        let adapted = ChainCoeffs::from_settings(48_000, &settings);

        for (
            band,
            base_threshold,
            adapted_threshold,
            base_ratio,
            adapted_ratio,
            base_makeup,
            adapted_makeup,
        ) in [
            (
                "low",
                baseline.comp_low_threshold_db,
                adapted.comp_low_threshold_db,
                baseline.comp_low_ratio,
                adapted.comp_low_ratio,
                baseline.comp_low_makeup_db,
                adapted.comp_low_makeup_db,
            ),
            (
                "mid",
                baseline.comp_mid_threshold_db,
                adapted.comp_mid_threshold_db,
                baseline.comp_mid_ratio,
                adapted.comp_mid_ratio,
                baseline.comp_mid_makeup_db,
                adapted.comp_mid_makeup_db,
            ),
            (
                "high",
                baseline.comp_high_threshold_db,
                adapted.comp_high_threshold_db,
                baseline.comp_high_ratio,
                adapted.comp_high_ratio,
                baseline.comp_high_makeup_db,
                adapted.comp_high_makeup_db,
            ),
        ] {
            assert!(
                adapted_threshold > base_threshold,
                "{band} threshold should lift toward 0 dBFS, base={base_threshold} adapted={adapted_threshold}"
            );
            assert!(
                adapted_ratio <= base_ratio,
                "{band} ratio must not increase, base={base_ratio} adapted={adapted_ratio}"
            );
            assert!(
                adapted_makeup <= base_makeup,
                "{band} makeup must not increase, base={base_makeup} adapted={adapted_makeup}"
            );
        }

        assert_eq!(
            adapted.ceiling_lin.to_bits(),
            baseline.ceiling_lin.to_bits()
        );
        assert_eq!(
            adapted.export_landing_gain_lin.to_bits(),
            baseline.export_landing_gain_lin.to_bits()
        );
        assert_eq!(
            adapted.user_output_gain_lin.to_bits(),
            baseline.user_output_gain_lin.to_bits()
        );
    }

    #[test]
    fn adaptive_compression_random_resolutions_are_reduce_only() {
        use crate::confidence::{AxisConfidence, Confidence};
        use crate::deep_analysis::BandPsrStats;

        let _lock = crate::guardrails::ADAPTIVE_COMPRESSION_GATE_TEST_LOCK
            .lock()
            .expect("adaptive gate lock");
        let _reset = adaptive_gate_for_test(true);
        let mut rng = 0x00A5_1C02_u32;
        let mut next_unit = || {
            rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (rng >> 8) as f32 / 16_777_215.0
        };

        for _ in 0..128 {
            let mut settings = default_master_settings();
            settings.preset = Preset::Loud;
            settings.intensity = next_unit();
            settings.advanced.compression_density = Some(next_unit());
            let baseline = ChainCoeffs::from_settings(48_000, &settings);

            let band_psr = Some(BandPsrStats {
                low_p10_db: Some(4.0 + next_unit() * 16.0),
                mid_p10_db: Some(4.0 + next_unit() * 16.0),
                high_p10_db: Some(4.0 + next_unit() * 16.0),
            });
            let density_confidence = next_unit();
            let confidence = Confidence {
                density: AxisConfidence {
                    coverage: 1.0,
                    consistency: density_confidence,
                    confidence: density_confidence,
                },
                ..Confidence::full()
            };
            settings.advanced.compression_guards = crate::guardrails::resolve_compression_guards(
                band_psr,
                &confidence,
                crate::guardrails::AlreadyMasteredStandDown::identity(),
                next_unit(),
                true,
            );
            let adapted = ChainCoeffs::from_settings(48_000, &settings);

            for (
                band,
                base_threshold,
                adapted_threshold,
                base_ratio,
                adapted_ratio,
                base_makeup,
                adapted_makeup,
            ) in [
                (
                    "low",
                    baseline.comp_low_threshold_db,
                    adapted.comp_low_threshold_db,
                    baseline.comp_low_ratio,
                    adapted.comp_low_ratio,
                    baseline.comp_low_makeup_db,
                    adapted.comp_low_makeup_db,
                ),
                (
                    "mid",
                    baseline.comp_mid_threshold_db,
                    adapted.comp_mid_threshold_db,
                    baseline.comp_mid_ratio,
                    adapted.comp_mid_ratio,
                    baseline.comp_mid_makeup_db,
                    adapted.comp_mid_makeup_db,
                ),
                (
                    "high",
                    baseline.comp_high_threshold_db,
                    adapted.comp_high_threshold_db,
                    baseline.comp_high_ratio,
                    adapted.comp_high_ratio,
                    baseline.comp_high_makeup_db,
                    adapted.comp_high_makeup_db,
                ),
            ] {
                assert!(
                    adapted_threshold >= base_threshold,
                    "{band} threshold got more aggressive: base={base_threshold} adapted={adapted_threshold}"
                );
                assert!(
                    adapted_ratio <= base_ratio,
                    "{band} ratio got more aggressive: base={base_ratio} adapted={adapted_ratio}"
                );
                assert!(
                    adapted_makeup <= base_makeup,
                    "{band} makeup increased: base={base_makeup} adapted={adapted_makeup}"
                );
            }
        }
    }

    #[test]
    fn guardrails_compose_across_bright_dense_and_wide_axes() {
        use crate::types::{SourceProfile, SpectralBalance6};
        let mut settings = default_master_settings();
        settings.preset = Preset::Universal;
        settings.intensity = 0.5;
        let base = ChainCoeffs::from_settings(48_000, &settings);

        // Bright AND dense AND wide simultaneously — each axis trims independently.
        settings.advanced.source_profile = Some(SourceProfile {
            spectral_6: SpectralBalance6 {
                sub: 0.08,
                low: 0.22,
                low_mid: 0.15,
                mid: 0.15,
                presence: 0.20,
                air: 0.20,
            },
            dynamic_range_p95_p10_db: 2.0,
            dynamic_range_lu: 2.0,
            stereo_correlation: Some(0.1),
            stereo_width: 1.0,
        });
        settings.advanced.adaptive_strength = Some(1.0);
        let adapted = ChainCoeffs::from_settings(48_000, &settings);

        assert_ne!(
            adapted.high.b0, base.high.b0,
            "bright axis trims the high shelf"
        );
        assert!(
            adapted.comp_low_threshold_db > base.comp_low_threshold_db,
            "dense axis softens compression"
        );
        assert!(
            adapted.width_side_scale < base.width_side_scale,
            "wide axis pulls width toward neutral"
        );
    }

    #[test]
    fn guardrails_preserve_explicit_user_overrides() {
        use crate::types::{CompressionMode, SourceProfile, SpectralBalance6};
        let mut settings = default_master_settings();
        settings.preset = Preset::Universal;
        settings.intensity = 0.5;
        // A profile that would trigger bright + dense + wide at full strength.
        settings.advanced.source_profile = Some(SourceProfile {
            spectral_6: SpectralBalance6 {
                sub: 0.08,
                low: 0.22,
                low_mid: 0.15,
                mid: 0.15,
                presence: 0.20,
                air: 0.20,
            },
            dynamic_range_p95_p10_db: 2.0,
            dynamic_range_lu: 2.0,
            stereo_correlation: Some(0.1),
            stereo_width: 1.0,
        });
        settings.advanced.adaptive_strength = Some(1.0);

        // Explicit user moves the guardrail must NOT touch.
        settings.advanced.width = Some(1.5);
        settings.advanced.compression_mode = CompressionMode::Manual;
        settings.advanced.compression_low_threshold_db = Some(-20.0);

        let coeffs = ChainCoeffs::from_settings(48_000, &settings);

        assert!(
            (coeffs.width_side_scale - 1.5).abs() < 1e-6,
            "explicit advanced.width survives the wide guardrail"
        );
        assert!(
            (coeffs.comp_low_threshold_db - (-20.0)).abs() < 1e-6,
            "Manual compression threshold survives the dense guardrail"
        );
    }

    mod preset_byte_identity {
        use super::*;
        use sha2::{Digest, Sha256};

        const SR_HZ: u32 = 48_000;
        const STEREO: usize = 2;
        const DURATION_SEC: usize = 1;
        const PROBE_PEAK: f32 = 0.3;

        /// Paul Kellet six-stage pinking IIR fed by a deterministic LCG.
        /// Mirrors the existing preset distinctness source so chain-output
        /// snapshots run on stable, pink-noise-shaped stereo material.
        fn synth_pink_stereo(samples_per_channel: usize, target_peak: f32) -> Vec<f32> {
            let mut state: u32 = 0xCAFE_BABE;
            let mut b0p = 0.0_f32;
            let mut b1p = 0.0_f32;
            let mut b2p = 0.0_f32;
            let mut b3p = 0.0_f32;
            let mut b4p = 0.0_f32;
            let mut b5p = 0.0_f32;

            let mut pink_mono = Vec::with_capacity(samples_per_channel);
            for _ in 0..samples_per_channel {
                state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
                let w = ((state >> 16) & 0x7FFF) as f32 / 32_768.0 - 0.5;
                b0p = 0.99886 * b0p + w * 0.0555179;
                b1p = 0.99332 * b1p + w * 0.0750759;
                b2p = 0.96900 * b2p + w * 0.153_852;
                b3p = 0.86650 * b3p + w * 0.3104856;
                b4p = 0.55000 * b4p + w * 0.5329522;
                b5p = -0.7616 * b5p - w * 0.0168980;
                let b6p = w * 0.115926;
                let p = b0p + b1p + b2p + b3p + b4p + b5p + w * 0.5362 + b6p;
                pink_mono.push(p);
            }

            let measured_peak = pink_mono
                .iter()
                .map(|s| s.abs())
                .fold(0.0_f32, f32::max)
                .max(f32::MIN_POSITIVE);
            let scale = target_peak / measured_peak;

            let mut interleaved = Vec::with_capacity(samples_per_channel * STEREO);
            for s in pink_mono {
                let scaled = s * scale;
                interleaved.push(scaled);
                interleaved.push(scaled);
            }
            interleaved
        }

        fn default_settings_for(preset: Preset) -> MasteringSettings {
            MasteringSettings {
                preset,
                intensity: 0.5,
                eq_sub_db: 0.0,
                eq_low_db: 0.0,
                eq_low_mid_db: 0.0,
                eq_mid_db: 0.0,
                eq_high_mid_db: 0.0,
                eq_high_db: 0.0,
                eq_sparkle_db: 0.0,
                eq_bands: crate::types::EqBandFrequencies::default(),
                volume_match: false,
                source_lufs_integrated: None,
                input_gain_db: 0.0,
                output_gain_db: 0.0,
                delivery_profile: DeliveryProfile::Custom,
                album: None,
                advanced: AdvancedSettings::default(),
            }
        }

        fn render_preset(preset: Preset) -> Vec<f32> {
            let samples_per_channel = SR_HZ as usize * DURATION_SEC;
            let input = synth_pink_stereo(samples_per_channel, PROBE_PEAK);
            let settings = default_settings_for(preset);
            let mut chain = MasteringChain::new(SR_HZ, STEREO, &settings);
            let mut output = input;
            for frame in output.chunks_mut(STEREO) {
                chain.process_frame_inplace(frame);
            }
            output
        }

        fn sha256_f32_le(samples: &[f32]) -> String {
            let mut hasher = Sha256::new();
            for sample in samples {
                hasher.update(sample.to_le_bytes());
            }
            format!("{:x}", hasher.finalize())
        }

        fn write_f32le(path: &std::path::Path, samples: &[f32]) {
            let mut bytes = Vec::with_capacity(std::mem::size_of_val(samples));
            for sample in samples {
                bytes.extend_from_slice(&sample.to_le_bytes());
            }
            std::fs::write(path, bytes).expect("write f32 diagnostic buffer");
        }

        fn peak_rms(samples: &[f32]) -> (f32, f32) {
            let peak = samples.iter().map(|s| s.abs()).fold(0.0_f32, f32::max);
            let mean_square = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
            (peak, mean_square.sqrt())
        }

        // Architecture- and OS-independent golden (replaces the old per-OS
        // exact-byte SHA, which split Windows vs macOS purely because of ~6e-8
        // last-ULP libm rounding and would have spuriously failed on x86_64
        // macOS). The chain output is compared against ONE stored reference
        // within a tight tolerance: comfortably above the platform rounding,
        // far below any structural DSP drift. This changes ONLY the test's
        // comparison — the real-time chain is untouched.

        /// Decimation factor for the golden comparison: keep every Nth STEREO
        /// frame across the full 1 s render. Keeps the committed reference tiny
        /// while still sampling the entire signal, so a continuous DSP drift
        /// (which is what a coefficient/topology change produces) always shows.
        const GOLDEN_FRAME_STRIDE: usize = 16;
        /// Per-sample tolerance vs the stored reference. ~17x the measured
        /// Windows↔macOS-arm64 rounding (5.96e-8), far below any real drift.
        const GOLDEN_TOLERANCE: f32 = 1.0e-6;

        fn decimate_frames(interleaved: &[f32]) -> Vec<f32> {
            interleaved
                .chunks_exact(STEREO)
                .step_by(GOLDEN_FRAME_STRIDE)
                .flatten()
                .copied()
                .collect()
        }

        fn reference_path(name: &str) -> std::path::PathBuf {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/golden/preset_byte_identity")
                .join(format!("{name}.f32le"))
        }

        fn read_f32le(path: &std::path::Path) -> Vec<f32> {
            let bytes = std::fs::read(path).unwrap_or_else(|e| {
                panic!(
                    "missing golden reference {} ({e}); regenerate with \
                     YES_MASTER_UPDATE_GOLDEN=1 cargo test --lib preset_byte_identity",
                    path.display()
                )
            });
            bytes
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        }

        fn max_abs_delta(a: &[f32], b: &[f32]) -> f32 {
            // NaN-propagating max: `f32::max` would silently DROP a NaN delta, so
            // a future drift that emits NaN output could pass the golden. Sticky
            // NaN means the assert (`delta < tol`) fails on any non-finite drift.
            a.iter()
                .zip(b.iter())
                .map(|(x, y)| (x - y).abs())
                .fold(0.0_f32, |acc, v| {
                    if acc.is_nan() || v.is_nan() {
                        f32::NAN
                    } else {
                        acc.max(v)
                    }
                })
        }

        /// Assert the rendered chain output matches the single stored reference
        /// within `GOLDEN_TOLERANCE`. Set `YES_MASTER_UPDATE_GOLDEN=1` to
        /// (re)write the reference (do this only after a deliberate DSP change).
        fn assert_preset_matches_reference(name: &str, preset: Preset) {
            let rendered = decimate_frames(&render_preset(preset));
            let path = reference_path(name);
            if std::env::var("YES_MASTER_UPDATE_GOLDEN").as_deref() == Ok("1") {
                std::fs::create_dir_all(path.parent().unwrap()).expect("create golden dir");
                write_f32le(&path, &rendered);
                return;
            }
            let reference = read_f32le(&path);
            assert_eq!(
                rendered.len(),
                reference.len(),
                "{name} golden length changed; investigate DSP drift before regenerating"
            );
            let delta = max_abs_delta(&rendered, &reference);
            assert!(
                delta < GOLDEN_TOLERANCE,
                "{name} chain output drifted from the golden by max_abs_delta {delta} \
                 (tolerance {GOLDEN_TOLERANCE}); investigate DSP drift before regenerating \
                 with YES_MASTER_UPDATE_GOLDEN=1"
            );
        }

        #[test]
        fn synth_pink_stereo_is_fixed_seed_deterministic() {
            let a = synth_pink_stereo(512, PROBE_PEAK);
            let b = synth_pink_stereo(512, PROBE_PEAK);
            assert_eq!(a, b);
        }

        #[test]
        #[ignore = "writes raw snapshot buffers for cross-platform CI comparison"]
        fn snapshot_diagnostics_write_preset_buffers() {
            let out_dir = std::env::var("SNAPSHOT_DIAGNOSTIC_DIR")
                .expect("SNAPSHOT_DIAGNOSTIC_DIR must point at an artifact directory");
            let out_dir = std::path::PathBuf::from(out_dir).join("preset-byte-identity");
            std::fs::create_dir_all(&out_dir).expect("create preset diagnostic directory");

            let cases = vec![
                ("universal", Preset::Universal),
                ("clarity", Preset::Clarity),
                ("tape", Preset::Tape),
                ("spatial", Preset::Spatial),
                ("oomph", Preset::Oomph),
                ("warmth", Preset::Warmth),
                ("punch", Preset::Punch),
                ("loud", Preset::Loud),
                (
                    "custom",
                    Preset::Custom {
                        id: "byte-identity".to_string(),
                    },
                ),
            ];

            let mut manifest = String::from("[\n");
            for (index, (name, preset)) in cases.into_iter().enumerate() {
                let samples = render_preset(preset);
                write_f32le(&out_dir.join(format!("{name}.f32le")), &samples);
                let (peak, rms) = peak_rms(&samples);
                if index > 0 {
                    manifest.push_str(",\n");
                }
                manifest.push_str(&format!(
                    "  {{\"case\":\"{name}\",\"sample_count\":{},\"sha256_f32le\":\"{}\",\"peak\":{peak:?},\"rms\":{rms:?}}}",
                    samples.len(),
                    sha256_f32_le(&samples),
                ));
            }
            manifest.push_str("\n]\n");
            std::fs::write(out_dir.join("manifest.json"), manifest)
                .expect("write preset diagnostic manifest");
        }

        #[test]
        fn universal_chain_output_matches_golden() {
            assert_preset_matches_reference("universal", Preset::Universal);
        }

        #[test]
        fn clarity_chain_output_matches_golden() {
            assert_preset_matches_reference("clarity", Preset::Clarity);
        }

        #[test]
        fn tape_chain_output_matches_golden() {
            assert_preset_matches_reference("tape", Preset::Tape);
        }

        #[test]
        fn spatial_chain_output_matches_golden() {
            assert_preset_matches_reference("spatial", Preset::Spatial);
        }

        #[test]
        fn oomph_chain_output_matches_golden() {
            assert_preset_matches_reference("oomph", Preset::Oomph);
        }

        #[test]
        fn warmth_chain_output_matches_golden() {
            assert_preset_matches_reference("warmth", Preset::Warmth);
        }

        #[test]
        fn punch_chain_output_matches_golden() {
            assert_preset_matches_reference("punch", Preset::Punch);
        }

        #[test]
        fn loud_chain_output_matches_golden() {
            assert_preset_matches_reference("loud", Preset::Loud);
        }

        #[test]
        fn custom_chain_output_matches_golden() {
            assert_preset_matches_reference(
                "custom",
                Preset::Custom {
                    id: "byte-identity".to_string(),
                },
            );
        }
    }

    #[test]
    fn compression_density_default_is_identity() {
        let c = ChainCoeffs::from_settings(44_100, &default_master_settings());
        assert!(
            !c.compression_active,
            "default settings must set compression_active = false (got true)"
        );
    }

    #[test]
    fn lr4_crossover_sums_flat_at_unity() {
        // LR4 sums flat in magnitude (Linkwitz–Riley property) but the band
        // network has non-zero group delay, so sample-equality of L+M+H with
        // x is impossible — they're equal only as time-shifted signals. We
        // pin the magnitude property by RMS equality: the energy of the
        // summed bands matches the energy of the input within ~0.1 dB.
        let sr = 44_100.0f32;
        for &freq in &[60.0f32, 1_000.0, 8_000.0] {
            let mut state = LR4State::default();
            for n in 0..1024 {
                let x = (n as f32 * 2.0 * std::f32::consts::PI * freq / sr).sin();
                let _ = split_lr4_into_bands(x, &mut state);
            }
            let mut sum_in_sq = 0.0f64;
            let mut sum_out_sq = 0.0f64;
            let measure_len: usize = 4096;
            for n in 1024..(1024 + measure_len) {
                let x = (n as f32 * 2.0 * std::f32::consts::PI * freq / sr).sin();
                let (l, m, h) = split_lr4_into_bands(x, &mut state);
                sum_in_sq += (x as f64).powi(2);
                sum_out_sq += ((l + m + h) as f64).powi(2);
            }
            let rms_in = (sum_in_sq / measure_len as f64).sqrt();
            let rms_out = (sum_out_sq / measure_len as f64).sqrt();
            let ratio_db = 20.0 * (rms_out / rms_in.max(1e-9)).log10();
            assert!(
                ratio_db.abs() < 0.12,
                "LR4 summing flatness (RMS) violated at {} Hz: |L+M+H| / |x| = {:.3} dB (rms_in={}, rms_out={})",
                freq,
                ratio_db,
                rms_in,
                rms_out
            );
        }
    }

    #[test]
    fn compression_density_at_one_attenuates_loud_signal() {
        let sr = 44_100;
        let freq = 1_000.0f32;
        let amp = 0.8f32;
        let mut s0 = default_master_settings();
        s0.advanced.compression_density = Some(0.0);
        let mut s1 = default_master_settings();
        s1.advanced.compression_density = Some(1.0);
        let mut chain0 = MasteringChain::new(sr, 2, &s0);
        let mut chain1 = MasteringChain::new(sr, 2, &s1);
        let settle = (0.4 * sr as f32) as usize;
        let measure = (0.2 * sr as f32) as usize;
        let mut sum0 = 0.0f64;
        let mut sum1 = 0.0f64;
        for n in 0..(settle + measure) {
            let x = amp * (n as f32 * 2.0 * std::f32::consts::PI * freq / sr as f32).sin();
            let mut f0 = [x, x];
            let mut f1 = [x, x];
            chain0.process_frame_inplace(&mut f0);
            chain1.process_frame_inplace(&mut f1);
            if n >= settle {
                sum0 += (f0[0] as f64).powi(2);
                sum1 += (f1[0] as f64).powi(2);
            }
        }
        let rms0 = (sum0 / measure as f64).sqrt() as f32;
        let rms1 = (sum1 / measure as f64).sqrt() as f32;
        let delta_db = 20.0 * (rms1 / rms0.max(1e-9)).log10();
        assert!(
            delta_db <= -3.0,
            "density=1.0 should attenuate the loud mid-band sine by >=3 dB \
             vs density=0.0; got delta = {:.2} dB (rms0={}, rms1={})",
            delta_db,
            rms0,
            rms1
        );
    }

    #[test]
    fn compression_per_band_override_replaces_macro() {
        let mut s = default_master_settings();
        s.advanced.compression_mode = CompressionMode::Manual;
        s.advanced.compression_density = Some(0.0);
        s.advanced.compression_mid_threshold_db = Some(-30.0);
        let c = ChainCoeffs::from_settings(44_100, &s);
        assert!(
            (c.comp_mid_threshold_db - (-30.0)).abs() < 1e-4,
            "mid threshold should be -30, got {}",
            c.comp_mid_threshold_db
        );
        assert!(
            c.comp_low_threshold_db.abs() < 1e-4,
            "low threshold should be macro (0 dBFS at density=0), got {}",
            c.comp_low_threshold_db
        );
        assert!(
            c.comp_high_threshold_db.abs() < 1e-4,
            "high threshold should be macro (0 dBFS at density=0), got {}",
            c.comp_high_threshold_db
        );
    }

    #[test]
    fn compression_mode_preset_ignores_stale_manual_overrides() {
        let mut s = default_master_settings();
        s.preset = Preset::Universal;
        s.advanced.compression_mode = CompressionMode::Preset;
        s.advanced.compression_density = Some(0.0);
        s.advanced.compression_mid_threshold_db = Some(-30.0);
        let c = ChainCoeffs::from_settings(44_100, &s);
        assert!(
            c.comp_mid_threshold_db.abs() < 1e-4,
            "Preset mode should ignore stale manual threshold overrides; got {}",
            c.comp_mid_threshold_db
        );
        assert!(
            !c.compression_active,
            "Preset mode at density 0 should be inactive even with stale manual fields"
        );
    }

    #[test]
    fn compression_mode_manual_honors_per_band_overrides() {
        let mut s = default_master_settings();
        s.preset = Preset::Universal;
        s.advanced.compression_mode = CompressionMode::Manual;
        s.advanced.compression_density = Some(0.0);
        s.advanced.compression_mid_threshold_db = Some(-30.0);
        let c = ChainCoeffs::from_settings(44_100, &s);
        assert!(
            (c.comp_mid_threshold_db - (-30.0)).abs() < 1e-4,
            "Manual mode should honor explicit threshold overrides; got {}",
            c.comp_mid_threshold_db
        );
        assert!(
            c.compression_active,
            "Manual mode with an explicit threshold override should activate compression"
        );
    }

    #[test]
    fn compression_mode_manual_replaces_preset_instead_of_stacking() {
        let mut preset = default_master_settings();
        preset.preset = Preset::Universal;
        preset.advanced.compression_mode = CompressionMode::Preset;
        let preset_coeffs = ChainCoeffs::from_settings(44_100, &preset);

        let mut manual = default_master_settings();
        manual.preset = Preset::Universal;
        manual.advanced.compression_mode = CompressionMode::Manual;
        manual.advanced.compression_density = Some(1.0);
        manual.advanced.compression_low_threshold_db = Some(preset_coeffs.comp_low_threshold_db);
        manual.advanced.compression_mid_threshold_db = Some(preset_coeffs.comp_mid_threshold_db);
        manual.advanced.compression_high_threshold_db = Some(preset_coeffs.comp_high_threshold_db);
        manual.advanced.compression_low_ratio = Some(preset_coeffs.comp_low_ratio);
        manual.advanced.compression_mid_ratio = Some(preset_coeffs.comp_mid_ratio);
        manual.advanced.compression_high_ratio = Some(preset_coeffs.comp_high_ratio);
        manual.advanced.compression_low_attack_ms = Some(15.0);
        manual.advanced.compression_mid_attack_ms = Some(15.0);
        manual.advanced.compression_high_attack_ms = Some(15.0);
        manual.advanced.compression_low_release_ms = Some(250.0);
        manual.advanced.compression_mid_release_ms = Some(250.0);
        manual.advanced.compression_high_release_ms = Some(250.0);

        let manual_coeffs = ChainCoeffs::from_settings(44_100, &manual);
        assert!(
            (manual_coeffs.comp_mid_threshold_db - preset_coeffs.comp_mid_threshold_db).abs()
                < 1e-4,
            "Manual should replace the preset with explicit values, not stack density on top"
        );
        assert!(
            (manual_coeffs.comp_mid_ratio - preset_coeffs.comp_mid_ratio).abs() < 1e-4,
            "Manual ratio should equal the explicit value copied from Preset"
        );
        assert!(
            (manual_coeffs.comp_mid_makeup_db - preset_coeffs.comp_mid_makeup_db).abs() < 1e-4,
            "Manual makeup should not exceed the preset value when copied from Preset"
        );
    }

    #[test]
    fn compression_mode_off_bypasses_compressor_but_preserves_limiter() {
        let mut s = default_master_settings();
        s.preset = Preset::Loud;
        s.advanced.compression_mode = CompressionMode::Off;
        s.advanced.compression_density = Some(1.0);
        s.advanced.compression_mid_threshold_db = Some(-30.0);
        let c = ChainCoeffs::from_settings(44_100, &s);
        assert!(
            !c.compression_active,
            "Off mode should bypass preset and manual compressor settings"
        );
        assert!(
            c.comp_low_makeup_db.abs() < 1e-4
                && c.comp_mid_makeup_db.abs() < 1e-4
                && c.comp_high_makeup_db.abs() < 1e-4,
            "Off mode should not add compressor makeup"
        );
        assert!(
            c.ceiling_lin > 0.0 && c.ceiling_lin < 1.0,
            "Off mode must preserve limiter ceiling protection"
        );
    }

    #[test]
    fn compression_linked_stereo_applies_same_gain_to_both_channels() {
        // RMS-based comparison: per-sample ratios blow up at sine zero
        // crossings, so we measure gain via energy ratios. In linked mode,
        // both channels see the same band-gain envelope (driven by the louder
        // channel) — the L:R output-vs-input dB ratios should match within
        // a small tolerance. In unlinked mode, the quiet channel barely
        // triggers reduction while the loud one is hammered — the two ratios
        // diverge.
        let sr = 44_100;
        let freq = 1_000.0f32;
        let mut s_linked = default_master_settings();
        s_linked.advanced.compression_mode = CompressionMode::Manual;
        s_linked.advanced.compression_density = Some(1.0);
        s_linked.advanced.compression_link_stereo = Some(true);
        let mut s_unlinked = s_linked.clone();
        s_unlinked.advanced.compression_link_stereo = Some(false);
        let mut linked = MasteringChain::new(sr, 2, &s_linked);
        let mut unlinked = MasteringChain::new(sr, 2, &s_unlinked);
        let settle = (0.4 * sr as f32) as usize;
        let measure = (0.2 * sr as f32) as usize;
        let mut sum_l_in_sq = 0.0f64;
        let mut sum_r_in_sq = 0.0f64;
        let mut sum_l_lk_sq = 0.0f64;
        let mut sum_r_lk_sq = 0.0f64;
        let mut sum_l_un_sq = 0.0f64;
        let mut sum_r_un_sq = 0.0f64;
        for n in 0..(settle + measure) {
            let phase = n as f32 * 2.0 * std::f32::consts::PI * freq / sr as f32;
            let l_in = 0.8 * phase.sin();
            let r_in = 0.05 * phase.sin();
            let mut f_l = [l_in, r_in];
            let mut f_u = [l_in, r_in];
            linked.process_frame_inplace(&mut f_l);
            unlinked.process_frame_inplace(&mut f_u);
            if n >= settle {
                sum_l_in_sq += (l_in as f64).powi(2);
                sum_r_in_sq += (r_in as f64).powi(2);
                sum_l_lk_sq += (f_l[0] as f64).powi(2);
                sum_r_lk_sq += (f_l[1] as f64).powi(2);
                sum_l_un_sq += (f_u[0] as f64).powi(2);
                sum_r_un_sq += (f_u[1] as f64).powi(2);
            }
        }
        let to_db = |out_sq: f64, in_sq: f64| -> f32 {
            (10.0 * (out_sq / in_sq.max(1e-30)).log10()) as f32
        };
        let lk_l_db = to_db(sum_l_lk_sq, sum_l_in_sq);
        let lk_r_db = to_db(sum_r_lk_sq, sum_r_in_sq);
        let un_l_db = to_db(sum_l_un_sq, sum_l_in_sq);
        let un_r_db = to_db(sum_r_un_sq, sum_r_in_sq);
        // Linked: L and R should see the same dB change (the loud-L envelope
        // drives both channels).
        assert!(
            (lk_l_db - lk_r_db).abs() < 1.0,
            "linked stereo should give matching gain to L and R; \
             L delta = {:.2} dB, R delta = {:.2} dB",
            lk_l_db,
            lk_r_db
        );
        // Unlinked: the loud L gets reduced; the quiet R sees almost no
        // reduction. Difference should be material (>= 3 dB).
        assert!(
            (un_l_db - un_r_db).abs() > 3.0,
            "unlinked stereo should diverge L vs R; L delta = {:.2} dB, \
             R delta = {:.2} dB (linked was L={:.2}, R={:.2})",
            un_l_db,
            un_r_db,
            lk_l_db,
            lk_r_db
        );
    }

    #[test]
    fn compression_makeup_gain_compensates_threshold_drop() {
        // Phase A4: at density=0.5 the preset_engagement is 1.0, so the
        // compressor lands on the preset's threshold/ratio identity. Custom
        // mirrors Universal: threshold = -16 dBFS, ratio = 1.8.
        // makeup = (-(-16)) * (1 - 1/1.8) / 2 = 16 * 0.4444 / 2 = 3.555 dB.
        let mut s = default_master_settings();
        s.advanced.compression_density = Some(0.5);
        let c = ChainCoeffs::from_settings(44_100, &s);
        let expected_makeup = 16.0 * (1.0 - 1.0 / 1.8) / 2.0;
        assert!(
            (c.comp_mid_makeup_db - expected_makeup).abs() < 0.1,
            "mid makeup_db at density=0.5 with Custom (-16/1.8) should be {expected_makeup:.3} dB, got {}",
            c.comp_mid_makeup_db
        );
        let sr = 44_100;
        let freq = 1_000.0f32;
        let amp = 0.1f32;
        let mut chain = MasteringChain::new(sr, 2, &s);
        let settle = (0.4 * sr as f32) as usize;
        let measure = (0.2 * sr as f32) as usize;
        let mut sum_in = 0.0f64;
        let mut sum_out = 0.0f64;
        for n in 0..(settle + measure) {
            let x = amp * (n as f32 * 2.0 * std::f32::consts::PI * freq / sr as f32).sin();
            let mut f = [x, x];
            chain.process_frame_inplace(&mut f);
            if n >= settle {
                sum_in += (x as f64).powi(2);
                sum_out += (f[0] as f64).powi(2);
            }
        }
        let in_db = 10.0 * (sum_in / measure as f64).log10();
        let out_db = 10.0 * (sum_out / measure as f64).log10();
        let delta_db = (out_db - in_db) as f32;
        assert!(
            (delta_db - expected_makeup).abs() < 1.5,
            "sub-threshold sine should see ~+{expected_makeup:.2} dB makeup at density=0.5; got delta = {:.2} dB",
            delta_db
        );
    }

    #[test]
    fn compression_clamps_density_into_range() {
        // Phase A4: density clamps to [0,1]. With Custom mirror of
        // Universal (threshold=-16 dBFS), density=5.0 → clamped to 1.0 →
        // preset_engagement=1, overdrive=1 → effective threshold =
        // -16 + (-3) = -19 dBFS.
        let mut s_high = default_master_settings();
        s_high.advanced.compression_density = Some(5.0);
        let c_high = ChainCoeffs::from_settings(44_100, &s_high);
        assert!(
            (c_high.comp_mid_threshold_db - (-19.0)).abs() < 1e-3,
            "density=5.0 should clamp to 1.0 (Custom threshold = -16 dBFS + overdrive -3 = -19 dBFS); got {}",
            c_high.comp_mid_threshold_db
        );
        // density=-1.0 → clamped to 0 → preset_engagement=0 → effective
        // threshold = 0 dBFS regardless of preset.
        let mut s_neg = default_master_settings();
        s_neg.advanced.compression_density = Some(-1.0);
        let c_neg = ChainCoeffs::from_settings(44_100, &s_neg);
        assert!(
            c_neg.comp_mid_threshold_db.abs() < 1e-3,
            "density=-1.0 should clamp to 0.0 (threshold = 0 dBFS); got {}",
            c_neg.comp_mid_threshold_db
        );
    }

    /// Feed `seconds` of a sine at `amp_dbfs` (peak) into the integrator and
    /// return the final integrated LUFS reading. Used by the tests below to
    /// build representative listening-pass signals.
    fn feed_sine(
        meter: &mut IntegratedLufs,
        sample_rate: u32,
        seconds: f32,
        freq_hz: f32,
        amp_dbfs: f32,
    ) {
        let amp_lin = 10.0_f32.powf(amp_dbfs / 20.0);
        let total = (sample_rate as f32 * seconds) as u32;
        let omega = 2.0 * std::f32::consts::PI * freq_hz / sample_rate as f32;
        for n in 0..total {
            let s = amp_lin * (omega * n as f32).sin();
            meter.process_frame(s, s);
        }
    }

    fn feed_silence(meter: &mut IntegratedLufs, sample_rate: u32, seconds: f32) {
        let total = (sample_rate as f32 * seconds) as u32;
        for _ in 0..total {
            meter.process_frame(0.0, 0.0);
        }
    }

    /// Sanity check: a steady 1 kHz sine at -23 dBFS peak (≈ -26 dBFS RMS for a
    /// pure sine, ≈ -23 LUFS after K-weighting + sum-of-channels — the K-shelf
    /// adds ~+2 dB at 1 kHz and stereo summation adds +3 dB to the channel-mean
    /// energy) should integrate to roughly -22 LUFS. We allow ±2 LU because the
    /// K-weighting magnitude at 1 kHz depends on the exact RBJ shelf shape.
    #[test]
    fn integrated_lufs_steady_sine_lands_near_expected() {
        let sr = 48_000;
        let mut meter = IntegratedLufs::new(sr);
        feed_sine(&mut meter, sr, 3.0, 1000.0, -23.0);
        let integrated = meter.lufs();
        assert!(
            integrated > -26.0 && integrated < -18.0,
            "1 kHz -23 dBFS sine should integrate to ~ -22 LUFS, got {integrated}"
        );
    }

    /// Absolute gate: a signal where half the time is well below -70 LUFS
    /// (silence) and half is at a normal listening level should integrate near
    /// the loud-half value, not midway between loud and silent. Validates that
    /// the absolute gate is dropping silent blocks per BS.1770-4.
    #[test]
    fn integrated_lufs_absolute_gate_drops_silence() {
        let sr = 48_000;
        let mut meter = IntegratedLufs::new(sr);
        // Sandwich: 2 s sine, 2 s silence, 2 s sine. Without gating, the silence
        // would pull the mean down by ~3 dB (half the energy gone). With the
        // absolute gate at -70 LUFS, the silence blocks fall out and the
        // integrated value tracks the sine sections.
        feed_sine(&mut meter, sr, 2.0, 1000.0, -20.0);
        feed_silence(&mut meter, sr, 2.0);
        feed_sine(&mut meter, sr, 2.0, 1000.0, -20.0);
        let integrated = meter.lufs();
        // Sine-only baseline for comparison.
        let mut baseline = IntegratedLufs::new(sr);
        feed_sine(&mut baseline, sr, 3.0, 1000.0, -20.0);
        let baseline_lufs = baseline.lufs();
        assert!(
            (integrated - baseline_lufs).abs() < 1.5,
            "absolute gate should reject silence — sandwich integrated = {integrated}, sine-only baseline = {baseline_lufs}"
        );
    }

    /// Relative gate: the BS.1770-4 algorithm drops blocks more than 10 LU
    /// below the absolute-gated mean. So a clip with mostly loud material and a
    /// short -20 LU dip should land near the loud-section LUFS, not pulled
    /// down by the dip.
    #[test]
    fn integrated_lufs_relative_gate_drops_quiet_tail() {
        let sr = 48_000;
        let mut meter = IntegratedLufs::new(sr);
        // 4 seconds at -18 dBFS, then 1 second at -55 dBFS (≈ -55 LUFS — passes
        // the absolute gate but should be well below the relative gate).
        feed_sine(&mut meter, sr, 4.0, 1000.0, -18.0);
        feed_sine(&mut meter, sr, 1.0, 1000.0, -55.0);
        let integrated_with_tail = meter.lufs();

        let mut baseline = IntegratedLufs::new(sr);
        feed_sine(&mut baseline, sr, 4.0, 1000.0, -18.0);
        let baseline_loud = baseline.lufs();

        assert!(
            (integrated_with_tail - baseline_loud).abs() < 1.0,
            "relative gate should drop -55 LUFS tail; got integrated = {integrated_with_tail}, baseline (no tail) = {baseline_loud}"
        );
    }

    /// Until the first 400 ms block has filled, the integrated reading should
    /// stay at the -120.0 sentinel (UI uses this to suppress the readout).
    #[test]
    fn integrated_lufs_returns_sentinel_until_first_block() {
        let sr = 48_000;
        let mut meter = IntegratedLufs::new(sr);
        // 100 ms — less than one block, so no block has been emitted yet.
        feed_sine(&mut meter, sr, 0.1, 1000.0, -20.0);
        assert!(
            meter.lufs() <= -119.0,
            "should return -120.0 sentinel before first block fills, got {}",
            meter.lufs()
        );
    }

    /// Reset clears all integrator state — feeding the same signal post-reset
    /// should yield the same reading as a fresh instance.
    #[test]
    fn integrated_lufs_reset_zeroes_state() {
        let sr = 48_000;
        let mut meter = IntegratedLufs::new(sr);
        feed_sine(&mut meter, sr, 2.0, 1000.0, -10.0);
        let loud_lufs = meter.lufs();
        meter.reset();
        assert!(
            meter.lufs() <= -119.0,
            "reset must return to sentinel, got {}",
            meter.lufs()
        );
        feed_sine(&mut meter, sr, 2.0, 1000.0, -23.0);
        let after_reset = meter.lufs();
        assert!(
            (after_reset - loud_lufs) < -8.0,
            "post-reset reading should reflect the new (quieter) material; got after_reset = {after_reset}, prior loud = {loud_lufs}"
        );
    }

    // ========================================================================
    // Phase A1: BS.1770-4 K-weighting + momentary LUFS conformance tests.
    // ========================================================================

    /// At 48 kHz the K-weighting Stage 1 (high-shelf) coefficients must match
    /// the published ITU-R BS.1770-4 Annex 1 reference within 1e-6. f32
    /// epsilon at this magnitude is ~1.2e-7, so the f64-computed coefficients
    /// narrowed to f32 storage easily land inside the tolerance.
    #[test]
    fn k_weighting_pre_matches_bs1770_reference_at_48k() {
        let c = BiquadCoeffs::k_weighting_pre(48_000);
        assert!(
            (c.b0 - 1.535_124_9_f32).abs() < 1.0e-6,
            "b0: expected ~1.5351249, got {}",
            c.b0
        );
        assert!(
            (c.b1 - (-2.691_696_2_f32)).abs() < 1.0e-6,
            "b1: expected ~-2.69169619, got {}",
            c.b1
        );
        assert!(
            (c.b2 - 1.198_392_8_f32).abs() < 1.0e-6,
            "b2: expected ~1.19839281, got {}",
            c.b2
        );
        assert!(
            (c.a1 - (-1.690_659_3_f32)).abs() < 1.0e-6,
            "a1: expected ~-1.69065929, got {}",
            c.a1
        );
        assert!(
            (c.a2 - 0.732_480_8_f32).abs() < 1.0e-6,
            "a2: expected ~0.73248077, got {}",
            c.a2
        );
    }

    /// At 48 kHz the K-weighting Stage 2 (RLB high-pass) coefficients must
    /// match the published ITU-R BS.1770-4 Annex 1 reference within 1e-6.
    /// Note that the b values are kept un-normalized per the standard
    /// (b0 = 1, b1 = -2, b2 = 1), which adds a ~+0.04 dB asymptotic gain at
    /// Nyquist relative to a naïvely-normalized HP biquad.
    #[test]
    fn k_weighting_rlb_matches_bs1770_reference_at_48k() {
        let c = BiquadCoeffs::k_weighting_rlb(48_000);
        assert!(
            (c.b0 - 1.0_f32).abs() < 1.0e-6,
            "b0 expected 1.0, got {}",
            c.b0
        );
        assert!(
            (c.b1 - (-2.0_f32)).abs() < 1.0e-6,
            "b1 expected -2.0, got {}",
            c.b1
        );
        assert!(
            (c.b2 - 1.0_f32).abs() < 1.0e-6,
            "b2 expected 1.0, got {}",
            c.b2
        );
        assert!(
            (c.a1 - (-1.990_047_5_f32)).abs() < 1.0e-6,
            "a1: expected ~-1.99004745, got {}",
            c.a1
        );
        assert!(
            (c.a2 - 0.990_072_3_f32).abs() < 1.0e-6,
            "a2: expected ~0.99007225, got {}",
            c.a2
        );
    }

    /// Phase B+ Step 8.7 — K-weighting transfer-function lock.
    ///
    /// Asserts the BS.1770-4 K-weighting cascade (pre-filter + RLB
    /// high-pass, applied in series so their dB magnitudes add) holds
    /// at canonical test frequencies. A future filter-form change can't
    /// silently shift the curve without firing this test.
    ///
    /// Targets here are the *measured* response of our existing
    /// BS.1770-4-compliant coefficients at 48 kHz (verified bit-exact
    /// against the published reference by
    /// `k_weighting_pre_matches_bs1770_reference_at_48k` and the RLB
    /// sibling test). The plan v1's "0 dB at 1 kHz" pitched targets
    /// conflated the *filter* response with the *LUFS reading* (which
    /// subtracts the standard -0.691 dB gating offset); the actual
    /// filter cascade at 1 kHz inherently sits near +0.7 dB, and the
    /// -0.691 offset is applied later in the LUFS formula, not in the
    /// filter. So these targets lock our true response.
    #[test]
    fn k_weighting_cascade_matches_bs1770_reference_at_48k() {
        let sr = 48_000_f32;
        let pre = BiquadCoeffs::k_weighting_pre(48_000);
        let rlb = BiquadCoeffs::k_weighting_rlb(48_000);
        // (frequency Hz, target cascade gain dB) — values measured on
        // our coefficients at 48 kHz; tolerance covers small f32 rounding.
        let cases: &[(f32, f32)] = &[
            (20.0, -13.28),
            (60.0, -2.90),
            (100.0, -1.13),
            (1_000.0, 0.70),
            (2_000.0, 3.07),
            (6_000.0, 4.03),
            (10_000.0, 4.04),
        ];
        for &(f, expected_db) in cases {
            let pre_db = biquad_magnitude_db_at(&pre, f, sr);
            let rlb_db = biquad_magnitude_db_at(&rlb, f, sr);
            let cascade_db = pre_db + rlb_db;
            let delta = cascade_db - expected_db;
            assert!(
                delta.abs() < 0.3,
                "K-weight cascade @{f:.0} Hz: expected {expected_db:+.2} dB ±0.3, got {cascade_db:+.3} dB (pre={pre_db:+.3}, rlb={rlb_db:+.3}, delta={delta:+.3})",
            );
        }
    }

    /// Momentary meter must hold the silence sentinel until the rectangular
    /// 400 ms window has filled. Feed 200 ms of -20 dBFS audio (well above
    /// silence floor); meter should still report -120 because the ring isn't
    /// yet wrapped.
    #[test]
    fn momentary_lufs_returns_sentinel_before_window_fills() {
        let sr = 48_000;
        let mut meter = MomentaryLufs::new(sr);
        let n = (sr as f32 * 0.2) as u32;
        let amp = 0.1_f32; // -20 dBFS peak
        let omega = 2.0 * std::f32::consts::PI * 1000.0 / sr as f32;
        for i in 0..n {
            let s = amp * (omega * i as f32).sin();
            meter.process_frame(s, s);
        }
        assert!(
            meter.lufs() <= -119.0,
            "should still be at sentinel after 200 ms, got {}",
            meter.lufs()
        );
    }

    /// Pink noise at -23 dBFS RMS routed to a single channel must read
    /// -23 LUFS ± 0.5 LU once the 400 ms window has filled. This is the
    /// BS.1770 calibration anchor — the entire K-weighting + LUFS-offset
    /// derivation is constructed so that this signal lands at exactly
    /// -23 LUFS for an ideal pink generator.
    ///
    /// We use Paul Kellet's IIR pink approximation, which has ~±0.2 dB
    /// spectral deviation from an ideal 1/f curve across the audio band;
    /// the K-weighting net gain on Kellet-pink is therefore not exactly
    /// the calibrated +0.691 dB, hence the ±0.5 LU window.
    #[test]
    fn momentary_lufs_pink_noise_at_minus_23_dbfs_reads_minus_23_within_half_lu() {
        let sr = 48_000_u32;
        let n_samples = (sr as f32 * 1.0) as usize; // 1 s — well past the 400 ms window
                                                    // Deterministic LCG → Paul Kellet pinking IIR.
        let mut state: u32 = 0xCAFE_BABE;
        let mut b0p = 0.0_f32;
        let mut b1p = 0.0_f32;
        let mut b2p = 0.0_f32;
        let mut b3p = 0.0_f32;
        let mut b4p = 0.0_f32;
        let mut b5p = 0.0_f32;
        let mut b6p;
        let mut pink = Vec::with_capacity(n_samples);
        for _ in 0..n_samples {
            state = state.wrapping_mul(1103515245).wrapping_add(12345);
            let w = ((state >> 16) & 0x7FFF) as f32 / 32768.0 - 0.5; // ~±0.5 uniform
            b0p = 0.99886 * b0p + w * 0.0555179;
            b1p = 0.99332 * b1p + w * 0.0750759;
            b2p = 0.96900 * b2p + w * 0.153_852;
            b3p = 0.86650 * b3p + w * 0.3104856;
            b4p = 0.55000 * b4p + w * 0.5329522;
            b5p = -0.7616 * b5p - w * 0.0168980;
            let p = b0p + b1p + b2p + b3p + b4p + b5p + w * 0.5362;
            b6p = w * 0.115926;
            // b6p is used as part of the next iteration's output but Kellet's
            // canonical form folds it into the current p; we approximate by
            // adding the current `b6p` carry. Mirror the standard.
            pink.push(p + b6p);
        }
        // Calibrate pink to -23 dBFS RMS.
        let measured_rms: f32 =
            (pink.iter().map(|&x| x * x).sum::<f32>() / n_samples as f32).sqrt();
        let target_rms = 10.0_f32.powf(-23.0 / 20.0);
        let scale = target_rms / measured_rms;
        // Feed to the LEFT channel only so the BS.1770 sum-of-channels
        // produces the mono-pink anchor reading (-23 LUFS); routing the
        // same signal to both channels would add +3 LU per the standard.
        let mut meter = MomentaryLufs::new(sr);
        for &p in &pink {
            meter.process_frame(p * scale, 0.0);
        }
        let reading = meter.lufs();
        assert!(
            (reading - (-23.0)).abs() < 0.5,
            "pink at -23 dBFS RMS (L-channel only) should read -23 LUFS ± 0.5 LU, got {reading}"
        );
    }

    // ========================================================================
    // Phase A2: low-mid band frequency response sanity check.
    // ========================================================================

    /// New 400 Hz Q=0.9 peaking biquad should produce ~+6 dB at 400 Hz when
    /// configured at +6 dB gain, and ~0 dB at 100 Hz and 1500 Hz (well below
    /// and above the band centre). Verifies the band lives in the mud zone
    /// without bleeding into the existing low-shelf (200 Hz) or peaking-mid
    /// (1500 Hz) bands.
    #[test]
    fn low_mid_band_centred_at_400hz_with_q_point_9() {
        let sr = 48_000.0_f32;
        let coeffs = BiquadCoeffs::peaking(sr, 400.0, 0.9, 6.0);
        let at_400 = biquad_magnitude_db_at(&coeffs, 400.0, sr);
        let at_100 = biquad_magnitude_db_at(&coeffs, 100.0, sr);
        let at_1500 = biquad_magnitude_db_at(&coeffs, 1500.0, sr);
        assert!(
            (at_400 - 6.0).abs() < 0.3,
            "400 Hz @ +6 dB gain: expected ~+6 dB, got {:.3}",
            at_400
        );
        assert!(
            at_100.abs() < 1.5,
            "100 Hz (well below band): expected ~0 dB, got {:.3}",
            at_100
        );
        assert!(
            at_1500.abs() < 1.5,
            "1500 Hz (above band): expected ~0 dB, got {:.3}",
            at_1500
        );
    }

    #[test]
    fn sub_band_centred_at_80hz_with_q_point_8() {
        let sr = 48_000.0_f32;
        let coeffs = BiquadCoeffs::peaking(sr, 80.0, 0.8, 6.0);
        let at_80 = biquad_magnitude_db_at(&coeffs, 80.0, sr);
        let at_20 = biquad_magnitude_db_at(&coeffs, 20.0, sr);
        let at_400 = biquad_magnitude_db_at(&coeffs, 400.0, sr);
        assert!(
            (at_80 - 6.0).abs() < 0.3,
            "80 Hz @ +6 dB gain: expected ~+6 dB, got {:.3}",
            at_80
        );
        assert!(
            at_20.abs() < 2.0,
            "20 Hz (below band): expected near 0 dB, got {:.3}",
            at_20
        );
        assert!(
            at_400.abs() < 1.5,
            "400 Hz (above band): expected near 0 dB, got {:.3}",
            at_400
        );
    }

    #[test]
    fn high_mid_band_centred_at_3500hz_with_q_point_9() {
        let sr = 48_000.0_f32;
        let coeffs = BiquadCoeffs::peaking(sr, 3500.0, 0.9, 6.0);
        let at_3500 = biquad_magnitude_db_at(&coeffs, 3500.0, sr);
        let at_1500 = biquad_magnitude_db_at(&coeffs, 1500.0, sr);
        let at_12000 = biquad_magnitude_db_at(&coeffs, 12_000.0, sr);
        assert!(
            (at_3500 - 6.0).abs() < 0.3,
            "3500 Hz @ +6 dB gain: expected ~+6 dB, got {:.3}",
            at_3500
        );
        assert!(
            at_1500.abs() < 1.7,
            "1500 Hz (below band): expected near 0 dB, got {:.3}",
            at_1500
        );
        assert!(
            at_12000.abs() < 1.5,
            "12000 Hz (above band): expected near 0 dB, got {:.3}",
            at_12000
        );
    }

    #[test]
    fn sparkle_band_centred_at_12khz_high_shelf_slope_point_7() {
        let sr = 48_000.0_f32;
        let coeffs = BiquadCoeffs::high_shelf(sr, 12_000.0, 6.0, 0.7);
        let low_3000 = biquad_magnitude_db_at(&coeffs, 3000.0, sr);
        let at_12000 = biquad_magnitude_db_at(&coeffs, 12_000.0, sr);
        let high_20000 = biquad_magnitude_db_at(&coeffs, 20_000.0, sr);
        assert!(
            low_3000.abs() < 1.0,
            "3000 Hz (well below shelf): expected near 0 dB, got {:.3}",
            low_3000
        );
        assert!(
            (at_12000 - 3.0).abs() < 0.3,
            "12000 Hz shelf midpoint @ +6 dB gain: expected ~+3 dB, got {:.3}",
            at_12000
        );
        assert!(
            (high_20000 - 6.0).abs() < 0.5,
            "20000 Hz (above shelf): expected near +6 dB, got {:.3}",
            high_20000
        );
    }

    /// 2026-08-18 — band frequencies come from settings. Untouched settings
    /// must yield the SAME coefficients as the historical constants (this is
    /// the local form of the byte-identity guarantee), and moving one band's
    /// frequency must move ONLY that band's filter.
    #[test]
    fn eq_band_frequencies_drive_the_chain() {
        let sr = 48_000u32;
        let mut base = default_master_settings();
        base.eq_mid_db = 4.0;
        base.eq_low_mid_db = -3.0;
        let reference = ChainCoeffs::from_settings(sr, &base);
        let expected_mid = BiquadCoeffs::peaking(sr as f32, 1500.0, 0.8, 4.0);
        assert_eq!(
            reference.mid, expected_mid,
            "default band == historical constant"
        );

        let mut moved = base.clone();
        moved.eq_bands.mid_hz = 2200.0;
        let shifted = ChainCoeffs::from_settings(sr, &moved);
        assert_ne!(
            shifted.mid, reference.mid,
            "moving mid_hz must change the mid filter"
        );
        assert_eq!(
            shifted.low_mid, reference.low_mid,
            "…and only the mid filter"
        );
        assert_eq!(
            shifted.mid,
            BiquadCoeffs::peaking(sr as f32, 2200.0, 0.8, 4.0)
        );

        // Out-of-range values are clamped by the engine, not trusted.
        let mut hostile = base.clone();
        hostile.eq_bands.mid_hz = 20_000.0;
        let clamped = ChainCoeffs::from_settings(sr, &hostile);
        assert_eq!(
            clamped.mid,
            BiquadCoeffs::peaking(sr as f32, 3000.0, 0.8, 4.0)
        );
    }

    /// The live frame path must apply the low_mid EQ band. (The legacy
    /// per-sample path that intentionally skipped it was deleted 2026-06-09,
    /// owner-approved engine-adjacent cleanup; this keeps the positive half
    /// of that old divergence pin.)
    #[test]
    fn frame_path_applies_low_mid() {
        let mut neutral = default_master_settings();
        neutral.eq_low_mid_db = 0.0;
        let mut boosted = neutral.clone();
        boosted.eq_low_mid_db = 6.0;

        let mut frame_neutral = MasteringChain::new(48_000, 1, &neutral);
        let mut frame_boosted = MasteringChain::new(48_000, 1, &boosted);
        let mut frame_max_delta = 0.0_f32;
        for n in 0..2048 {
            let x = 0.05 * (2.0 * std::f32::consts::PI * 400.0 * n as f32 / 48_000.0).sin();
            let mut a = [x];
            let mut b = [x];
            frame_neutral.process_frame_inplace(&mut a);
            frame_boosted.process_frame_inplace(&mut b);
            frame_max_delta = frame_max_delta.max((a[0] - b[0]).abs());
        }
        assert!(
            frame_max_delta > 0.01,
            "process_frame_inplace should still include low_mid; max_delta={frame_max_delta}"
        );
    }

    // ========================================================================
    // Volume Match attenuation formula.
    // ========================================================================

    /// Phase A4 hotfix-2: VM attenuation is computed from the chain's
    /// deterministic gain stages (input gain + average compressor makeup +
    /// saturation correction + user output trim), not from
    /// `effective_target_lufs()`. Custom (default_master_settings) gives
    /// the simplest math: input_gain = 1.5 (Custom baseline_gain_push) ×
    /// preset_scale 0.4 at intensity 0.0 = 0.6 dB; makeup = 0 (density
    /// default = 0 for Custom, no compression engaged); saturation = 0;
    /// output = 0. chain_push = 0.6, attenuation ≈ -0.6 dB → gain ≈ 0.933.
    #[test]
    fn volume_match_attenuates_by_estimated_chain_push() {
        let mut s = default_master_settings();
        s.volume_match = true;
        let c = ChainCoeffs::from_settings(48_000, &s);
        // Custom + intensity 0.0 + density default(0) → only the gain push
        // contributes. preset_scale = 0.4 + 1.2 * 0.0 = 0.4.
        let expected_push_db = 1.5 * 0.4; // 0.6 dB
        let expected = 10.0_f32.powf(-expected_push_db / 20.0);
        assert!(
            (c.volume_match_gain_lin - expected).abs() < 1e-3,
            "VM should attenuate by estimated chain push = -{:.2} dB; got {} (expected {})",
            expected_push_db,
            c.volume_match_gain_lin,
            expected
        );
    }

    /// VM attenuation grows when compression engages: density=0.5 on a
    /// non-Custom preset adds the preset's compressor makeup gain to the
    /// estimated chain push. The chain output is louder, so VM must
    /// attenuate more to land at source level.
    #[test]
    fn volume_match_includes_compressor_makeup() {
        let mut s = default_master_settings();
        s.preset = Preset::Loud; // threshold -23, ratio 3.5 → biggest makeup
        s.intensity = 0.5;
        s.volume_match = true;
        // density=0 → bypass → no makeup
        s.advanced.compression_density = Some(0.0);
        let c_no_comp = ChainCoeffs::from_settings(48_000, &s);
        // density=0.5 → full preset compressor → full makeup
        s.advanced.compression_density = Some(0.5);
        let c_full_comp = ChainCoeffs::from_settings(48_000, &s);
        assert!(
            c_full_comp.volume_match_gain_lin < c_no_comp.volume_match_gain_lin,
            "VM with compressor engaged should attenuate MORE than VM without; \
             no_comp gain = {}, full_comp gain = {}",
            c_no_comp.volume_match_gain_lin,
            c_full_comp.volume_match_gain_lin
        );
    }

    /// VM attenuation is independent of `source_lufs_integrated`
    /// WHEN THE CAP DOESN'T FIRE. The raw chain-push estimate is
    /// purely a function of the chain's own gain stages (input gain,
    /// makeup, saturation, output trim). For the test's specific
    /// scenario — default_master_settings + intensity 0 — raw_push
    /// is small (~0.6 dB) and stays well below the limiter-bounded
    /// cap, so the cap doesn't kick in and source_lufs doesn't
    /// influence the result.
    ///
    /// **Do NOT use this test as evidence that VM is globally
    /// source-LUFS-independent.** It isn't. The cap (added after
    /// Dan's "VM lands 11 dB below source on aggressive settings"
    /// repro) DOES consult source_lufs_integrated; see the
    /// `volume_match_caps_attenuation_at_limiter_bound` test for
    /// the dependent case. This test gates the un-capped path
    /// specifically.
    #[test]
    fn volume_match_uncapped_estimate_independent_of_source_lufs() {
        let mut a = default_master_settings();
        a.volume_match = true;
        a.source_lufs_integrated = Some(-10.0);
        let mut b = a.clone();
        b.source_lufs_integrated = Some(-25.0);
        let ca = ChainCoeffs::from_settings(48_000, &a);
        let cb = ChainCoeffs::from_settings(48_000, &b);
        assert!(
            (ca.volume_match_gain_lin - cb.volume_match_gain_lin).abs() < 1e-6,
            "uncapped VM estimate must be source-LUFS-independent on \
             default_master_settings + intensity 0 (raw_push small \
             enough that the cap never fires); got a={}, b={}",
            ca.volume_match_gain_lin,
            cb.volume_match_gain_lin
        );
    }

    /// VM never amplifies: when the chain's deterministic gain stages
    /// sum NEGATIVE (e.g., user has dialed a negative output trim that
    /// outweighs the preset push), the attenuation would mathematically
    /// be positive (gain > 1.0). Clamp to 0 dB so VM never accidentally
    /// pushes the signal into the limiter ceiling.
    #[test]
    fn volume_match_never_amplifies() {
        let mut s = default_master_settings();
        s.volume_match = true;
        s.input_gain_db = -6.0; // negative input
        s.output_gain_db = -6.0; // negative output
                                 // chain_push ≈ -6 (input) + 0 (no comp on Custom) + 0 + -6 (output) = -12
                                 // → attenuation = -(-12) = +12, clamped to 0 → gain_lin = 1.0.
        let c = ChainCoeffs::from_settings(48_000, &s);
        assert!(
            (c.volume_match_gain_lin - 1.0).abs() < 1e-4,
            "VM should clamp negative chain-push to 0 dB attenuation; got {}",
            c.volume_match_gain_lin
        );
    }

    /// VM off (default) leaves the gain at 1.0 regardless of source/target.
    #[test]
    fn volume_match_off_is_unity_gain() {
        let mut s = default_master_settings();
        s.volume_match = false;
        s.source_lufs_integrated = Some(-19.0);
        let c = ChainCoeffs::from_settings(48_000, &s);
        assert!((c.volume_match_gain_lin - 1.0).abs() < 1e-6);
    }

    /// Regression for the "VM lands 11 dB below source on aggressive
    /// settings" bug Dan reported on Tape preset at Intensity 100% with
    /// +13 dB input gain and heavy EQ. The raw chain-push estimate
    /// (input gain + comp makeup + saturation) would push 18-22 dB, but
    /// the limiter actually caps post-chain LUFS at roughly
    /// (ceiling - typical_crest). VM should attenuate by the REAL push
    /// (~6 dB for source -13 LUFS / ceiling -1 dBTP), not the
    /// over-estimated raw push.
    ///
    /// Asserts the effective attenuation stays bounded by what the
    /// limiter could plausibly let through, so post-VM playback lands
    /// near source LUFS rather than 10+ dB below it.
    #[test]
    fn volume_match_caps_attenuation_at_limiter_bound() {
        let mut s = default_master_settings();
        s.preset = Preset::Tape;
        s.intensity = 1.0;
        s.input_gain_db = 13.0;
        s.volume_match = true;
        s.source_lufs_integrated = Some(-13.0);
        // Default ceiling -1.0 dBTP (Custom profile + None advanced).
        // max_real_push = ceiling - typical_crest - source
        //               = -1 - 6 - (-13) = 6 dB
        // So VM should attenuate AT MOST 6 dB, not the raw 18-22 dB
        // the chain-stage sum would produce.
        let c = ChainCoeffs::from_settings(48_000, &s);
        let attenuation_db = 20.0 * c.volume_match_gain_lin.log10();
        assert!(
            attenuation_db >= -8.0,
            "VM cap should prevent over-attenuation on extreme settings — \
             max real push given (ceiling -1, source -13) is 6 dB, plus a \
             little numerical slack; got {:.2} dB attenuation (gain = {})",
            attenuation_db,
            c.volume_match_gain_lin
        );
    }

    /// VM cap requires `source_lufs_integrated` to compute the
    /// limiter-bound max push. When source LUFS isn't injected (rare:
    /// the playback driver populates it from the current track's
    /// analysis), VM falls back to the raw chain-push estimate. Verifies
    /// the same extreme settings produce the OLD (unsafely-large)
    /// attenuation when source LUFS is None — proves the cap fires
    /// only when the data needed to compute it is present.
    #[test]
    fn volume_match_falls_back_to_raw_push_when_source_lufs_missing() {
        let mut s = default_master_settings();
        s.preset = Preset::Tape;
        s.intensity = 1.0;
        s.input_gain_db = 13.0;
        s.volume_match = true;
        s.source_lufs_integrated = None; // <- explicit
        let c = ChainCoeffs::from_settings(48_000, &s);
        let attenuation_db = 20.0 * c.volume_match_gain_lin.log10();
        // Raw push at these settings is well over 10 dB — no cap means
        // VM applies it. Asserts the fallback branch is wired.
        assert!(
            attenuation_db <= -10.0,
            "Without source_lufs_integrated the cap can't fire and VM \
             should apply the raw chain-push estimate (>= 10 dB on these \
             aggressive settings); got {:.2} dB",
            attenuation_db
        );
    }

    // ========================================================================
    // Phase A3: DeliveryProfile shadowing.
    // ========================================================================

    /// When the user picks a non-Custom profile, the chain's effective
    /// ceiling and effective target LUFS must come from the profile,
    /// not from the user's explicit advanced fields. This verifies the
    /// shadow flows all the way to ChainCoeffs.
    #[test]
    fn delivery_profile_shadows_ceiling_in_chain() {
        let mut s = default_master_settings();
        // User set ceiling to -3.0 explicitly, but BroadcastUs profile says
        // -2.0 — the profile should win since it's non-Custom.
        s.advanced.ceiling_dbtp = Some(-3.0);
        s.delivery_profile = DeliveryProfile::BroadcastUs;
        let c = ChainCoeffs::from_settings(48_000, &s);
        let expected = 10.0_f32.powf(-2.0 / 20.0);
        assert!(
            (c.ceiling_lin - expected).abs() < 1.0e-4,
            "BroadcastUs profile should shadow ceiling to -2.0 dBTP; got ceiling_lin = {} (expected {})",
            c.ceiling_lin,
            expected
        );
    }

    /// Custom profile must NOT shadow — the user's explicit advanced
    /// fields pass through unchanged.
    #[test]
    fn delivery_profile_custom_preserves_user_ceiling() {
        let mut s = default_master_settings();
        s.advanced.ceiling_dbtp = Some(-3.0);
        s.delivery_profile = DeliveryProfile::Custom;
        let c = ChainCoeffs::from_settings(48_000, &s);
        let expected = 10.0_f32.powf(-3.0 / 20.0);
        assert!(
            (c.ceiling_lin - expected).abs() < 1.0e-4,
            "Custom profile should NOT shadow; user's -3.0 dBTP must pass through; got ceiling_lin = {} (expected {})",
            c.ceiling_lin,
            expected
        );
    }

    /// effective_target_lufs returns the profile's value when non-Custom
    /// even if the user has set lufs_offset_db explicitly.
    #[test]
    fn delivery_profile_target_lufs_shadows_user_value() {
        let mut s = default_master_settings();
        s.advanced.lufs_offset_db = Some(-9.0);
        s.delivery_profile = DeliveryProfile::AppleMusic;
        assert_eq!(s.effective_target_lufs(), Some(-16.0));
    }

    /// effective_bit_depth returns the profile's value when non-Custom.
    #[test]
    fn delivery_profile_bit_depth_shadow() {
        let mut s = default_master_settings();
        s.advanced.bit_depth = Some(24);
        s.delivery_profile = DeliveryProfile::Cd;
        assert_eq!(s.effective_bit_depth(), 16);
    }

    /// Serde round-trip: a DeliveryProfile-bearing MasteringSettings
    /// serializes and deserializes back to the same value.
    #[test]
    fn delivery_profile_serde_round_trip() {
        let mut s = default_master_settings();
        s.delivery_profile = DeliveryProfile::VinylPremaster;
        let json = serde_json::to_string(&s).expect("serialize");
        let parsed: MasteringSettings = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.delivery_profile, DeliveryProfile::VinylPremaster);
    }

    // ========================================================================
    // Phase B Step 1: AlbumPlan serde round-trip.
    // ========================================================================

    /// AlbumPlan with 4 tracks + 3 transitions (Direct, Gap 1.5 s, Direct)
    /// must serialize and deserialize back to the same shape.
    #[test]
    fn album_plan_serde_round_trip() {
        let plan = AlbumPlan {
            title: "Test Album".to_string(),
            arc: AlbumArc::Preset {
                preset: AlbumArcKind::Cinematic,
            },
            tracks: vec![
                AlbumTrackEntry {
                    track_id: TrackId("t1".to_string()),
                    position: 1,
                    role: TrackRole::Opener,
                    role_locked: false,
                    arc_lufs_offset_db: -2.1,
                    intensity_scale: 1.0,
                    album_character: None,
                },
                AlbumTrackEntry {
                    track_id: TrackId("t2".to_string()),
                    position: 2,
                    role: TrackRole::AlbumTrack,
                    role_locked: true,
                    arc_lufs_offset_db: 0.0,
                    intensity_scale: 0.95,
                    album_character: None,
                },
                AlbumTrackEntry {
                    track_id: TrackId("t3".to_string()),
                    position: 3,
                    role: TrackRole::Single,
                    role_locked: false,
                    arc_lufs_offset_db: 1.8,
                    intensity_scale: 1.1,
                    album_character: None,
                },
                AlbumTrackEntry {
                    track_id: TrackId("t4".to_string()),
                    position: 4,
                    role: TrackRole::Closer,
                    role_locked: false,
                    arc_lufs_offset_db: -1.4,
                    intensity_scale: 0.85,
                    album_character: None,
                },
            ],
            transitions: vec![
                TransitionSpec::direct(),
                TransitionSpec::gap(1.5),
                TransitionSpec::direct(),
            ],
            intensity: 1.0,
            delivery_sample_rate: None,
            delivery_bit_depth: None,
        };
        let json = serde_json::to_string(&plan).expect("serialize");
        let parsed: AlbumPlan = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.title, plan.title);
        assert_eq!(parsed.tracks.len(), 4);
        assert_eq!(parsed.tracks[0].role, TrackRole::Opener);
        assert!(parsed.tracks[1].role_locked);
        assert_eq!(parsed.tracks[2].arc_lufs_offset_db, 1.8);
        assert_eq!(parsed.transitions.len(), 3);
        assert!(matches!(parsed.transitions[1].kind, TransitionKind::Gap));
        assert_eq!(parsed.transitions[1].duration_seconds, 1.5);
        match parsed.arc {
            AlbumArc::Preset { preset } => assert_eq!(preset, AlbumArcKind::Cinematic),
            AlbumArc::Custom { .. } => panic!("expected Preset arc, got Custom"),
        }
    }

    /// MasteringSettings with an album plan round-trips through .ams.json.
    /// Verifies the `Option<AlbumPlan>` field doesn't break the existing
    /// settings shape.
    #[test]
    fn mastering_settings_with_album_plan_round_trip() {
        let mut s = default_master_settings();
        s.album = Some(AlbumPlan::default());
        let json = serde_json::to_string(&s).expect("serialize");
        let parsed: MasteringSettings = serde_json::from_str(&json).expect("deserialize");
        assert!(parsed.album.is_some());
        let album = parsed.album.unwrap();
        assert_eq!(album.intensity, 1.0);
        assert_eq!(album.tracks.len(), 0);
        match album.arc {
            AlbumArc::Preset { preset } => assert_eq!(preset, AlbumArcKind::Cinematic),
            AlbumArc::Custom { .. } => panic!("expected default Preset"),
        }
    }

    /// Older `.ams.json` projects with no `album` field load with `None`.
    #[test]
    fn mastering_settings_album_field_defaults_to_none() {
        let json = r#"{
            "preset": {"kind": "universal"},
            "intensity": 0.5,
            "eq_low_db": 0.0,
            "eq_mid_db": 0.0,
            "eq_high_db": 0.0,
            "volume_match": false,
            "advanced": {}
        }"#;
        let parsed: MasteringSettings = serde_json::from_str(json).expect("deserialize");
        assert!(parsed.album.is_none());
    }

    /// Backward compatibility: an older .ams.json that lacks the field
    /// loads with the StreamingUniversal default.
    #[test]
    fn delivery_profile_serde_default_for_older_files() {
        let json = r#"{
            "preset": {"kind": "universal"},
            "intensity": 0.5,
            "eq_low_db": 0.0,
            "eq_mid_db": 0.0,
            "eq_high_db": 0.0,
            "volume_match": false,
            "advanced": {}
        }"#;
        let parsed: MasteringSettings = serde_json::from_str(json).expect("deserialize");
        assert_eq!(parsed.delivery_profile, DeliveryProfile::StreamingUniversal);
        assert_eq!(parsed.eq_sub_db, 0.0);
        assert_eq!(parsed.eq_low_mid_db, 0.0);
        assert_eq!(parsed.eq_high_mid_db, 0.0);
        assert_eq!(parsed.eq_sparkle_db, 0.0);
    }

    /// Heavy presets (Punch / Loud / Oomph) must carry low-mid CUTS in the
    /// 1.25–2.2 dB range to clean up the mud zone. Reads the calibration
    /// values directly from the const table so a future numeric tweak
    /// breaks this test and forces a re-think.
    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn heavy_presets_cut_low_mid_band() {
        assert!(
            PRESET_PUNCH.low_mid_db <= -1.5 && PRESET_PUNCH.low_mid_db >= -2.5,
            "Punch should cut low-mid; got {}",
            PRESET_PUNCH.low_mid_db
        );
        assert!(
            PRESET_LOUD.low_mid_db <= -1.0 && PRESET_LOUD.low_mid_db >= -2.0,
            "Loud should cut low-mid; got {}",
            PRESET_LOUD.low_mid_db
        );
        // Phase A4 conservative-target retune deepened Oomph's mud-zone
        // scoop from -1.25 to -3.0 dB (analysis doc line 256). The bound
        // moved with it; if a future tune softens this past -2.5 the
        // preset stops cleaning up bass-forward material and the
        // distinctness contract test will fail anyway.
        assert!(
            PRESET_OOMPH.low_mid_db <= -2.5 && PRESET_OOMPH.low_mid_db >= -3.5,
            "Oomph should cut low-mid hard (target -3.0 dB); got {}",
            PRESET_OOMPH.low_mid_db
        );
    }

    /// Reset clears the ring; lufs() returns sentinel until the window
    /// re-fills.
    #[test]
    fn momentary_lufs_reset_returns_to_sentinel() {
        let sr = 48_000;
        let mut meter = MomentaryLufs::new(sr);
        let n = (sr as f32 * 0.5) as u32;
        let amp = 0.1_f32;
        let omega = 2.0 * std::f32::consts::PI * 1000.0 / sr as f32;
        for i in 0..n {
            let s = amp * (omega * i as f32).sin();
            meter.process_frame(s, s);
        }
        assert!(meter.lufs() > -119.0, "should have a reading before reset");
        meter.reset();
        assert!(
            meter.lufs() <= -119.0,
            "reset must return to sentinel, got {}",
            meter.lufs()
        );
    }

    /// Deterministic xorshift stream for the envelope equivalence tests.
    fn xorshift(state: &mut u64) -> f32 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state >> 40) as f32 / (1u64 << 24) as f32
    }

    /// 2026-12-07 speed-up: the blockwise envelope must equal the original
    /// one-frame-at-a-time scan bit for bit for every queue shape, including
    /// all-unity queues, partial chunks, both ring segments and the stop rule
    /// landing in every lane.
    #[test]
    fn ramp_envelope_matches_the_reference_scan_exactly() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        for case in 0..200_000 {
            let lookahead = TRUE_PEAK_TAPS + 1 + (case % 400);
            let fractions = limiter_ramp_fractions(lookahead);
            let unity_share = xorshift(&mut state);
            let mut limited = 0;
            let targets: Vec<f32> = (0..lookahead)
                .map(|_| {
                    if xorshift(&mut state) < unity_share {
                        1.0
                    } else {
                        limited += 1;
                        // Mostly mild reduction, sometimes deep or tiny.
                        match case % 4 {
                            0 => 0.5 + 0.5 * xorshift(&mut state),
                            1 => xorshift(&mut state).max(1e-6),
                            2 => 1.0 - 1e-6 * xorshift(&mut state).max(0.01),
                            _ => 0.9 + 0.1 * xorshift(&mut state),
                        }
                    }
                })
                .collect();
            let head = (xorshift(&mut state) * lookahead as f32) as usize % lookahead;
            let outgoing = if case % 3 == 0 {
                1.0
            } else {
                xorshift(&mut state).max(1e-6)
            };
            let (before, after) = targets.split_at(head);
            let expected = reference_ramp_envelope(outgoing, limited, lookahead, after, before);
            let actual = if limited == 0 {
                outgoing
            } else {
                ramp_envelope(outgoing, [after, before], &fractions)
            };
            assert_eq!(
                actual.to_bits(),
                expected.to_bits(),
                "case {case}: lookahead {lookahead}, head {head}, outgoing {outgoing}"
            );
        }
    }

    /// The whole limiter, not only the scan: output samples, gain envelope and
    /// queued constraints stay identical to the original over hot programme
    /// (constant limiting, near-Nyquist overs, silence, quiet passages) at
    /// every supported rate and both channel counts.
    #[test]
    fn limiter_output_and_state_match_the_reference_scan_exactly() {
        for rate in [44_100, 48_000, 96_000, 192_000] {
            for channels in [1, 2] {
                for ceiling_db in [-1.0, -0.1, -6.0] {
                    let mut fast = Limiter::new(rate, channels, ceiling_db, 3.0, 50.0);
                    let mut reference = fast.clone();
                    let mut state = 0x2545_F491_4F6C_DD1D_u64 ^ u64::from(rate);
                    let frames = rate as usize / 2;
                    for n in 0..frames {
                        let t = n as f32 / rate as f32;
                        let section = (n * 8) / frames;
                        let frame: Vec<f32> = (0..channels)
                            .map(|c| {
                                let noise = xorshift(&mut state) * 2.0 - 1.0;
                                match section {
                                    0 => {
                                        1.6 * (std::f32::consts::TAU * 97.0 * t).sin() + 0.3 * noise
                                    }
                                    1 => {
                                        if (n + c) % 2 == 0 {
                                            1.3
                                        } else {
                                            -1.3
                                        }
                                    }
                                    2 => 0.0,
                                    3 => 0.05 * noise,
                                    4 => 2.5 * noise,
                                    5 => {
                                        if n % 2_000 < 3 {
                                            4.0
                                        } else {
                                            0.2 * noise
                                        }
                                    }
                                    6 => {
                                        (0.4 + 1.4 * t.fract())
                                            * (std::f32::consts::TAU * 3_000.0 * t).sin()
                                    }
                                    _ => {
                                        0.98 * (std::f32::consts::TAU * (rate as f32 * 0.49) * t)
                                            .sin()
                                    }
                                }
                            })
                            .collect();
                        let mut a = frame.clone();
                        let mut b = frame;
                        fast.process_frame_inplace(&mut a);
                        reference.process_frame_reference(&mut b);
                        assert_eq!(
                            a.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                            b.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                            "{rate} Hz, {channels} ch, ceiling {ceiling_db}: frame {n}"
                        );
                        assert_eq!(fast.gain.to_bits(), reference.gain.to_bits());
                        assert_eq!(fast.limited_frames, reference.limited_frames);
                    }
                    assert_eq!(
                        fast.required_gains
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>(),
                        reference
                            .required_gains
                            .iter()
                            .map(|x| x.to_bits())
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
    }

    /// 2026-12-07: the offline render may run the dynamics stages and the
    /// limiter on helper threads. Output, flushed tail and final state must
    /// equal the one-thread render bit for bit with zero, one or two spare
    /// threads, for every stage combination, rate, channel count, block size
    /// and length (empty, partial, exact and ragged blocks).
    /// Speed hunt 2026-12-08: below `compressor_quiet_envelope` the original
    /// gain computation always lands in its "below the knee" branch. Checked
    /// for every f32 envelope in the last 1% under the quiet level, for floors
    /// across the whole range the chain can produce (and well beyond it).
    #[test]
    fn compressor_quiet_envelope_is_below_the_knee_for_every_f32() {
        let mut floors: Vec<f32> = (-560..=120).map(|i| i as f32 * 0.25).collect();
        let mut seed = 0x1234_5678_u32;
        for _ in 0..300 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            floors.push(seed as f32 / u32::MAX as f32 * 160.0 - 140.0);
        }
        for floor in floors {
            let (key, quiet) = compressor_quiet_envelope(floor);
            assert_eq!(key, floor.to_bits());
            assert!(quiet > 0.0 && quiet.is_finite(), "{floor}");
            let mut env = quiet;
            let lowest = quiet * 0.99;
            let mut checked = 0_u32;
            loop {
                env = f32::from_bits(env.to_bits() - 1);
                if env <= lowest || env <= 1.0e-7 {
                    break;
                }
                let env_db = 20.0 * env.log10();
                assert!(
                    env_db < floor,
                    "floor {floor}: env {env:e} gives {env_db} dB"
                );
                checked += 1;
            }
            assert!(checked > 0 || quiet <= 1.0e-7 / 0.99, "{floor}");
        }
    }

    /// The dynamics stage with the quiet-band shortcut, the cached
    /// saturation divisor and the skipped zero meter updates equals the
    /// original stage bit for bit: every output sample, every follower
    /// state, and the gain-reduction meter readings.
    #[test]
    fn dynamics_stage_matches_the_original_stage_exactly() {
        let mut variants: Vec<MasteringSettings> = Vec::new();
        for preset in [
            Preset::Universal,
            Preset::Punch,
            Preset::Warmth,
            Preset::Clarity,
        ] {
            for intensity in [0.2, 0.6, 1.0] {
                let mut settings = flush_test_settings();
                settings.preset = preset.clone();
                settings.intensity = intensity;
                variants.push(settings);
            }
        }
        for (threshold, ratio, link) in [
            (-30.0, 4.0, true),
            (-18.0, 2.5, false),
            (-8.0, 1.0, true),
            (-45.0, 8.0, false),
            (-1.0, 20.0, true),
        ] {
            let mut settings = flush_test_settings();
            settings.advanced.compression_mode = CompressionMode::Manual;
            settings.advanced.compression_low_threshold_db = Some(threshold);
            settings.advanced.compression_mid_threshold_db = Some(threshold + 3.0);
            settings.advanced.compression_high_threshold_db = Some(threshold - 4.0);
            settings.advanced.compression_low_ratio = Some(ratio);
            settings.advanced.compression_mid_ratio = Some(ratio);
            settings.advanced.compression_high_ratio = Some(ratio);
            settings.advanced.compression_link_stereo = Some(link);
            settings.advanced.width = Some(1.3);
            variants.push(settings);
        }
        let mut checked_variants = 0;
        for (index, settings) in variants.iter().enumerate() {
            for (rate, channels) in [(44_100_u32, 2_usize), (96_000, 2), (48_000, 1)] {
                let coeffs = MasteringChain::new(rate, channels, settings).coeffs;
                if !coeffs.compression_active && coeffs.saturation_amount <= 0.0 {
                    continue;
                }
                checked_variants += 1;
                let frames = rate as usize * 3;
                // Level sweeps from silence to over full scale, bursts and a
                // stretch of near-silence, so every branch is taken.
                let mut seed = 0x9E37_79B9_u32 ^ index as u32;
                let mut input = Vec::with_capacity(frames * channels);
                for i in 0..frames {
                    let t = i as f32 / rate as f32;
                    let level = if t < 0.4 {
                        1.0e-6
                    } else {
                        10_f32.powf(-3.0 + 3.3 * ((t * 0.7).fract()))
                    };
                    let burst = if (t * 5.0).fract() < 0.02 { 0.8 } else { 0.0 };
                    for c in 0..channels {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        let noise = seed as f32 / u32::MAX as f32 - 0.5;
                        let tone = (std::f32::consts::TAU * (90.0 + 40.0 * c as f32) * t).sin();
                        input.push(level * (0.7 * tone + 0.6 * noise) + burst);
                    }
                }
                let mut new_states = vec![ChannelState::default(); channels];
                let mut old_states = vec![ChannelState::default(); channels];
                let new_meter = GrSnapshotSlots::default();
                let old_meter = GrSnapshotSlots::default();
                let mut new_out = input.clone();
                let mut old_out = input;
                for (frame_index, (new_frame, old_frame)) in new_out
                    .chunks_mut(channels)
                    .zip(old_out.chunks_mut(channels))
                    .enumerate()
                {
                    dynamics_frame(&coeffs, &mut new_states[..], &new_meter, new_frame);
                    super::reference_dynamics::reference_dynamics_frame(
                        &coeffs,
                        &mut old_states[..],
                        &old_meter,
                        old_frame,
                    );
                    if frame_index % 4096 == 0 {
                        // The interface reads and clears the meters.
                        for (a, b) in [
                            (&new_meter.low, &old_meter.low),
                            (&new_meter.mid, &old_meter.mid),
                            (&new_meter.high, &old_meter.high),
                        ] {
                            assert_eq!(
                                a.swap(0, std::sync::atomic::Ordering::Relaxed),
                                b.swap(0, std::sync::atomic::Ordering::Relaxed),
                                "variant {index}, {rate} Hz, frame {frame_index}: meter"
                            );
                        }
                    }
                }
                let what = format!("variant {index}, {rate} Hz, {channels} ch");
                assert_eq!(
                    new_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    old_out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                    "{what}: samples"
                );
                assert_eq!(
                    format!("{new_states:?}"),
                    format!("{old_states:?}"),
                    "{what}: state"
                );
            }
        }
        assert!(checked_variants >= 20, "{checked_variants}");
    }

    /// The shortcuts are keyed by the settings they were derived from: a
    /// coefficient set edited in place (a research bench does this) falls
    /// back to the original computation instead of a stale value.
    #[test]
    fn dynamics_shortcuts_ignore_values_from_other_settings() {
        let mut settings = flush_test_settings();
        settings.preset = Preset::Warmth;
        settings.intensity = 1.0;
        let mut coeffs = MasteringChain::new(48_000, 2, &settings).coeffs;
        assert!(coeffs.compression_active && coeffs.saturation_amount > 0.0);
        coeffs.saturation_amount *= 0.5;
        coeffs.comp_low_threshold_db -= 20.0;
        coeffs.comp_mid_threshold_db += 6.0;
        let input: Vec<f32> = (0..96_000)
            .map(|i| 0.4 * (i as f32 * 0.013).sin() * (i as f32 * 0.0001).cos())
            .collect();
        let (mut a, mut b) = (input.clone(), input);
        let mut new_states = vec![ChannelState::default(); 2];
        let mut old_states = vec![ChannelState::default(); 2];
        let meter = GrSnapshotSlots::default();
        for (x, y) in a.chunks_mut(2).zip(b.chunks_mut(2)) {
            dynamics_frame(&coeffs, &mut new_states[..], &meter, x);
            super::reference_dynamics::reference_dynamics_frame(
                &coeffs,
                &mut old_states[..],
                &meter,
                y,
            );
        }
        assert_eq!(a, b);
    }

    #[test]
    fn offline_threaded_render_matches_process_interleaved_exactly() {
        let mut variants = Vec::new();
        for preset in [
            Preset::Universal,
            Preset::Punch,
            Preset::Warmth,
            Preset::Clarity,
        ] {
            let mut settings = flush_test_settings();
            settings.preset = preset;
            settings.intensity = 0.8;
            variants.push(settings);
        }
        let mut wide = flush_test_settings();
        wide.preset = Preset::Universal;
        wide.intensity = 1.0;
        wide.advanced.width = Some(1.4);
        wide.advanced.compression_density = Some(1.0);
        wide.output_gain_db = 2.5;
        wide.eq_low_db = 4.0;
        variants.push(wide);
        let mut quiet = flush_test_settings();
        quiet.advanced.compression_mode = CompressionMode::Off;
        quiet.input_gain_db = -12.0;
        variants.push(quiet);
        for (index, settings) in variants.iter().enumerate() {
            for rate in [44_100, 96_000] {
                for channels in [1, 2] {
                    for frames in [0, 1, 300, 8_192, 8_193, 3 * 8_192 + 77] {
                        for (block_frames, spare_threads) in
                            [(8_192, 0), (8_192, 1), (8_192, 2), (1_000, 1), (1_000, 2)]
                        {
                            let input: Vec<f32> = (0..frames * channels)
                                .map(|i| {
                                    let t = (i / channels) as f32 / rate as f32;
                                    1.3 * (std::f32::consts::TAU * 180.0 * t).sin()
                                        + 0.4 * (std::f32::consts::TAU * 7_000.0 * t).sin()
                                        + if i % 997 == 0 { 0.9 } else { 0.0 }
                                })
                                .collect();
                            let mut serial = input.clone();
                            let mut threaded = input;
                            let mut serial_chain = MasteringChain::new(rate, channels, settings);
                            let mut threaded_chain = MasteringChain::new(rate, channels, settings);
                            serial_chain.process_interleaved(&mut serial, channels);
                            assert!(threaded_chain.process_interleaved_offline(
                                &mut threaded,
                                channels,
                                block_frames,
                                &|| false,
                                spare_threads,
                            ));
                            serial_chain.flush_render_tail(&mut serial, channels);
                            threaded_chain.flush_render_tail(&mut threaded, channels);
                            assert_eq!(
                                serial.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                                threaded.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                                "variant {index}, {rate} Hz, {channels} ch, {frames} frames, block {block_frames}, {spare_threads} spare"
                            );
                            assert_eq!(
                                format!("{:?}", serial_chain.states),
                                format!("{:?}", threaded_chain.states)
                            );
                            assert_eq!(
                                format!("{:?}", serial_chain.limiter),
                                format!("{:?}", threaded_chain.limiter)
                            );
                        }
                    }
                }
            }
        }
    }

    /// `perf-4`. The stages ahead of the limiter on two threads give, to the
    /// bit, the samples and the chain state of the frame-by-frame capture
    /// auto gain staging's resolver used to run on one.
    #[test]
    fn offline_stage_capture_matches_the_frame_by_frame_capture_exactly() {
        let mut variants = Vec::new();
        for preset in [
            Preset::Universal,
            Preset::Punch,
            Preset::Warmth,
            Preset::Clarity,
        ] {
            let mut settings = flush_test_settings();
            settings.preset = preset;
            settings.intensity = 0.8;
            variants.push(settings);
        }
        let mut wide = flush_test_settings();
        wide.preset = Preset::Universal;
        wide.intensity = 1.0;
        wide.advanced.width = Some(1.4);
        wide.advanced.compression_density = Some(1.0);
        wide.eq_low_db = 4.0;
        variants.push(wide);
        let mut quiet = flush_test_settings();
        quiet.advanced.compression_mode = CompressionMode::Off;
        quiet.input_gain_db = -12.0;
        variants.push(quiet);
        for (index, settings) in variants.iter().enumerate() {
            for rate in [44_100, 96_000] {
                for channels in [1, 2] {
                    for frames in [0, 1, 300, 4_096, 4_097, 3 * 4_096 + 77] {
                        for (block_frames, spare_threads) in
                            [(4_096, 0), (4_096, 1), (1_000, 1), (4_096, 2)]
                        {
                            let input: Vec<f32> = (0..frames * channels)
                                .map(|i| {
                                    let t = (i / channels) as f32 / rate as f32;
                                    1.3 * (std::f32::consts::TAU * 180.0 * t).sin()
                                        + 0.4 * (std::f32::consts::TAU * 7_000.0 * t).sin()
                                        + if i % 997 == 0 { 0.9 } else { 0.0 }
                                })
                                .collect();
                            let mut serial = input.clone();
                            let mut threaded = input;
                            let mut serial_chain = MasteringChain::new(rate, channels, settings);
                            let mut threaded_chain = MasteringChain::new(rate, channels, settings);
                            for frame in serial.chunks_exact_mut(channels) {
                                serial_chain.process_stages_inplace(frame);
                            }
                            assert!(threaded_chain.process_stages_offline(
                                &mut threaded,
                                channels,
                                block_frames,
                                &|| false,
                                spare_threads,
                            ));
                            assert_eq!(
                                serial.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                                threaded.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                                "variant {index}, {rate} Hz, {channels} ch, {frames} frames, block {block_frames}, {spare_threads} spare"
                            );
                            assert_eq!(
                                format!("{:?}", serial_chain.states),
                                format!("{:?}", threaded_chain.states)
                            );
                            // The limiter has seen nothing either way.
                            assert_eq!(
                                format!("{:?}", serial_chain.limiter),
                                format!("{:?}", threaded_chain.limiter)
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn offline_stage_capture_stops_between_blocks_when_cancelled() {
        let settings = flush_test_settings();
        for spare_threads in [0, 1] {
            let mut chain = MasteringChain::new(48_000, 2, &settings);
            let mut samples = vec![0.25_f32; 2 * 10 * 1_000];
            let checks = std::sync::atomic::AtomicUsize::new(0);
            let cancelled = || checks.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 3;
            assert!(!chain.process_stages_offline(
                &mut samples,
                2,
                1_000,
                &cancelled,
                spare_threads
            ));
            assert_eq!(checks.load(std::sync::atomic::Ordering::Relaxed), 4);
        }
    }

    /// `perf-4`. The detector level of a signal is the largest of the levels
    /// of any ranges of frames that cover it, to the bit, wherever the cuts
    /// fall (inside the filter's reach of the start, mid-signal, at the end).
    #[test]
    fn detector_level_of_ranges_is_the_whole_scans_level() {
        for channels in [1_usize, 2] {
            for frames in [0_usize, 1, 7, 63, 64, 65, 4_000] {
                let samples: Vec<f32> = (0..frames * channels)
                    .map(|i| {
                        let t = (i / channels) as f32;
                        0.7 * (t * 0.37).sin()
                            + 0.25 * (t * 2.9).sin()
                            + if i % 613 == 0 { -0.95 } else { 0.0 }
                            + if i % 2 == 1 { 0.01 } else { 0.0 }
                    })
                    .collect();
                let whole = Limiter::detector_level(&samples, channels);
                for cuts in [
                    vec![],
                    vec![1],
                    vec![3, 4, 5],
                    vec![frames / 2],
                    vec![frames / 3, frames / 3, 2 * frames / 3],
                    vec![frames.saturating_sub(1)],
                    vec![frames + 10],
                ] {
                    let mut edges = vec![0];
                    edges.extend(cuts.iter().map(|&c| c.min(frames)));
                    edges.push(frames);
                    let split = edges
                        .windows(2)
                        .map(|pair| {
                            Limiter::detector_level_in(&samples, channels, pair[0]..pair[1])
                        })
                        .fold(0.0_f32, f32::max);
                    assert_eq!(
                        split.to_bits(),
                        whole.to_bits(),
                        "{channels} ch, {frames} frames, cuts {cuts:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn offline_render_stops_between_blocks_when_cancelled() {
        let settings = flush_test_settings();
        for spare_threads in [0, 1, 2] {
            let mut chain = MasteringChain::new(48_000, 2, &settings);
            let mut samples = vec![0.25_f32; 2 * 10 * 1_000];
            let checks = std::sync::atomic::AtomicUsize::new(0);
            let cancelled = || checks.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 3;
            assert!(!chain.process_interleaved_offline(
                &mut samples,
                2,
                1_000,
                &cancelled,
                spare_threads
            ));
            assert_eq!(checks.load(std::sync::atomic::Ordering::Relaxed), 4);
        }
    }
}
