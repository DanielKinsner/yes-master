// Hand-written TS types matching src-tauri/src/types.rs.
// Phase 1.2 will replace this file with auto-generated bindings via tauri-specta.

export type TrackId = string;

export interface ImportedTrack {
  id: TrackId;
  path: string;
  display_name: string;
  source_format: string;
  duration_seconds: number | null;
  sample_rate: number | null;
  channels: number | null;
}

export interface SpectralBalance {
  low: number;
  mid: number;
  high: number;
}

export type Preset =
  | { kind: "universal" }
  | { kind: "clarity" }
  | { kind: "tape" }
  | { kind: "spatial" }
  | { kind: "oomph" }
  | { kind: "warmth" }
  | { kind: "punch" }
  | { kind: "loud" }
  | { kind: "custom"; id: string };

export type CompressionMode = "preset" | "manual" | "off";

export interface AdvancedSettings {
  lufs_offset_db: number | null;
  ceiling_dbtp: number | null;
  width: number | null;
  warmth: number | null;
  presence_air: number | null;
  compression_mode?: CompressionMode;
  compression_density: number | null;
  // Phase 12.2 per-band compressor overrides. `null` = let the macro
  // (compression_density) drive that band's threshold; per-band ratio/
  // attack/release fall back to fixed musical defaults in the backend.
  compression_low_threshold_db: number | null;
  compression_low_ratio: number | null;
  compression_low_attack_ms: number | null;
  compression_low_release_ms: number | null;
  compression_mid_threshold_db: number | null;
  compression_mid_ratio: number | null;
  compression_mid_attack_ms: number | null;
  compression_mid_release_ms: number | null;
  compression_high_threshold_db: number | null;
  compression_high_ratio: number | null;
  compression_high_attack_ms: number | null;
  compression_high_release_ms: number | null;
  /// `null` or `true` = linked stereo (max-of-|L|,|R| envelope per band).
  /// `false` = independent L/R envelopes per band.
  compression_link_stereo: boolean | null;
  bit_depth: number | null;
  target_sample_rate: number | null;
  /// Tier-1 adaptive guardrail strength in [0,1]. `null`/omitted = backend
  /// default (on). `0` = guardrails off (presets behave exactly as the
  /// non-adaptive chain). Scales all defensive trims.
  adaptive_strength?: number | null;
  /// Level-invariant source snapshot for the adaptive guardrails. Backend-owned
  /// (B2): the backend resolves it from its SourceProfileStore before each chain
  /// build; a value set here is honored as an FE override. Not user-facing.
  source_profile?: SourceProfile | null;
  /// Smart Match: the chosen reference, the switch and the amount. Mirrors
  /// `types::SmartMatchSettings`. Absent when there is no Smart Match state
  /// (the backend never writes `null` here). Saved user presets never carry
  /// it; applying a preset keeps the current value.
  smart_match?: SmartMatchSettings | null;
  /// Auto gain staging (Beta): the Advanced switch and the loudness
  /// priority. Mirrors `types::AutoGainStagingSettings`. Absent when the song
  /// never used it, which means off (the backend never writes `null` here).
  /// The gains it resolves are backend-only and never on the wire.
  auto_gain_staging?: AutoGainStagingSettings | null;
}

/// Mirrors `types::LoudnessPriority`.
export type LoudnessPriority = "clean" | "reach_target";

/// Mirrors `types::AutoGainStagingSettings`.
export interface AutoGainStagingSettings {
  enabled: boolean;
  priority: LoudnessPriority;
}

/// Mirrors `types::SmartMatchSettings`. The reference's measured numbers and
/// display name only; never the audio or a file path.
export interface SmartMatchSettings {
  reference: SmartMatchReference | null;
  enabled: boolean;
  /// Match amount in [0, 1]. Default `SMART_MATCH_DEFAULT_AMOUNT`.
  amount: number;
}

/// Mirrors `types::SmartMatchReference`. `name` is plain display text (the
/// file name without its extension), never a path.
export interface SmartMatchReference {
  name: string;
  spectral_6: SpectralBalance6;
  /// The reference's integrated loudness in LUFS, measured when its file was
  /// picked (2026-12-11). Shown and offered as a loudness target; the chain
  /// never reads it. Absent on a reference picked by an earlier build.
  loudness_lufs?: number | null;
}

/// Keep in sync with `smart_match::DEFAULT_AMOUNT` in
/// `src-tauri/src/smart_match.rs`; the backend is authoritative.
export const SMART_MATCH_DEFAULT_AMOUNT = 0.5;

/// Phase A3 — delivery profile presets. Mirrors `types::DeliveryProfile`
/// in the Rust crate. Serializes as kebab-case so it round-trips through
/// the .ams.json schema.
export type DeliveryProfile =
  | "streaming-universal"
  | "apple-music"
  | "cd"
  | "vinyl-premaster"
  | "loud-rock"
  | "broadcast-eu"
  | "broadcast-us"
  | "custom";

export const DELIVERY_PROFILE_DISPLAY: Record<DeliveryProfile, string> = {
  "streaming-universal":
    "Streaming (Spotify / YouTube / Tidal / Amazon)",
  "apple-music": "Apple Music",
  "cd": "CD (16-bit)",
  "vinyl-premaster": "Vinyl Premaster",
  "loud-rock": "Loud Rock / Aggressive",
  "broadcast-eu": "Broadcast EU (EBU R128)",
  "broadcast-us": "Broadcast US (ATSC A/85)",
  "custom": "Custom",
};

/// Short profile names for tight surfaces — today only the export receipt's
/// "Mastering target" chip ("Streaming · -14.0 LUFS"). The Delivery Profile
/// dropdown keeps `DELIVERY_PROFILE_DISPLAY`, where there is room for the
/// descriptive name (D11b, 2026-09-01). Key set is pinned to the Rust
/// fixture by delivery-profile-parity.test.ts.
export const DELIVERY_PROFILE_SHORT: Record<DeliveryProfile, string> = {
  "streaming-universal": "Streaming",
  "apple-music": "Apple Music",
  "cd": "CD",
  "vinyl-premaster": "Vinyl",
  "loud-rock": "Loud Rock",
  "broadcast-eu": "Broadcast EU",
  "broadcast-us": "Broadcast US",
  "custom": "Custom",
};

/// Target LUFS for each non-`custom` profile. Used by the UI to display
/// the implied value next to the profile name, and to detect "user
/// deviated from profile, flip to Custom" in the settings editor.
export const DELIVERY_PROFILE_TARGET_LUFS: Record<DeliveryProfile, number | null> = {
  "streaming-universal": -14.0,
  "apple-music": -16.0,
  "cd": -14.0,
  "vinyl-premaster": -18.0,
  "loud-rock": -10.5,
  "broadcast-eu": -23.0,
  "broadcast-us": -24.0,
  "custom": null,
};

export const DELIVERY_PROFILE_CEILING_DBTP: Record<DeliveryProfile, number | null> = {
  "streaming-universal": -1.0,
  "apple-music": -1.0,
  "cd": -1.0,
  "vinyl-premaster": -3.0,
  "loud-rock": -1.0,
  "broadcast-eu": -1.0,
  "broadcast-us": -2.0,
  "custom": null,
};

export const DELIVERY_PROFILE_BIT_DEPTH: Record<DeliveryProfile, number | null> = {
  "streaming-universal": 24,
  "apple-music": 24,
  "cd": 16,
  "vinyl-premaster": 24,
  "loud-rock": 24,
  "broadcast-eu": 24,
  "broadcast-us": 24,
  "custom": null,
};

export const DELIVERY_PROFILE_SAMPLE_RATE: Record<DeliveryProfile, number | null> = {
  "streaming-universal": 48_000,
  "apple-music": 48_000,
  "cd": 44_100,
  "vinyl-premaster": 48_000,
  "loud-rock": 48_000,
  "broadcast-eu": 48_000,
  "broadcast-us": 48_000,
  "custom": null,
};

/// Phase B — Album Master mode types. Mirror of the Rust types in
/// types.rs; the four AlbumArcKind values map to the same 6-point
/// curves the Rust runtime cosine-resamples to actual track count.
export type AlbumArcKind =
  | "cinematic"
  | "afterhours"
  | "club-peak"
  | "fever-dream";

export const ALBUM_ARC_DISPLAY: Record<AlbumArcKind, string> = {
  "cinematic": "Cinematic",
  "afterhours": "Afterhours",
  "club-peak": "Club Peak",
  "fever-dream": "Fever Dream",
};

export type AlbumArc =
  | { kind: "preset"; preset: AlbumArcKind }
  | { kind: "custom"; lufs_offsets: number[] };

export type TransitionKind = "direct" | "gap";

export interface TransitionSpec {
  kind: TransitionKind;
  /// Clamped to [0, 5] seconds at the planner / render layer. Ignored
  /// for kind = "direct".
  duration_seconds: number;
}

/// Mirror of Rust `types::AlbumCharacter` (kebab-case). Per-track album
/// character used by the render-side mastering bias. Optional — older
/// serialized plans load without it.
export type AlbumCharacter =
  | "acoustic-folk"
  | "transition"
  | "heavy-djent"
  | "return-acoustic";

export interface AlbumTrackEntry {
  track_id: TrackId;
  position: number;
  role: TrackRole;
  role_locked?: boolean;
  arc_lufs_offset_db: number;
  intensity_scale: number;
  album_character?: AlbumCharacter | null;
}

export interface AlbumPlan {
  title: string;
  arc: AlbumArc;
  tracks: AlbumTrackEntry[];
  transitions: TransitionSpec[];
  intensity: number;
  /// Album-wide delivery sample rate (Hz). null/absent = Auto (highest source rate).
  delivery_sample_rate?: number | null;
  /// Album-wide delivery bit depth. null/absent = Auto (first-track effective).
  delivery_bit_depth?: number | null;
}

/// Per-band centre / corner frequencies for the seven user EQ bands (Hz).
/// Mirrors `EqBandFrequencies` in src-tauri/src/types.rs. The defaults are
/// the chain's historical fixed frequencies; the engine clamps every band
/// into `EQ_BAND_RANGES` on the way in, so the UI's clamp is a courtesy.
export interface EqBandFrequencies {
  sub_hz: number;
  low_hz: number;
  low_mid_hz: number;
  mid_hz: number;
  high_mid_hz: number;
  high_hz: number;
  sparkle_hz: number;
}

export const EQ_BAND_DEFAULTS: Readonly<EqBandFrequencies> = Object.freeze({
  sub_hz: 80,
  low_hz: 200,
  low_mid_hz: 400,
  mid_hz: 1500,
  high_mid_hz: 3500,
  high_hz: 6000,
  sparkle_hz: 12_000,
});

/// `[min, max]` per band — keep in lockstep with `EqBandFrequencies::RANGES`
/// in src-tauri/src/types.rs (a Rust unit test pins the Rust side; the
/// bindings-drift lane pins the key set). Ceilings sit UNDER the next band's
/// default and floors ABOVE the previous band's, so an extreme never lands
/// on a neighbour's resting spot.
export const EQ_BAND_RANGES: Readonly<Record<keyof EqBandFrequencies, readonly [number, number]>> =
  Object.freeze({
    sub_hz: [30, 150],
    low_hz: [100, 350],
    low_mid_hz: [250, 800],
    mid_hz: [800, 3000],
    high_mid_hz: [2000, 5500],
    high_hz: [4000, 10_000],
    sparkle_hz: [8000, 16_000],
  });

export interface MasteringSettings {
  preset: Preset;
  intensity: number;
  eq_sub_db: number;
  eq_low_db: number;
  /// Phase A2 — user offset on top of the preset's low-mid baseline
  /// (400 Hz peaking @ Q=0.9). 0 = use preset value as-is.
  eq_low_mid_db: number;
  eq_mid_db: number;
  eq_high_mid_db: number;
  eq_high_db: number;
  eq_sparkle_db: number;
  /// 2026-08-18 — per-band frequencies. Optional on the TS side because
  /// settings objects built before this field existed (older localStorage
  /// state, tests) may lack it; readers use `EQ_BAND_DEFAULTS` as the
  /// fallback and Rust's `#[serde(default)]` does the same on load.
  eq_bands?: EqBandFrequencies;
  volume_match: boolean;
  /// Source-track integrated LUFS — populated by the frontend before
  /// each `updateChain` so the chain can compute proper Volume Match
  /// attenuation. Not user-facing.
  source_lufs_integrated?: number | null;
  /// Pre-chain gain in dB. Negative reduces the source level before the
  /// preset / EQ / limiter sees it. Default 0.
  input_gain_db: number;
  /// Post-limiter output trim in dB. Default 0. Boosting may reintroduce
  /// peaks above the ceiling.
  output_gain_db: number;
  /// Phase A3 — delivery profile preset. Shadows lufs_offset_db /
  /// ceiling_dbtp / bit_depth at render time when non-`custom`.
  delivery_profile: DeliveryProfile;
  /// Phase B — album-mode plan. `null` for Track Master mode.
  album?: AlbumPlan | null;
  advanced: AdvancedSettings;
}

export type TrackRole =
  | "opener"
  | "closer"
  | "single"
  | "ballad"
  | "interlude"
  | "album_track";

export type TrackCharacter =
  | "bright"
  | "dark"
  | "dense"
  | "sparse"
  | "balanced";

export type InferenceConfidence = "strong" | "moderate" | "unsure";

export interface SpectralBalance6 {
  sub: number;
  low: number;
  low_mid: number;
  mid: number;
  presence: number;
  air: number;
}

/// Mirrors `types::SourceProfile`. Compact, level-invariant source snapshot
/// the Tier-1 adaptive guardrails read to trim preset moves the source already
/// makes. Injected onto `AdvancedSettings.source_profile` before each chain
/// build. See docs/plans/2026-06-02-001-adaptive-dsp-tier1-guardrails.md.
export interface SourceProfile {
  spectral_6: SpectralBalance6;
  dynamic_range_p95_p10_db: number;
  dynamic_range_lu: number;
  stereo_correlation?: number | null;
  stereo_width: number;
}

/// Default Adapt Strength when unset. Keep in sync with
/// `ADAPTIVE_STRENGTH_DEFAULT` in `src-tauri/src/guardrails.rs` — the backend is
/// authoritative (`unwrap_or`); this is only the UI's display fallback.
export const ADAPTIVE_STRENGTH_DEFAULT = 0.5;

/// Mirrors `confidence::AxisConfidence`. Per-axis coverage (fraction of windows
/// exhibiting the trait) × consistency (1 - dispersion/scale) = confidence, the
/// reduce-only trim multiplier in [0, 1].
export interface AxisConfidence {
  coverage: number;
  consistency: number;
  confidence: number;
}

/// Mirrors `confidence::Confidence`. Per-axis Phase B confidence that gated the
/// adaptive trims (backend-internal; surfaced on the readout for eye-validation).
export interface Confidence {
  bright: AxisConfidence;
  low: AxisConfidence;
  density: AxisConfidence;
  width: AxisConfidence;
}

/// Mirrors `guardrails::GuardrailReadout`. Read-only per-axis adaptive trim
/// summary (CHAIN trims, before the post-chain LUFS-landing stage). `*_trim` are
/// fractions removed from each preset move; the `*_share`/`dynamic_range_db`/
/// `stereo_correlation` fields are the source context that drove them.
export interface GuardrailReadout {
  signal_chain?: SignalChainReadout | null;
  compression?: ResolvedCompressionReadout | null;
  active: boolean;
  strength: number;
  bright_trim: number;
  low_trim: number;
  density_trim: number;
  width_trim: number;
  brightness_share: number;
  low_share: number;
  dynamic_range_db: number;
  // Deadband thresholds the source must cross before an axis trims. Lets the UI
  // explain a -0% as "source in range" vs broken. brightness/low trim when the
  // share EXCEEDS the deadband; width trims when correlation is BELOW it.
  bright_deadband?: number;
  low_deadband?: number;
  width_corr_deadband?: number;
  stereo_correlation?: number | null;
  /// Per-axis Phase B confidence that gated the trims; null/absent => Tier-1 full
  /// confidence. Surfaced so a calibration session can read the numbers by eye.
  confidence?: Confidence | null;
  // F10: the width the chain uses while advanced.width is on Auto — the
  // preset baseline after the Tier-1 trim (raw baseline when inactive).
  // Drives the Width slider's Auto thumb position + "Auto · 1.11" readout.
  effective_auto_width?: number | null;
  /// Smart Match: the row's state, the six bands, the amount and the partial
  /// flag, from the decision the chain uses. Absent when the song has no
  /// Smart Match state. Mirrors `smart_match::SmartMatchReadout`.
  smart_match?: SmartMatchReadout | null;
}

/// Mirrors `smart_match::SmartMatchState`: the copy-table states the backend
/// knows about. "Measuring the reference" and "Reference refused" are the
/// frontend's own transient states.
export type SmartMatchState =
  | "no_reference"
  | "track_not_ready"
  | "applied"
  | "nothing_to_change"
  | "switched_off"
  | "zero_amount"
  | "album_disabled";

/// Mirrors `smart_match::SmartMatchBandReadout`, one per meter band in order
/// (sub, bass, low mids, mids, presence, air).
export interface SmartMatchBandReadout {
  /// Reference minus track, offset removed; null until both are measured.
  gap_db: number | null;
  /// The move the chain's EQ makes in this band, in dB: the decided
  /// correction, or, where the EQ could not deliver it (two EQ bands dragged
  /// onto each other), the move it did deliver.
  correction_db: number;
  capped: boolean;
  /// A boost was wanted here and withheld because the track has almost
  /// nothing in this band. Absent on readouts from before 2026-12-11.
  withheld?: boolean;
}

/// Mirrors `smart_match::SmartMatchReadout`.
export interface SmartMatchReadout {
  state: SmartMatchState;
  amount: number;
  /// The "match is partial" notice: a cap limited at least one band.
  partial: boolean;
  bands: SmartMatchBandReadout[];
}

/// Mirrors `smart_match_reference::SmartMatchRefusal`.
export type SmartMatchRefusal = "too_short" | "silent" | "unreadable" | "low_sample_rate";

/// The locked refusal reasons, as they follow
/// `That file can't be used as a reference: `. Keep in sync with
/// `SmartMatchRefusal::reason` in `src-tauri/src/smart_match_reference.rs`.
export const SMART_MATCH_REFUSAL_REASONS: Record<SmartMatchRefusal, string> = {
  too_short: "it is shorter than 30 seconds",
  silent: "it is silent",
  unreadable: "it could not be read",
  low_sample_rate: "its sample rate is too low",
};

/// Mirrors `smart_match_reference::SmartMatchReferenceMeasurement`: the
/// result of measuring a chosen file as a reference.
export type SmartMatchReferenceMeasurement =
  | { status: "measured"; reference: SmartMatchReference }
  | { status: "refused"; reason: SmartMatchRefusal };

/** Actual guarded chain values for display only; never Manual seed values. */
export interface ResolvedCompressionBand {
  threshold_db: number;
  ratio: number;
  attack_ms: number;
  release_ms: number;
  makeup_db: number;
}

export interface ResolvedCompressionReadout {
  active: boolean;
  low: ResolvedCompressionBand;
  mid: ResolvedCompressionBand;
  high: ResolvedCompressionBand;
}

export interface SignalChainReadout {
  eq_active: boolean;
  warmth_active: boolean;
  air_active: boolean;
  compression_active: boolean;
  width: number;
  saturation: number;
}

export type GuardReason =
  | "low_band_dense"
  | "mid_band_dense"
  | "high_band_dense"
  | "already_mastered";

export interface CompressionBandPlan {
  threshold_db: number;
  ratio: number;
  density_mult: number;
  threshold_lift_db: number;
  ratio_mult: number;
  adaptive: boolean;
}

export interface CompressionPlanReason {
  code: GuardReason;
  message: string;
}

export interface CompressionPlan {
  active: boolean;
  low: CompressionBandPlan;
  mid: CompressionBandPlan;
  high: CompressionBandPlan;
  reasons: CompressionPlanReason[];
  guidance?: string | null;
  digest?: string | null;
}

export interface AnalysisResult {
  track_id: TrackId;
  lufs_integrated: number;
  lufs_short_term_max: number;
  true_peak_dbtp: number;
  dynamic_range_lu: number;
  spectral_balance: SpectralBalance;
  transient_density: number;
  stereo_width: number;
  recommended_universal: MasteringSettings;
  measured_at_iso: string;
  inferred_role?: TrackRole | null;
  role_confidence?: InferenceConfidence | null;
  inferred_character?: TrackCharacter | null;
  character_confidence?: InferenceConfidence | null;
  /// Phase A5: richer analysis measurements (optional — older
  /// serialized analyses lack them and `null` falls through).
  spectral_balance_6band?: SpectralBalance6 | null;
  transient_flux?: number | null;
  stereo_correlation?: number | null;
  dynamic_range_p95_p10_db?: number | null;
  lufs_short_term_max_3s?: number | null;
  energy_density_score?: number | null;
}

export interface WaveformPeaks {
  track_id: TrackId;
  channels: number[][];
  samples_per_pixel: number;
  total_samples: number;
  sample_rate: number;
}

export interface AudioOutputDevice {
  id: string;
  name: string;
  is_default: boolean;
  is_selected: boolean;
}

export type RenderKind = "preview" | "master" | "album";

export type JobStatus =
  | { status: "pending" }
  | { status: "running" }
  | { status: "done" }
  | { status: "failed"; reason: string }
  | { status: "cancelled" };

export interface RenderedMeasurements {
  mp3_bitrate_kbps?: number | null;
  lufs_integrated: number;
  true_peak_dbtp: number;
  dynamic_range_lu: number;
  sample_rate: number;
  bit_depth: number;
  // B5 — adaptive-DSP traceability. effective_adaptive_strength is the Adapt
  // Strength the chain used; source_profile_digest is a one-line summary of the
  // source profile that drove adaptation, or null when guardrails were inert.
  effective_adaptive_strength?: number;
  source_profile_digest?: string | null;
  // Tier-2 Phase B traceability: per-axis confidence digest that gated adaptation,
  // or null when confidence gating was inert.
  confidence_digest?: string | null;
  // Adaptive Compressor MVP traceability: backend-resolved guard summary for
  // per-band compression easing, or null while the gate is off/inert.
  compression_digest?: string | null;
  // Smart Match: the receipt's locked Smart Match line; absent when no
  // reference was stored.
  smart_match_digest?: string | null;
  // Auto gain staging: the receipt's locked line, from the gains the render
  // used; absent when the song never used the feature.
  auto_gain_staging_digest?: string | null;
  // The loudness target, present only when the render fell short of it:
  // stopped at the clean limit or by the peak check, or delivered further
  // below it than the export's "target not reached" check allows.
  auto_gain_staging_target_lufs?: number | null;
}

export interface RenderJob {
  delivered_format?: import("./lib/export-formats").DeliveredFormat | null;
  id: string;
  job_id: string;
  kind: RenderKind;
  target_tracks: TrackId[];
  status: JobStatus;
  progress: number;
  started_at_iso: string;
  output_paths: string[];
  measurements?: RenderedMeasurements | null;
}

export type QualityLevel = "info" | "warning" | "critical";

export interface QualityCheck {
  level: QualityLevel;
  code: string;
  message: string;
}

export interface ExportReport {
  delivered_format?: import("./lib/export-formats").DeliveredFormat | null;
  track_id: TrackId;
  output_path: string;
  measured_lufs: number;
  measured_true_peak_dbtp: number;
  measured_dynamic_range_lu: number;
  source_format: string;
  destination_format: string;
  sample_rate: number;
  bit_depth: number;
  // B5 — adaptive-DSP traceability mirrored onto the receipt.
  effective_adaptive_strength?: number;
  source_profile_digest?: string | null;
  confidence_digest?: string | null;
  compression_digest?: string | null;
  smart_match_digest?: string | null;
  auto_gain_staging_digest?: string | null;
  auto_gain_staging_target_lufs?: number | null;
  // True when the measured_* fields describe the rendered output rather than
  // the legacy source-analysis fallback; gates target-comparison checks.
  measurements_are_rendered?: boolean;
  checks: QualityCheck[];
}

export type ProjectMode = "track" | "album";

export type ViewMode = "standard" | "advanced";

export interface ProjectState {
  schema_version: number;
  mode: ProjectMode;
  tracks: ImportedTrack[];
  track_order: TrackId[];
  track_settings: Record<string, MasteringSettings>;
  album_intent: MasteringSettings | null;
  album_arc_kind?: AlbumArcKind;
  album_intensity?: number;
  album_title?: string;
  album_sample_rate?: number | null;
  album_bit_depth?: number | null;
  track_override_album?: TrackId[];
  // F5: the track selected at save time; restore falls back to the first
  // track when absent (older sessions) or stale (track since removed).
  selected_track_id?: TrackId | null;
  // F6: the view (Standard/Advanced) the user last explicitly chose for each
  // track. Defaulted empty in Rust, so older sessions omit it.
  view_by_track_id?: Record<TrackId, ViewMode>;
  last_saved_iso: string | null;
}

// What `load_recent_session` found at startup. "unreadable" (the file did not
// parse) and "unsupported_schema" (it parsed with a schema this build cannot
// open) both move the autosave aside before anything can write over it.
export type RecentSessionStatus =
  | "none"
  | "restored"
  | "unreadable"
  | "unsupported_schema";

export interface RecentSessionLoad {
  status: RecentSessionStatus;
  // The restored session; set only when status is "restored".
  state: ProjectState | null;
  // The backup's file name when an unreadable autosave was kept aside; null
  // when the copy could not be made (autosave is then off for this run).
  kept_as: string | null;
  // False only when an unreadable autosave could not be kept aside: the app
  // must not autosave over the only copy for the rest of this run.
  autosave_enabled: boolean;
}

export type PresetKind = "track" | "album" | "shared";

export interface UserPreset {
  id: string;
  name: string;
  kind: PresetKind;
  settings: MasteringSettings;
  created_at_iso: string;
}

// Rust's CommandError is serialized to a string via Display, so on the JS side it arrives as a string.
export type CommandError = string;

export interface AnalysisProgress {
  batch_id: string;
  fraction: number;
  label: string;
}

export interface LandingStatus {
  track_id: TrackId | null;
  pending: boolean;
}

/// Mirrors `types::AutoGainStagingReadout`: the Advanced line's state for one
/// song, from the computation the audio uses. Never recomputed here.
export type AutoGainStagingReadout =
  | { state: "no_target" }
  | { state: "album" }
  | { state: "unusable" }
  | { state: "measuring" }
  | ({ state: "estimated" } & AutoGainStagingGains)
  | ({ state: "settled" } & AutoGainStagingGains);

/// The numbers in an estimated or settled auto gain staging readout.
/// `estimated` (Slice 8) is audition's fast estimate while the exact result
/// is pending; `settled` is the exact result an export delivers.
export interface AutoGainStagingGains {
  level_in_db: number;
  limiter_drive_db: number;
  limiter_load_db: number;
  stopped_at_clean_limit: boolean;
  stopped_by_peak_check: boolean;
  delivered_lufs: number;
  target_lufs: number;
}

/// Mirrors `types::AutoGainStagingStatus` (`auto-gain-staging:status`).
export interface AutoGainStagingStatus {
  track_id: TrackId | null;
  readout: AutoGainStagingReadout | null;
}

export interface PlaybackDeviceLost {
  track_id: TrackId | null;
  position_sec: number;
}

export interface PlaybackTick {
  track_id: TrackId | null;
  position_sec: number;
  is_playing: boolean;
  is_loaded: boolean;
  device_lost?: boolean;
  /// A conversion failure, retained until a new playback attempt. Optional for
  /// older/mobile backends; generation distinguishes a failed retry.
  playback_error?: { generation: number; message: string } | null;
  /// Post-output-gain peak across all channels since the last tick, in dBFS.
  /// `-120` is the silence sentinel (no signal seen in the window). Values
  /// above `-0.1` indicate clipping risk; values above `0` are clipping.
  peak_dbfs: number;
  /// Post-output-gain per-channel peak since the last tick, in dBFS. Left and
  /// right are measured separately so the meter shows a true stereo image;
  /// mono sources report the same value on both. `-120` is the silence
  /// sentinel. Optional for back-compat with older backends.
  peak_left_dbfs?: number;
  peak_right_dbfs?: number;
  /// Phase 12.2 — per-band compressor gain reduction in dB (negative).
  /// `-120` is the silence sentinel; values like -2.3 mean 2.3 dB of GR.
  gr_low_db: number;
  gr_mid_db: number;
  gr_high_db: number;
  /// Phase 12.2 P3 — live BS.1770 momentary LUFS (400 ms K-weighted
  /// sliding window). `-120` is the silence sentinel.
  lufs_momentary: number;
  /// Phase 12.2 P3+ — live BS.1770-4 integrated LUFS over the current
  /// playback session. Updates every 100 ms; resets when a new playback
  /// starts. `-120` is the silence sentinel.
  lufs_integrated: number;
  /// UI L4b — live FFT spectrum from the audio thread, log-binned to
  /// ~32 dB values (-60 floor, +6 ceil). Empty array means "no spectrum
  /// data for this tick" (idle / Original playback / pre-L4b backend).
  spectrum_db?: number[];
}

export interface LoopRegion {
  start_sec: number;
  end_sec: number;
}
