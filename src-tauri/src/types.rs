use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct TrackId(pub String);

impl TrackId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for TrackId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImportedTrack {
    pub id: TrackId,
    pub path: String,
    pub display_name: String,
    pub source_format: String,
    pub duration_seconds: Option<f64>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u16>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SpectralBalance {
    pub low: f32,
    pub mid: f32,
    pub high: f32,
}

/// Phase A5 — finer-grained spectral split via FFT. Bands (approx.):
///   sub      20–80 Hz
///   low      80–250 Hz
///   low_mid  250–800 Hz
///   mid      800–2500 Hz
///   presence 2500–6500 Hz
///   air      6500–min(sr/2, 16000) Hz
/// Fractional values sum to ~1.0. None when the signal is too short or
/// silent for a meaningful FFT.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct SpectralBalance6 {
    pub sub: f32,
    pub low: f32,
    pub low_mid: f32,
    pub mid: f32,
    pub presence: f32,
    pub air: f32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AnalysisResult {
    pub track_id: TrackId,
    pub lufs_integrated: f32,
    /// Whole-track short-term loudness max: the true 3 s BS.1770 Mode::S value
    /// when the signal is long enough, else an `integrated + LRA/2` fallback for
    /// sub-3 s / silent clips. Use `lufs_short_term_max_3s` (below) for the
    /// guaranteed-pure Mode::S value.
    pub lufs_short_term_max: f32,
    pub true_peak_dbtp: f32,
    pub dynamic_range_lu: f32,
    pub spectral_balance: SpectralBalance,
    pub transient_density: f32,
    pub stereo_width: f32,
    pub recommended_universal: MasteringSettings,
    pub measured_at_iso: String,
    // Phase 9: heuristic role + character inference. Optional so older callers
    // / serialized analyses still parse cleanly.
    #[serde(default)]
    pub inferred_role: Option<TrackRole>,
    #[serde(default)]
    pub role_confidence: Option<InferenceConfidence>,
    #[serde(default)]
    pub inferred_character: Option<TrackCharacter>,
    #[serde(default)]
    pub character_confidence: Option<InferenceConfidence>,
    // Phase A5: richer analysis measurements ported from Codex's
    // analysis.py. All optional so older serialized analyses still load.
    /// 6-band spectral balance via FFT (Hann-windowed, whole-track Welch-averaged mono).
    #[serde(default)]
    pub spectral_balance_6band: Option<SpectralBalance6>,
    /// Spectral-flux-based transient density. Higher = more percussive.
    /// 40 ms windows, 10 ms hop, positive flux normalized to mean RMS.
    #[serde(default)]
    pub transient_flux: Option<f32>,
    /// Pearson correlation between L and R channels. `[-1.0, +1.0]`.
    /// `None` for mono input.
    #[serde(default)]
    pub stereo_correlation: Option<f32>,
    /// Dynamic range as P95 minus P10 of RMS-block dB values. Better
    /// "how dynamic does this track feel" than crest factor. 100 ms
    /// windows at 50 ms hop.
    #[serde(default)]
    pub dynamic_range_p95_p10_db: Option<f32>,
    /// Maximum short-term (3 s sliding) LUFS via ebur128 Mode::S. True
    /// measurement, replaces the integrated+LRA*0.5 estimate.
    #[serde(default)]
    pub lufs_short_term_max_3s: Option<f32>,
    /// Composite "how hot does this mix feel" score in `[0, 1]`. Weighted
    /// combination of loudness, brightness, density, transient flux per
    /// Codex's analysis.py formula.
    #[serde(default)]
    pub energy_density_score: Option<f32>,
    /// Tier-2 Phase A backend-internal deep analysis. NEVER serialized
    /// (`serde(skip)` -> off the wire; defaults to None on deserialize). Moved
    /// into the profile store by `populate_profile_store` (Task 8).
    #[serde(skip)]
    pub deep_analysis: Option<std::sync::Arc<crate::deep_analysis::DeepAnalysis>>,
}

/// Compact, level-invariant snapshot of the source used by the Tier-1 adaptive
/// guardrails (see `docs/plans/2026-06-02-001-adaptive-dsp-tier1-guardrails.md`).
/// Carried on `AdvancedSettings` and injected before each chain build. **Backend-
/// owned (B2):** the backend resolves it from the `SourceProfileStore` via
/// `apply_resolved_profile` on the live-audition, preview, and Track Master paths
/// (an FE-supplied value is honored as an override); the Rust slow-lane runners
/// build it directly via `SourceProfile::from_analysis`. Every field is a share or
/// ratio independent of absolute level, so no LUFS normalization is required
/// before comparison. Not user-facing.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct SourceProfile {
    /// 6-band normalized energy shares (sum ~1.0).
    pub spectral_6: SpectralBalance6,
    /// Dynamic range as P95-P10 of 100 ms RMS blocks, in dB.
    pub dynamic_range_p95_p10_db: f32,
    /// EBU loudness range (LRA), in LU.
    pub dynamic_range_lu: f32,
    /// L/R Pearson correlation in `[-1, 1]`; `None` for mono sources.
    #[serde(default)]
    pub stereo_correlation: Option<f32>,
    /// Side-energy stereo width ratio (`analysis.rs::compute_stereo_width`).
    pub stereo_width: f32,
}

impl SourceProfile {
    /// Build from a completed source analysis. Returns `None` when the 6-band
    /// spectral balance is unavailable (signal too short/silent) — the EQ
    /// guardrails would have nothing to compare against in that case. Falls
    /// back to LRA when the P95-P10 dynamic-range measure is missing.
    pub fn from_analysis(a: &AnalysisResult) -> Option<Self> {
        Self::from_measurements(
            a.spectral_balance_6band,
            a.dynamic_range_p95_p10_db,
            a.dynamic_range_lu,
            a.stereo_correlation,
            a.stereo_width,
        )
    }

    /// The one place the raw measurements become a profile. `from_analysis`
    /// and the browser try-it engine (which measures the same whole-track
    /// values without an `AnalysisResult`) both route through here so the
    /// sentinels below cannot drift between the two.
    pub fn from_measurements(
        spectral_6: Option<SpectralBalance6>,
        dynamic_range_p95_p10_db: Option<f32>,
        dynamic_range_lu: f32,
        stereo_correlation: Option<f32>,
        stereo_width: f32,
    ) -> Option<Self> {
        let spectral_6 = spectral_6?;
        Some(Self {
            spectral_6,
            // When P95-P10 DR is missing, do NOT fall back to LRA — that aliases
            // an LU value into the dB DR ramp (B11). Use a "no DR trigger" dB
            // sentinel (100.0) so density rests entirely on the LRA ramp, which
            // has its own LU thresholds.
            dynamic_range_p95_p10_db: dynamic_range_p95_p10_db.unwrap_or(100.0),
            dynamic_range_lu,
            stereo_correlation,
            stereo_width,
        })
    }

    /// One-line human-readable summary of the trigger inputs, for the export
    /// receipt's "what adaptation produced this master" line (B5). `>= 100 dB`
    /// P95-P10 is the "no DR trigger" sentinel, shown as `n/a`.
    pub fn digest(&self) -> String {
        let s = &self.spectral_6;
        let dr = if self.dynamic_range_p95_p10_db >= 100.0 {
            "n/a".to_string()
        } else {
            format!("{:.1}dB", self.dynamic_range_p95_p10_db)
        };
        let corr = self
            .stereo_correlation
            .map(|c| format!("{c:.2}"))
            .unwrap_or_else(|| "mono".to_string());
        format!(
            "bright {:.2} / low {:.2} / DR {dr} / LRA {:.1}LU / corr {corr}",
            s.presence + s.air,
            s.sub + s.low,
            self.dynamic_range_lu,
        )
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrackRole {
    Opener,
    Closer,
    Single,
    Ballad,
    Interlude,
    AlbumTrack,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TrackCharacter {
    Bright,
    Dark,
    Dense,
    Sparse,
    Balanced,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InferenceConfidence {
    Strong,
    Moderate,
    Unsure,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Preset {
    Universal,
    Clarity,
    Tape,
    Spatial,
    Oomph,
    Warmth,
    Punch,
    Loud,
    Custom { id: String },
}

/// Phase A3: Delivery profile presets ported from
/// `../album-mastering-studio/src/album_mastering_studio/standards.py`.
///
/// Each non-`Custom` variant carries a complete (target LUFS, ceiling,
/// sample-rate hint, bit-depth) bundle for a specific delivery target.
/// At render time, when `delivery_profile != Custom`, the profile's
/// values shadow the corresponding fields in `AdvancedSettings`. `Custom`
/// means "use the user's explicit `lufs_offset_db` / `ceiling_dbtp` /
/// `bit_depth` / `target_sample_rate` exactly as set."
///
/// Sample rate is captured per profile and Track Master export honors it
/// through the offline SRC path. Album Master resolves one album-wide delivery
/// sample rate/channel count and converts source files into that shape.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DeliveryProfile {
    /// -14 LUFS, -1 dBTP, 48 kHz, 24-bit. Spotify / YouTube / Tidal / Amazon.
    #[default]
    StreamingUniversal,
    /// -16 LUFS, -1 dBTP, 48 kHz, 24-bit. Apple Music's tighter target.
    AppleMusic,
    /// -14 LUFS, -1 dBTP, 44.1 kHz, 16-bit. Red Book CD.
    Cd,
    /// -18 LUFS, -3 dBTP, 48 kHz, 24-bit. Generous headroom for the
    /// cutting engineer / RIAA pre-emphasis.
    VinylPremaster,
    /// -10.5 LUFS, -1 dBTP, 48 kHz, 24-bit. Rock / metal masters that
    /// don't translate well at the streaming -14 target.
    LoudRock,
    /// -23 LUFS, -1 dBTP, 48 kHz, 24-bit. EBU R128 broadcast.
    BroadcastEu,
    /// -24 LUFS, -2 dBTP, 48 kHz, 24-bit. ATSC A/85 broadcast.
    BroadcastUs,
    /// No shadowing — render uses the user's explicit `lufs_offset_db`,
    /// `ceiling_dbtp`, `bit_depth`, and `target_sample_rate` fields
    /// from `AdvancedSettings` verbatim.
    Custom,
}

impl DeliveryProfile {
    /// Target integrated LUFS for non-Custom profiles. `None` when
    /// `Custom` (engine falls back to `AdvancedSettings::lufs_offset_db`).
    pub fn target_lufs(&self) -> Option<f32> {
        match self {
            Self::StreamingUniversal => Some(-14.0),
            Self::AppleMusic => Some(-16.0),
            Self::Cd => Some(-14.0),
            Self::VinylPremaster => Some(-18.0),
            Self::LoudRock => Some(-10.5),
            Self::BroadcastEu => Some(-23.0),
            Self::BroadcastUs => Some(-24.0),
            Self::Custom => None,
        }
    }

    /// True-peak ceiling in dBTP for non-Custom profiles. `None` for
    /// `Custom`.
    pub fn ceiling_dbtp(&self) -> Option<f32> {
        match self {
            Self::StreamingUniversal
            | Self::AppleMusic
            | Self::Cd
            | Self::LoudRock
            | Self::BroadcastEu => Some(-1.0),
            Self::VinylPremaster => Some(-3.0),
            Self::BroadcastUs => Some(-2.0),
            Self::Custom => None,
        }
    }

    /// Recommended output sample rate. Captured for future resampling
    /// support — A3 does NOT resample; the renderer writes at the
    /// source's sample rate regardless of this value.
    pub fn output_sample_rate(&self) -> Option<u32> {
        match self {
            Self::Cd => Some(44_100),
            Self::StreamingUniversal
            | Self::AppleMusic
            | Self::VinylPremaster
            | Self::LoudRock
            | Self::BroadcastEu
            | Self::BroadcastUs => Some(48_000),
            Self::Custom => None,
        }
    }

    /// Output bit depth for non-Custom profiles. Honored by the WAV writer.
    pub fn output_bit_depth(&self) -> Option<u16> {
        match self {
            Self::Cd => Some(16),
            Self::StreamingUniversal
            | Self::AppleMusic
            | Self::VinylPremaster
            | Self::LoudRock
            | Self::BroadcastEu
            | Self::BroadcastUs => Some(24),
            Self::Custom => None,
        }
    }
}

// ============================================================================
// Phase B — Album Master mode types. See docs/ALBUM_MASTER_PLAN.md for the
// full spec. Each non-`Custom` AlbumArc variant carries one of the four
// 6-point intensity curves ported from Codex's `arc.py::ARC_PRESETS`. The
// runtime cosine-eased resample to actual track count lives in
// `engine.rs::arc_planner`.
// ============================================================================

/// Phase B+ — position-aware album character labels ported from Codex's
/// `character.py`. Distinct from `TrackCharacter` which is intrinsic
/// (Bright/Dark/Dense/Sparse/Balanced); these are inferred per-track in
/// the context of the WHOLE album: a track may be `AcousticFolk` on
/// its own but `ReturnAcoustic` if it sits in the back half AFTER a
/// `HeavyDjent` track in the same album.
///
/// Used by the arc planner to apply per-character LUFS offsets and the
/// per-character `mastering_bias` EQ moves. Optional — older serialized
/// plans / analyses load with None.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum AlbumCharacter {
    AcousticFolk,
    Transition,
    HeavyDjent,
    /// `AcousticFolk` whose album-position falls AFTER a `HeavyDjent`
    /// track and in the back half. Codex's listening sessions found
    /// these tracks needed a different (deeper) LUFS pull than a
    /// front-half acoustic track.
    ReturnAcoustic,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AlbumArcKind {
    /// Codex curve (0.32, 0.52, 0.78, 1.00, 0.70, 0.46). Invitation →
    /// climb → peak → release → afterglow.
    #[default]
    Cinematic,
    /// Codex curve (0.78, 0.66, 0.55, 0.43, 0.34, 0.28). Bright → dim →
    /// private.
    Afterhours,
    /// Codex curve (0.46, 0.62, 0.78, 0.96, 1.00, 0.74). DJ-set energy ramp.
    ClubPeak,
    /// Codex curve (0.58, 0.34, 0.86, 0.48, 1.00, 0.39). Deliberately
    /// unstable.
    FeverDream,
}

impl AlbumArcKind {
    /// The 6-point intensity curve for this arc — values in roughly
    /// `[0.2, 1.0]`. Ported verbatim from Codex's
    /// `arc.py::ARC_PRESETS`.
    pub fn curve(&self) -> [f32; 6] {
        match self {
            Self::Cinematic => [0.32, 0.52, 0.78, 1.00, 0.70, 0.46],
            Self::Afterhours => [0.78, 0.66, 0.55, 0.43, 0.34, 0.28],
            Self::ClubPeak => [0.46, 0.62, 0.78, 0.96, 1.00, 0.74],
            Self::FeverDream => [0.58, 0.34, 0.86, 0.48, 1.00, 0.39],
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum AlbumArc {
    /// One of the four named Codex arcs.
    Preset { preset: AlbumArcKind },
    /// Manual per-track LUFS offsets — one entry per track in playback
    /// order. Lets the user override the arc entirely.
    Custom { lufs_offsets: Vec<f32> },
}

impl Default for AlbumArc {
    fn default() -> Self {
        Self::Preset {
            preset: AlbumArcKind::Cinematic,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum TransitionKind {
    /// Sample-accurate butt-splice. No silence between tracks.
    Direct,
    /// `duration_seconds` of digital silence between tracks.
    Gap,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct TransitionSpec {
    pub kind: TransitionKind,
    /// Clamped to `[0.0, 5.0]` at the planner / render layer. Ignored
    /// when `kind = Direct`.
    pub duration_seconds: f32,
}

impl TransitionSpec {
    pub const fn direct() -> Self {
        Self {
            kind: TransitionKind::Direct,
            duration_seconds: 0.0,
        }
    }
    pub const fn gap(seconds: f32) -> Self {
        Self {
            kind: TransitionKind::Gap,
            duration_seconds: seconds,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlbumTrackEntry {
    pub track_id: TrackId,
    /// 1-indexed playback position. The Vec position in
    /// `AlbumPlan::tracks` is the canonical order; this field is for
    /// the manifest and the per-track file-name prefix.
    pub position: u32,
    pub role: TrackRole,
    /// `true` once the user manually overrides the role so re-planning
    /// doesn't clobber the choice.
    #[serde(default)]
    pub role_locked: bool,
    /// Per-track LUFS shift applied by the arc planner. Added on top of
    /// the per-track `MasteringSettings::effective_target_lufs()` at
    /// render time. Negative = quieter than the album-intent target.
    pub arc_lufs_offset_db: f32,
    /// Per-track intensity multiplier. `1.0` = the album-intent intensity;
    /// >1.0 pushes harder for this track; <1.0 softens.
    pub intensity_scale: f32,
    /// Phase B+ — position-aware character label. Drives the
    /// per-character LUFS offset (built into arc_lufs_offset_db) and
    /// the per-character mastering_bias EQ moves at render time.
    /// None means "no album-character signal — use intrinsic character
    /// only / treat as a default track."
    #[serde(default)]
    pub album_character: Option<AlbumCharacter>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlbumPlan {
    pub title: String,
    #[serde(default)]
    pub arc: AlbumArc,
    /// Tracks in playback order. Vec position is authoritative; the
    /// `position` field on each entry is derived for display / manifest.
    pub tracks: Vec<AlbumTrackEntry>,
    /// `tracks.len() - 1` entries (or 0 for single-track albums).
    /// `transitions[i]` is the join between `tracks[i]` and
    /// `tracks[i + 1]`.
    pub transitions: Vec<TransitionSpec>,
    /// Album-level intensity multiplier — feeds into the arc resample
    /// and per-track DSP. Clamped `[0.0, 2.0]`.
    pub intensity: f32,
    /// Album-wide delivery sample rate in Hz. `None` = Auto (highest
    /// source rate among the album's tracks). `Some(44100|48000|96000)`
    /// converts every track to this rate. Added for Album SR parity;
    /// `serde(default)` keeps pre-parity saved projects deserializing.
    #[serde(default)]
    pub delivery_sample_rate: Option<u32>,
    /// Album-wide delivery bit depth. `None` = Auto (first track's
    /// `effective_bit_depth()`, the historical behavior).
    #[serde(default)]
    pub delivery_bit_depth: Option<u16>,
}

impl Default for AlbumPlan {
    fn default() -> Self {
        Self {
            title: String::new(),
            arc: AlbumArc::default(),
            tracks: Vec::new(),
            transitions: Vec::new(),
            intensity: 1.0,
            delivery_sample_rate: None,
            delivery_bit_depth: None,
        }
    }
}

/// Per-band centre / corner frequencies for the seven user EQ bands, in Hz.
///
/// Until 2026-08-18 these were constants inside `ChainCoeffs::from_settings`;
/// the Visual EQ drew seven draggable points that could only move vertically,
/// which read as a parametric EQ and behaved as a fixed-band one (owner
/// feedback). The defaults below are EXACTLY those constants, so a settings
/// value that never touches this struct produces bit-identical coefficients —
/// that is what keeps every preset byte-identity snapshot green.
///
/// `#[serde(default)]` at the use site keeps every pre-existing `.ams.json`
/// project and user preset loading. Each band has a clamp range
/// (`RANGES`) chosen so neighbouring bands cannot cross and the two shelves
/// stay at the ends of the spectrum; the engine clamps on the way in, so a
/// hostile or stale value can never place a peak at 20 kHz.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct EqBandFrequencies {
    pub sub_hz: f32,
    pub low_hz: f32,
    pub low_mid_hz: f32,
    pub mid_hz: f32,
    pub high_mid_hz: f32,
    pub high_hz: f32,
    pub sparkle_hz: f32,
}

impl EqBandFrequencies {
    /// The chain's historical fixed frequencies. Do not retune casually — the
    /// preset calibration (`PresetCalibration`) was voiced against them.
    pub const DEFAULT: Self = Self {
        sub_hz: 80.0,
        low_hz: 200.0,
        low_mid_hz: 400.0,
        mid_hz: 1500.0,
        high_mid_hz: 3500.0,
        high_hz: 6000.0,
        sparkle_hz: 12_000.0,
    };

    /// `[min, max]` per band, in the struct's field order. Mirrored by
    /// `EQ_BAND_RANGES` in `src/bindings.ts`. Chosen so neighbours cannot
    /// cross AND so a band pushed to its extreme never lands exactly on the
    /// neighbouring band's DEFAULT (LOW tops out at 350, under LOW-MID's
    /// 400; HIGH-MID at 5500, under HIGH's 6000) — two nodes on the same
    /// pixel is an ambiguity the UI would otherwise have to guess at.
    pub const RANGES: [(f32, f32); 7] = [
        (30.0, 150.0),
        (100.0, 350.0),
        (250.0, 800.0),
        (800.0, 3000.0),
        (2000.0, 5500.0),
        (4000.0, 10_000.0),
        (8000.0, 16_000.0),
    ];

    /// Every band clamped into its range; non-finite values fall back to the
    /// default for that band.
    pub fn clamped(self) -> Self {
        fn c(v: f32, (lo, hi): (f32, f32), fallback: f32) -> f32 {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                fallback
            }
        }
        let d = Self::DEFAULT;
        let r = Self::RANGES;
        Self {
            sub_hz: c(self.sub_hz, r[0], d.sub_hz),
            low_hz: c(self.low_hz, r[1], d.low_hz),
            low_mid_hz: c(self.low_mid_hz, r[2], d.low_mid_hz),
            mid_hz: c(self.mid_hz, r[3], d.mid_hz),
            high_mid_hz: c(self.high_mid_hz, r[4], d.high_mid_hz),
            high_hz: c(self.high_hz, r[5], d.high_hz),
            sparkle_hz: c(self.sparkle_hz, r[6], d.sparkle_hz),
        }
    }
}

impl Default for EqBandFrequencies {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MasteringSettings {
    pub preset: Preset,
    pub intensity: f32,
    /// Phase B.1: 80 Hz peaking EQ. User offset on top of preset baseline.
    /// `#[serde(default)]` keeps older project files loading at 0.0.
    #[serde(default)]
    pub eq_sub_db: f32,
    pub eq_low_db: f32,
    /// Phase A2: low-mid peaking EQ (400 Hz, Q=0.9). User offset on top of
    /// the preset's baseline `low_mid_db`. `#[serde(default)]` so projects
    /// saved before this field existed load with a 0.0 value (matching the
    /// chain's identity behavior at neutral gain).
    #[serde(default)]
    pub eq_low_mid_db: f32,
    pub eq_mid_db: f32,
    /// Phase B.1: 3.5 kHz peaking EQ. User offset on top of preset baseline.
    /// `#[serde(default)]` keeps older project files loading at 0.0.
    #[serde(default)]
    pub eq_high_mid_db: f32,
    pub eq_high_db: f32,
    /// Phase B.1: 12 kHz high-shelf EQ. User offset on top of preset baseline.
    /// `#[serde(default)]` keeps older project files loading at 0.0.
    #[serde(default)]
    pub eq_sparkle_db: f32,
    /// 2026-08-18: per-band frequencies for the seven EQ bands above. Defaults
    /// are the chain's historical constants (see `EqBandFrequencies`), so
    /// older projects/presets load unchanged and sound unchanged.
    #[serde(default)]
    pub eq_bands: EqBandFrequencies,
    pub volume_match: bool,
    /// Source-track integrated LUFS, injected by the playback driver
    /// before each `updateChain` so the chain can compute a proper
    /// Volume Match attenuation (target_lufs - source_lufs) instead of
    /// merely undoing the input-gain stage. `None` falls back to the
    /// legacy "undo input gain" behavior. Not user-facing — set by the
    /// frontend from the current track's `AnalysisResult.lufs_integrated`.
    #[serde(default)]
    pub source_lufs_integrated: Option<f32>,
    /// Pre-chain gain. Negative values back off the source before the preset
    /// EQ/saturation/limiter sees it — useful for already-mastered material
    /// that would otherwise clip when the preset adds its baseline gain push.
    /// Default 0 dB. Phase 12.1 Dan feedback.
    #[serde(default)]
    pub input_gain_db: f32,
    /// Post-limiter trim. Applied after the chain's limiter and volume-match
    /// stages. Default 0 dB. Boosting above 0 here can re-introduce peaks
    /// above the ceiling, which is intentionally allowed so a user can match
    /// reference loudness — but the export receipt's true-peak check will
    /// catch the result.
    #[serde(default)]
    pub output_gain_db: f32,
    /// Phase A3 — delivery profile preset. When non-`Custom`, shadows
    /// `lufs_offset_db`, `ceiling_dbtp`, and `bit_depth` at render time
    /// with the profile's values. `Custom` means "use the explicit
    /// advanced fields as-is." `#[serde(default)]` so older `.ams.json`
    /// projects load with the streaming-universal default.
    #[serde(default)]
    pub delivery_profile: DeliveryProfile,
    /// Phase B — Album Master mode. `None` for Track Master mode. When
    /// `Some`, the render pipeline reads per-track arc offsets / intensity
    /// scales from the plan and shadows the per-track settings accordingly.
    #[serde(default)]
    pub album: Option<AlbumPlan>,
    pub advanced: AdvancedSettings,
}

impl MasteringSettings {
    /// Phase A3 — effective target LUFS for the post-chain landing stage.
    /// When `delivery_profile` is non-`Custom`, the profile's target wins;
    /// `Custom` falls back to `advanced.lufs_offset_db`. Used by the render
    /// pipeline in `engine.rs`.
    pub fn effective_target_lufs(&self) -> Option<f32> {
        self.delivery_profile
            .target_lufs()
            .or(self.advanced.lufs_offset_db)
    }

    /// Auto gain staging's switch is on (whether or not it can act).
    pub fn auto_gain_staging_enabled(&self) -> bool {
        self.advanced.auto_gain_staging.is_some_and(|a| a.enabled)
    }

    /// The resolved gains the chain applies: only while the switch is on, a
    /// loudness target exists, the surface is Track Master, and resolved,
    /// finite gains are present (contract rules 6 and 7). Everything else is
    /// inert, and the chain is then bit-identical to the feature not
    /// existing.
    pub fn active_gain_staging(&self) -> Option<ResolvedGainStaging> {
        if !self.auto_gain_staging_enabled()
            || self.album.is_some()
            || self.effective_target_lufs().is_none_or(|t| !t.is_finite())
        {
            return None;
        }
        self.advanced
            .gain_staging_resolved
            .filter(|r| r.level_in_db.is_finite() && r.limiter_drive_db.is_finite())
    }

    /// Phase A3 — effective true-peak ceiling in dBTP. Profile shadows the
    /// user-set value when non-`Custom`. Falls back to `-1.0` when no
    /// value is set anywhere (matches the prior default).
    pub fn effective_ceiling_dbtp(&self) -> f32 {
        self.delivery_profile
            .ceiling_dbtp()
            .or(self.advanced.ceiling_dbtp)
            .unwrap_or(-1.0)
    }

    /// Phase A3 — effective output bit depth. Profile shadows the user-
    /// set value when non-`Custom`. Falls back to `24` when no value is
    /// set anywhere (matches the prior default).
    pub fn effective_bit_depth(&self) -> u16 {
        self.delivery_profile
            .output_bit_depth()
            .or(self.advanced.bit_depth)
            .unwrap_or(24)
    }

    /// Effective rendered sample rate for Track Master export. Non-Custom
    /// profiles shadow `advanced.target_sample_rate`; Custom + `None` means
    /// preserve source rate.
    pub fn effective_sample_rate(&self, source_sample_rate: u32) -> u32 {
        self.delivery_profile
            .output_sample_rate()
            .or(self.advanced.target_sample_rate)
            .unwrap_or(source_sample_rate)
    }

    /// A concrete requested delivery rate when one exists. `None` means
    /// "Source" in Custom mode, so the expected rendered rate depends on the
    /// imported file rather than a fixed delivery target.
    pub fn requested_delivery_sample_rate(&self) -> Option<u32> {
        self.delivery_profile
            .output_sample_rate()
            .or(self.advanced.target_sample_rate)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CompressionMode {
    #[default]
    Preset,
    Manual,
    Off,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct AdvancedSettings {
    pub lufs_offset_db: Option<f32>,
    pub ceiling_dbtp: Option<f32>,
    pub width: Option<f32>,
    pub warmth: Option<f32>,
    pub presence_air: Option<f32>,
    #[serde(default)]
    pub compression_mode: CompressionMode,
    pub compression_density: Option<f32>,
    // Phase 12.2 — per-band compressor overrides. `None` => the macro slider
    // (compression_density) drives that band's threshold; per-band ratio /
    // attack / release fall back to fixed musical defaults (see
    // `ChainCoeffs::from_settings`). `Some(v)` => override the macro for this
    // band/parameter only. All `#[serde(default)]` so older sessions and
    // older frontends parse cleanly.
    #[serde(default)]
    pub compression_low_threshold_db: Option<f32>,
    #[serde(default)]
    pub compression_low_ratio: Option<f32>,
    #[serde(default)]
    pub compression_low_attack_ms: Option<f32>,
    #[serde(default)]
    pub compression_low_release_ms: Option<f32>,
    #[serde(default)]
    pub compression_mid_threshold_db: Option<f32>,
    #[serde(default)]
    pub compression_mid_ratio: Option<f32>,
    #[serde(default)]
    pub compression_mid_attack_ms: Option<f32>,
    #[serde(default)]
    pub compression_mid_release_ms: Option<f32>,
    #[serde(default)]
    pub compression_high_threshold_db: Option<f32>,
    #[serde(default)]
    pub compression_high_ratio: Option<f32>,
    #[serde(default)]
    pub compression_high_attack_ms: Option<f32>,
    #[serde(default)]
    pub compression_high_release_ms: Option<f32>,
    /// Phase 12.2 — when `Some(false)`, the multiband compressor runs
    /// independent L/R envelope followers per band. Default (`None` or
    /// `Some(true)`) links stereo: a single max-of-|L|,|R| envelope drives the
    /// same gain reduction on both channels, the standard mastering choice.
    #[serde(default)]
    pub compression_link_stereo: Option<bool>,
    pub bit_depth: Option<u16>,
    pub target_sample_rate: Option<u32>,
    /// Tier-1 adaptive guardrail strength in `[0, 1]`. `None` => engine default
    /// (`ADAPTIVE_STRENGTH_DEFAULT`, on). `0.0` => guardrails off (presets behave
    /// exactly like the non-adaptive chain). Scales all defensive trims; the
    /// per-axis caps and character floor apply independently of strength. See
    /// `docs/plans/2026-06-02-001-adaptive-dsp-tier1-guardrails.md`.
    #[serde(default)]
    pub adaptive_strength: Option<f32>,
    /// Tier-1 adaptive guardrails: level-invariant source snapshot, injected
    /// before each chain build. `None` => guardrails inert (the chain is
    /// byte-identical to the non-adaptive path, which is what keeps the
    /// `preset_byte_identity` snapshots stable). Not user-facing.
    #[serde(default)]
    pub source_profile: Option<SourceProfile>,
    /// Tier-2 Phase B: per-axis confidence derived from the cached `DeepAnalysis`,
    /// injected alongside `source_profile` before each chain build to scale the
    /// guardrail trims (reduce-only, anti-homogenization). `#[serde(skip)]` =>
    /// backend-internal, never on the wire; `None` => full confidence (the chain
    /// stays byte-identical to Tier-1). Resolved by `apply_resolved_confidence`.
    #[serde(skip)]
    pub source_confidence: Option<crate::confidence::Confidence>,
    /// Adaptive Compressor MVP: backend-resolved, gate-controlled per-band
    /// compressor easing. `serde(skip)` keeps AC-2 wire-clean; stale values are
    /// ignored unless the shared runtime gate is ON.
    #[serde(skip)]
    pub compression_guards: Option<crate::guardrails::CompressionGuards>,
    /// Smart Match: the chosen reference, the on/off switch and the match
    /// amount (Smart Match plan, Slice 4). `None` means no Smart Match state
    /// and is never written, so a project without a reference has exactly the
    /// shape earlier builds wrote. (The public 0.9.2 build also ignores
    /// unknown fields: its `read_session` parses with plain serde and no
    /// settings type denies unknown fields, checked at its tag.) Saved user
    /// presets never carry it (plan M12; `settings.rs` strips it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_match: Option<SmartMatchSettings>,
    /// Auto gain staging (Beta): the Advanced switch and the loudness
    /// priority (auto gain staging plan, Slice 2). `None` means the song never
    /// used it, which is off, and is never written, so a project that never
    /// touched it keeps the exact shape the public 0.9.2 build reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_gain_staging: Option<AutoGainStagingSettings>,
    /// Auto gain staging: the gains the backend resolved for this render.
    /// `serde(skip)` keeps them off the wire, so the frontend can never set
    /// them (contract rules 1 and 9). The chain applies them only while the
    /// feature is active (`MasteringSettings::active_gain_staging`).
    #[serde(skip)]
    pub gain_staging_resolved: Option<ResolvedGainStaging>,
}

/// Auto gain staging: which way to resolve a conflict between the chosen
/// loudness and the clean limit (plan A3/A4).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum LoudnessPriority {
    /// Stop when the limiter would take more than the clean limit.
    #[default]
    Clean,
    /// Reach the chosen loudness, past the clean limit if needed.
    ReachTarget,
}

/// Auto gain staging state saved with a song.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Default)]
pub struct AutoGainStagingSettings {
    /// The Advanced switch. Off by default (A2).
    #[serde(default)]
    pub enabled: bool,
    /// Loudness priority, shown only while the switch is on.
    #[serde(default)]
    pub priority: LoudnessPriority,
}

/// Auto gain staging: level in and the limiter drive are each limited to the
/// existing input-gain range (plan contract rule 2; E8 bounded gains).
pub const GAIN_STAGING_RANGE_DB: f32 = 24.0;

/// The gains auto gain staging resolved for one render. Backend-only.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ResolvedGainStaging {
    /// Level in, dB, added to the Style push and the user's input gain.
    pub level_in_db: f32,
    /// Limiter drive, dB, applied immediately before the limiter.
    pub limiter_drive_db: f32,
    /// The limiter's largest gain reduction in the render, dB.
    pub limiter_load_db: f32,
    /// The drive stopped at the clean limit short of the target.
    pub stopped_at_clean_limit: bool,
    /// Reach target: more drive stopped raising the delivered loudness,
    /// because the song's peaks hold it down under the ceiling.
    pub stopped_by_peak_check: bool,
}

/// What the Advanced line shows for auto gain staging while the switch is
/// on: the state of the loaded song's resolution, taken from the
/// computation the audio uses (decision A9). The frontend formats it and
/// never recomputes a gain.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AutoGainStagingReadout {
    /// No loudness target, so the feature is inert.
    NoTarget,
    /// Album renders: the feature applies to Track Master only.
    Album,
    /// No usable loudness measurement of the source.
    Unusable,
    /// A resolution is in flight. Nothing shown is settled (rule 8).
    Measuring,
    /// Audition plays the fast estimate while the exact resolution is still
    /// in flight (Slice 8); the line shows these numbers with "refining…".
    Estimated {
        level_in_db: f32,
        limiter_drive_db: f32,
        limiter_load_db: f32,
        stopped_at_clean_limit: bool,
        stopped_by_peak_check: bool,
        delivered_lufs: f32,
        target_lufs: f32,
    },
    /// The gains the chain applies, and the loudness they deliver.
    Settled {
        level_in_db: f32,
        limiter_drive_db: f32,
        limiter_load_db: f32,
        stopped_at_clean_limit: bool,
        stopped_by_peak_check: bool,
        delivered_lufs: f32,
        target_lufs: f32,
    },
}

/// Edge-triggered auto gain staging status for the loaded song, emitted on
/// `auto-gain-staging:status`. `readout` is `None` while the switch is off or
/// nothing is loaded.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct AutoGainStagingStatus {
    pub track_id: Option<TrackId>,
    pub readout: Option<AutoGainStagingReadout>,
}

/// Smart Match state saved with a song (plan M9): the reference's measured
/// numbers and its display name, never its audio or its path, so a project
/// reopens with the same match on any machine without the reference file.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SmartMatchSettings {
    /// The chosen reference; `None` when the user has not chosen one.
    #[serde(default)]
    pub reference: Option<SmartMatchReference>,
    /// The on/off switch. A newly chosen reference starts on.
    #[serde(default = "smart_match_default_enabled")]
    pub enabled: bool,
    /// Match amount in `[0, 1]`; starts at `smart_match::DEFAULT_AMOUNT`.
    /// Out-of-range values are clamped where the decision reads them.
    #[serde(default = "smart_match_default_amount")]
    pub amount: f32,
}

impl Default for SmartMatchSettings {
    fn default() -> Self {
        Self {
            reference: None,
            enabled: smart_match_default_enabled(),
            amount: smart_match_default_amount(),
        }
    }
}

fn smart_match_default_enabled() -> bool {
    true
}

fn smart_match_default_amount() -> f32 {
    crate::smart_match::DEFAULT_AMOUNT
}

/// A reference song as Smart Match stores it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SmartMatchReference {
    /// Display name: the file name without its extension. Plain text only;
    /// nothing ever uses it as a path.
    pub name: String,
    /// The reference's six band shares, measured by the same meter as the
    /// track (`analysis::compute_spectral_balance_6band`).
    pub spectral_6: SpectralBalance6,
    /// The reference's integrated loudness in LUFS, measured when the file
    /// was picked (2026-12-11). Shown and offered as a loudness target; the
    /// chain never reads it. Absent on a reference picked by an earlier
    /// build, and then not written, so such a reference is stored exactly
    /// as that build stored it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loudness_lufs: Option<f32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WaveformPeaks {
    pub track_id: TrackId,
    pub channels: Vec<Vec<f32>>,
    pub samples_per_pixel: u32,
    pub total_samples: u64,
    pub sample_rate: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RenderKind {
    Preview,
    Master,
    Album,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    Running,
    Done,
    Failed { reason: String },
    Cancelled,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RenderJob {
    /// File identity survives unavailable measurements. Absent in older jobs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivered_format: Option<crate::export_format::DeliveredFormat>,
    pub id: String,
    pub job_id: String,
    pub kind: RenderKind,
    pub target_tracks: Vec<TrackId>,
    pub status: JobStatus,
    pub progress: f32,
    pub started_at_iso: String,
    pub output_paths: Vec<String>,
    // Phase B+ Step 8 prep / Codex audit 2026-05-13 P0: measurements taken on
    // the rendered output samples, not on the source. `None` for render paths
    // that don't measure yet (album master). Single-track preview and master
    // populate this so the export receipt can stop quoting source analysis.
    #[serde(default)]
    pub measurements: Option<RenderedMeasurements>,
}

/// Post-render measurements taken on the final f32 sample buffer immediately
/// before WAV write. The receipt these feed shows the user what was actually
/// produced, not what the source looked like before the chain ran.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct RenderedMeasurements {
    #[serde(default)]
    pub mp3_bitrate_kbps: Option<u16>,
    pub lufs_integrated: f32,
    pub true_peak_dbtp: f32,
    pub dynamic_range_lu: f32,
    pub sample_rate: u32,
    pub bit_depth: u16,
    /// B5 — adaptive-DSP traceability: the Adapt Strength the chain actually used
    /// (clamped). `#[serde(default)]` keeps older serialized jobs loading.
    #[serde(default)]
    pub effective_adaptive_strength: f32,
    /// B5 — one-line digest of the source profile that drove adaptation, or
    /// `None` when guardrails were inert (no profile, strength 0, or album). A
    /// delivered master is then traceable to what adaptation produced it.
    #[serde(default)]
    pub source_profile_digest: Option<String>,
    /// Tier-2 Phase B traceability: one-line per-axis confidence digest that gated
    /// adaptation, or `None` when confidence gating was inert (off, no deep read, or
    /// strength 0). `#[serde(default)]` for back-compat with older receipts.
    #[serde(default)]
    pub confidence_digest: Option<String>,
    /// Adaptive Compressor MVP traceability: backend-resolved guard summary for
    /// per-band compression easing, or `None` while the gate is off/inert.
    #[serde(default)]
    pub compression_digest: Option<String>,
    /// Smart Match traceability: the export receipt's locked Smart Match line
    /// (`smart_match::receipt_digest`), or `None` when no reference is stored.
    /// Never written when `None`, so receipts that never used Smart Match
    /// (and every phone receipt) keep their exact shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_match_digest: Option<String>,
    /// Auto gain staging traceability: the receipt's locked line
    /// (`gain_staging::receipt_digest`), or `None` when the song never used
    /// the feature. Never written when `None`, so every other receipt (and
    /// every phone receipt) keeps its exact shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_gain_staging_digest: Option<String>,
    /// The loudness target, present only when the render fell short of it
    /// (stopped at the clean limit or by the peak check, or delivered further
    /// below it than the `target_not_reached` check allows), so the receipt
    /// can show the delivered loudness against the target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_gain_staging_target_lufs: Option<f32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum QualityLevel {
    Info,
    Warning,
    Critical,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QualityCheck {
    pub level: QualityLevel,
    pub code: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExportReport {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivered_format: Option<crate::export_format::DeliveredFormat>,
    pub track_id: TrackId,
    pub output_path: String,
    pub measured_lufs: f32,
    pub measured_true_peak_dbtp: f32,
    pub measured_dynamic_range_lu: f32,
    pub source_format: String,
    pub destination_format: String,
    pub sample_rate: u32,
    pub bit_depth: u16,
    /// B5 — adaptive-DSP traceability mirrored onto the receipt (sourced from the
    /// render's `RenderedMeasurements`). `#[serde(default)]` for back-compat.
    #[serde(default)]
    pub effective_adaptive_strength: f32,
    #[serde(default)]
    pub source_profile_digest: Option<String>,
    #[serde(default)]
    pub confidence_digest: Option<String>,
    #[serde(default)]
    pub compression_digest: Option<String>,
    /// Smart Match line, mirrored from the render's `RenderedMeasurements`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_match_digest: Option<String>,
    /// Auto gain staging line and stopped-at target, mirrored from the
    /// render's `RenderedMeasurements`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_gain_staging_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_gain_staging_target_lufs: Option<f32>,
    /// 2026-06-09 export-metrics inquiry — true when the measured_* fields
    /// describe the rendered output (`RenderedMeasurements`) rather than the
    /// legacy source-analysis fallback. Gates checks that compare delivered
    /// loudness against the target. `#[serde(default)]` for back-compat.
    #[serde(default)]
    pub measurements_are_rendered: bool,
    pub checks: Vec<QualityCheck>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum ProjectMode {
    Track,
    Album,
}

/// Standard vs Advanced UI view. Persisted PER TRACK in
/// `ProjectState::view_by_track_id` (F6 owner smoke) so switching tracks
/// restores the view the user last explicitly chose for each, instead of a
/// single global last-view that a force-bounce to Advanced could clobber.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ViewMode {
    Standard,
    Advanced,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProjectState {
    pub schema_version: u32,
    pub mode: ProjectMode,
    pub tracks: Vec<ImportedTrack>,
    pub track_order: Vec<TrackId>,
    pub track_settings: HashMap<String, MasteringSettings>,
    pub album_intent: Option<MasteringSettings>,
    /// Album-panel choices that live outside `album_intent` and are used
    /// when building the AlbumPlan at export time. Defaulted so older
    /// project/session files reopen with the same visible UI defaults.
    #[serde(default)]
    pub album_arc_kind: AlbumArcKind,
    #[serde(default = "default_album_intensity")]
    pub album_intensity: f32,
    #[serde(default)]
    pub album_title: String,
    #[serde(default)]
    pub album_sample_rate: Option<u32>,
    #[serde(default)]
    pub album_bit_depth: Option<u16>,
    /// Set of track IDs whose per-track `track_settings` should override the
    /// shared `album_intent` during album rendering. Defaulted so older
    /// sessions (without this field) deserialize cleanly as "no overrides."
    #[serde(default)]
    pub track_override_album: Vec<TrackId>,
    /// F5 (owner smoke): the track selected when the session was saved, so a
    /// restore lands the user where they left off instead of on the first
    /// track. Defaulted so older session files reopen unchanged (restore
    /// falls back to the first track when absent or stale).
    #[serde(default)]
    pub selected_track_id: Option<TrackId>,
    /// F6 (owner smoke): the view (Standard/Advanced) the user last explicitly
    /// chose for each track, keyed by track id. Switching tracks restores that
    /// choice; the force-bounce to Advanced for a dirty track still renders
    /// Advanced but never writes here — only explicit user choices land in this
    /// map. Defaulted (empty) so older sessions reopen unchanged.
    #[serde(default)]
    pub view_by_track_id: HashMap<String, ViewMode>,
    pub last_saved_iso: Option<String>,
}

fn default_album_intensity() -> f32 {
    1.0
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum PresetKind {
    Track,
    Album,
    Shared,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserPreset {
    pub id: String,
    pub name: String,
    pub kind: PresetKind,
    pub settings: MasteringSettings,
    pub created_at_iso: String,
}

#[derive(Debug, Error, Clone)]
pub enum CommandError {
    #[error("invalid path: {0}")]
    InvalidPath(String),
    #[error("decode error: {0}")]
    Decode(String),
    #[error("render error: {0}")]
    Render(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("{0}")]
    Other(String),
}

impl CommandError {
    /// Prefix `context` onto the message while KEEPING the variant. Wrapping
    /// errors into `Other` at aggregation points erases the error class the
    /// mobile bridges expose as a machine-readable `code` (S8.3a) — use this
    /// instead of `Other(format!(...))` when re-wrapping a typed error.
    pub fn with_context(self, context: &str) -> Self {
        match self {
            CommandError::InvalidPath(m) => CommandError::InvalidPath(format!("{context}: {m}")),
            CommandError::Decode(m) => CommandError::Decode(format!("{context}: {m}")),
            CommandError::Render(m) => CommandError::Render(format!("{context}: {m}")),
            CommandError::Io(m) => CommandError::Io(format!("{context}: {m}")),
            CommandError::Other(m) => CommandError::Other(format!("{context}: {m}")),
        }
    }
}

impl Serialize for CommandError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type CommandResult<T> = Result<T, CommandError>;

/// Deterministic ISO 8601 string used as a frozen timestamp in TEST
/// fixtures that construct `AnalysisResult` / `RenderJob` / `UserPreset`
/// by hand. Production code paths use `now_iso()` instead so reports
/// and manifests record real current timestamps.
pub const ISO_PLACEHOLDER: &str = "2026-05-11T12:00:00Z";

/// Current UTC timestamp formatted as RFC 3339 / ISO 8601. Used by every
/// production call site that needs a "when did this happen" string —
/// analysis `measured_at_iso`, render `started_at_iso` /
/// `rendered_at_iso`, preset `created_at_iso`, album manifest fields.
/// Prior to B4 these were all hardcoded to `ISO_PLACEHOLDER` (a frozen
/// `2026-05-11T12:00:00Z`), so reports couldn't distinguish between
/// two renders by timestamp. Tests still use `ISO_PLACEHOLDER` for
/// deterministic fixture construction.
pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339()
}

/// Real analysis progress emitted on the `analysis:progress` event channel.
/// `batch_id` lets the frontend ignore late events from superseded analyses.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct AnalysisProgress {
    pub batch_id: String,
    pub fraction: f32,
    pub label: String,
}

/// Edge-triggered loudness-landing status emitted on `landing:status`.
/// `track_id` keeps the UI from painting one track's catch-up note on another.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct LandingStatus {
    pub track_id: Option<TrackId>,
    pub pending: bool,
}

/// Edge-triggered when a loaded, playing sink stops advancing while still
/// reporting playback. The position is the frozen playhead so the UI can keep
/// A/B switches and a retry anchored at the same spot.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct PlaybackDeviceLost {
    pub track_id: Option<TrackId>,
    pub position_sec: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaybackError {
    /// Unique failed-source epoch, including retries and recreated devices.
    pub generation: u64,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlaybackTick {
    pub track_id: Option<TrackId>,
    pub position_sec: f64,
    pub is_playing: bool,
    pub is_loaded: bool,
    #[serde(default)]
    pub device_lost: bool,
    #[serde(default)]
    pub playback_error: Option<PlaybackError>,
    /// Post-output-gain peak across all channels since the last tick, in dBFS.
    /// `-120.0` is the silence sentinel (no signal in the window). Values
    /// above `-0.1` indicate clipping risk; values above `0.0` are clipping.
    /// Defaulted so older sessions/frontends parse cleanly as "no info."
    #[serde(default = "default_silence_dbfs")]
    pub peak_dbfs: f32,
    /// Post-output-gain per-channel peak since the last tick, in dBFS. Left and
    /// right are measured separately so the MASTER OUT meter can show a true
    /// stereo image (mono sources report the same value on both). `-120.0` is
    /// the silence sentinel. Defaulted so older sessions/frontends parse cleanly.
    #[serde(default = "default_silence_dbfs")]
    pub peak_left_dbfs: f32,
    #[serde(default = "default_silence_dbfs")]
    pub peak_right_dbfs: f32,
    /// Phase 12.2 — gain reduction (in dB, negative) from the low band of the
    /// multiband compressor, captured as the maximum reduction seen in the
    /// last snapshot window. `-120.0` is the silence sentinel (no signal or
    /// compressor inactive in the window). Defaulted so older sessions and
    /// older frontends parse cleanly.
    #[serde(default = "default_silence_dbfs")]
    pub gr_low_db: f32,
    #[serde(default = "default_silence_dbfs")]
    pub gr_mid_db: f32,
    #[serde(default = "default_silence_dbfs")]
    pub gr_high_db: f32,
    /// Phase 12.2 P3 — live BS.1770 momentary LUFS (400 ms K-weighted
    /// sliding window). `-120.0` is the silence sentinel.
    #[serde(default = "default_silence_dbfs")]
    pub lufs_momentary: f32,
    /// Phase 12.2 P3+ — live BS.1770-4 integrated LUFS over the current
    /// playback session. Updates every 100 ms as new 400 ms blocks complete
    /// and pass the absolute (-70 LUFS) and relative (-10 LU) gates. Resets
    /// when a new playback starts. `-120.0` is the silence sentinel.
    /// Defaulted so older sessions/frontends parse cleanly as "no info."
    #[serde(default = "default_silence_dbfs")]
    pub lufs_integrated: f32,
    /// L4b — live FFT spectrum, log-binned to ~32 dB values. The
    /// frontend EQ panel renders these as a filled area under the
    /// response curve. Defaulted to an empty vec for back-compat;
    /// the frontend treats empty as "no spectrum data yet."
    #[serde(default)]
    pub spectrum_db: Vec<f32>,
}

fn default_silence_dbfs() -> f32 {
    -120.0
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct LoopRegion {
    pub start_sec: f64,
    pub end_sec: f64,
}

#[cfg(test)]
mod eq_band_frequency_tests {
    use super::*;

    /// The pin that keeps every preset byte-identity snapshot honest: the
    /// defaults ARE the constants `ChainCoeffs::from_settings` used before
    /// bands became settings. Change these and the snapshots must change too.
    #[test]
    fn defaults_are_the_historical_chain_frequencies() {
        let d = EqBandFrequencies::default();
        assert_eq!(d.sub_hz, 80.0);
        assert_eq!(d.low_hz, 200.0);
        assert_eq!(d.low_mid_hz, 400.0);
        assert_eq!(d.mid_hz, 1500.0);
        assert_eq!(d.high_mid_hz, 3500.0);
        assert_eq!(d.high_hz, 6000.0);
        assert_eq!(d.sparkle_hz, 12_000.0);
        assert_eq!(d.clamped(), d, "defaults must sit inside their own ranges");
    }

    /// A band at its extreme must not sit on a neighbour's default position.
    #[test]
    fn extremes_never_coincide_with_a_neighbours_default() {
        let d = EqBandFrequencies::default();
        let defaults = [
            d.sub_hz,
            d.low_hz,
            d.low_mid_hz,
            d.mid_hz,
            d.high_mid_hz,
            d.high_hz,
            d.sparkle_hz,
        ];
        let r = EqBandFrequencies::RANGES;
        for i in 0..7 {
            if i + 1 < 7 {
                assert!(
                    r[i].1 < defaults[i + 1],
                    "band {i} ceiling hits band {}'s default",
                    i + 1
                );
            }
            if i > 0 {
                assert!(
                    r[i].0 > defaults[i - 1],
                    "band {i} floor hits band {}'s default",
                    i - 1
                );
            }
        }
    }

    #[test]
    fn ranges_are_ordered_and_contain_their_defaults() {
        let d = EqBandFrequencies::default();
        let defaults = [
            d.sub_hz,
            d.low_hz,
            d.low_mid_hz,
            d.mid_hz,
            d.high_mid_hz,
            d.high_hz,
            d.sparkle_hz,
        ];
        for (i, ((lo, hi), v)) in EqBandFrequencies::RANGES.iter().zip(defaults).enumerate() {
            assert!(lo < hi, "band {i}: range must be ascending");
            assert!(
                *lo <= v && v <= *hi,
                "band {i}: default {v} outside [{lo}, {hi}]"
            );
        }
        // Each band's floor stays at or above the previous band's floor so the
        // rendered plot never has bands swap places by default ordering.
        for w in EqBandFrequencies::RANGES.windows(2) {
            assert!(w[0].0 <= w[1].0);
        }
    }

    #[test]
    fn clamped_bounds_every_band_and_rejects_non_finite() {
        let wild = EqBandFrequencies {
            sub_hz: 1.0,
            low_hz: 99_999.0,
            low_mid_hz: f32::NAN,
            mid_hz: f32::INFINITY,
            high_mid_hz: -5.0,
            high_hz: 10_000.0,
            sparkle_hz: 16_000.0,
        };
        let c = wild.clamped();
        assert_eq!(c.sub_hz, 30.0);
        assert_eq!(c.low_hz, 350.0);
        assert_eq!(c.low_mid_hz, 400.0, "NaN falls back to the default");
        assert_eq!(c.mid_hz, 1500.0, "inf falls back to the default");
        assert_eq!(c.high_mid_hz, 2000.0);
        assert_eq!(c.high_hz, 10_000.0);
        assert_eq!(c.sparkle_hz, 16_000.0);
    }

    /// Older `.ams.json` projects and user presets carry no `eq_bands` key.
    #[test]
    fn mastering_settings_without_eq_bands_loads_defaults() {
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
        assert_eq!(parsed.eq_bands, EqBandFrequencies::default());
    }
}

#[cfg(test)]
mod album_plan_serde_tests {
    use super::*;

    #[test]
    fn album_plan_deserializes_without_delivery_fields_to_none() {
        // A v1 AlbumPlan JSON (pre-parity) has no delivery_* keys.
        let json = r#"{
            "title": "Legacy",
            "arc": { "kind": "preset", "preset": "cinematic" },
            "tracks": [],
            "transitions": [],
            "intensity": 1.0
        }"#;
        let plan: AlbumPlan =
            serde_json::from_str(json).expect("legacy AlbumPlan must deserialize");
        assert_eq!(plan.delivery_sample_rate, None);
        assert_eq!(plan.delivery_bit_depth, None);
    }

    #[test]
    fn album_plan_roundtrips_explicit_delivery_fields() {
        let plan = AlbumPlan {
            delivery_sample_rate: Some(44_100),
            delivery_bit_depth: Some(16),
            ..AlbumPlan::default()
        };
        let json = serde_json::to_string(&plan).expect("serialize");
        let back: AlbumPlan = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.delivery_sample_rate, Some(44_100));
        assert_eq!(back.delivery_bit_depth, Some(16));
    }
}

#[cfg(test)]
mod effective_settings_tests {
    //! Direct unit tests for `MasteringSettings::effective_*` accessors —
    //! the foundation behavior the live audio chain and the frontend
    //! display logic both depend on. Pre-existing tests cover the
    //! accessors indirectly through `delivery_profile_render.rs` (which
    //! renders and measures landing values), but no direct gate sat on
    //! the shadowing rule itself. These tests are that gate: if
    //! `effective_target_lufs` ever stops honoring the profile-over-
    //! advanced precedence, every downstream caller — landing block,
    //! ceiling-bounded math, LoudnessTarget readout — would drift in
    //! sync, and only render-time tests would catch it.
    use super::*;

    fn settings_with_profile_and_advanced(
        profile: DeliveryProfile,
        advanced: AdvancedSettings,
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
            delivery_profile: profile,
            album: None,
            advanced,
        }
    }

    // ----- effective_target_lufs ---------------------------------------

    /// Non-Custom profile wins over advanced.lufs_offset_db. This is the
    /// load-bearing rule that the LoudnessTarget UI readout must mirror —
    /// when the user picks a profile, the chain targets the profile's
    /// value regardless of any leftover advanced.lufs_offset_db.
    #[test]
    fn effective_target_lufs_profile_overrides_advanced() {
        let advanced = AdvancedSettings {
            lufs_offset_db: Some(-9.0), // user typed -9 but...
            ..Default::default()
        };
        let s = settings_with_profile_and_advanced(
            DeliveryProfile::StreamingUniversal, // ...profile says -14
            advanced,
        );
        assert_eq!(
            s.effective_target_lufs(),
            Some(-14.0),
            "non-Custom profile must shadow advanced.lufs_offset_db"
        );
    }

    /// Custom profile defers to advanced.lufs_offset_db. The fall-through
    /// path is what makes a manual LUFS target actually apply.
    #[test]
    fn effective_target_lufs_custom_uses_advanced_value() {
        let advanced = AdvancedSettings {
            lufs_offset_db: Some(-9.0),
            ..Default::default()
        };
        let s = settings_with_profile_and_advanced(DeliveryProfile::Custom, advanced);
        assert_eq!(
            s.effective_target_lufs(),
            Some(-9.0),
            "Custom profile must fall through to advanced.lufs_offset_db"
        );
    }

    /// Custom + None advanced → no target. Verifies the "no landing at
    /// all" path (the chain will skip the landing block entirely).
    #[test]
    fn effective_target_lufs_custom_with_none_advanced_returns_none() {
        let s = settings_with_profile_and_advanced(
            DeliveryProfile::Custom,
            AdvancedSettings::default(),
        );
        assert_eq!(s.effective_target_lufs(), None);
    }

    /// Every non-Custom profile reports a concrete target. Discriminator
    /// test that confirms each variant's `target_lufs()` is wired into
    /// the accessor.
    #[test]
    fn effective_target_lufs_known_for_every_non_custom_profile() {
        let cases: &[(DeliveryProfile, f32)] = &[
            (DeliveryProfile::StreamingUniversal, -14.0),
            (DeliveryProfile::AppleMusic, -16.0),
            (DeliveryProfile::Cd, -14.0),
            (DeliveryProfile::VinylPremaster, -18.0),
            (DeliveryProfile::LoudRock, -10.5),
            (DeliveryProfile::BroadcastEu, -23.0),
            (DeliveryProfile::BroadcastUs, -24.0),
        ];
        for (profile, expected) in cases {
            let s = settings_with_profile_and_advanced(*profile, AdvancedSettings::default());
            assert_eq!(
                s.effective_target_lufs(),
                Some(*expected),
                "profile {:?} must report {} LUFS",
                profile,
                expected
            );
        }
    }

    // ----- effective_ceiling_dbtp --------------------------------------

    /// Profile ceiling shadows advanced.ceiling_dbtp.
    #[test]
    fn effective_ceiling_dbtp_profile_overrides_advanced() {
        let advanced = AdvancedSettings {
            ceiling_dbtp: Some(-0.5), // user typed -0.5 but...
            ..Default::default()
        };
        let s = settings_with_profile_and_advanced(
            DeliveryProfile::VinylPremaster, // ...profile says -3.0
            advanced,
        );
        assert!(
            (s.effective_ceiling_dbtp() - -3.0).abs() < 1.0e-6,
            "VinylPremaster ceiling -3.0 must shadow advanced -0.5; got {}",
            s.effective_ceiling_dbtp()
        );
    }

    /// Custom defers to advanced.ceiling_dbtp.
    #[test]
    fn effective_ceiling_dbtp_custom_uses_advanced_value() {
        let advanced = AdvancedSettings {
            ceiling_dbtp: Some(-0.5),
            ..Default::default()
        };
        let s = settings_with_profile_and_advanced(DeliveryProfile::Custom, advanced);
        assert!(
            (s.effective_ceiling_dbtp() - -0.5).abs() < 1.0e-6,
            "Custom ceiling falls through to advanced -0.5; got {}",
            s.effective_ceiling_dbtp()
        );
    }

    /// Custom + None advanced → -1.0 dBTP default. The unwrap_or fallback
    /// is what the chain assumes when nothing else is set; verifying it
    /// here keeps the default from silently shifting.
    #[test]
    fn effective_ceiling_dbtp_custom_with_none_advanced_defaults_to_minus_one() {
        let s = settings_with_profile_and_advanced(
            DeliveryProfile::Custom,
            AdvancedSettings::default(),
        );
        assert!(
            (s.effective_ceiling_dbtp() - -1.0).abs() < 1.0e-6,
            "default ceiling must be -1.0 dBTP; got {}",
            s.effective_ceiling_dbtp()
        );
    }

    // ----- effective_bit_depth -----------------------------------------

    /// Profile bit depth shadows advanced.bit_depth.
    #[test]
    fn effective_bit_depth_profile_overrides_advanced() {
        let advanced = AdvancedSettings {
            bit_depth: Some(32), // user picked 32 but...
            ..Default::default()
        };
        let s = settings_with_profile_and_advanced(
            DeliveryProfile::Cd, // ...CD profile says 16
            advanced,
        );
        assert_eq!(
            s.effective_bit_depth(),
            16,
            "CD profile must shadow advanced 32-bit choice"
        );
    }

    /// Custom defers to advanced.bit_depth.
    #[test]
    fn effective_bit_depth_custom_uses_advanced_value() {
        let advanced = AdvancedSettings {
            bit_depth: Some(32),
            ..Default::default()
        };
        let s = settings_with_profile_and_advanced(DeliveryProfile::Custom, advanced);
        assert_eq!(s.effective_bit_depth(), 32);
    }

    /// Custom + None advanced → 24-bit default.
    #[test]
    fn effective_bit_depth_custom_with_none_advanced_defaults_to_24() {
        let s = settings_with_profile_and_advanced(
            DeliveryProfile::Custom,
            AdvancedSettings::default(),
        );
        assert_eq!(s.effective_bit_depth(), 24);
    }

    // ----- effective_sample_rate ---------------------------------------

    #[test]
    fn effective_sample_rate_profile_overrides_advanced() {
        let advanced = AdvancedSettings {
            target_sample_rate: Some(96_000),
            ..Default::default()
        };
        let s = settings_with_profile_and_advanced(DeliveryProfile::Cd, advanced);
        assert_eq!(
            s.effective_sample_rate(48_000),
            44_100,
            "CD profile must shadow an advanced 96 kHz value"
        );
    }

    #[test]
    fn effective_sample_rate_custom_uses_advanced_value() {
        let advanced = AdvancedSettings {
            target_sample_rate: Some(48_000),
            ..Default::default()
        };
        let s = settings_with_profile_and_advanced(DeliveryProfile::Custom, advanced);
        assert_eq!(s.effective_sample_rate(44_100), 48_000);
    }

    #[test]
    fn effective_sample_rate_custom_with_none_advanced_preserves_source() {
        let s = settings_with_profile_and_advanced(
            DeliveryProfile::Custom,
            AdvancedSettings::default(),
        );
        assert_eq!(s.effective_sample_rate(96_000), 96_000);
    }

    #[test]
    fn requested_delivery_sample_rate_is_none_for_custom_source() {
        let s = settings_with_profile_and_advanced(
            DeliveryProfile::Custom,
            AdvancedSettings::default(),
        );
        assert_eq!(s.requested_delivery_sample_rate(), None);
    }
}
