// Browser-preview mocks for the Tauri backend.
//
// Only loaded by `tauri-runtime.ts` when `window.__TAURI_INTERNALS__` is
// missing — i.e. when the app is being viewed in a plain browser (Vite
// dev server at localhost:1420, agent-browser screenshots, etc).
// In the real Tauri WebView these mocks are never imported.
//
// The mock seeds a "preview project" with one realistic-looking track so
// the loaded-track UI renders immediately on boot. Playback ticks emit at
// ~50 Hz with bouncing meter values so the live readouts animate.

import type {
  AutoGainStagingReadout,
  AnalysisResult,
  AudioOutputDevice,
  CompressionPlan,
  GuardrailReadout,
  ImportedTrack,
  MasteringSettings,
  PlaybackTick,
  ProjectState,
  QualityCheck,
  TrackId,
  UserPreset,
  WaveformPeaks,
} from "../bindings";
import { EQ_BAND_DEFAULTS } from "../bindings";
import { EXPORT_FORMATS, exportEncoding, type ExportEncoding, type DeliveredFormat } from "./export-formats";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { NO_RECENT_SESSION, restoredSession } from "./recent-session";

const PREVIEW_TRACK_ID = "preview-track-1";

function previewDelivery(encoding: ExportEncoding, rate: number, bits: number, requestedRate: number | null): DeliveredFormat {
  const lossy = EXPORT_FORMATS[encoding.format].lossy;
  const sampleRate = lossy ? rate % 44100 === 0 ? 44100 : encoding.format === "mp3" && rate === 32000 ? 32000 : 48000 : rate;
  const precision = lossy ? null : encoding.format === "wav" ? bits : Math.min(bits,24);
  const codec = encoding.format === "wav" ? bits === 32 ? "pcm_f32le" : `pcm_s${bits}le`
    : encoding.format === "aiff" ? `pcm_s${precision}be` : encoding.format === "m4a" || encoding.format === "aac" ? "aac_lc"
    : encoding.format === "ogg" ? "vorbis" : encoding.format;
  return { encoding, codec, container: encoding.format === "aac" ? "adts" : encoding.format,
    sample_rate: sampleRate, channels:2, bit_depth:precision, requested_sample_rate:requestedRate,requested_bit_depth:bits };
}
const PREVIEW_DURATION = 245;
let mockSelectedAudioOutput: string | null = null;

// Deterministic clock. The preview used to stamp `new Date()` / `Date.now()`
// into analysis results, preset ids, and job ids, which made two runs of the
// same scenario differ. The headless lane (U3) and the capture manifests (U7)
// both need byte-stable output, so the preview uses a fixed instant and a
// monotonic counter instead of wall-clock time.
const PREVIEW_ISO = "2026-01-01T00:00:00.000Z";
let previewIdCounter = 0;
const nextPreviewId = (prefix: string) => `${prefix}-${++previewIdCounter}`;

// ---------------------------------------------------------------------------
// Deterministic preview scenarios (U3).
//
// Selected with `?scenario=<name>` on the /app URL. Each one is a fixed,
// reproducible starting state so a headless test can assert a named expected
// result instead of whatever the mock happened to seed. `?empty=1` is kept as
// an alias for the `empty` scenario so existing links and docs still work.
//
// These are BROWSER-ONLY. `tauri-runtime.ts` never imports this module inside
// the real WebView, so nothing here can change production behavior.
// ---------------------------------------------------------------------------

export type PreviewScenarioName =
  | "clean"
  | "empty"
  | "warning"
  | "long-copy"
  | "export-success"
  | "export-cancel"
  | "album-1"
  | "album-4"
  | "album-12"
  | "album-long"
  | "album-warning"
  | "smart-match-none"
  | "smart-match-active"
  | "smart-match-partial"
  | "smart-match-off"
  | "auto-gain-staging-on"
  | "auto-gain-staging-stopped";

interface PreviewScenario {
  /// Human-readable purpose, surfaced to the headless lane for failure output.
  readonly purpose: string;
  /// false => `load_recent_session` returns null (true first-run state).
  readonly seedProject: boolean;
  /// 0 => track mode. >0 => album mode with that many tracks.
  readonly albumTracks: number;
  /// Deliberately long display names, to exercise truncation and wrapping.
  readonly longNames: boolean;
  /// What `run_export_checks` returns.
  readonly exportChecks: "clean" | "warning";
  /// Whether the native save dialog resolves to a path or to cancellation.
  readonly saveDialog: "path" | "cancel";
  /// Audit T-02: whether the album export DIRECTORY picker resolves to a
  /// path. Separate from saveDialog — album export picks a folder, not a
  /// file. Cancel stays the browser-conservative default; a scenario must
  /// opt in to the export-proceeds path.
  readonly albumDirectory: "path" | "cancel";
  /// Album positions (1-based) that override the album settings.
  readonly overridePositions: readonly number[];
  /// Audit T-02: per-position (1-based) SOURCE formats for seeded album
  /// tracks. Positions not listed keep the 48 kHz stereo preview default.
  /// The album render report derives from these seeded records, so delivery
  /// advisories (upsample/upmix/fold) emerge from real data, not a flag.
  readonly albumSourceFormats: Readonly<
    Record<number, { sampleRate: number; channels: number }>
  >;
  /// Smart Match (plan Slice 7): the seeded track's reference state. "none"
  /// seeds no reference; the others seed a reference that is on with a
  /// typical gap, on with a far gap that hits the caps, or switched off.
  readonly smartMatch: "none" | "active" | "partial" | "off";
  /// Auto gain staging (Beta, plan Slice 6): the seeded track's switch. "on"
  /// has a target the mock reaches with some limiting; "stopped" has one it
  /// stops short of at the clean limit.
  readonly autoGainStaging: "off" | "on" | "stopped";
}

const BASE_SCENARIO: PreviewScenario = {
  purpose: "Seeded single-track project, no warnings.",
  seedProject: true,
  albumTracks: 0,
  longNames: false,
  exportChecks: "clean",
  saveDialog: "cancel",
  albumDirectory: "cancel",
  overridePositions: [],
  albumSourceFormats: {},
  smartMatch: "none",
  autoGainStaging: "off",
};

export const PREVIEW_SCENARIOS: Record<PreviewScenarioName, PreviewScenario> = {
  clean: BASE_SCENARIO,
  empty: {
    ...BASE_SCENARIO,
    purpose: "True first-run state: no session, no track, empty state visible.",
    seedProject: false,
  },
  warning: {
    ...BASE_SCENARIO,
    purpose: "Export checks report a warning and a critical, both reviewable.",
    exportChecks: "warning",
    // The checks only reach the UI through a COMPLETED export receipt, so this
    // scenario has to take the save-succeeds path. With the default cancel the
    // export never runs and the scenario would silently assert nothing.
    saveDialog: "path",
  },
  "long-copy": {
    ...BASE_SCENARIO,
    purpose:
      "Pathological filename length at the supported minimum desktop size.",
    longNames: true,
  },
  "export-success": {
    ...BASE_SCENARIO,
    purpose: "Save dialog returns a path; export completes and shows a receipt.",
    saveDialog: "path",
  },
  "export-cancel": {
    ...BASE_SCENARIO,
    purpose:
      "Save dialog is cancelled; the UI must NOT show a success receipt.",
    saveDialog: "cancel",
  },
  "album-1": {
    ...BASE_SCENARIO,
    purpose: "Album mode with a single track — the degenerate album case.",
    albumTracks: 1,
  },
  "album-4": {
    ...BASE_SCENARIO,
    purpose: "Album mode, four tracks, one overriding the album settings.",
    albumTracks: 4,
    overridePositions: [3],
  },
  "album-12": {
    ...BASE_SCENARIO,
    purpose:
      "Album mode, twelve tracks — scrolling, reorder boundaries, selection.",
    albumTracks: 12,
    overridePositions: [2, 9],
  },
  "album-long": {
    ...BASE_SCENARIO,
    purpose:
      "Album mode with deliberately long track names and a long album title.",
    albumTracks: 12,
    longNames: true,
    overridePositions: [5],
  },
  "album-warning": {
    ...BASE_SCENARIO,
    // Audit T-02: this scenario used to stop at a settled album view. It now
    // seeds mixed source formats and lets the directory pick succeed, so the
    // headless lane can run a REAL Export Album and prove the supported
    // post-export delivery advisories (upsample / upmix / fold / override).
    purpose:
      "Album mode: a real Export Album run surfaces the supported post-export delivery advisories.",
    albumTracks: 4,
    exportChecks: "warning",
    albumDirectory: "path",
    overridePositions: [3],
    albumSourceFormats: {
      1: { sampleRate: 44_100, channels: 1 },
      2: { sampleRate: 48_000, channels: 2 },
      3: { sampleRate: 48_000, channels: 4 },
      4: { sampleRate: 48_000, channels: 2 },
    },
  },
  "smart-match-none": {
    ...BASE_SCENARIO,
    purpose: "Smart Match with no reference: the Choose reference button and the prompt line.",
  },
  "smart-match-active": {
    ...BASE_SCENARIO,
    purpose: "Smart Match on with a reference: the applied sentence and the Advanced strip.",
    smartMatch: "active",
  },
  "smart-match-partial": {
    ...BASE_SCENARIO,
    purpose: "Smart Match with a very different reference: capped moves and the partial notice.",
    smartMatch: "partial",
  },
  "smart-match-off": {
    ...BASE_SCENARIO,
    purpose: "Smart Match switched off with the reference kept.",
    smartMatch: "off",
  },
  "auto-gain-staging-on": {
    ...BASE_SCENARIO,
    purpose: "Auto gain staging on in Advanced: the switch, the settled line and Loudness priority.",
    autoGainStaging: "on",
  },
  "auto-gain-staging-stopped": {
    ...BASE_SCENARIO,
    purpose: "Auto gain staging stopped at the clean limit; Reach target goes louder.",
    autoGainStaging: "stopped",
  },
};

export const DEFAULT_SCENARIO: PreviewScenarioName = "clean";

function currentSearchParams(): URLSearchParams {
  return new URLSearchParams(globalThis.location?.search ?? "");
}

export function activeScenarioName(): PreviewScenarioName {
  const params = currentSearchParams();
  const requested = params.get("scenario");
  if (requested && requested in PREVIEW_SCENARIOS) {
    return requested as PreviewScenarioName;
  }
  if (requested) {
    // An unrecognized scenario is a test-authoring bug, not a UI state. Say so
    // loudly — the headless lane treats any [preview-mock] warning as a failure.
    console.warn(`[preview-mock] unhandled scenario: ${requested}`);
  }
  // Back-compat: `?empty=1` predates the scenario switch.
  if (params.has("empty")) return "empty";
  return DEFAULT_SCENARIO;
}

function activeScenario(): PreviewScenario {
  return PREVIEW_SCENARIOS[activeScenarioName()];
}

const LONG_NAME_TAIL =
  "an-absurdly-long-working-title-that-should-truncate-not-overlap";

const MOCK_AUDIO_OUTPUTS: AudioOutputDevice[] = [
  {
    id: "Preview Speakers",
    name: "Preview Speakers",
    is_default: true,
    is_selected: false,
  },
  {
    id: "Preview Headphones",
    name: "Preview Headphones",
    is_default: false,
    is_selected: false,
  },
];

const DEFAULT_ADVANCED: MasteringSettings["advanced"] = {
  lufs_offset_db: null,
  ceiling_dbtp: null,
  width: null,
  warmth: null,
  presence_air: null,
  compression_density: null,
  compression_low_threshold_db: null,
  compression_low_ratio: null,
  compression_low_attack_ms: null,
  compression_low_release_ms: null,
  compression_mid_threshold_db: null,
  compression_mid_ratio: null,
  compression_mid_attack_ms: null,
  compression_mid_release_ms: null,
  compression_high_threshold_db: null,
  compression_high_ratio: null,
  compression_high_attack_ms: null,
  compression_high_release_ms: null,
  compression_link_stereo: null,
  bit_depth: null,
  target_sample_rate: null,
};

const DEFAULT_SETTINGS: MasteringSettings = {
  preset: { kind: "universal" },
  intensity: 0.5,
  eq_sub_db: 0,
  eq_low_db: 0,
  eq_low_mid_db: 0,
  eq_mid_db: 0,
  eq_high_mid_db: 0,
  eq_high_db: 0,
  eq_sparkle_db: 0,
  eq_bands: { ...EQ_BAND_DEFAULTS },
  volume_match: false,
  input_gain_db: 0,
  output_gain_db: 0,
  delivery_profile: "streaming-universal",
  advanced: DEFAULT_ADVANCED,
};

const PREVIEW_TRACK: ImportedTrack = {
  id: PREVIEW_TRACK_ID,
  path: "/preview/sample.wav",
  display_name: "Preview Track (browser preview)",
  source_format: "wav",
  duration_seconds: PREVIEW_DURATION,
  sample_rate: 48000,
  channels: 2,
};

const PREVIEW_ANALYSIS: AnalysisResult = {
  track_id: PREVIEW_TRACK_ID,
  lufs_integrated: -14.6,
  lufs_short_term_max: -10.2,
  true_peak_dbtp: -4.0,
  dynamic_range_lu: 5.2,
  spectral_balance: { low: 0.32, mid: 0.42, high: 0.26 },
  transient_density: 0.55,
  stereo_width: 1.0,
  recommended_universal: DEFAULT_SETTINGS,
  measured_at_iso: PREVIEW_ISO,
  inferred_role: null,
  role_confidence: null,
  inferred_character: null,
  character_confidence: null,
};

// Scenario-driven project construction. Deterministic for a given scenario:
// same ids, same names, same order, every run.
function albumTrackName(position: number, longNames: boolean): string {
  const nn = String(position).padStart(2, "0");
  return longNames
    ? `${nn} - ${LONG_NAME_TAIL}-take-${position}.wav`
    : `${nn} - Preview Track ${position}.wav`;
}

function previewProject(): ProjectState {
  const scenario = activeScenario();

  if (scenario.albumTracks > 0) {
    const tracks: ImportedTrack[] = Array.from(
      { length: scenario.albumTracks },
      (_, index) => {
        const position = index + 1;
        const sourceFormat = scenario.albumSourceFormats[position];
        return {
          ...PREVIEW_TRACK,
          id: `${PREVIEW_TRACK_ID}-${position}`,
          path: `/preview/album/${position}.wav`,
          display_name: albumTrackName(position, scenario.longNames),
          // Vary duration a little so the sequence is not visually uniform.
          duration_seconds: PREVIEW_DURATION - 40 + position * 7,
          // Audit T-02: scenario-owned source formats, so the album render
          // report can derive real delivery advisories from the seed.
          sample_rate: sourceFormat?.sampleRate ?? PREVIEW_TRACK.sample_rate,
          channels: sourceFormat?.channels ?? PREVIEW_TRACK.channels,
        };
      },
    );
    const order = tracks.map((track) => track.id);
    return {
      schema_version: 1,
      mode: "album",
      tracks,
      track_order: order,
      track_settings: Object.fromEntries(
        order.map((id) => [id, DEFAULT_SETTINGS]),
      ),
      album_intent: DEFAULT_SETTINGS,
      album_arc_kind: "cinematic",
      album_intensity: 1.0,
      album_title: scenario.longNames
        ? `A Deliberately Overlong Album Title For Truncation Testing (${LONG_NAME_TAIL})`
        : "Preview Album",
      album_sample_rate: null,
      album_bit_depth: null,
      track_override_album: scenario.overridePositions
        .filter((position) => position <= order.length)
        .map((position) => order[position - 1]),
      selected_track_id: order[0],
      last_saved_iso: null,
    };
  }

  const track: ImportedTrack = scenario.longNames
    ? {
        ...PREVIEW_TRACK,
        display_name: `${LONG_NAME_TAIL}-final-master-v7-FINAL-actually-final.wav`,
      }
    : PREVIEW_TRACK;

  return {
    schema_version: 1,
    mode: "track",
    tracks: [track],
    track_order: [PREVIEW_TRACK_ID],
    track_settings: {
      [PREVIEW_TRACK_ID]: previewAutoGainStagingSettings(
        previewSmartMatchSettings(scenario.smartMatch),
        scenario.autoGainStaging,
      ),
    },
    album_intent: null,
    track_override_album: [],
    selected_track_id: PREVIEW_TRACK_ID,
    last_saved_iso: null,
  };
}

// Warning-scenario export checks. One warning and one critical so the review
// surface has to render both levels and their detail text.
const WARNING_EXPORT_CHECKS: QualityCheck[] = [
  {
    level: "warning",
    code: "lufs_very_loud",
    message:
      "Delivered loudness is very high. Compare with the original before sharing.",
  },
  {
    level: "critical",
    code: "true_peak_over_ceiling",
    message:
      "True peak exceeds the delivery ceiling. Lossy encoders are likely to clip this file.",
  },
];

// Synthesize a stereo waveform that visually reads like a music track —
// a couple of dynamic envelope swells over the duration, with stereo
// asymmetry so the two channels don't look identical.
function syntheticWaveform(targetPixels: number): WaveformPeaks {
  const px = Math.max(64, Math.min(4096, targetPixels));
  const peaks: number[][] = [[], []];
  for (let i = 0; i < px; i++) {
    const t = i / px;
    // Envelope: slow swell over the track + a quieter intro + a chorus bump.
    const envelope =
      0.55 +
      0.25 * Math.sin(t * Math.PI * 2 - Math.PI / 2) +
      0.15 * Math.sin(t * Math.PI * 6) +
      0.05 * Math.sin(t * Math.PI * 27);
    const ampL = Math.max(0.05, envelope) * (0.9 + 0.1 * Math.sin(t * 41));
    const ampR = Math.max(0.05, envelope) * (0.9 + 0.1 * Math.cos(t * 37));
    peaks[0].push(Math.min(0.98, ampL));
    peaks[1].push(Math.min(0.98, ampR));
  }
  return {
    track_id: PREVIEW_TRACK_ID,
    channels: peaks,
    samples_per_pixel: Math.floor((PREVIEW_DURATION * 48000) / px),
    total_samples: PREVIEW_DURATION * 48000,
    sample_rate: 48000,
  };
}

// Mock playback ticker state. The browser-preview meters animate when the
// user "plays" so the LIVE pill, gradient bars, and live integrated LUFS
// have something visually interesting to do.
let mockPlaying = false;
let mockPosition = 0;
let mockLoadedTrackId: TrackId | null = PREVIEW_TRACK_ID;
const TICK_HZ = 20;
const TICK_INTERVAL_MS = Math.floor(1000 / TICK_HZ);

// Monotonic id source for preview imports (see import_tracks).
let mockImportCounter = 0;

export async function mockInvoke<T>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> {
  switch (cmd) {
    case "load_recent_session":
      // The `empty` scenario boots with no session — the true first-run state
      // (EmptyState, auto-select on first import, analysis orb in the main
      // slot). Every other scenario seeds its project.
      if (!activeScenario().seedProject) {
        return NO_RECENT_SESSION as unknown as T;
      }
      return restoredSession(previewProject()) as unknown as T;
    case "load_project":
      return previewProject() as unknown as T;
    case "autosave_session":
    case "save_project":
      return null as unknown as T;
    case "suggest_export_filename":
      // No filesystem in the preview — the base suggestion is always "free".
      return (args?.fileName ?? "master.wav") as unknown as T;
    case "build_info":
      return "0.9.6 · build preview · browser" as unknown as T;

    case "import_tracks": {
      const paths = (args?.paths as string[]) ?? [];
      // Unique per CALL, not per batch index — a second preview import must
      // not mint the same React key as the first (duplicate-key errors).
      const imported: ImportedTrack[] = paths.map((p) => ({
        ...PREVIEW_TRACK,
        id: `${PREVIEW_TRACK_ID}-${++mockImportCounter}`,
        path: p,
        display_name: p.split(/[\\/]/).pop() ?? `Track ${paths.indexOf(p) + 1}`,
      }));
      return imported as unknown as T;
    }

    case "analyze_tracks": {
      // Real analysis takes seconds; resolve slowly AND emit the same
      // staged "analysis:progress" events the desktop engine now sends, so
      // the browser preview exercises the real-progress path end to end.
      // (Browser-only code — Tauri never loads this.)
      const stages: Array<[number, string]> = [
        [0.0, "Analyzing audio"],
        [0.35, "Checking dynamics"],
        [0.55, "Evaluating stereo field"],
        [0.65, "Reading tonal balance"],
        [0.8, "Building mastering context"],
      ];
      const tracks =
        (args?.tracks as Array<{ id: TrackId; path: string }>) ?? [];
      const results: AnalysisResult[] = tracks.map((t) => ({
        ...PREVIEW_ANALYSIS,
        true_peak_dbtp: activeScenario().exportChecks === "warning"
          ? 0.2 : PREVIEW_ANALYSIS.true_peak_dbtp,
        track_id: t.id,
      }));
      for (const result of results) {
        for (const [fraction,label] of stages) {
          for (const handler of analysisProgressHandlers) handler({batch_id:args?.batchId,track_id:result.track_id,fraction,label});
          await new Promise(resolve=>setTimeout(resolve,800/Math.max(1,results.length)));
        }
        for (const handler of analysisReadyHandlers) handler({batch_id:args?.batchId,result});
      }
      return results as unknown as T;
    }

    case "prepare_waveform": {
      // Mirror the real flow's decode gap (analysis ends, THEN peaks land)
      // so the browser preview exercises the orb -> morph transition.
      await new Promise((resolve) => setTimeout(resolve, 800));
      const pixels = (args?.targetPixels as number | null) ?? 1600;
      return syntheticWaveform(pixels) as unknown as T;
    }

    case "list_audio_output_devices":
      return MOCK_AUDIO_OUTPUTS.map((device) => ({
        ...device,
        is_selected: mockSelectedAudioOutput === device.id,
      })) as unknown as T;

    case "set_audio_output_device":
      mockSelectedAudioOutput = (args?.deviceId as string | null) ?? null;
      return null as unknown as T;

    case "play_track":
      mockLoadedTrackId = (args?.trackId as TrackId | undefined) ?? PREVIEW_TRACK_ID;
      mockPosition = (args?.startPositionSec as number | null) ?? mockPosition;
      mockPlaying = true;
      return null as unknown as T;

    case "resume_playback":
      mockPlaying = true;
      return null as unknown as T;

    case "play_master":
      mockLoadedTrackId = (args?.trackId as TrackId | undefined) ?? PREVIEW_TRACK_ID;
      mockPosition = (args?.startPositionSec as number | null) ?? mockPosition;
      mockPlaying = true;
      // Mimic the real engine's landing window: Mastered starts hotter than
      // target while the corrective gain is measured, then settles.
      emitLandingStatus(true);
      setTimeout(() => emitLandingStatus(false), 2500);
      return null as unknown as T;

    case "pause_playback":
      mockPlaying = false;
      return null as unknown as T;

    case "stop_playback":
      mockPlaying = false;
      mockLoadedTrackId = null;
      mockPosition = 0;
      return null as unknown as T;

    case "seek_playback":
      mockPosition = (args?.positionSec as number) ?? 0;
      return null as unknown as T;

    case "auto_gain_staging_readout":
      return mockAutoGainStagingReadout(
        args?.settings as MasteringSettings | undefined,
        args?.album === true,
      ) as unknown as T;

    case "cancel_auto_gain_staging_readout":
    case "set_loop_region":
    case "update_chain":
    case "prepare_preview_level":
    case "cancel_preview_preparation":
    case "prewarm_decode":
    case "open_output":
    case "delete_user_preset":
      return null as unknown as T;

    case "save_diagnostics_report":
      // Browser preview has no filesystem — echo the chosen path back so
      // the Help panel's saved-confirmation flow can be exercised.
      return ((args?.targetPath as string) ?? "") as unknown as T;

    case "list_user_presets":
      return [] as unknown as T;

    case "save_user_preset": {
      const preset: UserPreset = {
        id: nextPreviewId("mock-preset"),
        name: (args?.name as string) ?? "Preview Preset",
        kind: (args?.kind as UserPreset["kind"]) ?? "track",
        settings: (args?.settings as MasteringSettings) ?? DEFAULT_SETTINGS,
        created_at_iso: PREVIEW_ISO,
      };
      return preset as unknown as T;
    }

    case "plan_album": {
      // Mock: return a single-track plan from whatever the caller passed.
      const req = (args?.request as Record<string, unknown>) ?? {};
      const analyses = (req.analyses as Array<{ track_id: string }> | undefined) ?? [];
      const tracks = analyses.map((a, i) => ({
        track_id: a.track_id,
        position: i + 1,
        role: i === 0
          ? "opener"
          : i === analyses.length - 1
            ? "closer"
            : "album_track",
        role_locked: false,
        arc_lufs_offset_db: 0,
        intensity_scale: 1.0,
      }));
      return {
        title: req.title ?? "Mock Album",
        arc: req.arc ?? { kind: "preset", preset: "cinematic" },
        tracks,
        transitions: Array(Math.max(0, analyses.length - 1)).fill({
          kind: "direct",
          duration_seconds: 0,
        }),
        intensity: req.intensity ?? 1.0,
      } as unknown as T;
    }

    case "render_album_plan": {
      emitRenderProgress(
        nextPreviewId("mock-album-render"),
        PREVIEW_TRACK_ID,
        "album",
      );
      // Audit T-02: the report DERIVES from the seeded project joined to the
      // actual request — never a fabricated block. Source rates/channels come
      // from the seeded ImportedTrack records (joined by track id, falling
      // back to path); override_album comes from request.tracks[], so broken
      // UI-to-render wiring cannot be masked by the seed. Delivery follows
      // the real engine's album policy: highest source rate, stereo fold.
      const albumRequest = (args?.request ?? {}) as {
        plan?: { delivery_sample_rate?: number | null; delivery_bit_depth?: number | null };
        tracks?: Array<{
          track_id?: string;
          source_path?: string;
          override_album?: boolean;
        }>;
      };
      const requestTracks = albumRequest.tracks ?? [];
      const seededTracks = previewProject().tracks;
      const joined = requestTracks.map((requested, index) => {
        const source =
          seededTracks.find((t) => t.id === requested.track_id) ??
          seededTracks.find((t) => t.path === requested.source_path) ??
          null;
        return {
          track_id: (requested.track_id ??
            source?.id ??
            `unknown-${index + 1}`) as TrackId,
          position: index + 1,
          source_sample_rate: source?.sample_rate ?? 48_000,
          source_channels: source?.channels ?? 2,
          override_album: Boolean(requested.override_album),
        };
      });
      const requestedRate = albumRequest.plan?.delivery_sample_rate ?? Math.max(
        44_100,
        ...joined.map((t) => t.source_sample_rate),
      );
      const mp3Bitrate = args?.mp3Bitrate as number | undefined;
      const requestEncoding = args?.encoding as ExportEncoding | undefined ?? exportEncoding(mp3Bitrate ? "mp3" : "wav", mp3Bitrate);
      const facts = previewDelivery(requestEncoding, requestedRate, albumRequest.plan?.delivery_bit_depth ?? 24, albumRequest.plan?.delivery_sample_rate ?? null);
      const encoding = requestEncoding.format;
      const renderedSampleRate = facts.sample_rate;
      const renderedChannels = 2;
      return {
        delivered_format: facts,
        job_id: nextPreviewId("mock-album-render"),
        status: { status: "done" },
        album_wav_path: `/preview/album.${encoding}`,
        manifest_path: "/preview/metadata/manifest.json",
        continuous_peak: { true_peak_dbtp: -1.05, ceiling_dbtp: -1.0 },
        requested_sample_rate: facts.requested_sample_rate,
        rendered_sample_rate: renderedSampleRate,
        source_sample_rates: joined.map((t) => t.source_sample_rate),
        bit_depth: facts.bit_depth ?? 0,
        mp3_bitrate_kbps: mp3Bitrate ?? null,
        rendered_channels: renderedChannels,
        source_channels: joined.map((t) => t.source_channels),
        tracks: joined.map((t) => ({
          track_id: t.track_id,
          position: t.position,
          output_path: `/preview/exports/${String(t.position).padStart(2, "0")}.${encoding}`,
          measured_lufs: -14.0,
          target_lufs: -14.0,
          true_peak_dbtp: -1.05,
          ceiling_dbtp: -1.0,
          source_sample_rate: t.source_sample_rate,
          rendered_sample_rate: renderedSampleRate,
          source_channels: t.source_channels,
          rendered_channels: renderedChannels,
          override_album: t.override_album,
        })),
      } as unknown as T;
    }

    case "render_track_preview":
    case "render_track_master": {
      const trackId = (args?.trackId as TrackId | undefined) ?? mockLoadedTrackId ?? PREVIEW_TRACK_ID;
      const outputPath = (args?.outputPath as string | null | undefined) ?? "/preview/output.wav";
      const jobId = nextPreviewId("mock-render");
      const kind = cmd === "render_track_master" ? "master" : "preview";
      const settings = args?.settings as MasteringSettings | undefined;
      const mp3Bitrate = args?.mp3Bitrate as number | undefined;
      const encoding = args?.encoding as ExportEncoding | undefined ?? exportEncoding(mp3Bitrate ? "mp3" : "wav", mp3Bitrate);
      const facts = previewDelivery(encoding, settings?.advanced?.target_sample_rate ?? 44_100, settings?.advanced?.bit_depth ?? 24, settings?.advanced?.target_sample_rate ?? null);
      emitRenderProgress(jobId, trackId, kind);
      return {
        delivered_format: facts,
        id: jobId,
        job_id: jobId,
        kind,
        target_tracks: [trackId],
        status: { status: "done" },
        progress: 1.0,
        started_at_iso: PREVIEW_ISO,
        output_paths: [outputPath],
        // Pass 4 (2026-08-19): delivered measurements, so the preview's
        // Export Complete card shows its Results section like the real one.
        measurements: {
          lufs_integrated: activeScenario().exportChecks === "warning" ? -6.0 : -14.1,
          true_peak_dbtp: activeScenario().exportChecks === "warning" ? 0.2 : -1.02,
          dynamic_range_lu: 7.4,
          sample_rate: facts.sample_rate,
          bit_depth: facts.bit_depth ?? 0,
          mp3_bitrate_kbps: args?.mp3Bitrate ?? null,
          effective_adaptive_strength: 0.5,
          source_profile_digest: null,
          confidence_digest: null,
          compression_digest: null,
        },
      } as unknown as T;
    }

    case "cancel_render":
      return null as unknown as T;

    case "prepare_demo_track":
      return "/preview/demo/yes-master-demo.wav" as unknown as T;

    case "run_export_checks":
      return (
        activeScenario().exportChecks === "warning" ? WARNING_EXPORT_CHECKS : []
      ) as unknown as T;

    // -----------------------------------------------------------------------
    // Owner-gated calibration surfaces (U3 contract completion).
    //
    // These gates are OFF in production and stay OFF here. The setters mirror
    // the real echo-back semantics so the UI toggle can be exercised, but the
    // state is browser-local: this module is never loaded inside the Tauri
    // WebView, so nothing here can enable a gated system in the product.
    // -----------------------------------------------------------------------
    case "adaptive_compression_enabled":
      return mockAdaptiveCompression as unknown as T;

    case "set_adaptive_compression":
      mockAdaptiveCompression = Boolean(args?.enabled);
      return mockAdaptiveCompression as unknown as T;

    case "confidence_gating_enabled":
      return mockConfidenceGating as unknown as T;

    case "set_confidence_gating":
      mockConfidenceGating = Boolean(args?.enabled);
      return mockConfidenceGating as unknown as T;

    // -----------------------------------------------------------------------
    // Read-only adaptive readouts. Fixed, plausible values -- the preview does
    // not run the DSP, and inventing a *varying* readout would imply it does.
    // -----------------------------------------------------------------------
    case "guardrail_readout": {
      const smartMatch = previewSmartMatchReadout(
        args?.settings as MasteringSettings | undefined,
        args?.album === true,
      );
      return (smartMatch
        ? { ...PREVIEW_GUARDRAIL_READOUT, smart_match: smartMatch }
        : PREVIEW_GUARDRAIL_READOUT) as unknown as T;
    }

    case "measure_smart_match_reference": {
      // The preview cannot decode a picked file. It answers like a real pick:
      // the file's name without its extension, and fixed shares.
      const path = typeof args?.path === "string" ? args.path : "";
      const name = path.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, "") || "Reference";
      return {
        status: "measured",
        reference: { name, spectral_6: PREVIEW_REFERENCE_SHARES, loudness_lufs: PREVIEW_REFERENCE_LUFS },
      } as unknown as T;
    }

    case "resolve_compression_plan":
      return PREVIEW_COMPRESSION_PLAN as unknown as T;

    case "evict_source_profile":
      // Backend cache eviction; the preview holds no profile cache.
      return null as unknown as T;

    case "changed_sources":
      // The preview's songs are not files on disk; none is ever bounced over.
      return [] as unknown as T;

    case "clear_device_lost":
      // The preview never loses a device (playback:device-lost is a no-op),
      // so clearing the latch is a genuine no-op rather than a stub.
      return null as unknown as T;

    default:
      if (NATIVE_ONLY_COMMANDS.has(cmd)) {
        // Recognized and DELIBERATELY unsupported in a browser. Logged with a
        // distinct prefix the headless lane allowlists, so "we know about this"
        // is mechanically distinguishable from "nobody has looked at this".
        console.info(`[preview-mock] native-only command, not simulated: ${cmd}`);
        return null as unknown as T;
      }
      console.warn(`[preview-mock] unhandled command: ${cmd}`, args);
      return null as unknown as T;
  }
}

// Commands whose real behavior only exists on an installed desktop build.
// Faking them would be worse than declining: a browser cannot prove that an
// update installs, and a green preview must never imply that it did.
const NATIVE_ONLY_COMMANDS = new Set<string>([
  "install_update",
  // Queried on every mount (L-02 replay); a browser has no updater, and the
  // null return means "no update" — exactly the truthful preview answer.
  "available_update_version",
  // Fixed-origin manual recovery (L-03): only an installed build has the
  // opener plugin; a browser preview has no update failure to recover from.
  "open_release_page",
]);

// Owner-gated systems: OFF by default, exactly as they ship.
let mockAdaptiveCompression = false;
let mockConfidenceGating = false;

// ---------------------------------------------------------------------------
// Smart Match stand-in (browser preview only). The real numbers come from the
// Rust decision; the preview cannot run it, so it answers with fixed,
// plausible gaps and the same visible rules (50% default, 4 dB cut and 3 dB
// boost caps, 0.3 dB dead zone), enough to show every row state.
// ---------------------------------------------------------------------------

const PREVIEW_REFERENCE_SHARES = { sub: 0.2, low: 0.28, low_mid: 0.2, mid: 0.16, presence: 0.1, air: 0.06 };
/// The loudness a reference picked in the preview reads (nearest Standard
/// step: High, −9), and the far reference's (nearest: Medium, −11).
const PREVIEW_REFERENCE_LUFS = -8.3;
const PREVIEW_FAR_REFERENCE_LUFS = -11.6;
const PREVIEW_GAPS_TYPICAL = [-0.6, -2.4, -2.6, 0.4, 0.9, 1.6];
const PREVIEW_GAPS_FAR = [3.2, -9.5, -6.0, 0.4, 7.8, 9.0];
/// With the far reference the preview's track has almost nothing in its sub
/// band, so the boost wanted there is withheld (the backend's missing-band
/// rule), and the strip says so.
const PREVIEW_WITHHELD_FAR = [true, false, false, false, false, false];
const FAR_REFERENCE_NAME = "Far Reference (browser preview)";

function previewAutoGainStagingSettings(
  settings: MasteringSettings,
  state: PreviewScenario["autoGainStaging"],
): MasteringSettings {
  if (state === "off") return settings;
  return {
    ...settings,
    delivery_profile: "custom",
    advanced: {
      ...settings.advanced,
      lufs_offset_db: state === "on" ? -11 : -9,
      auto_gain_staging: { enabled: true, priority: "clean" },
    },
  };
}

function previewSmartMatchSettings(state: PreviewScenario["smartMatch"]): MasteringSettings {
  if (state === "none") return DEFAULT_SETTINGS;
  return {
    ...DEFAULT_SETTINGS,
    advanced: {
      ...DEFAULT_SETTINGS.advanced,
      smart_match: {
        reference: {
          name: state === "partial" ? FAR_REFERENCE_NAME : "Warm Reference (browser preview)",
          spectral_6: PREVIEW_REFERENCE_SHARES,
          // The switched-off scenario's reference is one picked by an earlier
          // build: it has no loudness, so its row offers "Measure again".
          ...(state === "off"
            ? {}
            : { loudness_lufs: state === "partial" ? PREVIEW_FAR_REFERENCE_LUFS : PREVIEW_REFERENCE_LUFS }),
        },
        enabled: state !== "off",
        amount: 0.5,
      },
    },
  };
}

function previewSmartMatchReadout(
  settings: MasteringSettings | undefined,
  album: boolean,
): GuardrailReadout["smart_match"] {
  const sm = settings?.advanced?.smart_match;
  if (!sm) return undefined;
  const gaps = sm.reference?.name === FAR_REFERENCE_NAME ? PREVIEW_GAPS_FAR : PREVIEW_GAPS_TYPICAL;
  const amount = Math.min(1, Math.max(0, sm.amount));
  const active = !album && !!sm.reference && sm.enabled && amount > 0;
  const far = sm.reference?.name === FAR_REFERENCE_NAME;
  const bands = gaps.map((gap, band) => {
    const intended = active ? amount * gap : 0;
    if (active && far && PREVIEW_WITHHELD_FAR[band]) {
      return { gap_db: gap, correction_db: 0, capped: false, withheld: true };
    }
    const limited = Math.min(3, Math.max(-4, intended));
    const correction = Math.abs(limited) < 0.3 ? 0 : limited;
    return {
      gap_db: sm.reference ? gap : null,
      correction_db: correction,
      capped: limited !== intended,
      withheld: false,
    };
  });
  const changes = bands.some((b) => b.correction_db !== 0);
  const state = album
    ? "album_disabled"
    : !sm.reference
      ? "no_reference"
      : !sm.enabled
        ? "switched_off"
        : amount <= 0
          ? "zero_amount"
          : changes
            ? "applied"
            : "nothing_to_change";
  return { state, amount, partial: bands.some((b) => b.capped), bands };
}

const PREVIEW_GUARDRAIL_READOUT: GuardrailReadout = {
  signal_chain: { eq_active: true, warmth_active: false, air_active: false, compression_active: true, width: 1.11, saturation: 0.055 },
  active: true,
  strength: 0.62,
  bright_trim: 0.18,
  low_trim: 0.0,
  density_trim: 0.24,
  width_trim: 0.0,
  brightness_share: 0.27,
  low_share: 0.31,
  dynamic_range_db: 5.2,
  bright_deadband: 0.24,
  low_deadband: 0.36,
  width_corr_deadband: 0.35,
  stereo_correlation: 0.52,
  confidence: null,
  effective_auto_width: 1.11,
};

const PREVIEW_COMPRESSION_PLAN: CompressionPlan = {
  active: true,
  low: {
    threshold_db: -18.0,
    ratio: 2.0,
    density_mult: 1.0,
    threshold_lift_db: 0.0,
    ratio_mult: 1.0,
    adaptive: false,
  },
  mid: {
    threshold_db: -16.0,
    ratio: 1.8,
    density_mult: 1.0,
    threshold_lift_db: 0.0,
    ratio_mult: 1.0,
    adaptive: false,
  },
  high: {
    threshold_db: -14.0,
    ratio: 1.6,
    density_mult: 1.0,
    threshold_lift_db: 0.0,
    ratio_mult: 1.0,
    adaptive: false,
  },
  reasons: [],
  guidance: null,
  digest: null,
};

export async function mockListen<T>(
  channel: string,
  handler: (event: { payload: T }) => void,
): Promise<UnlistenFn> {
  if (channel === "playback:tick") {
    const interval = setInterval(() => {
      if (mockPlaying) {
        mockPosition = (mockPosition + 1 / TICK_HZ) % PREVIEW_DURATION;
      }
      // Animate live readouts so the meter has something to do. Sinusoidal
      // bounce around a plausible mastered-track level. When paused, all
      // live signals collapse to the silence sentinel (-120) so the UI
      // renders the same "idle" state the real backend would emit.
      const t = mockPosition;
      // Left/right bounce on slightly different phases so the browser preview
      // shows a moving stereo image, not two identical bars.
      const peakLeft = mockPlaying ? -3.5 + 2.5 * Math.sin(t * 7) : -120;
      const peakRight = mockPlaying ? -3.5 + 2.5 * Math.sin(t * 7 + 0.9) : -120;
      const peakDb = mockPlaying ? Math.max(peakLeft, peakRight) : -120;
      const lufsMomentary = mockPlaying ? -11 + 3 * Math.sin(t * 4) : -120;
      const lufsIntegrated = mockPlaying ? -14.2 + 0.4 * Math.sin(t * 0.6) : -120;
      const tick: PlaybackTick = {
        track_id: mockLoadedTrackId,
        position_sec: mockPosition,
        is_playing: mockPlaying,
        is_loaded: mockLoadedTrackId !== null,
        device_lost: false,
        peak_dbfs: peakDb,
        peak_left_dbfs: peakLeft,
        peak_right_dbfs: peakRight,
        gr_low_db: mockPlaying ? -1.2 + 0.8 * Math.sin(t * 3) : -120,
        gr_mid_db: mockPlaying ? -2.3 + 1.1 * Math.sin(t * 5 + 1) : -120,
        gr_high_db: mockPlaying ? -0.6 + 0.4 * Math.sin(t * 9 + 2) : -120,
        lufs_momentary: lufsMomentary,
        lufs_integrated: lufsIntegrated,
      };
      handler({ payload: tick as unknown as T });
    }, TICK_INTERVAL_MS);
    return () => clearInterval(interval);
  }
  if (channel === "landing:status") {
    const wrapped = (pending: boolean) => handler({ payload: pending as unknown as T });
    landingStatusHandlers.add(wrapped as (pending: boolean) => void);
    return () => landingStatusHandlers.delete(wrapped as (pending: boolean) => void);
  }
  if (channel === "playback:device-lost") {
    return () => {};
  }
  if (channel === "auto-gain-staging:status") {
    // The mock has no live chain; the Advanced line uses the readout command.
    return () => {};
  }
  if (channel === "updater:available") {
    // Startup update check (Slice 7). The preview has no real updater, so this
    // is a known no-op — registered explicitly to avoid the unhandled-channel warning.
    return () => {};
  }
  if (channel === "render:progress") {
    const wrapped = (payload: unknown) => handler({ payload: payload as T });
    renderProgressHandlers.add(wrapped);
    return () => renderProgressHandlers.delete(wrapped);
  }
  if (channel === "analysis:progress") {
    const wrapped = (payload: unknown) => handler({payload:payload as T});
    analysisProgressHandlers.add(wrapped);
    return () => analysisProgressHandlers.delete(wrapped);
  }
  if (channel === "analysis:ready") {
    const wrapped = (payload: unknown) => handler({payload:payload as T});
    analysisReadyHandlers.add(wrapped);
    return () => analysisReadyHandlers.delete(wrapped);
  }
  if (channel === "tauri://focus") {
    // The desktop shell's "the window is active again" signal. A browser tab
    // has the page's own focus and visibility events, which the hook also
    // listens to, so this is a known no-op.
    return () => {};
  }
  // Unknown channel — return a no-op unlisten.
  console.warn(`[preview-mock] unhandled listen channel: ${channel}`);
  return () => {};
}

// "Measuring preview level…" simulation plumbing: play_master flips pending on,
// then off after a short window (see mockInvoke).
const landingStatusHandlers = new Set<(pending: boolean) => void>();
function emitLandingStatus(pending: boolean): void {
  for (const h of landingStatusHandlers) h(pending);
}

// Real analysis-progress simulation: analyze_tracks emits the same staged
// events the desktop engine sends (see mockInvoke).
const analysisProgressHandlers = new Set<(payload:unknown) => void>();
const analysisReadyHandlers = new Set<(payload:unknown) => void>();

// Render progress. The backend emits "render:progress" during preview, master,
// and album renders; before U3 the preview left the channel unregistered, which
// produced an unhandled-listen warning on every /app boot. Renders resolve
// immediately in the preview, so this emits a single honest 1.0 completion
// rather than a fake ramp -- inventing intermediate percentages would be
// exactly the "no fake progress" failure U11 forbids.
const renderProgressHandlers = new Set<(payload: unknown) => void>();
function emitRenderProgress(
  jobId: string,
  trackId: TrackId,
  kind: "preview" | "master" | "album",
): void {
  const payload = { job_id: jobId, track_id: trackId, kind, fraction: 1.0 };
  for (const h of renderProgressHandlers) h(payload);
}

export async function mockOpen(
  opts?: { directory?: boolean; defaultPath?: string; multiple?: boolean; title?: string },
): Promise<string | string[] | null> {
  // Audit T-02: the album export DIRECTORY pick may resolve so Export Album
  // can actually run in the browser lane. Scenario-gated; file picks and
  // every non-opted scenario keep the conservative cancel.
  if (opts?.directory && activeScenario().albumDirectory === "path") {
    const chosen = "/preview/exports";
    console.info(`[preview-mock] open() returned ${chosen} (scenario album directory)`);
    return chosen;
  }
  // Smart Match: the no-reference scenario lets a reference pick resolve, so
  // the browser lane can drive Choose reference… through to a match.
  if (opts?.title === "Choose a reference song" && activeScenarioName() === "smart-match-none") {
    const chosen = "/preview/references/Warm Reference (browser preview).wav";
    console.info(`[preview-mock] open() returned ${chosen} (scenario reference pick)`);
    return chosen;
  }
  // Browser-preview can't access the OS filesystem. Returning null mimics
  // "user cancelled the dialog" so error paths render correctly.
  console.info("[preview-mock] open() returned null (cancelled)", opts);
  return null;
}

export async function mockSave(): Promise<string | null> {
  // The export-success / export-cancel scenarios differ ONLY here. Cancel is
  // the conservative default because a browser has no filesystem: a scenario
  // must opt in to the success path rather than get it by accident.
  if (activeScenario().saveDialog === "path") {
    const chosen = "/preview/exports/preview-master.wav";
    console.info(`[preview-mock] save() returned ${chosen} (scenario)`);
    return chosen;
  }
  console.info("[preview-mock] save() returned null (cancelled)");
  return null;
}

export function mockWebview(): {
  onDragDropEvent: (
    handler: (event: { payload: unknown }) => void,
  ) => Promise<UnlistenFn>;
} {
  return {
    onDragDropEvent: async (handler) => {
      // Browser preview can't receive OS file drops, so expose the handler
      // as a global: devtools (or agent tooling driving the preview) can
      // call __previewDropAudio(["C:/demo.wav"]) to exercise the full
      // import -> analyze -> waveform pipeline, including the analysis orb.
      const g = globalThis as { __previewDropAudio?: (paths: string[]) => void };
      const fire = (paths: string[]) => handler({ payload: { type: "drop", paths } });
      g.__previewDropAudio = fire;
      return () => {
        // StrictMode double-mounts: a stale unlisten must not wipe the
        // re-registered hook — only remove our own registration.
        if (g.__previewDropAudio === fire) delete g.__previewDropAudio;
      };
    },
  };
}

/// Auto gain staging (Beta) in the browser preview: plausible, deterministic
/// lines for each copy-table state. The desktop app resolves real gains.
function mockAutoGainStagingReadout(
  settings: MasteringSettings | undefined,
  album: boolean,
): AutoGainStagingReadout | null {
  const ags = settings?.advanced.auto_gain_staging;
  if (!settings || !ags?.enabled) return null;
  if (album) return { state: "album" };
  const target = settings.advanced.lufs_offset_db ?? -14;
  const settled = (
    drive: number,
    load: number,
    delivered: number,
    stopped = false,
  ): AutoGainStagingReadout => ({
    state: "settled",
    level_in_db: -2.4,
    limiter_drive_db: drive,
    limiter_load_db: load,
    stopped_at_clean_limit: stopped,
    stopped_by_peak_check: false,
    delivered_lufs: delivered,
    target_lufs: target,
  });
  if (target <= -12) return settled(0, 0, target);
  if (target <= -10) return settled(2.6, 1.8, target - 0.1);
  if (ags.priority === "reach_target") return settled(7.8, 8.6, target - 0.1);
  return settled(4.9, 6.0, target - 1.4, true);
}
