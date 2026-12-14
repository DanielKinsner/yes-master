import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { open, save, getCurrentWebview } from "../lib/tauri-runtime";
import { rememberView, rememberedView } from "../lib/view-by-track";
import { EXPORT_FORMATS, ensureExportExtension, exportEncoding, exportApiArgs, previewEncodingArgs, type ExportEncoding, type ExportFormat } from "../lib/export-formats";
import {
  ADAPTIVE_COMPRESSION_GATE_EVENT,
  api,
  onAnalysisProgress,
  onLandingStatus,
  onPlaybackDeviceLost,
  onPlaybackTick,
  onRenderProgress,
} from "../lib/api";
import {
  browserExportLocationStore,
  defaultExportPath,
  lastExportDirectory,
  rememberExportDirectory,
} from "../lib/export-location";
import {
  applyAdvancedWithProfileFlip,
  applyChainDispatchOverrides,
  applyDeliveryBitDepthSelection,
  applyDeliveryProfileSelection,
  applyDeliverySampleRateSelection,
  applyExplicitLoudnessTarget,
  applyLoudnessTargetSelection,
} from "../lib/settings-transitions";
import {
  appendToPast,
  applyRedo,
  applyUndo,
  shouldCoalesceCommit,
} from "../lib/history-stack";
import { resetToneSettings } from "../lib/tone-reset";
import {
  resetForStandardReturn as resetForStandardReturnSettings,
  resetToStandardManaged as resetToStandardManagedSettings,
} from "../lib/standard-managed";
import { standardAuditionSettings, standardExportSettings } from "../lib/standard-export";
import { recentSessionNotice } from "../lib/recent-session";
import {
  SEEK_STEP_LARGE_SEC,
  SEEK_STEP_SEC,
  isModalDialogOpen,
  isTextEntryTarget,
  isValueControlTarget,
  leaveEntryField,
} from "../lib/shortcuts";
import { buildExportReport } from "../lib/export-receipt";
import {
  autoGainStagingView,
  withAutoGainStaging,
  withLoudnessPriority,
  type AutoGainStagingView,
} from "../lib/auto-gain-staging";
import {
  presetSettingsKeepingSmartMatch,
  referenceLoudnessTargetFor,
  smartMatchView,
  withSmartMatchAmount,
  withSmartMatchEnabled,
  withSmartMatchReference,
  withoutSmartMatchReference,
  type SmartMatchView,
} from "../lib/smart-match";
import {
  browserReferenceStore,
  readRecentReferences,
  sameReference,
  withRecentReference,
  writeRecentReferences,
} from "../lib/recent-references";
import { userErrorMessage, type UserErrorContext } from "../lib/user-errors";
import {
  AUDIO_DIALOG_FILTER,
  SUPPORTED_FORMATS_COPY,
  supportedAudioExtensionFromName,
} from "../lib/supported-formats";
import type {
  AutoGainStagingReadout,
  AutoGainStagingStatus,
  LoudnessPriority,
  SmartMatchReadout,
  SmartMatchReference,
  SmartMatchReferenceMeasurement,
  SmartMatchRefusal,
  AdvancedSettings,
  AlbumArcKind,
  AnalysisResult,
  CompressionPlan,
  GuardrailReadout,
  ImportedTrack,
  LoopRegion,
  MasteringSettings,
  PlaybackDeviceLost,
  Preset,
  PresetKind,
  ProjectMode,
  ProjectState,
  QualityCheck,
  RenderJob,
  TrackId,
  UserPreset,
  ViewMode,
  WaveformPeaks,
} from "../bindings";
import { EQ_BAND_DEFAULTS, EQ_BAND_RANGES } from "../bindings";

// The autosave and Save-As paths must serialize the SAME project snapshot.
// These were two byte-identical literals edited in lockstep — a real
// autosave/save-as drift hazard once a field lands in only one of them.
function buildProjectState(args: {
  mode: ProjectMode;
  tracks: ImportedTrack[];
  settingsMap: ProjectState["track_settings"];
  albumIntent: ProjectState["album_intent"];
  albumArcKind: AlbumArcKind;
  albumIntensity: number;
  albumTitle: string;
  albumSampleRate: number | null;
  albumBitDepth: number | null;
  overrideAlbum: Iterable<TrackId>;
  selectedTrackId: TrackId | null;
  viewByTrackId: Record<TrackId, ViewMode>;
}): ProjectState {
  return {
    schema_version: 1,
    mode: args.mode,
    tracks: args.tracks,
    track_order: args.tracks.map((t) => t.id),
    track_settings: args.settingsMap,
    album_intent: args.albumIntent,
    album_arc_kind: args.albumArcKind,
    album_intensity: args.albumIntensity,
    album_title: args.albumTitle,
    album_sample_rate: args.albumSampleRate,
    album_bit_depth: args.albumBitDepth,
    track_override_album: Array.from(args.overrideAlbum),
    selected_track_id: args.selectedTrackId,
    view_by_track_id: args.viewByTrackId,
    last_saved_iso: new Date().toISOString(),
  };
}

/// Project basics B1 (owner-approved 2026-12-01): a canonical text of what a
/// save would write, so "unsaved" means the content differs from what was
/// last saved or opened (and Undo back to it reads as saved again). Left out:
/// the save time, the selected track and each track's remembered
/// Standard/Advanced view (looking around is not a change to the work), and
/// the order of the album-override set. Keys are sorted, so the same content
/// always gives the same text.
function projectContentKey(state: ProjectState): string {
  const content: Record<string, unknown> = { ...state };
  delete content.last_saved_iso;
  delete content.selected_track_id;
  delete content.view_by_track_id;
  content.track_override_album = [...(state.track_override_album ?? [])].sort();
  return stableStringify(content);
}

function stableStringify(value: unknown): string {
  if (value === null || typeof value !== "object") {
    return JSON.stringify(value) ?? "null";
  }
  if (Array.isArray(value)) return `[${value.map(stableStringify).join(",")}]`;
  const record = value as Record<string, unknown>;
  return `{${Object.keys(record)
    .filter((key) => record[key] !== undefined)
    .sort()
    .map((key) => `${JSON.stringify(key)}:${stableStringify(record[key])}`)
    .join(",")}}`;
}

/// Project basics B4: the project New project adopts, the same as the app's
/// state before anything is imported.
function emptyProjectState(): ProjectState {
  return buildProjectState({
    mode: "track",
    tracks: [],
    settingsMap: {},
    albumIntent: DEFAULT_SETTINGS,
    albumArcKind: "cinematic",
    albumIntensity: 1.0,
    albumTitle: "",
    albumSampleRate: null,
    albumBitDepth: null,
    overrideAlbum: [],
    selectedTrackId: null,
    viewByTrackId: {},
  });
}

/// Band id (as the UI names it) → the `eq_bands` key it edits.
const EQ_BAND_KEY = {
  sub: "sub_hz",
  low: "low_hz",
  "low-mid": "low_mid_hz",
  mid: "mid_hz",
  "high-mid": "high_mid_hz",
  high: "high_hz",
  sparkle: "sparkle_hz",
} as const;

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
  advanced: {
    lufs_offset_db: null,
    ceiling_dbtp: null,
    width: null,
    warmth: null,
    presence_air: null,
    compression_mode: "preset",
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
    // Explicit so a fresh track is honestly "on at 0.5" rather than a null that
    // displays as 50% but reads ambiguously (B4). Durable "off" = 0.0.
    adaptive_strength: 0.5,
  },
};

function suggestedMasterFilename(track: ImportedTrack): string {
  const withoutExtension = track.display_name.replace(/\.[^/.]+$/, "");
  const safeBase =
    withoutExtension.replace(/[^a-z0-9-_]+/gi, "_").replace(/^_+|_+$/g, "") ||
    "master";
  return `${safeBase}_mastered.wav`;
}

function projectDisplayName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

function extensionLabel(path: string): string {
  const name = path.split(/[\\/]/).filter(Boolean).pop() ?? path;
  const ext = name.includes(".") ? name.split(".").pop()?.trim() : "";
  return ext ? ext.toUpperCase() : "no extension";
}

function unsupportedDropMessage(paths: string[]): string {
  const rejected = Array.from(new Set(paths.map(extensionLabel))).join(", ");
  return `Unsupported file type${paths.length === 1 ? "" : "s"}: ${rejected}. Supported audio: ${SUPPORTED_FORMATS_COPY}.`;
}

function missingAnalysisTracks(
  targetTracks: ImportedTrack[],
  results: AnalysisResult[],
): ImportedTrack[] {
  const analyzedIds = new Set(results.map((result) => result.track_id));
  return targetTracks.filter((track) => !analyzedIds.has(track.id));
}

function analysisGapSummary(missingTracks: ImportedTrack[]): string {
  const count = missingTracks.length;
  const names = missingTracks
    .map((track) => track.display_name || projectDisplayName(track.path))
    .join(", ");
  return `${count} track${count === 1 ? "" : "s"} still ${
    count === 1 ? "needs" : "need"
  } analysis: ${names}`;
}

async function chooseAlbumExportFolder(): Promise<string | null> {
  const store = browserExportLocationStore();
  const selected = await open({
    directory: true,
    defaultPath: lastExportDirectory(store, "album") ?? undefined,
    multiple: false,
    title: "Choose album export folder",
  });
  const outputDir = Array.isArray(selected) ? selected[0] ?? null : selected;
  if (outputDir) rememberExportDirectory(store, "album", outputDir);
  return outputDir;
}

export type PlaybackKindUI = "source" | "master";

export interface ExportReceipt {
  trackId: TrackId;
  outputPath: string;
  checks: QualityCheck[];
  job: RenderJob;
  kind: "track";
  /// The path chosen in the save dialog when the engine saved under a
  /// different NAME: the chosen file already existed and never-overwrite
  /// diverted to a `__{n}` sibling (ship review S6.4, 2026-09-01). Absent
  /// when the render landed exactly where the user pointed.
  divertedFrom?: string;
  /// Beta-fix S4: the exact settings object submitted to the render, and the
  /// track and source analysis it was rendered from, captured at submission.
  /// Every receipt surface reads these, never the live controls, so changing
  /// the style, target or selected track afterwards cannot change what the
  /// receipt says about the finished file.
  settings: MasteringSettings;
  track: ImportedTrack;
  analysis: AnalysisResult;
}

export interface ProjectFeedback {
  tone: "ok" | "info" | "warn";
  message: string;
}

/// What adopting a project left unrecovered (beta-fix S2). `superseded` means
/// another replacement started before this one finished: its caller reports
/// nothing, because the project it would describe is no longer on screen.
interface ProjectRecovery {
  superseded: boolean;
  analysisRecoveryFailed: boolean;
  missingAnalysis: ImportedTrack[];
  waveformRecoveryFailures: number;
}

type RenderProgressKind = "preview" | "master" | "album";

export interface RenderProgressState {
  job_id: string;
  fraction: number;
  kind: RenderProgressKind;
  /** Repair R4: the file is written and only the report checks remain, so
   *  there is nothing left for Cancel to stop. Show the finishing state, no
   *  Cancel. */
  finishing?: boolean;
}

export interface RenderFeedback {
  kind: RenderProgressKind;
  message: string;
}

function isCancelledStatus(status: { status: string }): boolean {
  return status.status === "cancelled";
}

function cancelledRenderMessage(kind: RenderProgressKind): string {
  if (kind === "album") return "Album export cancelled. No files were written.";
  if (kind === "preview") return "Audit render cancelled. No file was written.";
  return "Export cancelled. No file was written.";
}

/// The set without `id`, or the same set when it was not there (no re-render).
function withoutTrack(set: ReadonlySet<TrackId>, id: TrackId): ReadonlySet<TrackId> {
  if (!set.has(id)) return set;
  const next = new Set(set);
  next.delete(id);
  return next;
}

export function shouldPushLiveChainForSettingsEdit({
  trackId,
  editingAlbumIntent,
  loadedTrackId,
  loadedKindByTrack,
  overrideAlbum,
}: {
  trackId: TrackId | null;
  editingAlbumIntent: boolean;
  loadedTrackId: TrackId | null;
  loadedKindByTrack: Record<TrackId, PlaybackKindUI>;
  overrideAlbum: Set<TrackId>;
}): boolean {
  if (editingAlbumIntent) {
    return Object.entries(loadedKindByTrack).some(
      ([id, kind]) => kind === "master" && !overrideAlbum.has(id as TrackId),
    );
  }
  if (!trackId) return false;
  const kindForTrack = loadedKindByTrack[trackId];
  if (kindForTrack === "source") return false;
  if (kindForTrack === "master") return true;
  return loadedTrackId === trackId;
}

/// Normalize a caught value to its display message. Errors expose `.message`
/// (no `"Error: "` prefix); anything else stringifies. Used by every catch
/// that calls `setError`, so thrown `Error`s and raw string rejections render
/// identically.
export function messageOf(err: unknown, context?: UserErrorContext): string {
  return userErrorMessage(err, context);
}

export function playbackErrorMessage(
  err: unknown,
  kind: PlaybackKindUI,
): string {
  const raw = String(err);
  if (
    kind === "master" &&
    /audio thread reply timeout|mastered preview did not become ready/i.test(raw)
  ) {
    return "Mastered preview is still preparing for this file. Wait a moment and try Mastered again, or export the master directly.";
  }
  return raw;
}

const MASTERED_REQUIRES_ANALYSIS_MESSAGE =
  "Analyze this track before using Mastered playback.";

const EOF_RESTART_EPSILON_SEC = 0.05;

function isPausedAtEffectiveEnd(
  positionSec: number,
  durationSec: number,
  isPlaying: boolean,
): boolean {
  if (!Number.isFinite(durationSec) || isPlaying) return false;
  if (durationSec <= EOF_RESTART_EPSILON_SEC) {
    return positionSec >= durationSec;
  }
  return positionSec >= durationSec - EOF_RESTART_EPSILON_SEC;
}

function sameNumbers(a: readonly number[], b: readonly number[]): boolean {
  return a === b || (a.length === b.length && a.every((value, i) => value === b[i]));
}

let analysisBatchSeq = 0;

function nextAnalysisBatchId(): string {
  analysisBatchSeq += 1;
  return `analysis-${Date.now()}-${analysisBatchSeq}`;
}

export function useTrackMaster() {
  const [tracks, setTracks] = useState<ImportedTrack[]>([]);
  const [selectedTrackId, setSelectedTrackId] = useState<TrackId | null>(null);
  // F6: per-track remembered view (Standard/Advanced). Only explicit user
  // choices are written here (see rememberTrackView); persisted in ProjectState.
  const [viewByTrackId, setViewByTrackId] = useState<Record<TrackId, ViewMode>>({});
  const [analysisMap, setAnalysisMap] = useState<Record<TrackId, AnalysisResult>>({});
  const [waveformMap, setWaveformMap] = useState<Record<TrackId, WaveformPeaks>>({});
  const [settingsMap, setSettingsMap] = useState<Record<TrackId, MasteringSettings>>({});
  const [staleSet, setStaleSet] = useState<Set<TrackId>>(new Set());
  // Which tracks are in an in-flight analysis batch (2026-08-19): the
  // "analyzing" flag is per TRACK. The selected track's pill / Insight card /
  // waveform slot follow ITS batch; another track's batch does not light
  // them over a finished result.
  const [analyzingTrackIds, setAnalyzingTrackIds] = useState<TrackId[]>([]);
  const [isLoadingWaveform, setIsLoadingWaveform] = useState(false);
  const [isRendering, setIsRendering] = useState(false);
  const [isExporting, setIsExporting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const reportedPlaybackFailure = useRef<string | null>(null);
  const [projectFeedback, setProjectFeedback] = useState<ProjectFeedback | null>(null);
  const [transport, setTransport] = useState({
    isPlaying: false,
    currentTimeSec: 0,
    playbackKind: "source" as PlaybackKindUI,
    loop: false,
    deviceLost: false,
    volumeMatch: false,
    exportLufsPreview: false,
    // Phase 12.2 live clipping meter — post-output-gain peak since the last
    // tick, in dBFS. -120 means "no signal" (silence sentinel from backend).
    // Stored here so the StaleBar's indicator can flash red on clipping
    // without DevTools or an export round-trip.
    peakDbfs: -120,
    // Per-channel post-output peak (dBFS) for the stereo MASTER OUT meter.
    // -120 = silence sentinel; mono sources mirror the same value on both.
    peakLeftDbfs: -120,
    peakRightDbfs: -120,
    // Phase 12.2 per-band compressor GR readouts. -120 = silence sentinel
    // ("no reduction in the window"). Driven by PlaybackTick → snapshot →
    // atomic-swap on the backend audio thread.
    compressionGr: { low: -120, mid: -120, high: -120 },
    // Phase 12.2 P3 — live BS.1770 momentary LUFS. -120 = silence sentinel.
    lufsMomentary: -120,
    // Phase 12.2 P3+ — live BS.1770-4 integrated LUFS over the current
    // playback session.  Resets when a new playback starts.
    lufsIntegrated: -120,
    // L4b — live FFT spectrum, log-binned dB values. Empty array
    // means no spectrum yet (idle / Original playback / pre-L4b
    // backend). The frontend EQ panel uses this to draw bars under
    // the response curve.
    spectrumDb: [] as number[],
  });
  const [lastExportReceipt, setLastExportReceipt] = useState<ExportReceipt | null>(null);
  const [mode, setMode] = useState<ProjectMode>("track");
  const [albumIntent, setAlbumIntent] = useState<MasteringSettings>(DEFAULT_SETTINGS);
  const [sessionLoaded, setSessionLoaded] = useState(false);
  // Beta-fix S1: false for the rest of the run when an unreadable autosave
  // could not be kept aside, so nothing ever writes over the only copy.
  const [autosaveEnabled, setAutosaveEnabled] = useState(true);
  const [hadPriorSession, setHadPriorSession] = useState<boolean | null>(null);
  const [overrideAlbum, setOverrideAlbum] = useState<Set<TrackId>>(new Set());
  // Phase B — Album Master mode controls. Stored on the hook because the
  // AlbumPlan is rebuilt at export time from current tracks + analyses +
  // arc + intensity + delivery choices.
  const [albumArcKind, setAlbumArcKind] = useState<AlbumArcKind>("cinematic");
  const [albumIntensity, setAlbumIntensityState] = useState<number>(1.0);
  const [albumTitle, setAlbumTitle] = useState<string>("");
  const setAlbumArc = useCallback((kind: AlbumArcKind) => setAlbumArcKind(kind), []);
  const setAlbumIntensity = useCallback((v: number) => {
    setAlbumIntensityState(Math.max(0, Math.min(2, v)));
  }, []);
  // Album delivery format. `null` = Auto (backend resolves: rate = highest
  // source rate, bit depth = first-track effective).
  const [albumSampleRate, setAlbumSampleRateState] = useState<number | null>(
    null,
  );
  const [albumBitDepth, setAlbumBitDepthState] = useState<number | null>(null);
  const setAlbumSampleRate = useCallback(
    (v: number | null) => setAlbumSampleRateState(v),
    [],
  );
  const setAlbumBitDepth = useCallback(
    (v: number | null) => setAlbumBitDepthState(v),
    [],
  );
  const [userPresets, setUserPresets] = useState<UserPreset[]>([]);
  const [savingPreset, setSavingPreset] = useState(false);
  const [isDragOver, setIsDragOver] = useState(false);
  const [loadedTrackId, setLoadedTrackId] = useState<TrackId | null>(null);
  // Auto gain staging (Beta, plan Slices 5 and 6). The live line for the
  // loaded Mastered song (edge-triggered from the backend) and the readout
  // command's line for the selected song; both come from the one backend
  // resolution the audio uses.
  const [autoGainStagingLive, setAutoGainStagingLive] =
    useState<AutoGainStagingStatus | null>(null);
  const [autoGainStagingReadout, setAutoGainStagingReadout] = useState<{
    trackId: TrackId;
    readout: AutoGainStagingReadout | null;
  } | null>(null);
  const [autoGainStagingMeasuring, setAutoGainStagingMeasuring] = useState(false);
  const [loadedKindByTrack, setLoadedKindByTrack] = useState<Record<TrackId, PlaybackKindUI>>({});
  // Songs just found bounced over and analysed again by the window-focus
  // check; one of them may be playing its old file right now (see
  // `refreshChangedSources`).
  const [changedSourceReload, setChangedSourceReload] = useState<TrackId[] | null>(null);
  const [playbackDeviceLost, setPlaybackDeviceLost] = useState<PlaybackDeviceLost | null>(null);
  const [regionByTrack, setRegionByTrack] = useState<Record<TrackId, LoopRegion | null>>({});
  const regionByTrackRef = useRef(regionByTrack);
  regionByTrackRef.current = regionByTrack;
  // Phase 12.1 render progress: backend emits "render:progress" with a 0-1
  // fraction during render_track_preview / render_track_master. Used to
  // render a real progress bar instead of an indeterminate "Rendering…".
  const [renderProgress, setRenderProgress] = useState<RenderProgressState | null>(null);
  const [renderFeedback, setRenderFeedback] = useState<RenderFeedback | null>(null);
  const [cancelRequestedJobId, setCancelRequestedJobId] = useState<string | null>(null);
  const clearIncompleteRenderProgress = useCallback(
    (kind: RenderProgressKind) => {
      setRenderProgress((prev) =>
        prev?.kind === kind && prev.fraction < 1.0 ? null : prev,
      );
    },
    [],
  );
  // Beta-fix S7: the progress bar and its Cancel belong to the render COMMAND,
  // not to the progress fraction. The engine reports 100% when its DSP loop
  // ends, but sample-rate conversion, verification, encoding and the write
  // still follow; the old 600 ms "clear at 100%" timer dropped the job id
  // during that tail, so Cancel sent nothing. Now the bar (showing
  // "Finishing…") and Cancel stay until the command settles, and are cleared
  // exactly then.
  // Beta-fix S2 / repair R3: the project identity (see `adoptProject`).
  const projectGeneration = useRef(0);
  // Repair R3: the project an action belongs to, captured at the START of the
  // action, before its first await. The returned check is true until a
  // project replacement; check it before dispatching native work and before
  // publishing a result. Reusable from any callback (the feature stack's
  // reference picker needs the same guard).
  const captureProject = useCallback(() => {
    const generation = projectGeneration.current;
    return () => projectGeneration.current === generation;
  }, []);
  const pendingRenderCommands = useRef(new Map<RenderProgressKind, number>());
  const beginRenderCommand = useCallback((kind: RenderProgressKind) => {
    const map = pendingRenderCommands.current;
    map.set(kind, (map.get(kind) ?? 0) + 1);
  }, []);
  const settleRenderCommand = useCallback((kind: RenderProgressKind) => {
    const map = pendingRenderCommands.current;
    const left = (map.get(kind) ?? 1) - 1;
    if (left > 0) {
      map.set(kind, left);
      return;
    }
    map.delete(kind);
    setRenderProgress((prev) => (prev?.kind === kind ? null : prev));
    setCancelRequestedJobId(null);
  }, []);
  // Repair R10: render jobs whose command has returned. The last progress
  // message and the command's reply are not ordered, so a progress event can
  // arrive after the reply; for these jobs it is ignored (it would otherwise
  // replace the "Finishing…" state, or create a fresh bar, and bring Cancel
  // back for a file already written). Job ids are unique per render, so a
  // later export still shows its own progress and Cancel.
  const returnedRenderJobs = useRef(new Set<string>());
  const noteRenderReturned = useCallback((jobId: string | null | undefined) => {
    if (jobId) returnedRenderJobs.current.add(jobId);
  }, []);
  // Repair R4: the render command returned with the file written; the bar
  // stays on "Finishing…" until the export call ends, without Cancel.
  const markRenderFinishing = useCallback((kind: RenderProgressKind) => {
    setRenderProgress((prev) =>
      prev?.kind === kind ? { ...prev, fraction: 1, finishing: true } : prev,
    );
    setCancelRequestedJobId(null);
  }, []);
  // Repair R4 (owner decision: one active export across Track and Album; an
  // album export is one job). The export is owned from the click until its
  // call ends: a second Track or Album export, a double click included,
  // returns before opening any dialog, and only the owning call clears the
  // busy state. A ref, because the click and a double click land before any
  // re-render.
  const exportOwner = useRef<number | null>(null);
  const exportOwnerSeq = useRef(0);
  const claimExport = useCallback((): number | null => {
    if (exportOwner.current !== null) return null;
    exportOwner.current = ++exportOwnerSeq.current;
    return exportOwner.current;
  }, []);
  const releaseExport = useCallback((token: number) => {
    if (exportOwner.current === token) exportOwner.current = null;
  }, []);
  // Requested preview landing or Volume Match is being measured in the
  // background. Edge-triggered from the backend, including while paused.
  const [exportFormat,setExportFormat] = useState<ExportFormat>("wav");
  const [mp3Bitrate,setMp3Bitrate] = useState(320);
  const [aacBitrate,setAacBitrate] = useState(256);
  const [vorbisQuality,setVorbisQuality] = useState(6);
  const previewEncoding = useMemo(() => exportEncoding(exportFormat, exportFormat === "mp3" ? mp3Bitrate : aacBitrate, vorbisQuality),
    [exportFormat,mp3Bitrate,aacBitrate,vorbisQuality]);
  const [landingPending, setLandingPending] = useState(false);
  // Real analysis progress from the backend's "analysis:progress" events
  // (actual phase boundaries). Queued tracks wait at zero until their first
  // event; no timer invents progress for work that has not started.
  const [realAnalysisProgress, setRealAnalysisProgress] = useState<{
    label: string;
    progress: number;
    trackId?: TrackId;
  } | null>(null);
  const isAnyAnalyzing = analyzingTrackIds.length > 0;
  // Per-track (2026-08-19): true only while the SELECTED track is in an
  // in-flight batch. Consumers (header pill, Insight card, waveform slot,
  // Standard) all speak about the selected track.
  const isAnalyzing =
    selectedTrackId !== null && analyzingTrackIds.includes(selectedTrackId);
  const analysisProgress = isAnalyzing
    ? (realAnalysisProgress && (!realAnalysisProgress.trackId || realAnalysisProgress.trackId === selectedTrackId)
      ? realAnalysisProgress : { label:"Waiting to analyze", progress:0 })
    : null;
  // Phase 7.4 undo/redo: snapshot-based history of the undoable state pieces.
  // Refs (not state) so commitToHistory mutations don't trigger re-renders by
  // themselves; we bump `historyVersion` separately when undo/redo state
  // changes so canUndo/canRedo derived values re-evaluate.
  type HistorySnapshot = {
    settingsMap: Record<string, MasteringSettings>;
    albumIntent: MasteringSettings;
    overrideAlbum: string[];
  };
  const historyPast = useRef<HistorySnapshot[]>([]);
  const historyFuture = useRef<HistorySnapshot[]>([]);
  // Coalesce window: consecutive commits within this many ms collapse into the
  // first snapshot, so a slider drag becomes ONE undo step rather than N.
  const lastCommitAt = useRef<number>(0);
  const [historyVersion, setHistoryVersion] = useState(0);
  const HISTORY_MAX = 100;
  const HISTORY_COALESCE_MS = 300;

  // Settings → backend bridge. Two transformations every payload needs
  // before it reaches the audio chain:
  //
  //   1. Inject `source_lufs_integrated` from the analysis result for
  //      this track. Currently unused by the VM math (which estimates
  //      from chain gain stages instead), but kept future-friendly for
  //      a real measure-and-target loop.
  //
  //   2. Override `volume_match` with the session-level transport state.
  //      VM is a UI A/B utility, not a per-track creative choice — the
  //      checkbox the user is looking at always wins. Without this
  //      override, VM "got lost" when the user clicked around: per-track
  //      `settings.volume_match` stayed on the value it had when last
  //      toggled FROM that specific track, so switching tracks made VM
  //      disagree with the checkbox until the user re-toggled. Once
  //      lost, it stayed lost. This forces consistency on every payload
  //      that goes to the backend.
  //
  // The volume_match read uses a ref, not transport.volumeMatch directly,
  // so setVolumeMatch can update the ref synchronously and have the
  // updateSettings call in the same tick already see the new value
  // (otherwise React's setState batching would have us reading the OLD
  // transport.volumeMatch and overriding the toggle BACK to its prior
  // state — exactly the bug this override was meant to prevent).
  //
  // Renaming preserved as `withSourceLufs` to keep diffs small; the
  // comment block above is the source of truth for what it actually does.
  // The SET of in-flight analysis batch ids (§6). Tracking a set rather than a
  // single "current" id means a batch finishing never drops a *different* batch's
  // analysis:progress events — the old single-ref design nulled the ref when the
  // most-recent batch finished first, silently dropping an earlier batch's progress.
  // batchId -> the track ids that batch covers.
  const inFlightAnalysisBatchesRef = useRef<Map<string, TrackId[]>>(new Map());
  const selectedTrackIdRef = useRef<TrackId | null>(null);
  selectedTrackIdRef.current = selectedTrackId;

  // F6 per-track view memory. A ref keeps the reader callback stable while
  // always seeing the latest map. `rememberTrackView` is the ONLY writer, and
  // the force-bounce path never calls it, so a bounce can't clobber a choice.
  const viewByTrackIdRef = useRef<Record<TrackId, ViewMode>>({});
  viewByTrackIdRef.current = viewByTrackId;
  const rememberTrackView = useCallback((trackId: TrackId | null, view: ViewMode) => {
    setViewByTrackId((prev) => rememberView(prev, trackId, view));
  }, []);
  const rememberedTrackView = useCallback(
    (trackId: TrackId | null): ViewMode | null => rememberedView(viewByTrackIdRef.current, trackId),
    [],
  );
  const volumeMatchRef = useRef(false);
  const exportLufsPreviewRef = useRef(false);
  // A/B swaps are async and can overlap under rapid clicking. Only the newest
  // switch owns user-facing failure state; the backend already cancels older
  // play epochs, so surfacing a late timeout/cancellation from one of them
  // would report an error even after the requested source is playing.
  const playbackKindRequestRef = useRef(0);
  // Internal "force WYSIWYG" flag, distinct from the user-facing Advanced
  // `Preview LUFS` toggle (`transport.exportLufsPreview`). Standard auditions
  // with the loudness landing + limiter applied without ever mutating that
  // visible toggle; `effectivePreviewLanding()` ORs the two for the live chain.
  const forceWysiwygRef = useRef(false);
  const [forceWysiwyg, setForceWysiwygState] = useState(false);
  const [previewPreparing, setPreviewPreparing] = useState(false);
  useEffect(() => {
    volumeMatchRef.current = transport.volumeMatch;
  }, [transport.volumeMatch]);
  useEffect(() => {
    exportLufsPreviewRef.current = transport.exportLufsPreview;
  }, [transport.exportLufsPreview]);
  // Single source of truth for "should live playback apply the export landing?".
  // ORs the user toggle with the forced flag, but yields to Volume Match (an
  // input-referenced A/B aid that is mutually exclusive with the landing — the
  // surrounding setters already keep one off when the other is on).
  const effectivePreviewLanding = useCallback(
    () => exportLufsPreviewRef.current || (forceWysiwygRef.current && !volumeMatchRef.current),
    [],
  );
  const publishAnalyzingTrackIds = useCallback(() => {
    const ids = new Set<TrackId>();
    for (const list of inFlightAnalysisBatchesRef.current.values()) {
      for (const id of list) ids.add(id);
    }
    setAnalyzingTrackIds(Array.from(ids));
  }, []);

  const beginAnalysis = useCallback(
    (trackIds: TrackId[]) => {
      const batchId = nextAnalysisBatchId();
      inFlightAnalysisBatchesRef.current.set(batchId, trackIds);
      for (const id of trackIds) latestAnalysisBatch.current.set(id,batchId);
      publishAnalyzingTrackIds();
      return batchId;
    },
    [publishAnalyzingTrackIds],
  );

  // A begun batch is ALWAYS finished — callers put this in `finally` with no
  // guard. (The session-restore path used to skip it when its effect had
  // been cancelled mid-flight; the batch then stayed in this map forever and
  // the UI said "analyzing" over a finished result — owner report 2026-08-19.)
  const finishAnalysis = useCallback(
    (batchId: string) => {
      inFlightAnalysisBatchesRef.current.delete(batchId);
      publishAnalyzingTrackIds();
    },
    [publishAnalyzingTrackIds],
  );

  const latestAnalysisBatch = useRef(new Map<TrackId,string>());
  const analysisReadySubscription = useRef<Promise<void>>(Promise.resolve());
  const tracksRef = useRef(tracks);
  tracksRef.current = tracks;
  const waveformQueue = useRef<Promise<unknown>>(Promise.resolve());
  const preparedWaveformBatch = useRef(new Map<TrackId,string>());

  // React-state glue around `applyChainDispatchOverrides` (Vitest-
  // tested). Pulls volumeMatchRef + analysisMap from the hook's
  // closure; the override rules themselves live in the pure helper.
  // Beta-fix S3: in Standard (the forced-WYSIWYG flag; Standard is Track-only)
  // audition carries the Standard recipe's loudness target, delivery profile
  // and ceiling: exactly what `exportStandardMaster` renders with. Before S3
  // audition sent the raw stored settings, so a profile picked in Advanced
  // (say Broadcast US, -24 LUFS / -2 dBTP) was auditioned in Standard while
  // Standard exported -14 LUFS / -1 dBTP. Stored settings are never rewritten;
  // Advanced and Album audition them as before. Read from the ref so a push
  // made inside setForceWysiwyg already sees the new view.
  const auditionSettingsFor = useCallback(
    (settings: MasteringSettings): MasteringSettings =>
      forceWysiwygRef.current && mode !== "album"
        ? standardAuditionSettings(settings)
        : settings,
    [mode],
  );

  // `fresh`: an analysis made a moment ago in this same call (a file found
  // bounced over), which this render's `analysisMap` does not hold yet.
  const withSourceLufs = useCallback(
    (id: TrackId | null, settings: MasteringSettings, fresh?: AnalysisResult): MasteringSettings =>
      applyChainDispatchOverrides(
        auditionSettingsFor(settings),
        id,
        id && fresh ? { ...analysisMap, [id]: fresh } : analysisMap,
        volumeMatchRef.current,
      ),
    [analysisMap, auditionSettingsFor],
  );

  // Live-edit updateChain dispatcher: rAF-gated, single-in-flight, latest-
  // wins. Slider drags and EQ tweaks can fire updateSettings dozens of
  // times per frame; without this gate every one of those mutations
  // would issue a Tauri IPC call and push another LiveCoeffUpdate at the
  // audio command thread. The backend handles latest-only correctly
  // (Fix A on the output thread, Fix C for LUFS workers), but reducing
  // raw IPC + serialization volume keeps the JS bridge and the React
  // commit phase responsive under heavy interaction.
  //
  // Behavior:
  //   - Caller passes the LATEST desired (settings, previewLufsLanding)
  //     for the live chain; we never replay older values.
  //   - At most one Tauri call is outstanding at a time; subsequent
  //     calls overwrite the pending slot and wait their turn.
  //   - The next pending dispatch waits for the next animation frame
  //     so multiple state mutations within one frame coalesce into a
  //     single IPC after the frame paints.
  //   - On Tauri error we clear the in-flight gate AND attempt to
  //     drain the pending slot, so a transient failure can't strand
  //     the user's latest setting.
  //   - `attempts` is incremented at the call-site (counted as
  //     "user-initiated edits"); `applied` increments here on each
  //     completed IPC. Gap = edits that were coalesced into a later
  //     send — a meaningful liveness signal, not a bug.
  const updateChainInFlight = useRef(false);
  const updateChainPending = useRef<{
    settings: MasteringSettings;
    preview: boolean;
    album: boolean;
    encoding: ExportEncoding;
  } | null>(null);
  const updateChainRafScheduled = useRef(false);
  const lastPlaybackTickRef = useRef<{
    trackId: TrackId | null;
    positionSec: number;
    isPlaying: boolean;
    receivedAtMs: number;
  }>({
    trackId: null,
    positionSec: 0,
    isPlaying: false,
    receivedAtMs: 0,
  });

  const sendUpdateChain = useCallback(
    (settings: MasteringSettings, preview: boolean) => {
      // Capture album-ness at edit time so a Track<->Album switch mid-audition is
      // reflected on the very next live edit (the backend otherwise reuses the
      // flag cached at the last playMaster). Coalescing keeps the latest pending,
      // so the surviving send carries the most-recent edit's mode.
      updateChainPending.current = {
        settings,
        preview,
        album: mode === "album",
        encoding: previewEncoding,
      };
      const drain = () => {
        const next = updateChainPending.current;
        if (!next) {
          updateChainInFlight.current = false;
          return;
        }
        updateChainPending.current = null;
        updateChainInFlight.current = true;
        // Repair R9 (sweep): a failure reports only into the project the
        // update was sent for.
        const stillCurrent = captureProject();
        api
          .updateChain(next.settings, next.preview, next.album, ...previewEncodingArgs(next.encoding))
          .then(() => {
            drain();
          })
          .catch((err) => {
            updateChainInFlight.current = false;
            if (stillCurrent()) setError(messageOf(err));
            // Drain anyway — a fresher setting may have arrived during
            // the failed call and should still try to land.
            if (updateChainPending.current) drain();
          });
      };
      if (updateChainInFlight.current || updateChainRafScheduled.current) return;
      updateChainRafScheduled.current = true;
      // Use rAF where available (browser/Tauri); fall back to a 16 ms
      // timer in node-test environments that lack requestAnimationFrame.
      const scheduleDrain = () => {
        updateChainRafScheduled.current = false;
        drain();
      };
      if (typeof requestAnimationFrame === "function") {
        requestAnimationFrame(scheduleDrain);
      } else {
        setTimeout(scheduleDrain, 16);
      }
    },
    [mode,previewEncoding,captureProject],
  );

  useEffect(() => {
    let unlistenTick: (() => void) | undefined;
    let unlistenDeviceLost: (() => void) | undefined;
    let unlistenProgress: (() => void) | undefined;
    let unlistenLanding: (() => void) | undefined;
    let unlistenGainStaging: (() => void) | undefined;
    let gainStagingListenerActive = true;
    let unlistenAnalysis: (() => void) | undefined;
    let unlistenReady: (() => void) | undefined;
    let analysisListenerActive = true;
    analysisReadySubscription.current = Promise.resolve(api.onAnalysisReady?.(evt => {
      const id=evt.result.track_id;
      if (!analysisListenerActive || !inFlightAnalysisBatchesRef.current.has(evt.batch_id) || latestAnalysisBatch.current.get(id)!==evt.batch_id) return;
      setAnalysisMap(prev => ({...prev,[id]:evt.result}));
      const remaining=inFlightAnalysisBatchesRef.current.get(evt.batch_id) ?? [];
      inFlightAnalysisBatchesRef.current.set(evt.batch_id,remaining.filter(t=>t!==id));
      publishAnalyzingTrackIds();
      waveformQueue.current = waveformQueue.current.catch(()=>{}).then(async () => {
        const track=tracksRef.current.find(t=>t.id===id);
        if (!track || latestAnalysisBatch.current.get(id)!==evt.batch_id) return;
        const wf=await api.prepareWaveform(id,track.path,1200);
        if (analysisListenerActive && tracksRef.current.some(t=>t.id===id) && latestAnalysisBatch.current.get(id)===evt.batch_id) {
          preparedWaveformBatch.current.set(id,evt.batch_id);
          setWaveformMap(prev=>({...prev,[id]:wf}));
        }
      }).catch(err => console.warn('Incremental waveform preparation failed',err));
    })).then(fn => { if (analysisListenerActive) unlistenReady=fn; else fn?.(); });
    let renderProgressClearTimer: ReturnType<typeof setTimeout> | undefined;
    onLandingStatus((pending, event) => {
      const selectedId = selectedTrackIdRef.current;
      if (event.track_id && selectedId && event.track_id !== selectedId) {
        return;
      }
      setLandingPending(pending);
    }).then((fn) => {
      unlistenLanding = fn;
    });
    void Promise.resolve(
      api.onAutoGainStagingStatus?.((status) => setAutoGainStagingLive(status)),
    ).then((fn) => {
      if (gainStagingListenerActive) unlistenGainStaging = fn;
      else fn?.();
    });
    onAnalysisProgress((evt) => {
      if (!inFlightAnalysisBatchesRef.current.has(evt.batch_id)) return;
      setRealAnalysisProgress({ label: evt.label, progress: evt.fraction, trackId:evt.track_id });
    }).then((fn) => {
      unlistenAnalysis = fn;
    });
    onPlaybackTick((tick) => {
      const selectedId = selectedTrackIdRef.current;
      if (tick.playback_error && selectedId && tick.track_id !== selectedId) {
        return;
      }
      setLoadedTrackId(tick.is_loaded ? tick.track_id : null);
      if (tick.is_loaded && selectedId && tick.track_id !== selectedId) {
        return;
      }
      const deviceLost = tick.device_lost ?? false;
      const playbackFailure = tick.playback_error;
      if (playbackFailure) {
        const key = JSON.stringify([tick.track_id, playbackFailure.generation, playbackFailure.message]);
        if (reportedPlaybackFailure.current !== key) {
          reportedPlaybackFailure.current = key;
          setError(playbackFailure.message);
        }
        setLandingPending(false);
      } else {
        reportedPlaybackFailure.current = null;
      }
      if (deviceLost) {
        setPlaybackDeviceLost({
          track_id: tick.track_id,
          position_sec: tick.position_sec,
        });
      } else if (tick.is_playing) {
        setPlaybackDeviceLost(null);
      }
      lastPlaybackTickRef.current = {
        trackId: tick.track_id,
        positionSec: tick.position_sec,
        isPlaying: tick.is_playing && !deviceLost && !playbackFailure,
        receivedAtMs: Date.now(),
      };
      setTransport((t) => {
        const isPlaying = tick.is_playing && !deviceLost && !playbackFailure;
        const peakLeftDbfs = tick.peak_left_dbfs ?? tick.peak_dbfs;
        const peakRightDbfs = tick.peak_right_dbfs ?? tick.peak_dbfs;
        const spectrumDb = tick.spectrum_db ?? t.spectrumDb;
        // While paused the backend repeats the same tick 20 times a second.
        // Returning the current state lets React skip re-rendering the whole
        // app for a tick that changes nothing (2026-09-22 review).
        if (
          t.currentTimeSec === tick.position_sec &&
          t.isPlaying === isPlaying &&
          t.deviceLost === deviceLost &&
          t.peakDbfs === tick.peak_dbfs &&
          t.peakLeftDbfs === peakLeftDbfs &&
          t.peakRightDbfs === peakRightDbfs &&
          t.compressionGr.low === tick.gr_low_db &&
          t.compressionGr.mid === tick.gr_mid_db &&
          t.compressionGr.high === tick.gr_high_db &&
          t.lufsMomentary === tick.lufs_momentary &&
          t.lufsIntegrated === tick.lufs_integrated &&
          sameNumbers(t.spectrumDb, spectrumDb)
        ) {
          return t;
        }
        return {
          ...t,
          currentTimeSec: tick.position_sec,
          isPlaying,
          deviceLost,
          peakDbfs: tick.peak_dbfs,
          peakLeftDbfs,
          peakRightDbfs,
          compressionGr: {
            low: tick.gr_low_db,
            mid: tick.gr_mid_db,
            high: tick.gr_high_db,
          },
          lufsMomentary: tick.lufs_momentary,
          lufsIntegrated: tick.lufs_integrated,
          spectrumDb,
        };
      });
    }).then((fn) => {
      unlistenTick = fn;
    });
    onPlaybackDeviceLost((event) => {
      const selectedId = selectedTrackIdRef.current;
      if (event.track_id && selectedId && event.track_id !== selectedId) {
        return;
      }
      setPlaybackDeviceLost(event);
      setLandingPending(false);
      lastPlaybackTickRef.current = {
        trackId: event.track_id,
        positionSec: event.position_sec,
        isPlaying: false,
        receivedAtMs: Date.now(),
      };
      setTransport((t) => ({
        ...t,
        currentTimeSec: event.position_sec,
        isPlaying: false,
        deviceLost: true,
        peakDbfs: -120,
        peakLeftDbfs: -120,
        peakRightDbfs: -120,
        compressionGr: { low: -120, mid: -120, high: -120 },
        lufsMomentary: -120,
        lufsIntegrated: -120,
        spectrumDb: [],
      }));
    }).then((fn) => {
      unlistenDeviceLost = fn;
    });
    onRenderProgress((evt) => {
      // Repair R10: a late event for a render whose command already
      // returned changes nothing.
      if (returnedRenderJobs.current.has(evt.job_id)) return;
      // Any fresh progress supersedes a still-pending "clear the bar" timer
      // from a prior completion. Without cancelling on EVERY event, render A
      // reaching 1.0 schedules a 600ms clear that can fire mid render B (which
      // started <600ms later) and wipe B's bar. The effect cleanup cancels a
      // still-pending clear on unmount.
      if (renderProgressClearTimer) {
        clearTimeout(renderProgressClearTimer);
        renderProgressClearTimer = undefined;
      }
      setCancelRequestedJobId((prev) => (prev === evt.job_id ? prev : null));
      setRenderProgress({ job_id: evt.job_id, fraction: evt.fraction, kind: evt.kind });
      // Clear the bar shortly after reaching 1.0 so it doesn't linger, but
      // never while its render command is still pending (beta-fix S7): the
      // command's own settle clears it then.
      if (evt.fraction >= 1.0) {
        renderProgressClearTimer = setTimeout(() => {
          if ((pendingRenderCommands.current.get(evt.kind) ?? 0) > 0) return;
          setRenderProgress(null);
          setCancelRequestedJobId(null);
        }, 600);
      }
    }).then((fn) => {
      unlistenProgress = fn;
    });
    return () => {
      unlistenTick?.();
      unlistenDeviceLost?.();
      unlistenProgress?.();
      unlistenLanding?.();
      gainStagingListenerActive = false;
      unlistenGainStaging?.();
      unlistenAnalysis?.();
      analysisListenerActive=false;
      unlistenReady?.();
      if (renderProgressClearTimer) clearTimeout(renderProgressClearTimer);
    };
  }, []);

  useEffect(() => {
    if (!isAnyAnalyzing) {
      // A finished (or failed) analysis must not leak its last real event
      // into the next run's first frames.
      setRealAnalysisProgress(null);
      return;
    }
  }, [isAnyAnalyzing]);

  // Phase 7.3: load user presets on mount; subsequent saves/deletes refresh
  // the list directly so we don't need to re-fetch.
  useEffect(() => {
    let cancelled = false;
    api
      .listUserPresets()
      .then((presets) => {
        if (!cancelled) setUserPresets(presets);
      })
      .catch((err) => {
        console.warn("Failed to load user presets", err);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  // (Phase A4 hotfix-2 removed an analysis-arrival re-push effect here.
  // Live chain updates inject source LUFS through `withSourceLufs`; if analysis
  // arrives later, the normal settings/update path rebuilds the chain.)

  // Beta-fix S2: the ONE routine that replaces the whole project. Open Project
  // and the startup restore both go through it. It stops native playback,
  // empties undo/redo (opening a project is not undoable), drops everything
  // derived from the old project (analysis, waveforms, stale flags, loop
  // regions, receipts, readouts, pending live-chain and preview work, the
  // backend's per-track profiles), then adopts `state` and re-analyses it.
  //
  // `projectGeneration` is what keeps the old project out of the new one:
  // every writer that can outlive a replacement (import, analysis, waveforms,
  // exports, preview renders, playback starts) captures it before awaiting
  // and drops its result if a replacement happened meanwhile. Before S2 an
  // opened project kept the previous project's Undo history, kept playing
  // its audio, and a repeated track id kept its old analysis when the new
  // re-analysis failed.
  // (`projectGeneration` and `captureProject` are declared earlier, with
  // the render bookkeeping, so every callback can use them.)
  // Repair R3: open requests are numbered in the order the user made them.
  // Open Project takes a number once the user has chosen a file (a dismissed
  // dialog takes none), and the startup restore takes one when it starts.
  // Repair R8: a finished read is compared with the request that was last
  // ADOPTED, not the one last MADE. A read is dropped only when a newer
  // request has actually replaced the project, so a request that never
  // adopts (a failed read, an unsupported schema) supersedes nothing: the
  // project shown stays, and an earlier pending read (or the startup
  // restore) still loads. Before R8 a failed Open B made a pending restore or
  // Open A count as superseded, leaving an empty project that autosave then
  // wrote over a healthy session.
  const projectRequest = useRef(0);
  const adoptedRequest = useRef(0);
  const isSupersededRequest = useCallback(
    (request: number) => adoptedRequest.current > request,
    [],
  );
  // Ctrl+S (owner request, 2026-12-01): the project file the current project
  // was opened from or last saved to, so Save can write over it without
  // asking. It changes with the project: adoption sets it (Open Project passes
  // the file it read; the startup restore passes none), and a save sets it
  // only while the project it saved is still the one open. Kept for this run
  // only, not persisted, so the project file and session are unchanged.
  const currentProjectFile = useRef<string | null>(null);
  // Project basics B1/B3: the same file as render state (for the window title
  // and the unsaved check), and the content key of what was last saved or
  // opened. Both change together, once the content they describe is in place
  // (adoption's step 4, or a save that finished in its own project).
  const [projectFile, setProjectFile] = useState<string | null>(null);
  const [savedContentKey, setSavedContentKey] = useState<string | null>(null);
  const currentContentKey = useMemo(
    () =>
      projectContentKey(
        buildProjectState({
          mode,
          tracks,
          settingsMap,
          albumIntent,
          albumArcKind,
          albumIntensity,
          albumTitle,
          albumSampleRate,
          albumBitDepth,
          overrideAlbum,
          selectedTrackId: null,
          viewByTrackId: {},
        }),
      ),
    [
      mode,
      tracks,
      settingsMap,
      albumIntent,
      albumArcKind,
      albumIntensity,
      albumTitle,
      albumSampleRate,
      albumBitDepth,
      overrideAlbum,
    ],
  );
  // A project with no file is unsaved once it has tracks; the empty app never
  // is. A project with a file is unsaved when its content differs from what
  // was last saved or opened.
  const isUnsaved =
    projectFile === null ? tracks.length > 0 : currentContentKey !== savedContentKey;
  const adoptProject = useCallback(
    async (
      state: ProjectState,
      isCurrent: () => boolean = () => true,
      file: string | null = null,
    ): Promise<ProjectRecovery> => {
      const generation = ++projectGeneration.current;
      currentProjectFile.current = file;
      const stillCurrent = () =>
        projectGeneration.current === generation && isCurrent();
      const recovery: ProjectRecovery = {
        superseded: false,
        analysisRecoveryFailed: false,
        missingAnalysis: [],
        waveformRecoveryFailures: 0,
      };
      const previousTracks = tracksRef.current;

      // 1. Transport: the old project's audio stops and its loop disarms.
      playbackKindRequestRef.current += 1;
      reportedPlaybackFailure.current = null;
      updateChainPending.current = null;
      api.stopPlayback().catch(() => {
        /* swallow — best-effort */
      });
      api.setLoopRegion(null).catch(() => {
        /* swallow — best-effort */
      });
      setLoadedTrackId(null);
      setLoadedKindByTrack({});
      setLandingPending(false);
      lastPlaybackTickRef.current = {
        trackId: null,
        positionSec: 0,
        isPlaying: false,
        receivedAtMs: Date.now(),
      };
      setTransport((t) => ({
        ...t,
        isPlaying: false,
        currentTimeSec: 0,
        loop: false,
        peakDbfs: -120,
        peakLeftDbfs: -120,
        peakRightDbfs: -120,
        compressionGr: { low: -120, mid: -120, high: -120 },
        lufsMomentary: -120,
        lufsIntegrated: -120,
        spectrumDb: [],
      }));

      // 2. Undo/redo, including the coalescing window.
      historyPast.current = [];
      historyFuture.current = [];
      lastCommitAt.current = 0;
      setHistoryVersion((v) => v + 1);

      // 3. Everything derived from the old project.
      latestAnalysisBatch.current.clear();
      preparedWaveformBatch.current.clear();
      inFlightAnalysisBatchesRef.current.clear();
      publishAnalyzingTrackIds();
      setRealAnalysisProgress(null);
      setAnalysisMap({});
      setWaveformMap({});
      setStaleSet(new Set());
      setRegionByTrack({});
      setLastExportReceipt(null);
      setAlbumExportReport(null);
      setRenderFeedback(null);
      setResolvedReadout(null);
      setLastAutoWidth(null);
      setCompressionPlan(null);
      setAlbumPlanPreview(null);
      setError(null);
      // Smart Match and auto gain staging keep their per-song state by song
      // ID alone, and two saved copies of one project share their IDs: none
      // of it belongs to the project being adopted. A reference pick still
      // being measured is dropped by its own project check (see
      // `chooseSmartMatchReference`); here its "measuring" mark, a refusal
      // line and the last readouts go with the old project.
      smartMatchPickBySong.current.clear();
      setSmartMatchMeasuring(new Set());
      setSmartMatchRefusal(null);
      setLastSmartMatchReadout(null);
      setAutoGainStagingReadout(null);
      // The backend's per-track source profiles: a repeated track id must not
      // inherit the old one. Synchronous commands, awaited so they land before
      // the new project's analysis can store fresh profiles.
      await Promise.allSettled(
        previousTracks.map((t) =>
          Promise.resolve().then(() => api.evictSourceProfile(t.id)),
        ),
      );
      if (!stillCurrent()) return { ...recovery, superseded: true };

      // 4. Adopt the new project.
      const nextTracks = state.tracks ?? [];
      const nextAlbumIntent: MasteringSettings = state.album_intent ?? DEFAULT_SETTINGS;
      // Project basics B1: the values put on screen are also what counts as
      // "saved", so a project reads as saved right after it is opened.
      const adopted: Parameters<typeof buildProjectState>[0] = {
        mode: state.mode ?? "track",
        tracks: nextTracks,
        settingsMap: state.track_settings ?? {},
        albumIntent: nextAlbumIntent,
        albumArcKind: state.album_arc_kind ?? "cinematic",
        albumIntensity: Math.max(0, Math.min(2, state.album_intensity ?? 1.0)),
        albumTitle: state.album_title ?? "",
        albumSampleRate: state.album_sample_rate ?? null,
        albumBitDepth: state.album_bit_depth ?? null,
        overrideAlbum: new Set(state.track_override_album ?? []),
        selectedTrackId: null,
        viewByTrackId: {},
      };
      tracksRef.current = nextTracks;
      setTracks(nextTracks);
      setSettingsMap(adopted.settingsMap);
      setMode(adopted.mode);
      setAlbumIntent(nextAlbumIntent);
      setAlbumArcKind(adopted.albumArcKind);
      setAlbumIntensityState(adopted.albumIntensity);
      setAlbumTitle(adopted.albumTitle);
      setAlbumSampleRateState(adopted.albumSampleRate);
      setAlbumBitDepthState(adopted.albumBitDepth);
      setOverrideAlbum(adopted.overrideAlbum as Set<TrackId>);
      setViewByTrackId(state.view_by_track_id ?? {});
      setProjectFile(file);
      setSavedContentKey(projectContentKey(buildProjectState(adopted)));
      // F5 (owner smoke): land on the saved selection; fall back to the first
      // track when it is absent (older file) or stale (track since removed).
      const selected =
        nextTracks.find((t) => t.id === state.selected_track_id) ??
        nextTracks[0] ??
        null;
      setSelectedTrackId(selected?.id ?? null);
      selectedTrackIdRef.current = selected?.id ?? null;
      if (selected) {
        // Prewarm so the first Mastered click does not pay a cold decode.
        api.prewarmDecode(selected.path).catch(() => {
          /* opportunistic; cold decode path still works */
        });
      }
      if (nextTracks.length === 0) return recovery;

      // 5. Best-effort re-analyse and re-waveform, so the user lands in a
      // working state without pressing Analyze.
      await analysisReadySubscription.current;
      if (!stillCurrent()) return { ...recovery, superseded: true };
      const batchId = beginAnalysis(nextTracks.map((t) => t.id));
      try {
        const results = await api.analyzeTracks(
          nextTracks.map((t) => ({ id: t.id, path: t.path })),
          batchId,
        );
        if (stillCurrent()) {
          setAnalysisMap((prev) => {
            const next = { ...prev };
            for (const r of results) {
              if (latestAnalysisBatch.current.get(r.track_id) === batchId) next[r.track_id] = r;
            }
            return next;
          });
          recovery.missingAnalysis = missingAnalysisTracks(nextTracks, results);
        }
      } catch (err) {
        recovery.analysisRecoveryFailed = true;
        console.warn("Re-analyze after opening a project failed", err);
      } finally {
        // Unconditional: a begun batch is always finished, or isAnalyzing
        // sticks for the life of the session.
        finishAnalysis(batchId);
      }
      await waveformQueue.current;
      for (const t of nextTracks) {
        if (!stillCurrent()) return { ...recovery, superseded: true };
        if (preparedWaveformBatch.current.get(t.id) === latestAnalysisBatch.current.get(t.id)) continue;
        try {
          const wf = await api.prepareWaveform(t.id, t.path, 1200);
          if (stillCurrent()) setWaveformMap((prev) => ({ ...prev, [t.id]: wf }));
        } catch (err) {
          recovery.waveformRecoveryFailures += 1;
          console.warn(`Waveform re-decode failed for ${t.display_name}`, err);
        }
      }
      return stillCurrent() ? recovery : { ...recovery, superseded: true };
    },
    [beginAnalysis, finishAnalysis, publishAnalyzingTrackIds],
  );

  // Phase 7.2: load the autosaved session on mount, then enable autosave.
  useEffect(() => {
    let cancelled = false;
    const request = ++projectRequest.current;
    api
      .loadRecentSession()
      .then(async (loaded) => {
        // Beta-fix S1: an autosave that could not be reopened was moved aside
        // natively before this call returned. Say so once, and keep autosave
        // off when no copy could be made. Applied even when this effect run
        // was cancelled: under StrictMode the second run finds the file
        // already moved and reports "none", so this run is the only one that
        // knows.
        if (!loaded.autosave_enabled) setAutosaveEnabled(false);
        const notice = recentSessionNotice(loaded);
        if (notice) setProjectFeedback({ tone: "warn", message: notice });
        const session = loaded.status === "restored" ? loaded.state : null;
        // Repair R3/R8: a project the user opened meanwhile (and that was
        // actually adopted) wins; a failed Open does not.
        const superseded = isSupersededRequest(request);
        if (cancelled || superseded || !session || session.schema_version !== 1) {
          setHadPriorSession(false);
          setSessionLoaded(true);
          return;
        }
        setHadPriorSession((session.tracks ?? []).length > 0);
        adoptedRequest.current = request;
        await adoptProject(session, () => !cancelled);
        setSessionLoaded(true);
      })
      .catch((err) => {
        console.warn("Session load failed", err);
        setHadPriorSession(false);
        setSessionLoaded(true);
      });
    return () => {
      cancelled = true;
    };
  }, [adoptProject, isSupersededRequest]);

  // One snapshot builder shared by both autosave paths — the debounced save
  // below and the explicit analysis-complete save (Q29) — so they can never
  // serialize divergent state.
  const snapshotProjectState = useCallback(
    () =>
      buildProjectState({
        mode,
        tracks,
        settingsMap,
        albumIntent,
        albumArcKind,
        albumIntensity,
        albumTitle,
        albumSampleRate,
        albumBitDepth,
        overrideAlbum,
        selectedTrackId,
        viewByTrackId,
      }),
    [
      mode,
      tracks,
      settingsMap,
      albumIntent,
      albumArcKind,
      albumIntensity,
      albumTitle,
      albumSampleRate,
      albumBitDepth,
      overrideAlbum,
      selectedTrackId,
      viewByTrackId,
    ],
  );

  // Phase 7.2: debounced autosave on relevant state changes.
  useEffect(() => {
    if (!sessionLoaded || !autosaveEnabled) return;
    const handle = setTimeout(() => {
      api.autosaveSession(snapshotProjectState()).catch((err) => {
        console.warn("Autosave failed", err);
      });
    }, 1500);
    return () => clearTimeout(handle);
  }, [sessionLoaded, autosaveEnabled, snapshotProjectState]);

  // Q29: fire an explicit autosave the instant analysis completes, so the
  // window the owner measured (analysis latency + the 1.5 s debounce) where
  // fresh work is not yet on disk collapses to zero. Fires only on the
  // analyzing true->false edge with tracks present, and is idempotent with
  // the debounced save.
  const wasAnalyzingRef = useRef(false);
  useEffect(() => {
    // App-wide edge (any batch), not the selected track's — a save must
    // follow every completed analysis, whichever track it was for.
    const justFinished = wasAnalyzingRef.current && !isAnyAnalyzing;
    wasAnalyzingRef.current = isAnyAnalyzing;
    if (!sessionLoaded || !autosaveEnabled || !justFinished || tracks.length === 0) return;
    api.autosaveSession(snapshotProjectState()).catch((err) => {
      console.warn("Analysis-complete autosave failed", err);
    });
  }, [isAnyAnalyzing, sessionLoaded, autosaveEnabled, tracks.length, snapshotProjectState]);

  const selectedTrack = useMemo(
    () => tracks.find((t) => t.id === selectedTrackId),
    [tracks, selectedTrackId],
  );
  const selectedAnalysis = selectedTrackId ? analysisMap[selectedTrackId] : undefined;
  const selectedWaveform = selectedTrackId ? waveformMap[selectedTrackId] : undefined;
  const selectedIsOverriding = selectedTrackId
    ? overrideAlbum.has(selectedTrackId)
    : false;
  const followingAlbumIntent = mode === "album" && !selectedIsOverriding && !!selectedTrackId;
  const selectedSettings: MasteringSettings = followingAlbumIntent
    ? albumIntent
    : (selectedTrackId ? settingsMap[selectedTrackId] : undefined) ?? DEFAULT_SETTINGS;
  const previewStale = selectedTrackId ? staleSet.has(selectedTrackId) : false;
  const selectedRegion: LoopRegion | null = selectedTrackId
    ? regionByTrack[selectedTrackId] ?? null
    : null;

  // Read-only per-axis adaptive-trim summary for the "what was trimmed" UI.
  // B2: computed in Rust (single source of truth), which resolves the profile
  // from its store by track id — the SAME profile the chain applies — so the FE
  // sends raw settings + the track id, not a pre-injected profile. Album mode is
  // non-adaptive. Recomputes on settings/analysis/mode change with a latest-wins
  // guard; depends on selectedAnalysis so a late-arriving analysis refetches.
  // Optional-chained so it is inert wherever the command isn't available (tests).
  const [resolvedReadout, setResolvedReadout] = useState<{
    value: GuardrailReadout; settings: MasteringSettings;
    analysis: typeof selectedAnalysis; surface: string;
  } | null>(null);
  const [compressionPlan, setCompressionPlan] = useState<CompressionPlan | null>(null);
  const [adaptiveCompressionGate, setAdaptiveCompressionGate] = useState(false);
  const guardrailReadoutReq = useRef(0);
  const widthSurface = `${selectedTrackId}:${mode}:${adaptiveCompressionGate}`;
  // Reject stale values during render, including the render before an effect
  // can clear them. The request's source/settings/analysis identity is retained
  // with its response; a pending or unavailable response is never "resolved".
  const guardrailReadout = resolvedReadout?.surface === widthSurface &&
    resolvedReadout.settings === selectedSettings && resolvedReadout.analysis === selectedAnalysis
    ? resolvedReadout.value : null;
  const [lastAutoWidth, setLastAutoWidth] = useState<{
    trackId: TrackId; surface: string; settings: MasteringSettings; value: number;
  } | null>(null);
  // Keep the same track's last position through mode changes as well as edits.
  // It is presentation-only and explicitly pending; never use it for processing
  // or carry it to a different track. The backend remains the value authority.
  const autoWidthReadout = lastAutoWidth && lastAutoWidth.trackId === selectedTrackId ? {
    value: lastAutoWidth.value,
    updating: lastAutoWidth.surface !== widthSurface || lastAutoWidth.settings !== selectedSettings || guardrailReadout === null,
  } : null;
  const compressionPlanSurface = useRef<string | null>(null);
  // Smart Match (plan Slice 7). The last readout section per track keeps the
  // row's numbers on screen while a fresh readout is on its way; it is
  // presentation only and marked pending. A pick in flight and a refusal are
  // per track and transient.
  const [lastSmartMatchReadout, setLastSmartMatchReadout] = useState<{
    trackId: TrackId; value: SmartMatchReadout | null;
  } | null>(null);
  // The songs with a pick being measured (V8: a pick on one song never
  // cancels a pick on another, so more than one can be in flight).
  const [smartMatchMeasuring, setSmartMatchMeasuring] = useState<ReadonlySet<TrackId>>(
    () => new Set(),
  );
  const [smartMatchRefusal, setSmartMatchRefusal] = useState<{
    trackId: TrackId; reason: SmartMatchRefusal;
  } | null>(null);
  // Rule 12, per song: the newest pick for each song, by a sequence number.
  // A newer pick or a removal on the same song supersedes an older pick.
  const smartMatchPickSeq = useRef(0);
  const smartMatchPickBySong = useRef(new Map<TrackId, number>());

  useEffect(() => {
    let cancelled = false;
    Promise.resolve(api.adaptiveCompressionEnabled?.())
      .then((enabled) => {
        if (!cancelled) {
          setAdaptiveCompressionGate(typeof enabled === "boolean" ? enabled : false);
        }
      })
      .catch(() => {
        if (!cancelled) {
          setAdaptiveCompressionGate(false);
        }
      });

    if (typeof window === "undefined") {
      return () => {
        cancelled = true;
      };
    }

    const onAdaptiveCompressionGate = (event: Event) => {
      const enabled = (event as CustomEvent<boolean>).detail;
      if (typeof enabled === "boolean") {
        setAdaptiveCompressionGate(enabled);
      }
    };
    window.addEventListener(ADAPTIVE_COMPRESSION_GATE_EVENT, onAdaptiveCompressionGate);
    return () => {
      cancelled = true;
      window.removeEventListener(
        ADAPTIVE_COMPRESSION_GATE_EVENT,
        onAdaptiveCompressionGate,
      );
    };
  }, []);

  useEffect(() => {
    const reqId = ++guardrailReadoutReq.current;
    if (!selectedTrackId) {
      setResolvedReadout(null);
      setLastAutoWidth(null);
      setCompressionPlan(null);
      compressionPlanSurface.current = null;
      return;
    }
    setResolvedReadout(null);
    void selectedAnalysis; // dep: refetch when analysis lands so the store is ready
    const album = mode === "album";
    const surface = `${selectedTrackId}:${album}:${adaptiveCompressionGate}`;
    if (compressionPlanSurface.current !== surface) {
      setCompressionPlan(null);
    }
    Promise.resolve(
      api.guardrailReadout?.(selectedSettings, selectedTrackId, album),
    )
      .then((r) => {
        if (guardrailReadoutReq.current === reqId) {
          setResolvedReadout(r ? {
            value: r, settings: selectedSettings, analysis: selectedAnalysis, surface: widthSurface,
          } : null);
          setLastSmartMatchReadout({ trackId: selectedTrackId, value: r?.smart_match ?? null });
          setLastAutoWidth(r && typeof r.effective_auto_width === "number" && Number.isFinite(r.effective_auto_width)
            ? { trackId: selectedTrackId, surface: widthSurface, settings: selectedSettings, value: r.effective_auto_width }
            : null);
        }
      })
      .catch(() => {
        if (guardrailReadoutReq.current === reqId) {
          setResolvedReadout(null);
          setLastAutoWidth(null);
        }
      });
    Promise.resolve(
      api.resolveCompressionPlan?.(selectedSettings, selectedTrackId, album),
    )
      .then((plan) => {
        if (guardrailReadoutReq.current === reqId) {
          compressionPlanSurface.current = surface;
          setCompressionPlan(plan ?? null);
        }
      })
      .catch(() => {
        if (guardrailReadoutReq.current === reqId) {
          compressionPlanSurface.current = surface;
          setCompressionPlan(null);
        }
      });
    return () => { guardrailReadoutReq.current += 1; };
  }, [
    selectedTrackId,
    selectedSettings,
    selectedAnalysis,
    mode,
    adaptiveCompressionGate,
    widthSurface,
  ]);

  const estimatedPlaybackPositionSec = useCallback(() => {
    const tick = lastPlaybackTickRef.current;
    let positionSec = tick.positionSec;
    if (tick.isPlaying && tick.trackId === selectedTrackId) {
      positionSec += Math.max(0, Date.now() - tick.receivedAtMs) / 1000;
    }
    const duration = selectedTrack?.duration_seconds;
    if (Number.isFinite(duration)) {
      positionSec = Math.min(positionSec, duration as number);
    }
    return Math.max(0, positionSec);
  }, [selectedTrack?.duration_seconds, selectedTrackId]);

  const markStale = useCallback((id: TrackId) => {
    setStaleSet((prev) => {
      const next = new Set(prev);
      next.add(id);
      return next;
    });
  }, []);

  const markFresh = useCallback((id: TrackId) => {
    setStaleSet((prev) => {
      const next = new Set(prev);
      next.delete(id);
      return next;
    });
  }, []);

  // Phase 7.4 — snapshot the undoable state pieces and push onto the past
  // stack. Called BEFORE each mutation so the popped state on undo is the
  // pre-mutation state. Coalesces consecutive commits within
  // HISTORY_COALESCE_MS into a single snapshot (the FIRST one in the burst)
  // so a slider drag is one undo step, not N. New commits always clear the
  // redo stack (standard undo/redo semantics).
  const commitToHistory = useCallback(() => {
    const now = Date.now();
    if (shouldCoalesceCommit(lastCommitAt.current, now, HISTORY_COALESCE_MS)) {
      // Inside a drag burst — extend the window but don't add a new snapshot.
      lastCommitAt.current = now;
      return;
    }
    lastCommitAt.current = now;
    const snapshot: HistorySnapshot = {
      settingsMap: { ...settingsMap },
      albumIntent: { ...albumIntent },
      overrideAlbum: Array.from(overrideAlbum),
    };
    historyPast.current = appendToPast(
      historyPast.current,
      snapshot,
      HISTORY_MAX,
    );
    historyFuture.current = [];
    setHistoryVersion((v) => v + 1);
  }, [settingsMap, albumIntent, overrideAlbum]);

  // Restore a snapshot. Helper used by both undo and redo.
  const restoreSnapshot = useCallback(
    (snapshot: HistorySnapshot) => {
      const restoredOverride = new Set(snapshot.overrideAlbum as TrackId[]);
      setSettingsMap(snapshot.settingsMap);
      setAlbumIntent(snapshot.albumIntent);
      setOverrideAlbum(restoredOverride);
      // After restoring state, push the restored settings to the live audio
      // chain if the affected track is currently playing as Mastered. Without
      // this, undo would change the UI state but the audible output would lag
      // until the user toggled Original/Master or made another adjustment.
      const id = selectedTrackId;
      const followingAlbum =
        !!id && mode === "album" && !snapshot.overrideAlbum.includes(id as string);
      if (
        shouldPushLiveChainForSettingsEdit({
          trackId: id,
          editingAlbumIntent: followingAlbum,
          loadedTrackId,
          loadedKindByTrack,
          overrideAlbum: restoredOverride,
        })
      ) {
        const effective = followingAlbum
          ? snapshot.albumIntent
          : snapshot.settingsMap[id as string] ?? DEFAULT_SETTINGS;
        const effectiveForChain = withSourceLufs(id as TrackId, effective);
        sendUpdateChain(effectiveForChain, effectivePreviewLanding());
      }
    },
    [
      selectedTrackId,
      loadedKindByTrack,
      loadedTrackId,
      mode,
      withSourceLufs,
      sendUpdateChain,
      effectivePreviewLanding,
    ],
  );

  // §5 — re-push the live chain when the Album<->Track mode flips while a
  // Mastered preview is loaded, so the album-ness flag / album-intent-vs-track
  // settings take effect immediately instead of waiting for an unrelated edit.
  // This runs as an effect (not a setMode wrapper) because sendUpdateChain reads
  // the album flag from the `mode` closure; a synchronous re-push would carry
  // the stale pre-switch flag.
  const prevModeRef = useRef(mode);
  useEffect(() => {
    const prev = prevModeRef.current;
    if (prev === mode) return;
    prevModeRef.current = mode;
    const id = selectedTrackIdRef.current;
    if (!id) return;
    const followingAlbum = mode === "album" && !overrideAlbum.has(id);
    if (
      shouldPushLiveChainForSettingsEdit({
        trackId: id,
        editingAlbumIntent: followingAlbum,
        loadedTrackId,
        loadedKindByTrack,
        overrideAlbum,
      })
    ) {
      const effective = followingAlbum
        ? albumIntent
        : settingsMap[id] ?? DEFAULT_SETTINGS;
      sendUpdateChain(withSourceLufs(id, effective), effectivePreviewLanding());
    }
  }, [
    mode,
    overrideAlbum,
    loadedTrackId,
    loadedKindByTrack,
    albumIntent,
    settingsMap,
    withSourceLufs,
    sendUpdateChain,
    effectivePreviewLanding,
  ]);

  const undo = useCallback(() => {
    const current: HistorySnapshot = {
      settingsMap: { ...settingsMap },
      albumIntent: { ...albumIntent },
      overrideAlbum: Array.from(overrideAlbum),
    };
    const result = applyUndo(historyPast.current, historyFuture.current, current);
    if (result.restored === null) return; // empty past — no-op
    historyPast.current = result.past;
    historyFuture.current = result.future;
    // Reset the coalesce window so the NEXT user edit always commits a new
    // snapshot rather than collapsing into the just-restored state.
    lastCommitAt.current = 0;
    restoreSnapshot(result.restored);
    setHistoryVersion((v) => v + 1);
  }, [settingsMap, albumIntent, overrideAlbum, restoreSnapshot]);

  const redo = useCallback(() => {
    const current: HistorySnapshot = {
      settingsMap: { ...settingsMap },
      albumIntent: { ...albumIntent },
      overrideAlbum: Array.from(overrideAlbum),
    };
    const result = applyRedo(historyPast.current, historyFuture.current, current);
    if (result.restored === null) return; // empty future — no-op
    historyPast.current = result.past;
    historyFuture.current = result.future;
    lastCommitAt.current = 0;
    restoreSnapshot(result.restored);
    setHistoryVersion((v) => v + 1);
  }, [settingsMap, albumIntent, overrideAlbum, restoreSnapshot]);

  const canUndo = historyPast.current.length > 0;
  const canRedo = historyFuture.current.length > 0;
  // historyVersion intentionally referenced here so the closures above
  // re-evaluate canUndo / canRedo on each render after a history change.
  void historyVersion;

  const updateSettings = useCallback(
    (
      id: TrackId,
      mutate: (prev: MasteringSettings) => MasteringSettings,
      // V8: an edit that belongs to the song's own Track settings whatever
      // mode is showing (a reference pick landing after a switch to Album).
      // It never reaches the Album settings, and it is not pushed to the
      // live chain while the song follows the Album settings there.
      { trackSettings = false }: { trackSettings?: boolean } = {},
    ) => {
      const followsAlbum = mode === "album" && !overrideAlbum.has(id);
      const editingAlbumIntent = followsAlbum && !trackSettings;
      // Phase 7.4: capture pre-mutation state for undo. Coalesces within
      // HISTORY_COALESCE_MS so slider drags are one undo step.
      commitToHistory();
      // Compute `nextSettings` from the CURRENT-RENDER closure values, not
      // from inside a setState updater. React 18's batched-updates model
      // makes side-effect assignments inside `setState((prev) => ...)`
      // unreliable when the call site needs to read the result synchronously;
      // pulling the current state into a local variable here removes that
      // hazard entirely so the api.updateChain call below always has a
      // defined value.
      let nextSettings: MasteringSettings;
      if (editingAlbumIntent) {
        nextSettings = mutate(albumIntent);
        setAlbumIntent(nextSettings);
      } else {
        const current = settingsMap[id] ?? DEFAULT_SETTINGS;
        nextSettings = mutate(current);
        setSettingsMap((prev) => ({ ...prev, [id]: nextSettings }));
        markStale(id);
      }

      // Push to live chain when the edit reaches the currently-playing master.
      // Source playback is an explicit no-push case; if the frontend kind is
      // unknown but the backend tick says this track is loaded, keep the
      // conservative Mastered fallback used by earlier live-chain fixes.
      const shouldPush =
        !(trackSettings && followsAlbum) &&
        shouldPushLiveChainForSettingsEdit({
          trackId: id,
          editingAlbumIntent,
          loadedTrackId,
          loadedKindByTrack,
          overrideAlbum,
        });
      if (shouldPush) {
        // Volume Match needs the current track's source-LUFS — see the
        // `withSourceLufs` helper at the top of this hook.
        const settingsForChain = withSourceLufs(id, nextSettings);
        sendUpdateChain(settingsForChain, effectivePreviewLanding());
      }
    },
    [
      mode,
      overrideAlbum,
      markStale,
      loadedKindByTrack,
      loadedTrackId,
      albumIntent,
      settingsMap,
      withSourceLufs,
      commitToHistory,
      sendUpdateChain,
      effectivePreviewLanding,
    ],
  );

  // The latest updateSettings, for edits applied after an await (a reference
  // measured while the user kept editing must not overwrite those edits).
  const updateSettingsRef = useRef(updateSettings);
  useEffect(() => {
    updateSettingsRef.current = updateSettings;
  }, [updateSettings]);

  // The last references picked on this computer (2026-12-11): read once
  // from the app window's storage, written back on each change. Never part
  // of a project.
  const [recentReferences, setRecentReferences] = useState<SmartMatchReference[]>(() =>
    readRecentReferences(browserReferenceStore()),
  );
  const rememberReference = useCallback((reference: SmartMatchReference) => {
    setRecentReferences((prev) => {
      const next = withRecentReference(prev, reference);
      writeRecentReferences(browserReferenceStore(), next);
      return next;
    });
  }, []);

  // Smart Match (plan Slice 7, contract rule 12). Choosing, switching,
  // removing and the amount are each one settings edit, so one undo step. A
  // newer pick for the same song supersedes an older one still being
  // measured; a pick on another song does not (V8). A refused or failed pick
  // leaves the previous reference in place. A pick lands in the song's own
  // Track settings whatever mode shows by then, never the Album settings,
  // and is dropped if the song was removed meanwhile (V8). A pick also
  // belongs to the project it started in (repair R3): the song ID alone
  // cannot tell two saved copies of one project apart, so a pick whose
  // project was replaced measures nothing and lands nowhere.
  //
  // `keepSwitch` is "Measure again" (2026-12-11): the file of a reference
  // that has no loudness is picked once more, and the switch stays as it is.
  const chooseSmartMatchReference = useCallback(async (options?: { keepSwitch?: boolean }) => {
    const keepSwitch = options?.keepSwitch === true;
    const trackId = selectedTrackId;
    if (!trackId || mode === "album") return;
    const inItsProject = captureProject();
    let path: string | null;
    try {
      const selected = await open({
        multiple: false,
        filters: [AUDIO_DIALOG_FILTER],
        title: "Choose a reference song",
      });
      path = Array.isArray(selected) ? selected[0] ?? null : selected;
    } catch (err) {
      if (inItsProject()) setError(messageOf(err));
      return;
    }
    if (!path || !inItsProject()) return;
    const req = ++smartMatchPickSeq.current;
    smartMatchPickBySong.current.set(trackId, req);
    setSmartMatchRefusal(null);
    setSmartMatchMeasuring((prev) => new Set(prev).add(trackId));
    let result: SmartMatchReferenceMeasurement;
    try {
      result = await api.measureSmartMatchReference(path);
    } catch {
      result = { status: "refused", reason: "unreadable" };
    }
    // The project was replaced while the reference was measured: adoption
    // already cleared this pick's marks, and nothing of it reaches the new
    // project, even a song there with the same ID.
    if (!inItsProject()) return;
    if (smartMatchPickBySong.current.get(trackId) !== req) return;
    smartMatchPickBySong.current.delete(trackId);
    setSmartMatchMeasuring((prev) => withoutTrack(prev, trackId));
    if (!tracksRef.current.some((t) => t.id === trackId)) return;
    if (result.status === "measured") {
      const reference = result.reference;
      updateSettingsRef.current(
        trackId,
        (prev) => withSmartMatchReference(prev, reference, keepSwitch),
        { trackSettings: true },
      );
      rememberReference(reference);
    } else {
      setSmartMatchRefusal({ trackId, reason: result.reason });
    }
  }, [selectedTrackId, mode, captureProject, rememberReference]);

  // Reusing a reference (2026-12-11, owner: decision brief 7b).
  //
  // A recent reference is applied as a pick is, without a file: it starts
  // switched on, the amount is kept, one undo step. It supersedes a pick
  // still being measured for the song.
  const applyRecentSmartMatchReference = useCallback(
    (reference: SmartMatchReference) => {
      if (!selectedTrackId || mode === "album") return;
      smartMatchPickBySong.current.delete(selectedTrackId);
      setSmartMatchMeasuring((prev) => withoutTrack(prev, selectedTrackId));
      setSmartMatchRefusal(null);
      updateSettings(selectedTrackId, (prev) => withSmartMatchReference(prev, reference));
      rememberReference(reference);
    },
    [selectedTrackId, mode, updateSettings, rememberReference],
  );

  // "Use for every song": the selected song's reference is copied to each
  // other song's own Track settings. There it starts switched on, as after a
  // pick, and that song's Match amount is kept. The edits run back to back,
  // inside the undo coalescing window, so Undo takes them all back at once.
  // Nothing else of any song changes.
  const applySmartMatchReferenceToEverySong = useCallback(() => {
    if (!selectedTrackId || mode === "album") return;
    const reference = settingsMap[selectedTrackId]?.advanced.smart_match?.reference;
    if (!reference) return;
    for (const track of tracks) {
      if (track.id === selectedTrackId) continue;
      smartMatchPickBySong.current.delete(track.id);
      updateSettings(track.id, (prev) => withSmartMatchReference(prev, reference), {
        trackSettings: true,
      });
    }
    setSmartMatchMeasuring((prev) => (prev.size === 0 ? prev : new Set()));
  }, [selectedTrackId, mode, settingsMap, tracks, updateSettings]);

  const measureSmartMatchReferenceAgain = useCallback(
    () => chooseSmartMatchReference({ keepSwitch: true }),
    [chooseSmartMatchReference],
  );

  // "Use reference loudness" (2026-12-11, owner): the song's loudness target
  // becomes the reference's own loudness, as if typed in. One settings edit,
  // so one undo step. Nothing else sets a target from a reference: not a
  // pick, not opening a project, not the switch.
  const applyReferenceLoudness = useCallback(() => {
    if (!selectedTrackId || mode === "album") return;
    if (referenceLoudnessTargetFor(selectedSettings) === null) return;
    updateSettings(selectedTrackId, (prev) => {
      const target = referenceLoudnessTargetFor(prev);
      return target === null ? prev : applyExplicitLoudnessTarget(prev, target);
    });
  }, [selectedTrackId, mode, selectedSettings, updateSettings]);

  // Auto gain staging (Beta): the switch and the Loudness priority are
  // Advanced settings; Album renders keep the feature inert.
  const toggleAutoGainStaging = useCallback(() => {
    if (!selectedTrackId || mode === "album") return;
    updateSettings(selectedTrackId, (prev) => ({
      ...prev,
      advanced: withAutoGainStaging(prev, !(prev.advanced.auto_gain_staging?.enabled ?? false)),
    }));
  }, [selectedTrackId, mode, updateSettings]);

  const setLoudnessPriority = useCallback(
    (priority: LoudnessPriority) => {
      if (!selectedTrackId || mode === "album") return;
      updateSettings(selectedTrackId, (prev) => ({
        ...prev,
        advanced: withLoudnessPriority(prev, priority),
      }));
    },
    [selectedTrackId, mode, updateSettings],
  );

  const toggleSmartMatch = useCallback(() => {
    if (!selectedTrackId || mode === "album") return;
    setSmartMatchRefusal(null);
    updateSettings(selectedTrackId, (prev) =>
      withSmartMatchEnabled(prev, !(prev.advanced.smart_match?.enabled ?? true)),
    );
  }, [selectedTrackId, mode, updateSettings]);

  const removeSmartMatchReference = useCallback(() => {
    if (!selectedTrackId || mode === "album") return;
    // A pick still being measured for this song is superseded by the removal.
    smartMatchPickBySong.current.delete(selectedTrackId);
    setSmartMatchMeasuring((prev) => withoutTrack(prev, selectedTrackId));
    setSmartMatchRefusal(null);
    updateSettings(selectedTrackId, (prev) => withoutSmartMatchReference(prev));
  }, [selectedTrackId, mode, updateSettings]);

  const setSmartMatchAmount = useCallback(
    (amount: number) => {
      if (!selectedTrackId || mode === "album") return;
      updateSettings(selectedTrackId, (prev) => withSmartMatchAmount(prev, amount));
    },
    [selectedTrackId, mode, updateSettings],
  );

  const toggleOverrideAlbum = useCallback(
    (id: TrackId) => {
      commitToHistory();
      const wasOverriding = overrideAlbum.has(id);
      setOverrideAlbum((prev) => {
        const next = new Set(prev);
        if (next.has(id)) next.delete(id);
        else next.add(id);
        return next;
      });
      if (!wasOverriding) {
        // Entering override — seed per-track settings from the current album
        // intent so the user has a sensible starting point to deviate from.
        setSettingsMap((prev) => ({ ...prev, [id]: { ...albumIntent } }));
      }
    },
    [overrideAlbum, albumIntent, commitToHistory],
  );

  // Stable-ref to importFiles so the drag-drop listener effect doesn't
  // re-attach on every render of the hook.
  const importFilesRef = useRef<(paths: string[]) => Promise<void>>(async () => {});

  const analyzeKnownTracks = useCallback(
    async (
      targetTracks: ImportedTrack[],
      // Repair R3: the caller's project, captured before its first await.
      stillCurrent: () => boolean = () => true,
    ): Promise<AnalysisResult[]> => {
      if (targetTracks.length === 0) return [];
      await analysisReadySubscription.current;
      if (!stillCurrent()) return [];
      const batchId = beginAnalysis(targetTracks.map((t) => t.id));
      try {
        const results = await api.analyzeTracks(
          targetTracks.map((t) => ({ id: t.id, path: t.path })),
          batchId,
        );
        if (!stillCurrent()) return [];
        setAnalysisMap((prev) => {
          const next = { ...prev };
          for (const r of results) if (latestAnalysisBatch.current.get(r.track_id)===batchId) next[r.track_id] = r;
          return next;
        });
        return results;
      } finally {
        finishAnalysis(batchId);
      }
    },
    [beginAnalysis, finishAnalysis],
  );

  const rebuildWaveforms = useCallback(
    async (
      targetTracks: ImportedTrack[],
      // Repair R3: a caller that awaited something first passes the project
      // it captured at its own start; otherwise this call's start counts.
      stillCurrentFromCaller?: () => boolean,
    ) => {
      if (targetTracks.length === 0) return;
      const stillCurrent = stillCurrentFromCaller ?? captureProject();
      if (!stillCurrent()) return;
      setIsLoadingWaveform(true);
      try {
        await waveformQueue.current;
        for (const track of targetTracks) {
          // Beta-fix S2: stop drawing the replaced project's waveforms.
          if (!stillCurrent()) return;
          if (preparedWaveformBatch.current.get(track.id)===latestAnalysisBatch.current.get(track.id)) continue;
          const wf = await api.prepareWaveform(track.id, track.path, 1200);
          if (!stillCurrent()) return;
          setWaveformMap((prev) => ({ ...prev, [track.id]: wf }));
        }
      } finally {
        setIsLoadingWaveform(false);
      }
    },
    [captureProject],
  );

  const reanalyzeTracks = useCallback(
    async (targetTracks: ImportedTrack[]) => {
      if (targetTracks.length === 0) return;
      // Beta-fix S2 / repair R3: a re-analysis outlived by a project
      // replacement neither analyses, draws nor reports tracks that are no
      // longer open. Captured before the first await; the waveform rebuild
      // uses the same capture, not a fresh one taken after the analysis.
      const stillCurrent = captureProject();
      setError(null);
      for (const track of targetTracks) {
        markStale(track.id);
      }
      try {
        const results = await analyzeKnownTracks(targetTracks, stillCurrent);
        if (!stillCurrent()) return;
        const missing = missingAnalysisTracks(targetTracks, results);
        await rebuildWaveforms(targetTracks, stillCurrent);
        if (missing.length > 0 && stillCurrent()) {
          setError(`${analysisGapSummary(missing)}.`);
        }
      } catch (err) {
        if (stillCurrent()) setError(messageOf(err));
      }
    },
    [analyzeKnownTracks, rebuildWaveforms, markStale, captureProject],
  );

  const reanalyzeTrack = useCallback(
    async (id: TrackId) => {
      const track = tracks.find((t) => t.id === id);
      if (!track) return;
      await reanalyzeTracks([track]);
    },
    [tracks, reanalyzeTracks],
  );

  const reanalyzeAll = useCallback(async () => {
    await reanalyzeTracks(tracks);
  }, [tracks, reanalyzeTracks]);

  // A song's file changed on disk: a new bounce written over the same name
  // while the project is open. Everything read from the old file is then out
  // of date (its loudness, peak and tone profile in the engine, the numbers
  // and waveform on screen, and the audio loaded for playback). The engine
  // knows which file version each analysis measured; this asks it which of
  // `targets` changed and analyses those again, as the Re-analyze button
  // does. It runs when the window becomes active again and before a play or
  // an export, so the user never has to do it by hand.
  //
  // Resolves to the changed songs: each with its fresh analysis, or `null`
  // when it could not be analysed (the error is already shown). Empty when
  // nothing changed, when the check itself failed (play and export then go
  // on as they did before the check existed) and when the project was
  // replaced meanwhile.
  //
  // The engine's loaded audio is the old file's, so a changed song's loaded
  // kind is forgotten: the next Play loads the new file at the playhead and
  // does not resume the old one. `reloadIfPlaying` (the focus check) also
  // restarts the song if it is playing at that moment.
  //
  // One check at a time: a second caller waits for the first and then finds
  // nothing left to do.
  const sourceRefreshQueue = useRef<Promise<unknown>>(Promise.resolve());
  // What the checks have found so far, kept outside React state. A caller
  // that was already waiting when another caller's check found the change (a
  // Play pressed while the window-focus check was analysing, an export whose
  // save dialog was open) gets an empty answer from its own check, and its
  // own captured state is from before the change. `version` counts the
  // changes found for a song; `analysis` is the fresh analysis of the latest
  // one, `null` while it is not in or when the file could not be analysed.
  const sourceChanges = useRef(
    new Map<TrackId, { version: number; analysis: AnalysisResult | null }>(),
  );
  const sourceVersionOf = useCallback(
    (id: TrackId) => sourceChanges.current.get(id)?.version ?? 0,
    [],
  );
  // The source version the engine's loaded audio was read at, per song.
  const loadedSourceVersion = useRef(new Map<TrackId, number>());
  // A song's analysis if its file changed since `sinceVersion`, whoever's
  // check found it: `undefined` when it did not change, `null` when it
  // changed and could not be analysed.
  const changedAnalysisSince = useCallback(
    (
      id: TrackId,
      sinceVersion: number,
      refreshed: Map<TrackId, AnalysisResult | null>,
    ): AnalysisResult | null | undefined => {
      if (refreshed.has(id)) return refreshed.get(id) ?? null;
      const seen = sourceChanges.current.get(id);
      return seen && seen.version !== sinceVersion ? seen.analysis : undefined;
    },
    [],
  );
  const refreshChangedSources = useCallback(
    (
      targets: ImportedTrack[],
      options: { reloadIfPlaying?: boolean } = {},
    ): Promise<Map<TrackId, AnalysisResult | null>> => {
      const nothing = () => new Map<TrackId, AnalysisResult | null>();
      const changedSources = api.changedSources;
      if (!changedSources || targets.length === 0) return Promise.resolve(nothing());
      // Repair R9: the check belongs to the project open when it was asked.
      const stillCurrent = captureProject();
      const run = async () => {
        if (!stillCurrent()) return nothing();
        let changedIds: TrackId[] | null;
        try {
          changedIds = await changedSources(targets.map((t) => ({ id: t.id, path: t.path })));
        } catch {
          return nothing();
        }
        if (!stillCurrent() || !Array.isArray(changedIds) || changedIds.length === 0) {
          return nothing();
        }
        const ids = new Set(changedIds);
        const changed = targets.filter(
          (t) => ids.has(t.id) && tracksRef.current.some((open) => open.id === t.id),
        );
        if (changed.length === 0) return nothing();
        const refreshed = nothing();
        for (const track of changed) {
          refreshed.set(track.id, null);
          sourceChanges.current.set(track.id, {
            version: sourceVersionOf(track.id) + 1,
            analysis: null,
          });
          markStale(track.id);
        }
        // The new file's own length and format. A bounce can be shorter,
        // longer or at another rate; the old numbers would set where the
        // song ends for Play, the seek limit and an album plan's durations.
        try {
          const probed = await api.importTracks(changed.map((t) => t.path));
          if (!stillCurrent()) return nothing();
          const fresh = new Map(changed.map((t, i) => [t.id, probed?.[i]] as const));
          const withFormat = (t: ImportedTrack): ImportedTrack => {
            const now = fresh.get(t.id);
            return now
              ? {
                  ...t,
                  source_format: now.source_format,
                  duration_seconds: now.duration_seconds,
                  sample_rate: now.sample_rate,
                  channels: now.channels,
                }
              : t;
          };
          tracksRef.current = tracksRef.current.map(withFormat);
          setTracks((prev) => prev.map(withFormat));
          // A loop region that ends past the new end cannot be played.
          const pastTheEnd = (id: TrackId, region: LoopRegion | null | undefined) => {
            const duration = fresh.get(id)?.duration_seconds;
            return !!region && typeof duration === "number" && region.end_sec > duration;
          };
          const selectedId = selectedTrackIdRef.current;
          if (selectedId && pastTheEnd(selectedId, regionByTrackRef.current[selectedId])) {
            setTransport((t) => (t.loop ? { ...t, loop: false } : t));
            void Promise.resolve(api.setLoopRegion(null)).catch(() => {});
          }
          setRegionByTrack((prev) => {
            const gone = Object.keys(prev).filter((id) => pastTheEnd(id, prev[id]));
            if (gone.length === 0) return prev;
            const next = { ...prev };
            for (const id of gone) delete next[id];
            return next;
          });
        } catch {
          // Unreadable now: the analysis below says so.
        }
        try {
          const results = await analyzeKnownTracks(changed, stillCurrent);
          if (!stillCurrent()) return nothing();
          for (const result of results) {
            refreshed.set(result.track_id, result);
            const seen = sourceChanges.current.get(result.track_id);
            if (seen) seen.analysis = result;
          }
          const missing = missingAnalysisTracks(changed, results);
          if (missing.length > 0) setError(`${analysisGapSummary(missing)}.`);
        } catch (err) {
          if (!stillCurrent()) return nothing();
          setError(messageOf(err));
        }
        setLoadedKindByTrack((prev) => {
          const next = { ...prev };
          for (const track of changed) delete next[track.id];
          return next;
        });
        if (options.reloadIfPlaying) setChangedSourceReload(changed.map((t) => t.id));
        // Waveforms of the songs that could be read; the analysis-ready
        // listener usually has drawn them already. Never held up for.
        void rebuildWaveforms(
          changed.filter((t) => refreshed.get(t.id)),
          stillCurrent,
        ).catch((err) => console.warn("Waveform of a changed file failed", err));
        return refreshed;
      };
      const next = sourceRefreshQueue.current.then(run, run);
      sourceRefreshQueue.current = next.catch(() => {});
      return next;
    },
    [captureProject, markStale, analyzeKnownTracks, rebuildWaveforms, sourceVersionOf],
  );
  const refreshChangedSourcesRef = useRef(refreshChangedSources);
  refreshChangedSourcesRef.current = refreshChangedSources;

  // Back from the DAW: the window is active again. Three signals for the one
  // moment (the desktop shell's own event, and the page's focus and
  // visibility events, which is all a browser has); the checks run one after
  // another and the later ones find nothing left to do.
  useEffect(() => {
    const check = () => {
      if (typeof document !== "undefined" && document.visibilityState === "hidden") return;
      void refreshChangedSourcesRef.current(tracksRef.current, { reloadIfPlaying: true });
    };
    window.addEventListener("focus", check);
    document.addEventListener("visibilitychange", check);
    let active = true;
    let unlisten: (() => void) | undefined;
    void Promise.resolve(api.onWindowFocus?.(check))
      .then((fn) => {
        if (active) unlisten = fn ?? undefined;
        else fn?.();
      })
      .catch(() => {});
    return () => {
      active = false;
      window.removeEventListener("focus", check);
      document.removeEventListener("visibilitychange", check);
      unlisten?.();
    };
  }, []);

  // Pass 4 (2026-08-19): the empty state's "Try a demo track" — the engine
  // synthesises the loop once into app-data and we import it like any file.
  const importDemoTrack = useCallback(async () => {
    // Repair R9 (sweep): the demo is for the project open at the click.
    const stillCurrent = captureProject();
    setError(null);
    try {
      const path = await api.prepareDemoTrack();
      if (!stillCurrent()) {
        setProjectFeedback({
          tone: "info",
          message: "Import canceled: a different project was opened.",
        });
        return;
      }
      await importFilesRef.current([path]);
    } catch (err) {
      if (stillCurrent()) setError(messageOf(err));
    }
  }, [captureProject]);

  const importFiles = useCallback(
    async (paths: string[]) => {
      if (paths.length === 0) return;
      setError(null);
      // Beta-fix S2: an import that finishes after a project replacement
      // belongs to the replaced project; it must not add tracks to the new one.
      const stillCurrent = captureProject();
      try {
        const imported = await api.importTracks(paths);
        if (imported.length === 0 || !stillCurrent()) return;

        setTracks((prev) => [...prev, ...imported]);
        setSettingsMap((prev) => {
          const next = { ...prev };
          for (const t of imported) next[t.id] = DEFAULT_SETTINGS;
          return next;
        });

        const newIds = imported.map((t) => t.id);
        for (const id of newIds) markStale(id);

        // Always jump to the newly imported track (not only when nothing was
        // selected before). Replicate selectTrack's transport/meter reset
        // INLINE — we cannot call selectTrack here because `imported[0]` is not
        // in `tracks` state yet on this render. Without the reset, a prior
        // track's "playing" transport and live meter readings leak onto the
        // fresh import: an active play button and moving meters with nothing
        // playing. Reset the meters back to their silence sentinels too.
        const selected = imported[0];
        setSelectedTrackId(selected.id);
        // Sync the ref synchronously — it is otherwise only refreshed on the
        // next render. A late playback tick for the PREVIOUS track can land in
        // the window before React commits; without this the tick guard would
        // read the stale (old) selected id, match it, and re-paint the old
        // track's "playing" state + meters onto the fresh import — exactly the
        // stale state the reset just below clears.
        selectedTrackIdRef.current = selected.id;
        setTransport((t) => ({
          ...t,
          isPlaying: false,
          currentTimeSec: 0,
          loop: false,
          peakDbfs: -120,
          peakLeftDbfs: -120,
          peakRightDbfs: -120,
          compressionGr: { low: -120, mid: -120, high: -120 },
          lufsMomentary: -120,
          lufsIntegrated: -120,
          spectrumDb: [],
        }));
        api.stopPlayback().catch(() => {
          /* swallow — best-effort */
        });
        api.setLoopRegion(null).catch(() => {
          /* swallow — best-effort */
        });
        // Prewarm the newly auto-selected import. Same rationale as selectTrack:
        // the user is likely to click Mastered shortly after import.
        // Fire-and-forget.
        api.prewarmDecode(selected.path).catch(() => {
          /* opportunistic; cold decode path still works */
        });

        const results = await analyzeKnownTracks(imported, stillCurrent);
        if (!stillCurrent()) return;
        const missing = missingAnalysisTracks(imported, results);
        setSettingsMap((prev) => {
          const next = { ...prev };
          for (const r of results) {
            const current = next[r.track_id] ?? DEFAULT_SETTINGS;
            if (current.preset.kind === "universal") {
              next[r.track_id] = r.recommended_universal;
            }
          }
          return next;
        });

        await rebuildWaveforms(imported, stillCurrent);
        if (missing.length > 0 && stillCurrent()) {
          setError(`${analysisGapSummary(missing)}.`);
        }
      } catch (err) {
        if (stillCurrent()) {
          setError(messageOf(err, { name: projectDisplayName(paths[0] ?? "") }));
        }
      }
    },
    [markStale, analyzeKnownTracks, rebuildWaveforms, captureProject],
  );

  // Keep the ref in sync with the latest importFiles closure so the long-lived
  // drag-drop listener always calls the freshest version (with the current
  // `selectedTrackId` selection logic etc.).
  importFilesRef.current = importFiles;

  // Tauri's window-level drag/drop listener. Attaches once on mount, lives for
  // the lifetime of the hook. Filters dropped paths by audio extension so we
  // ignore non-audio files quietly instead of failing import.
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (cancelled) return;
        const payload = event.payload as {
          type: "enter" | "over" | "drop" | "leave";
          paths?: string[];
        };
        if (payload.type === "enter") {
          setIsDragOver(true);
        } else if (payload.type === "leave") {
          setIsDragOver(false);
        } else if (payload.type === "drop") {
          setIsDragOver(false);
          const all = payload.paths ?? [];
          const audio = all.filter((p) => supportedAudioExtensionFromName(p));
          if (audio.length > 0) {
            importFilesRef.current(audio).catch((err) => {
              console.warn("drag-drop import failed", err);
            });
          } else if (all.length > 0) {
            setError(unsupportedDropMessage(all));
          }
        }
      })
      .then((fn) => {
        if (cancelled) {
          fn();
        } else {
          unlisten = fn;
        }
      })
      .catch((err) => {
        console.warn("Failed to attach drag-drop listener", err);
      });
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);

  const openImportDialog = useCallback(async () => {
    // Repair R9: the files are picked for the project open at the click. If
    // another project was opened while the picker was up, they are not added
    // to it; one info line says so.
    const stillCurrent = captureProject();
    try {
      const selected = await open({
        multiple: true,
        filters: [AUDIO_DIALOG_FILTER],
      });
      if (!selected) return;
      if (!stillCurrent()) {
        setProjectFeedback({
          tone: "info",
          message: "Import canceled: a different project was opened.",
        });
        return;
      }
      const paths = Array.isArray(selected) ? selected : [selected];
      await importFiles(paths);
    } catch (err) {
      if (stillCurrent()) setError(messageOf(err));
    }
  }, [importFiles, captureProject]);

  const selectTrack = useCallback(
    (id: TrackId) => {
      setSelectedTrackId(id);
      selectedTrackIdRef.current = id;
      setTransport((t) => ({
        ...t,
        isPlaying: false,
        currentTimeSec: 0,
        loop: false,
        peakDbfs: -120,
        peakLeftDbfs: -120,
        peakRightDbfs: -120,
        compressionGr: { low: -120, mid: -120, high: -120 },
        lufsMomentary: -120,
        lufsIntegrated: -120,
        spectrumDb: [],
      }));
      if (loadedTrackId && loadedTrackId !== id) {
        api.stopPlayback().catch(() => {
          /* swallow — best-effort */
        });
      }
      api.setLoopRegion(null).catch(() => {
        /* swallow — best-effort */
      });
      // Prewarm the backend decode cache for the newly-selected track
      // so the PCM is ready by the time the user clicks Mastered. The
      // decode runs on the Tauri blocking pool — fire-and-forget here,
      // idempotent on repeat selections of the same track. Eliminates
      // the 1-2 s freeze on first Mastered click for long WAVs.
      const selected = tracks.find((t) => t.id === id);
      if (selected) {
        api.prewarmDecode(selected.path).catch(() => {
          /* swallow — prewarm is opportunistic; cold-decode path
             still works if this fails */
        });
      }
    },
    [loadedTrackId, tracks],
  );

  const removeTrack = useCallback(
    (id: TrackId) => {
      latestAnalysisBatch.current.delete(id);
      setTracks((prev) => prev.filter((t) => t.id !== id));
      setAnalysisMap((prev) => {
        const next = { ...prev };
        delete next[id];
        return next;
      });
      setWaveformMap((prev) => {
        const next = { ...prev };
        delete next[id];
        return next;
      });
      setSettingsMap((prev) => {
        const next = { ...prev };
        delete next[id];
        return next;
      });
      setStaleSet((prev) => {
        const next = new Set(prev);
        next.delete(id);
        return next;
      });
      setLoadedKindByTrack((prev) => {
        const next = { ...prev };
        delete next[id];
        return next;
      });
      setRegionByTrack((prev) => {
        const next = { ...prev };
        delete next[id];
        return next;
      });
      setOverrideAlbum((prev) => {
        const next = new Set(prev);
        next.delete(id);
        return next;
      });
      api.evictSourceProfile(id).catch(() => {
        /* best-effort backend cache cleanup */
      });
      if (loadedTrackId === id) {
        api.stopPlayback().catch(() => {
          /* swallow — best-effort */
        });
        // The loaded chain is gone — clear the predicate and reset the live
        // transport/meter state so the auto-selected sibling does not inherit a
        // stale "playing" indicator, frozen meter values, or a still-armed loop
        // (§3). Mirrors selectTrack's reset, including disarming the backend loop.
        setLoadedTrackId(null);
        setTransport((t) => ({
          ...t,
          isPlaying: false,
          currentTimeSec: 0,
          loop: false,
          peakDbfs: -120,
          peakLeftDbfs: -120,
          peakRightDbfs: -120,
          compressionGr: { low: -120, mid: -120, high: -120 },
          lufsMomentary: -120,
          lufsIntegrated: -120,
          spectrumDb: [],
        }));
        api.setLoopRegion(null).catch(() => {
          /* swallow — best-effort */
        });
      }
      if (selectedTrackId === id) {
        const remaining = tracks.filter((t) => t.id !== id);
        setSelectedTrackId(remaining.length > 0 ? remaining[0].id : null);
      }
    },
    [loadedTrackId, selectedTrackId, tracks],
  );

  const setPreset = useCallback(
    (preset: Preset) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) => ({ ...prev, preset }));
    },
    [selectedTrackId, updateSettings],
  );

  const setIntensity = useCallback(
    (intensity: number) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) => ({ ...prev, intensity }));
    },
    [selectedTrackId, updateSettings],
  );

  const setEqBand = useCallback(
    (
      band: "sub" | "low" | "low-mid" | "mid" | "high-mid" | "high" | "sparkle",
      db: number,
    ) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) => {
        const next = { ...prev };
        if (band === "sub") next.eq_sub_db = db;
        else if (band === "low") next.eq_low_db = db;
        else if (band === "low-mid") next.eq_low_mid_db = db;
        else if (band === "mid") next.eq_mid_db = db;
        else if (band === "high-mid") next.eq_high_mid_db = db;
        else if (band === "high") next.eq_high_db = db;
        else next.eq_sparkle_db = db;
        return next;
      });
    },
    [selectedTrackId, updateSettings],
  );

  // 2026-08-18 — a Visual EQ node carries gain AND frequency, and a drag
  // moves both. They must land as ONE settings mutation: `updateSettings`
  // computes `next` from the current-render snapshot (see its comment), so
  // two calls inside one pointer event would each start from the same
  // `prev` and the second would silently drop the first. One call = one
  // undo step = one live-chain push. Hz is clamped to the band's range here
  // as a courtesy; the engine clamps again on the way in.
  const setEqBandPoint = useCallback(
    (
      band: "sub" | "low" | "low-mid" | "mid" | "high-mid" | "high" | "sparkle",
      db: number,
      hz: number,
    ) => {
      if (!selectedTrackId) return;
      const key = EQ_BAND_KEY[band];
      const [lo, hi] = EQ_BAND_RANGES[key];
      const clampedHz = Math.round(Math.max(lo, Math.min(hi, hz)));
      updateSettings(selectedTrackId, (prev) => {
        const next = { ...prev };
        if (band === "sub") next.eq_sub_db = db;
        else if (band === "low") next.eq_low_db = db;
        else if (band === "low-mid") next.eq_low_mid_db = db;
        else if (band === "mid") next.eq_mid_db = db;
        else if (band === "high-mid") next.eq_high_mid_db = db;
        else if (band === "high") next.eq_high_db = db;
        else next.eq_sparkle_db = db;
        next.eq_bands = { ...EQ_BAND_DEFAULTS, ...(prev.eq_bands ?? {}), [key]: clampedHz };
        return next;
      });
    },
    [selectedTrackId, updateSettings],
  );

  // Fast reset for the Visual EQ + Intensity area: flatten intensity and all
  // seven EQ bands in a SINGLE updateSettings mutation so it lands as one
  // undo step (vs. eight coalesced setEqBand/setIntensity calls) and pushes
  // the live chain once. Routes through updateSettings, so album-intent vs.
  // per-track and the stale/live-push bookkeeping are handled identically to
  // every other tone edit.
  const resetToneControls = useCallback(() => {
    if (!selectedTrackId) return;
    updateSettings(selectedTrackId, (prev) => resetToneSettings(prev));
  }, [selectedTrackId, updateSettings]);

  // Advanced -> Standard return: reset every non-managed field to its default
  // (broader than `resetToneSettings`), preserving the Standard-managed
  // {preset, intensity, loudness target, delivery format}. Routes through
  // updateSettings so the live-chain / album-intent bookkeeping is identical
  // to every other edit.
  const resetToStandardManaged = useCallback(() => {
    if (!selectedTrackId) return;
    updateSettings(selectedTrackId, (prev) => resetToStandardManagedSettings(prev));
  }, [selectedTrackId, updateSettings]);

  // Owner 2026-08-19: the Advanced→Standard return's reset. Same as Reset
  // all, plus an Advanced-only style (Spatial / Warmth / Punch / Loud /
  // custom) lands on Universal at the same intensity, because Standard has
  // no tile for it. One undo step like every other settings edit.
  const resetForStandardReturn = useCallback(() => {
    if (!selectedTrackId) return;
    updateSettings(selectedTrackId, (prev) => resetForStandardReturnSettings(prev));
  }, [selectedTrackId, updateSettings]);

  // UI-truthfulness contract (B7): when the user edits a field that a
  // non-Custom DeliveryProfile would shadow at render time, the
  // displayed value MUST become the value export uses. The pure logic
  // lives in `src/lib/settings-transitions.ts::applyAdvancedWithProfileFlip`
  // (Vitest-tested) — this callback is the React-state glue.
  const setAdvanced = useCallback(
    (advanced: AdvancedSettings) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) =>
        applyAdvancedWithProfileFlip(prev, advanced),
      );
    },
    [selectedTrackId, updateSettings],
  );

  const setInputGain = useCallback(
    (db: number) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) => ({ ...prev, input_gain_db: db }));
    },
    [selectedTrackId, updateSettings],
  );

  const setOutputGain = useCallback(
    (db: number) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) => ({ ...prev, output_gain_db: db }));
    },
    [selectedTrackId, updateSettings],
  );

  const [albumRendering, setAlbumRendering] = useState<boolean>(false);
  const [albumExportReport, setAlbumExportReport] =
    useState<import("../lib/api").AlbumRenderReport | null>(null);

  // U10 — live album plan preview for the sidebar sequence overview.
  //
  // The sequence overview must show what will ACTUALLY render (roles, arc
  // offsets), not a client-side re-derivation that could drift from the
  // backend planner. So it asks the same `plan_album` the export uses.
  //
  // Read-only and disposable: it never feeds a render, and a failure just
  // leaves the overview without roles/offsets rather than surfacing an error —
  // a preview that cannot compute must not look like a broken export.
  const [albumPlanPreview, setAlbumPlanPreview] =
    useState<import("../bindings").AlbumPlan | null>(null);

  useEffect(() => {
    if (mode !== "album" || tracks.length === 0) {
      setAlbumPlanPreview(null);
      return;
    }
    const analyses = tracks
      .map((t) => analysisMap[t.id])
      .filter((a): a is AnalysisResult => !!a);
    if (analyses.length !== tracks.length) {
      setAlbumPlanPreview(null);
      return;
    }

    let cancelled = false;
    // Debounced: reorder and the flow-amount slider both fire rapidly, and the
    // planner is a backend round trip.
    const timer = setTimeout(() => {
      const durations = tracks.map((t) => t.duration_seconds ?? 0);
      const arc: import("../bindings").AlbumArc = {
        kind: "preset",
        preset: albumArcKind,
      };
      void api
        .planAlbum(
          albumTitle.trim() || tracks[0]?.display_name || "Album",
          analyses,
          durations,
          arc,
          albumIntensity,
          albumSampleRate,
          albumBitDepth,
        )
        .then((plan) => {
          if (!cancelled) setAlbumPlanPreview(plan);
        })
        .catch(() => {
          if (!cancelled) setAlbumPlanPreview(null);
        });
    }, 180);

    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [
    mode,
    tracks,
    analysisMap,
    albumArcKind,
    albumIntensity,
    albumTitle,
    albumSampleRate,
    albumBitDepth,
  ]);

  /// Phase B: build + render the album via the new AlbumPlan path. Picks
  /// up the current tracks, per-track analyses, per-track settings,
  /// current arc + intensity, and hands it to the backend. Returns the
  /// AlbumRenderReport via `albumExportReport` state. This is the only
  /// frontend album export path; the older simple-album hook was removed
  /// after the UI converged on AlbumPlan export.
  const exportAlbumPlan = useCallback(async () => {
    if (tracks.length === 0) return;
    // Repair R4: one export at a time across Track and Album; the album
    // render is one job. A click while any export runs starts nothing.
    const owner = claimExport();
    if (owner === null) return;
    // Repair R3: this export belongs to the project open at the click.
    const stillCurrent = captureProject();
    setAlbumRendering(true);
    setError(null);
    setRenderFeedback(null);
    setCancelRequestedJobId(null);
    let began = false;
    try {
      const analyses = tracks
        .map((t) => analysisMap[t.id])
        .filter((a): a is AnalysisResult => !!a);
      if (analyses.length !== tracks.length) {
        throw new Error(
          "Analyze all tracks before exporting the album (some are missing analysis).",
        );
      }
      const versionsAtClick = tracks.map((t) => sourceVersionOf(t.id));
      const outputDir = await chooseAlbumExportFolder();
      if (!outputDir || !stillCurrent()) return;
      // A song bounced over since its analysis is analysed first, so the
      // album is planned from the files on disk now. That includes a change
      // the window-focus check found while the folder dialog was open: the
      // analyses captured above predate it.
      const refreshed = await refreshChangedSources(tracks);
      if (!stillCurrent()) return;
      const fresh = tracks.map((t, index) =>
        changedAnalysisSince(t.id, versionsAtClick[index], refreshed),
      );
      if (fresh.some((analysis) => analysis === null)) return;
      for (const [index, analysis] of fresh.entries()) {
        analyses[index] = analysis ?? analyses[index];
      }
      // Durations as the files are now (a re-bounce can change the length).
      const durations = tracks.map(
        (t) => (tracksRef.current.find((open) => open.id === t.id) ?? t).duration_seconds ?? 0,
      );
      // A receipt describes the previous attempt. Keep it if the picker is
      // dismissed, but never show its cancelled/success state during a new job.
      setAlbumExportReport(null);
      const arc: import("../bindings").AlbumArc = {
        kind: "preset",
        preset: albumArcKind,
      };
      const title = albumTitle.trim() || tracks[0]?.display_name || "Album";
      const plan = await api.planAlbum(
        title,
        analyses,
        durations,
        arc,
        albumIntensity,
        albumSampleRate,
        albumBitDepth,
      );
      const renderTracks: import("../lib/api").AlbumTrackRenderInput[] =
        plan.tracks.map((entry) => {
          const isOverride = overrideAlbum.has(entry.track_id);
          const settings = isOverride
            ? settingsMap[entry.track_id] ?? albumIntent
            : albumIntent;
          const sourceTrack = tracks.find((t) => t.id === entry.track_id);
          return {
            track_id: entry.track_id,
            source_path: sourceTrack?.path ?? "",
            settings,
            // D9 full sound exemption: the backend skips arc offset +
            // character bias for overridden tracks so the on-screen promise
            // ("its own settings will be applied at export") is kept.
            override_album: isOverride,
          };
        });
      // Repair R3: a plan that returns after a replacement is not rendered.
      if (!stillCurrent()) return;
      beginRenderCommand("album");
      began = true;
      const report = await api.renderAlbumPlan(plan, renderTracks, outputDir,
        ...exportApiArgs(exportEncoding(exportFormat, exportFormat === "mp3" ? mp3Bitrate : aacBitrate, vorbisQuality)));
      noteRenderReturned(report?.job_id);
      // Beta-fix S2: an album receipt for a replaced project is not shown.
      if (!stillCurrent()) return;
      setAlbumExportReport(report);
      if (isCancelledStatus(report.status)) {
        setRenderFeedback({
          kind: "album",
          message: cancelledRenderMessage("album"),
        });
      }
    } catch (err) {
      if (stillCurrent()) setError(messageOf(err));
    } finally {
      if (began) settleRenderCommand("album");
      else clearIncompleteRenderProgress("album");
      setCancelRequestedJobId(null);
      setAlbumRendering(false);
      releaseExport(owner);
    }
  }, [
    captureProject,
    claimExport,
    releaseExport,
    noteRenderReturned,
    exportFormat,mp3Bitrate,aacBitrate,vorbisQuality,
    tracks,
    analysisMap,
    settingsMap,
    albumIntent,
    overrideAlbum,
    albumArcKind,
    albumIntensity,
    albumTitle,
    albumSampleRate,
    albumBitDepth,
    clearIncompleteRenderProgress,
    beginRenderCommand,
    settleRenderCommand,
    refreshChangedSources,
  ]);

  /// Phase A3 — pick a delivery profile. Replaces lufs_offset_db /
  /// ceiling_dbtp / bit_depth at render time when non-`custom`. Picking
  /// `custom` doesn't touch the user's existing advanced fields.
  const setDeliveryProfile = useCallback(
    (profile: MasteringSettings["delivery_profile"]) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) =>
        applyDeliveryProfileSelection(prev, profile),
      );
    },
    [selectedTrackId, updateSettings],
  );

  const setLoudnessTarget = useCallback(
    (targetLufs: number | null) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) =>
        applyExplicitLoudnessTarget(prev, targetLufs),
      );
    },
    [selectedTrackId, updateSettings],
  );

  const setLoudnessTargetProfile = useCallback(
    (profileId: string) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) =>
        applyLoudnessTargetSelection(prev, profileId),
      );
    },
    [selectedTrackId, updateSettings],
  );

  const setDeliveryBitDepth = useCallback(
    (bitDepth: number | null) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) =>
        applyDeliveryBitDepthSelection(prev, bitDepth),
      );
    },
    [selectedTrackId, updateSettings],
  );

  const setDeliverySampleRate = useCallback(
    (sampleRate: number | null) => {
      if (!selectedTrackId) return;
      updateSettings(selectedTrackId, (prev) =>
        applyDeliverySampleRateSelection(prev, sampleRate),
      );
    },
    [selectedTrackId, updateSettings],
  );

  const updatePreview = useCallback(async () => {
    if (!selectedTrackId || !selectedTrack) return;
    if (!selectedAnalysis) {
      setError(MASTERED_REQUIRES_ANALYSIS_MESSAGE);
      return;
    }
    // Repair R9 (sweep): this preview belongs to the project open now.
    const stillCurrent = captureProject();
    setError(null);
    // A new bounce over the same file is analysed before it is rendered.
    const refreshed = await refreshChangedSources([selectedTrack]);
    if (!stillCurrent() || refreshed.get(selectedTrackId) === null) return;
    setIsRendering(true);
    setRenderFeedback(null);
    setCancelRequestedJobId(null);
    beginRenderCommand("preview");
    try {
      // Phase 5: Mastered playback runs through the live chain, so a "preview
      // render" no longer needs to swap the audio source. The button still
      // produces an offline WAV (useful when auditing the would-be master in
      // another player) and clears the stale flag for export bookkeeping.
      // WYSIWYG: the offline preview WAV runs the SAME adapted chain as export
      // and live audition. B2: the backend derives + injects the source profile
      // (keyed by track id) inside render_track_preview, so the FE just sends the
      // raw settings — no FE-side profile injection.
      const job = await api.renderTrackPreview(
        selectedTrackId,
        selectedTrack.path,
        auditionSettingsFor(selectedSettings),
      );
      noteRenderReturned(job?.job_id);
      // Beta-fix S2: a preview of a replaced project marks nothing fresh.
      if (!stillCurrent()) return;
      if (isCancelledStatus(job.status)) {
        setRenderFeedback({
          kind: "preview",
          message: cancelledRenderMessage("preview"),
        });
        return;
      }
      markFresh(selectedTrackId);
    } catch (err) {
      if (stillCurrent()) setError(messageOf(err));
    } finally {
      settleRenderCommand("preview");
      setCancelRequestedJobId(null);
      setIsRendering(false);
    }
  }, [
    selectedTrackId,
    selectedTrack,
    selectedAnalysis,
    selectedSettings,
    auditionSettingsFor,
    markFresh,
    beginRenderCommand,
    settleRenderCommand,
    noteRenderReturned,
    captureProject,
    refreshChangedSources,
  ]);

  const runExport = useCallback(
    async (exportSettings: MasteringSettings) => {
      if (!selectedTrackId || !selectedAnalysis) return;
      // The file version `selectedAnalysis` describes, as far as the
      // changed-source checks know at this click.
      const versionAtClick = sourceVersionOf(selectedTrackId);
      // Repair R4: one export at a time, from this click until this call
      // ends; a second click returns here without opening a dialog.
      const owner = claimExport();
      if (owner === null) return;
      // Repair R3: this export belongs to the project open at the click,
      // captured before the filename lookup and the save dialog.
      const stillCurrent = captureProject();
      setError(null);
      let began = false;
      try {
        if (!selectedTrack) return;
        const store = browserExportLocationStore();
        // Never suggest a name that already exists in the remembered export
        // dir — "exports never overwrite prior renders by default" is the
        // app's guard, not the OS replace prompt's. Backend picks the first
        // free <name>.wav / <name>-2.wav / …; any failure (or no remembered
        // dir yet) falls back to the base suggestion unchanged.
        const baseFilename = suggestedMasterFilename(selectedTrack).replace(/\.wav$/i,`.${exportFormat}`);
        const exportDir = lastExportDirectory(store, "track");
        const uniqueFilename = exportDir
          ? await Promise.resolve(
              api.suggestExportFilename?.(exportDir, baseFilename),
            )
              .then((name) => name || baseFilename)
              .catch(() => baseFilename)
          : baseFilename;
        const chosenPath = await save({
          defaultPath: defaultExportPath(store, "track", uniqueFilename),
          filters: [{ name: `${EXPORT_FORMATS[exportFormat].label} audio`, extensions: [EXPORT_FORMATS[exportFormat].extension] }],
        });
        // Repair R3: a save dialog answered after a project replacement starts
        // no render for the replaced project.
        if (!chosenPath || !stillCurrent()) return;
        const chosenOutputPath = ensureExportExtension(chosenPath, exportFormat);
        rememberExportDirectory(store, "track", chosenOutputPath);
        // A new bounce over the same file since its analysis: analyse it
        // first, so the master and its report are of the file on disk now.
        // (The engine holds the same lock for the master itself.)
        const refreshed = await refreshChangedSources([selectedTrack]);
        if (!stillCurrent()) return;
        // Also a change the window-focus check found while the save dialog
        // was open: this export's own `selectedAnalysis` predates it.
        const freshAnalysis = changedAnalysisSince(selectedTrackId, versionAtClick, refreshed);
        if (freshAnalysis === null) return;
        const sourceAnalysis = freshAnalysis ?? selectedAnalysis;
        const sourceFormat =
          tracksRef.current.find((t) => t.id === selectedTrackId)?.source_format ??
          selectedTrack.source_format ??
          "unknown";
        setIsExporting(true);
        setRenderFeedback(null);
        setCancelRequestedJobId(null);
        beginRenderCommand("master");
        began = true;
        // B2: the backend derives + injects the source profile inside
        // render_track_master (keyed by track id); the FE sends raw settings.
        const job = await api.renderTrackMaster(
          selectedTrackId,
          selectedTrack.path,
          exportSettings,
          chosenOutputPath,
          ...exportApiArgs(exportEncoding(exportFormat, exportFormat === "mp3" ? mp3Bitrate : aacBitrate, vorbisQuality)),
        );
        noteRenderReturned(job?.job_id);
        // Beta-fix S2: the file is written either way, but its receipt
        // describes a project that has since been replaced; do not show it.
        if (!stillCurrent()) return;
        if (isCancelledStatus(job.status)) {
          setRenderFeedback({
            kind: "master",
            message: cancelledRenderMessage("master"),
          });
          return;
        }
        // Repair R4: the file is written; only the report checks remain, and
        // Cancel cannot affect them.
        markRenderFinishing("master");
        const outputPath = job.output_paths[0] ?? "";
        // S6.4: the engine diverts to a `__{n}` sibling when the chosen file
        // already exists (never-overwrite, engine.rs explicit_output_path /
        // wav_writer finalize). Compare file NAMES rather than whole strings:
        // a divert only ever changes the name, and this must never fire on a
        // directory spelled differently but pointing at the same place.
        const chosenName = chosenOutputPath.split(/[\\/]/).pop() ?? chosenOutputPath;
        const savedName = outputPath.split(/[\\/]/).pop() ?? outputPath;
        const divertedFrom =
          outputPath && savedName !== chosenName ? chosenOutputPath : undefined;
        const report = buildExportReport({
          trackId: selectedTrackId,
          outputPath,
          job,
          sourceAnalysis,
          sourceFormat,
          exportSettings,
        });
        const checks = await api.runExportChecks(report, sourceAnalysis, exportSettings);
        if (!stillCurrent()) return;
        setLastExportReceipt({
          trackId: selectedTrackId,
          outputPath,
          checks,
          job,
          kind: "track",
          divertedFrom,
          // Beta-fix S4: this call's own values, as they were at submission.
          settings: exportSettings,
          // The song as the changed-source check left it: a bounce found
          // while the save dialog was open has its own length and format.
          track: tracksRef.current.find((t) => t.id === selectedTrackId) ?? selectedTrack,
          analysis: sourceAnalysis,
        });
      } catch (err) {
        if (stillCurrent()) setError(messageOf(err));
      } finally {
        if (began) settleRenderCommand("master");
        else clearIncompleteRenderProgress("master");
        setCancelRequestedJobId(null);
        // Only the owning call reaches here, so only it clears the busy state.
        setIsExporting(false);
        releaseExport(owner);
      }
    },
    [selectedTrackId, selectedAnalysis, selectedTrack, clearIncompleteRenderProgress, beginRenderCommand, settleRenderCommand,exportFormat,mp3Bitrate,aacBitrate,vorbisQuality,captureProject,noteRenderReturned,claimExport,releaseExport,markRenderFinishing,refreshChangedSources],
  );

  const exportMaster = useCallback(
    () => runExport(selectedSettings),
    [runExport, selectedSettings],
  );

  const exportStandardMaster = useCallback(
    () => runExport(standardExportSettings(selectedSettings)),
    [runExport, selectedSettings],
  );

  const cancelActiveRender = useCallback(async () => {
    const jobId = renderProgress?.job_id;
    // Repair R4: a written file's report checks cannot be cancelled.
    // Repair R10: nor can any render whose command has already returned.
    if (
      !jobId ||
      renderProgress?.finishing ||
      returnedRenderJobs.current.has(jobId) ||
      cancelRequestedJobId === jobId
    ) {
      return;
    }
    // Repair R9 (sweep): a failed cancel reports into the project it was for.
    const stillCurrent = captureProject();
    setCancelRequestedJobId(jobId);
    try {
      await api.cancelRender(jobId);
    } catch (err) {
      setCancelRequestedJobId((prev) => (prev === jobId ? null : prev));
      if (stillCurrent()) setError(messageOf(err));
    }
  }, [renderProgress?.job_id, renderProgress?.finishing, cancelRequestedJobId, captureProject]);

  const playWithKind = useCallback(
    async (
      kind: PlaybackKindUI,
      positionSec: number,
      // A caller that has just asked `refreshChangedSources` passes its answer.
      refreshedByCaller?: Map<TrackId, AnalysisResult | null>,
    ) => {
      if (!selectedTrack || !selectedTrackId) return;
      const stillCurrent = captureProject();
      // Every load of a song goes through here. A new bounce over the same
      // file is analysed before it plays, so what plays is the new file with
      // its own level and tone profile.
      const versionAtCall = sourceVersionOf(selectedTrackId);
      const refreshed = refreshedByCaller ?? (await refreshChangedSources([selectedTrack]));
      if (!stillCurrent()) return;
      // Also a change another check found while this one waited behind it.
      const freshAnalysis = changedAnalysisSince(selectedTrackId, versionAtCall, refreshed);
      // The file is read by the load below: at this version or a later one.
      const versionLoaded = sourceVersionOf(selectedTrackId);
      if (kind === "source") {
        await api.playTrack(selectedTrackId, selectedTrack.path, positionSec);
      } else {
        // The new file could not be analysed: the error is already shown.
        if (freshAnalysis === null) return;
        if (!selectedAnalysis && !freshAnalysis) {
          throw new Error(MASTERED_REQUIRES_ANALYSIS_MESSAGE);
        }
        // Phase 5: mastered playback streams the source through the live DSP
        // chain — no offline render required, settings changes are audible
        // immediately via updateChain.
        //
        // Inject source-LUFS so Volume Match resolves to the proper
        // "match the source's measured loudness" path on the first chain
        // build.
        try {
          await api.playMaster(
            selectedTrackId,
            selectedTrack.path,
            withSourceLufs(selectedTrackId, selectedSettings, freshAnalysis),
            positionSec,
            effectivePreviewLanding(),
            // B2: album mode is non-adaptive. The backend caches this and reuses
            // it for the settings-only update_chain dispatches that follow.
            mode === "album",
            ...previewEncodingArgs(previewEncoding),
          );
        } catch (err) {
          throw new Error(playbackErrorMessage(err, kind));
        }
      }
      if (!stillCurrent()) {
        // Repair R3: a play request from the replaced project answered after
        // the replacement. The replacement already stopped the old audio and
        // the new project may be playing now, so this late answer changes
        // nothing: no global stop (that used to stop the new project's
        // playback) and no transport state.
        return;
      }
      loadedSourceVersion.current.set(selectedTrackId, versionLoaded);
      setLoadedKindByTrack((prev) => ({ ...prev, [selectedTrackId]: kind }));
      setPlaybackDeviceLost(null);
      setTransport((t) => ({ ...t, deviceLost: false }));
    },
    [
      selectedTrack,
      selectedTrackId,
      selectedSettings,
      selectedAnalysis,
      withSourceLufs,
      mode,
      effectivePreviewLanding,
      previewEncoding,
      captureProject,
      refreshChangedSources,
      sourceVersionOf,
      changedAnalysisSince,
    ],
  );

  // The window-focus check found the selected song bounced over while it is
  // playing: play the new file from the same spot (the same swap as an
  // Original/Mastered flip), now that its fresh analysis is in.
  useEffect(() => {
    if (!changedSourceReload) return;
    setChangedSourceReload(null);
    if (!selectedTrackId || !changedSourceReload.includes(selectedTrackId)) return;
    if (loadedTrackId !== selectedTrackId || !transport.isPlaying) return;
    // The same spot, or the start when the new file ends before it.
    const position = estimatedPlaybackPositionSec();
    const duration = selectedTrack?.duration_seconds ?? Infinity;
    void playWithKind(
      transport.playbackKind,
      isPausedAtEffectiveEnd(position, duration, false) ? 0 : position,
    ).catch((err) => setError(messageOf(err)));
  }, [
    changedSourceReload,
    selectedTrackId,
    selectedTrack?.duration_seconds,
    loadedTrackId,
    transport.isPlaying,
    transport.playbackKind,
    playWithKind,
    estimatedPlaybackPositionSec,
  ]);

  const togglePlay = useCallback(async () => {
    if (!selectedTrack || !selectedTrackId) return;
    // Repair R9: a request from a replaced project that answers late, with
    // success or failure, changes nothing in the new project.
    const stillCurrent = captureProject();
    setError(null);
    try {
      const loadedCorrectTrack = loadedTrackId === selectedTrackId;
      const loadedCorrectKind = loadedKindByTrack[selectedTrackId] === transport.playbackKind;
      // Detect end-of-track: when a song finishes the sink empties but the
      // backend still reports is_loaded=true, so the previous code path
      // called resumePlayback() on a dead sink and nothing happened.  If
      // the playhead is at (or essentially at) the duration AND we're not
      // currently playing, treat this as "re-load and play from start".
      const duration = selectedTrack.duration_seconds ?? Infinity;
      const isAtEnd = isPausedAtEffectiveEnd(
        transport.currentTimeSec,
        duration,
        transport.isPlaying,
      );
      if (!loadedCorrectTrack || !loadedCorrectKind || isAtEnd) {
        const startPosition =
          isAtEnd || !loadedCorrectTrack ? 0 : transport.currentTimeSec;
        await playWithKind(transport.playbackKind, startPosition);
      } else if (transport.isPlaying) {
        await api.pausePlayback();
      } else {
        // Paused on this song. Resume, unless its file was bounced over
        // meanwhile: the paused audio is then the old mix, and the new file
        // is loaded at the same spot.
        const refreshed = await refreshChangedSources([selectedTrack]);
        if (!stillCurrent()) return;
        // Changed, by this check or by one this Play waited behind (the
        // window-focus check, whose answer this Play's own state predates):
        // the engine's loaded audio is then an older version of the file.
        const loadedVersion = loadedSourceVersion.current.get(selectedTrackId) ?? 0;
        if (refreshed.has(selectedTrackId) || loadedVersion !== sourceVersionOf(selectedTrackId)) {
          const answer = refreshed.has(selectedTrackId)
            ? refreshed
            : new Map([
                [selectedTrackId, sourceChanges.current.get(selectedTrackId)?.analysis ?? null],
              ]);
          // The same spot, or the start when the new file ends before it.
          const newDuration =
            tracksRef.current.find((t) => t.id === selectedTrackId)?.duration_seconds ?? Infinity;
          const position = isPausedAtEffectiveEnd(transport.currentTimeSec, newDuration, false)
            ? 0
            : transport.currentTimeSec;
          await playWithKind(transport.playbackKind, position, answer);
          return;
        }
        await api.resumePlayback();
        if (!stillCurrent()) return;
        setPlaybackDeviceLost(null);
        setTransport((t) => ({ ...t, deviceLost: false }));
      }
    } catch (err) {
      if (stillCurrent()) setError(messageOf(err));
    }
  }, [
    selectedTrack,
    selectedTrackId,
    loadedTrackId,
    loadedKindByTrack,
    transport.playbackKind,
    transport.isPlaying,
    transport.currentTimeSec,
    playWithKind,
    captureProject,
    refreshChangedSources,
  ]);

  // Spacebar = toggle play/pause anywhere the app is focused (DAW-style
  // transport). Only skip when the user is actually typing TEXT — the
  // preset-name field, a textarea, or a contenteditable — so a literal space
  // still types (Phase 12.1 Dan feedback flagged that as mandatory). Number/
  // range inputs (knobs), selects, and buttons don't need space for entry, so
  // it drives play/stop there too; previously focus parking on a knob or the
  // Delivery Profile select swallowed it, which made play feel waveform-only.
  // Checkboxes and radios are the one carve-out (owner decision 2026-08-25):
  // Space is the ONLY keyboard way to toggle them, so a keyboard user could
  // never flip Link Stereo while Space was transport-everywhere. There the
  // native toggle wins and transport stays untouched. An open modal dialog
  // keeps Space for its own focused button (2026-09-22 review).
  // preventDefault stops page scroll and the focused control's own space action.
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.code !== "Space" && e.key !== " ") return;
      if (isModalDialogOpen()) return;
      const target = e.target as HTMLElement | null;
      const tag = target?.tagName;
      const inputType = (target as HTMLInputElement | null)?.type;
      if (tag === "INPUT" && (inputType === "checkbox" || inputType === "radio")) {
        return;
      }
      const isTextEntry =
        tag === "TEXTAREA" ||
        (target?.isContentEditable ?? false) ||
        (tag === "INPUT" && inputType !== "range" && inputType !== "number");
      if (isTextEntry) return;
      e.preventDefault();
      void togglePlay();
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [togglePlay]);

  // Phase 7.4 — Ctrl/Cmd+Z = undo, Ctrl/Cmd+Shift+Z (or Ctrl/Cmd+Y) = redo.
  // Skips when focus is in a text-editable field so the system-native
  // undo in those inputs still works, and while a modal dialog is open so
  // settings never change unseen behind it.
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      const isCtrl = e.ctrlKey || e.metaKey;
      if (!isCtrl) return;
      if (isModalDialogOpen()) return;
      const target = e.target as HTMLElement | null;
      const tag = target?.tagName;
      const isTextField =
        tag === "TEXTAREA" ||
        (tag === "INPUT" &&
          (target as HTMLInputElement | null)?.type !== "range") ||
        (target?.isContentEditable ?? false);
      if (isTextField) return;
      const key = e.key.toLowerCase();
      if (key === "z") {
        e.preventDefault();
        if (e.shiftKey) redo();
        else undo();
      } else if (key === "y") {
        e.preventDefault();
        redo();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [undo, redo]);

  const setPlaybackKind = useCallback(
    async (kind: PlaybackKindUI) => {
      if (!selectedTrackId) return;
      if (kind === "master" && !selectedAnalysis) {
        setError(MASTERED_REQUIRES_ANALYSIS_MESSAGE);
        return;
      }
      const requestId = playbackKindRequestRef.current + 1;
      playbackKindRequestRef.current = requestId;
      setTransport((t) => ({ ...t, playbackKind: kind }));
      // Mid-playback swap: only call backend play methods while audio is
      // actively running. A loaded-but-paused track should let the user choose
      // Original/Mastered without starting transport.
      if (loadedTrackId === selectedTrackId && transport.isPlaying) {
        setError(null);
        try {
          await playWithKind(kind, estimatedPlaybackPositionSec());
        } catch (err) {
          if (playbackKindRequestRef.current === requestId) {
            setError(messageOf(err));
          }
        }
      }
    },
    [
      selectedTrackId,
      selectedAnalysis,
      loadedTrackId,
      transport.isPlaying,
      estimatedPlaybackPositionSec,
      playWithKind,
    ],
  );

  const seek = useCallback(
    async (positionSec: number) => {
      if (!selectedTrack) return;
      // Repair R9 (sweep): a late failure reports only into this project.
      const stillCurrent = captureProject();
      const clamped = Math.max(0, positionSec);
      lastPlaybackTickRef.current = {
        trackId: selectedTrack.id,
        positionSec: clamped,
        isPlaying: transport.isPlaying,
        receivedAtMs: Date.now(),
      };
      setTransport((t) => ({ ...t, currentTimeSec: clamped }));
      // If the track ran to the end the sink is empty and seekPlayback is a
      // no-op on the backend. Re-prepare the source at the click position
      // so the next play actually starts from the new playhead.
      const duration = selectedTrack.duration_seconds ?? Infinity;
      const wasAtEnd = isPausedAtEffectiveEnd(
        transport.currentTimeSec,
        duration,
        transport.isPlaying,
      );
      if (loadedTrackId === selectedTrack.id) {
        try {
          if (wasAtEnd) {
            // Re-prep at the new offset (this also unpauses; the user
            // intends "play from here" after a finish).
            await playWithKind(transport.playbackKind, clamped);
          } else {
            await api.seekPlayback(clamped);
          }
        } catch (err) {
          if (stillCurrent()) setError(messageOf(err));
        }
      }
    },
    [selectedTrack, loadedTrackId, transport.currentTimeSec, transport.isPlaying, transport.playbackKind, playWithKind, captureProject],
  );

  const returnToStart = useCallback(async () => {
    if (!selectedTrack) return;
    const id = selectedTrack.id;
    // Repair R9 (sweep): the track id alone is not enough (a new project can
    // reuse it); the project must be the same too.
    const stillCurrent = captureProject();
    const sameTrack = () => stillCurrent() && selectedTrackIdRef.current === id;
    try {
      // Disarm first so the seek cannot be clamped back into the region.
      // Keep the drawn region available for the next explicit Loop action.
      if (transport.loop) await api.setLoopRegion(null);
      if (!sameTrack()) return;
      if (loadedTrackId === id) {
        if (isPausedAtEffectiveEnd(transport.currentTimeSec, selectedTrack.duration_seconds ?? Infinity, transport.isPlaying)) {
          await api.stopPlayback();
          if (!sameTrack()) return;
          setLoadedTrackId(null);
        } else {
          await api.seekPlayback(0);
        }
      }
      if (!sameTrack()) return;
      lastPlaybackTickRef.current = { trackId:id, positionSec:0, isPlaying:transport.isPlaying, receivedAtMs:Date.now() };
      setTransport(t => ({ ...t, currentTimeSec:0, loop:false }));
    } catch (err) { if (stillCurrent()) setError(messageOf(err)); }
  }, [selectedTrack, loadedTrackId, transport.currentTimeSec, transport.isPlaying, transport.loop, captureProject]);

  const toggleLoop = useCallback(async () => {
    // Arming requires a drawn region — the same rule that disables the loop
    // button. Guarded here (not per caller) so the L shortcut can't arm an
    // invisible loop that springs to life when a region is drawn later
    // (2026-08-20 adversarial review). Disarming is always allowed.
    if (!transport.loop && !selectedRegion) return;
    // Repair R9 (sweep): a late refusal rolls back only this project's flag.
    const stillCurrent = captureProject();
    const nextLoop = !transport.loop;
    setTransport((t) => ({ ...t, loop: nextLoop }));
    try {
      if (nextLoop && selectedRegion) {
        await api.setLoopRegion(selectedRegion);
      } else {
        await api.setLoopRegion(null);
      }
    } catch (err) {
      if (!stillCurrent()) return;
      // Roll the optimistic flip back — the UI must not claim a loop state
      // the backend refused.
      setTransport((t) => ({ ...t, loop: !nextLoop }));
      setError(messageOf(err));
    }
  }, [transport.loop, selectedRegion, captureProject]);

  // Pass 4 (2026-08-19) — transport keys beyond Space. Catalogue + target
  // rules live in lib/shortcuts.ts (shared with the `?` overlay):
  //   ← / →        seek ±5 s (Shift: ±30 s)      Home  jump to 0
  //   A            flip Original / Mastered       L     toggle loop (Advanced)
  // All yield to text entry; seek/A/L also yield to focused value controls
  // (knob range inputs, number fields, selects) where arrows and letters
  // already mean something. All of them stay out of an open modal dialog.
  // No modifiers — Ctrl/Cmd combos belong to the undo handler below.
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      if (isModalDialogOpen()) return;
      if (isTextEntryTarget(e.target) || isValueControlTarget(e.target)) return;
      if (!selectedTrack) return;
      const key = e.key;
      if (key === "ArrowLeft" || key === "ArrowRight") {
        e.preventDefault();
        const step = e.shiftKey ? SEEK_STEP_LARGE_SEC : SEEK_STEP_SEC;
        const delta = key === "ArrowRight" ? step : -step;
        const duration = selectedTrack.duration_seconds;
        const next = Math.max(0, estimatedPlaybackPositionSec() + delta);
        void seek(Number.isFinite(duration) ? Math.min(next, duration as number) : next);
        return;
      }
      if (key === "Home") {
        e.preventDefault();
        void returnToStart();
        return;
      }
      const lower = key.length === 1 ? key.toLowerCase() : key;
      if (lower === "a") {
        e.preventDefault();
        void setPlaybackKind(transport.playbackKind === "master" ? "source" : "master");
        return;
      }
      if (lower === "l") {
        // Standard (forced WYSIWYG) has no loop UI; a hidden loop there is
        // exactly what F3 removed. Advanced only.
        if (forceWysiwygRef.current) return;
        e.preventDefault();
        void toggleLoop();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [
    selectedTrack,
    estimatedPlaybackPositionSec,
    seek,
    returnToStart,
    setPlaybackKind,
    transport.playbackKind,
    toggleLoop,
  ]);

  // F3 (owner smoke): looping is Advanced-only, but the armed state used to
  // survive a switch to Standard — which has no loop UI at all, leaving a
  // hidden backend loop silently wrapping playback. Standard entry disarms
  // loop + the backend region; the per-track region memory is kept so
  // re-entering Advanced shows the region again (re-arm is explicit).
  const disarmLoop = useCallback(async () => {
    // Repair R9 (sweep): a late failure reports only into this project.
    const stillCurrent = captureProject();
    setTransport((t) => (t.loop ? { ...t, loop: false } : t));
    try {
      await api.setLoopRegion(null);
    } catch (err) {
      if (stillCurrent()) setError(messageOf(err));
    }
  }, [captureProject]);

  const setRegion = useCallback(
    async (region: LoopRegion) => {
      if (!selectedTrackId) return;
      const stillCurrent = captureProject();
      setRegionByTrack((prev) => ({ ...prev, [selectedTrackId]: region }));
      if (transport.loop) {
        try {
          await api.setLoopRegion(region);
        } catch (err) {
          if (stillCurrent()) setError(messageOf(err));
        }
      }
    },
    [selectedTrackId, transport.loop, captureProject],
  );

  const clearRegion = useCallback(async () => {
    if (!selectedTrackId) return;
    const stillCurrent = captureProject();
    setRegionByTrack((prev) => {
      const next = { ...prev };
      delete next[selectedTrackId];
      return next;
    });
    if (transport.loop) {
      try {
        await api.setLoopRegion(null);
      } catch (err) {
        if (stillCurrent()) setError(messageOf(err));
      }
    }
  }, [selectedTrackId, transport.loop, captureProject]);

  const setVolumeMatch = useCallback(
    (on: boolean) => {
      // Update the ref synchronously BEFORE setTransport / updateSettings
      // fire. The ref is what `withSourceLufs` reads when wrapping the
      // settings payload for the audio chain — without this synchronous
      // write, the override below would clobber the new VM value back to
      // the prior transport.volumeMatch (React batches setTransport, so
      // the deferred-effect-driven ref update lands one tick later).
      volumeMatchRef.current = on;
      if (on) {
        exportLufsPreviewRef.current = false;
      }
      setTransport((t) => ({
        ...t,
        volumeMatch: on,
        exportLufsPreview: on ? false : t.exportLufsPreview,
      }));
      // Route through updateSettings so the DSP chain picks up the change
      // (live for Mastered playback via api.updateChain, persisted to
      // settingsMap or albumIntent depending on mode). Source playback is
      // unaffected — it never goes through the chain.
      if (selectedTrackId) {
        updateSettings(selectedTrackId, (prev) => ({
          ...prev,
          volume_match: on,
        }));
      }
    },
    [selectedTrackId, updateSettings],
  );

  const setExportLufsPreview = useCallback(
    (on: boolean) => {
      exportLufsPreviewRef.current = on;
      if (on) {
        volumeMatchRef.current = false;
      }
      setTransport((t) => ({
        ...t,
        volumeMatch: on ? false : t.volumeMatch,
        exportLufsPreview: on,
      }));
      if (
        shouldPushLiveChainForSettingsEdit({
          trackId: selectedTrackId,
          editingAlbumIntent: mode === "album" && !selectedIsOverriding,
          loadedTrackId,
          loadedKindByTrack,
          overrideAlbum,
        })
      ) {
        // Route through the same gated dispatcher as live edits — if a
        // sweep is in flight, this toggle merges into the latest-wins
        // pending slot instead of slipping in out of order. Push the
        // EFFECTIVE landing (not the raw `on`): exportLufsPreviewRef was
        // already set to `on` above, so effectivePreviewLanding() reflects
        // this toggle while still ORing in the forced-WYSIWYG (Standard)
        // flag. Pushing raw `on` would drop Standard's landing when the
        // user toggle goes off.
        sendUpdateChain(withSourceLufs(selectedTrackId, selectedSettings), effectivePreviewLanding());
      }
    },
    [
      mode,
      selectedIsOverriding,
      selectedTrackId,
      loadedTrackId,
      loadedKindByTrack,
      overrideAlbum,
      selectedSettings,
      withSourceLufs,
      sendUpdateChain,
      effectivePreviewLanding,
    ],
  );

  const setForceWysiwyg = useCallback(
    (on: boolean) => {
      forceWysiwygRef.current = on;
      setForceWysiwygState(on);
      // Re-land the live chain if a master is currently auditioning, so
      // entering/leaving Standard mid-playback recomputes the landing.
      if (
        shouldPushLiveChainForSettingsEdit({
          trackId: selectedTrackId,
          editingAlbumIntent: mode === "album" && !selectedIsOverriding,
          loadedTrackId,
          loadedKindByTrack,
          overrideAlbum,
        })
      ) {
        sendUpdateChain(withSourceLufs(selectedTrackId, selectedSettings), effectivePreviewLanding());
      }
    },
    [
      mode,
      selectedIsOverriding,
      selectedTrackId,
      loadedTrackId,
      loadedKindByTrack,
      overrideAlbum,
      selectedSettings,
      withSourceLufs,
      sendUpdateChain,
      effectivePreviewLanding,
    ],
  );

  const previousPreviewEncoding = useRef(previewEncoding);
  useEffect(() => {
    if (previousPreviewEncoding.current === previewEncoding) return;
    previousPreviewEncoding.current = previewEncoding;
    if (shouldPushLiveChainForSettingsEdit({trackId:selectedTrackId,
      editingAlbumIntent:mode === "album" && !selectedIsOverriding, loadedTrackId, loadedKindByTrack, overrideAlbum})) {
      sendUpdateChain(withSourceLufs(selectedTrackId,selectedSettings),effectivePreviewLanding());
    }
  },[previewEncoding,selectedTrackId,mode,selectedIsOverriding,loadedTrackId,loadedKindByTrack,overrideAlbum,
    sendUpdateChain,withSourceLufs,selectedSettings,effectivePreviewLanding]);

  useEffect(() => {
    const enabled=transport.exportLufsPreview || (forceWysiwyg && !transport.volumeMatch);
    if (!enabled || !selectedTrack || !selectedAnalysis || !api.preparePreviewLevel) {
      setPreviewPreparing(false);
      return;
    }
    let active=true;
    const requestId=`preview-${Date.now()}-${Math.random()}`;
    setPreviewPreparing(true);
    // Beta-fix S3: prepare the level of what is actually auditioned (in
    // Standard, the Standard recipe), not the raw stored settings.
    const prepared = forceWysiwyg && mode !== "album" ? standardAuditionSettings(selectedSettings) : selectedSettings;
    const timer=setTimeout(() => {
      void api.preparePreviewLevel(requestId,selectedTrack.id,selectedTrack.path,prepared,mode === "album",...previewEncodingArgs(previewEncoding))
        .catch(err => { if(active) console.warn("Preview level preparation failed",err); })
        .finally(() => { if(active) setPreviewPreparing(false); });
    },180);
    return () => {
      active=false; clearTimeout(timer);
      void api.cancelPreviewPreparation?.(requestId).catch(() => {});
    };
  },[selectedTrack?.id,selectedTrack?.path,selectedAnalysis,selectedSettings,mode,transport.exportLufsPreview,transport.volumeMatch,forceWysiwyg,previewEncoding]);

  // Auto gain staging's line for the selected song (plan Slice 6). The same
  // shared permit and backend cache as the live chain, so the line shows
  // exactly what audition applies and an export resolves. `Measuring` from
  // the moment the settings change until the backend answers. A superseded
  // or cancelled request answers `null`, not an error, so a rejection is a
  // real failure for these settings (the file moved, would not decode or
  // resolve): the line then says there is no usable measurement (V10), never
  // the previous settings' numbers, and the next settings change tries again.
  //
  // The line's request and the live chain share one worker ticket (the
  // 2026-12-08 review's `perf-3`). While the live chain is working on this
  // song (its line reads measuring or refining) no request is sent from
  // here: it would ask for the answer the live chain is about to report, and
  // could take the ticket ahead of the sound. Once the live line has settled,
  // or there is none (Original, stopped, not loaded), the line is asked for
  // as before; settled, that is a read of the shared cache, which needs no
  // ticket. A request already running for the very same question is left to
  // finish when the live chain takes over: its answer goes into the cache
  // the live chain reads, and stopping it would only start that work again.
  //
  // The live line counts only while the loaded audio is the current version
  // of the file (0.9.5, `a2806de`). After a new bounce was found and before
  // the song is loaded again, the engine's line describes the old mix: the
  // line for the file on disk is then asked for here and shown, until the
  // next Play loads it. Both versions change together with state the render
  // already follows (the fresh analysis, the loaded kind).
  const loadedAudioIsCurrent =
    selectedTrackId !== null &&
    (loadedSourceVersion.current.get(selectedTrackId) ?? 0) === sourceVersionOf(selectedTrackId);
  const liveGainStaging =
    autoGainStagingLive &&
    selectedTrackId !== null &&
    autoGainStagingLive.track_id === selectedTrackId &&
    loadedTrackId === selectedTrackId &&
    loadedAudioIsCurrent
      ? autoGainStagingLive.readout
      : null;
  const liveGainStagingBusy =
    liveGainStaging !== null &&
    (liveGainStaging.state === "measuring" || liveGainStaging.state === "estimated");
  const readoutQuestion = [selectedTrack?.id, selectedTrack?.path, selectedAnalysis, selectedSettings, mode, previewEncoding];
  const readoutQuestionRef = useRef(readoutQuestion);
  readoutQuestionRef.current = readoutQuestion;
  // The request the engine is answering now, and the question it was sent for.
  const readoutInFlightRef = useRef<{ requestId: string; asked: unknown[] } | null>(null);
  // The question the stored answer (`autoGainStagingReadout`) belongs to.
  const readoutAnsweredRef = useRef<unknown[] | null>(null);
  if (autoGainStagingReadout === null) readoutAnsweredRef.current = null;
  useEffect(() => {
    const question = readoutQuestionRef.current;
    const inFlight = readoutInFlightRef.current;
    const stillAsked =
      inFlight !== null && inFlight.asked.every((value, index) => value === question[index]);
    if (inFlight && !stillAsked) {
      // Superseded: nobody asks that question now.
      readoutInFlightRef.current = null;
      void api.cancelAutoGainStagingReadout?.(inFlight.requestId).catch(() => {});
    }
    const enabled = selectedSettings?.advanced.auto_gain_staging?.enabled === true;
    if (!enabled || !selectedTrack || !selectedAnalysis || !api.autoGainStagingReadout) {
      setAutoGainStagingMeasuring(false);
      return;
    }
    // Already answered (the live chain went busy and settled again without
    // the question changing): the answer stands, as it did before `perf-3`.
    const answered = readoutAnsweredRef.current;
    if (answered && answered.every((value, index) => value === question[index])) {
      setAutoGainStagingMeasuring(false);
      return;
    }
    // Unanswered from here on. The flag stays up while the live chain is
    // busy too, so the previous settings' answer is never shown for a frame
    // when the live line goes away mid-measurement.
    setAutoGainStagingMeasuring(true);
    if (stillAsked || liveGainStagingBusy) return;
    const trackId = selectedTrack.id;
    const requestId = `gain-staging-${Date.now()}-${Math.random()}`;
    const timer = setTimeout(() => {
      readoutInFlightRef.current = { requestId, asked: question };
      const current = () => readoutInFlightRef.current?.requestId === requestId;
      void api.autoGainStagingReadout(requestId, trackId, selectedTrack.path, selectedSettings, mode === "album", ...previewEncodingArgs(previewEncoding))
        .then((readout) => {
          if (!current()) return;
          // `null`: the engine dropped the request as superseded. Not an answer.
          if (readout) readoutAnsweredRef.current = question;
          setAutoGainStagingReadout({ trackId, readout });
        })
        .catch((err) => {
          if (!current()) return;
          console.warn("Auto gain staging readout failed", err);
          readoutAnsweredRef.current = question;
          setAutoGainStagingReadout({ trackId, readout: { state: "unusable" } });
        })
        .finally(() => {
          if (!current()) return;
          readoutInFlightRef.current = null;
          setAutoGainStagingMeasuring(false);
        });
    }, 180);
    return () => clearTimeout(timer);
  },[selectedTrack?.id,selectedTrack?.path,selectedAnalysis,selectedSettings,mode,previewEncoding,liveGainStagingBusy]);
  // Leaving the screen stops a request still running.
  useEffect(() => () => {
    const inFlight = readoutInFlightRef.current;
    readoutInFlightRef.current = null;
    if (inFlight) void api.cancelAutoGainStagingReadout?.(inFlight.requestId).catch(() => {});
  }, []);

  const clearError = useCallback(() => setError(null), []);
  const clearProjectFeedback = useCallback(() => setProjectFeedback(null), []);
  const clearPlaybackDeviceLost = useCallback(() => {
    // Clear the backend latch FIRST: MarkDeviceLost paused the sink and set
    // a persistent device_lost bit that every 50 ms tick mirrors, so a
    // local-only clear was revived by the next tick (owner smoke F7 —
    // "could not click dismiss, the dialogue didn't go away"). Fire and
    // forget; a failed IPC just means the banner legitimately returns.
    void api.clearDeviceLost().catch(() => {});
    setPlaybackDeviceLost(null);
    setTransport((t) => ({ ...t, deviceLost: false }));
  }, []);
  const clearExportReceipt = useCallback(() => setLastExportReceipt(null), []);

  const saveUserPreset = useCallback(
    async (name: string): Promise<boolean> => {
      const trimmed = name.trim();
      if (!trimmed) {
        setError("Preset name cannot be empty");
        return false;
      }
      setSavingPreset(true);
      setError(null);
      try {
        const kind: PresetKind = mode === "album" ? "album" : "track";
        const base = followingAlbumIntent ? albumIntent : selectedSettings;
        // A preset is a tonal recipe — strip transport/session state so it's
        // portable across tracks: source_lufs_integrated is frontend-injected
        // per-track (re-injected on the next chain update), and Volume Match is
        // a transport preference, not a preset value. applyUserPreset likewise
        // preserves the current VM toggle rather than taking the preset's.
        const snapshot = {
          ...base,
          source_lufs_integrated: null,
          volume_match: false,
        };
        const created = await api.saveUserPreset(trimmed, kind, snapshot);
        setUserPresets((prev) => [...prev, created]);
        return true;
      } catch (err) {
        setError(messageOf(err));
        return false;
      } finally {
        setSavingPreset(false);
      }
    },
    [mode, followingAlbumIntent, albumIntent, selectedSettings],
  );

  const deleteUserPreset = useCallback(async (id: string) => {
    try {
      await api.deleteUserPreset(id);
      setUserPresets((prev) => prev.filter((p) => p.id !== id));
    } catch (err) {
      setError(messageOf(err));
    }
  }, []);

  const applyUserPreset = useCallback(
    (preset: UserPreset) => {
      commitToHistory();
      const editingAlbumIntent = mode === "album" && !selectedIsOverriding;
      // Volume Match is a transport preference, not part of a preset — keep
      // the user's current monitoring toggle instead of the preset's value.
      const currentVolumeMatch = editingAlbumIntent
        ? albumIntent?.volume_match ?? false
        : selectedSettings.volume_match;
      // A Smart Match reference belongs to the song, not the preset (M12):
      // keep the current one, whatever the preset carries.
      const currentSmartMatch = editingAlbumIntent
        ? albumIntent?.advanced.smart_match
        : selectedSettings.advanced.smart_match;
      const applied = {
        ...presetSettingsKeepingSmartMatch(preset.settings, currentSmartMatch),
        volume_match: currentVolumeMatch,
      };
      if (editingAlbumIntent) {
        // Apply to album intent.
        setAlbumIntent(applied);
      } else if (selectedTrackId) {
        setSettingsMap((prev) => ({
          ...prev,
          [selectedTrackId]: applied,
        }));
        markStale(selectedTrackId);
      }
      // Push to live chain if currently playing the affected master. Same
      // shared predicate as settings edits, so Source and unknown loaded-kind
      // cases stay consistent across presets, undo/redo, and sliders.
      const shouldPush = shouldPushLiveChainForSettingsEdit({
        trackId: selectedTrackId,
        editingAlbumIntent,
        loadedTrackId,
        loadedKindByTrack,
        overrideAlbum,
      });
      if (shouldPush) {
        sendUpdateChain(
          withSourceLufs(selectedTrackId, applied),
          effectivePreviewLanding(),
        );
      }
    },
    [
      mode,
      selectedIsOverriding,
      selectedTrackId,
      markStale,
      loadedKindByTrack,
      loadedTrackId,
      overrideAlbum,
      commitToHistory,
      withSourceLufs,
      sendUpdateChain,
      albumIntent,
      selectedSettings,
      effectivePreviewLanding,
    ],
  );

  // Phase 12.2 P3 — explicit Save As / Open Project for .ams.json files.
  // Autosave still runs every 1.5 s into app_data/session.json; these flows
  // let the user park a named snapshot anywhere on disk and reload it.
  //
  // Ctrl+S (owner request, 2026-12-01): one writer for Save and Save As.
  // `chooseFile` asks for a file (Save As, the floppy button, Ctrl+Shift+S);
  // otherwise it writes over the current project file, asking only when the
  // project has none. One save at a time: while a save is in its dialog or
  // its write, another save does nothing, so two writes never overlap on one
  // file. A save belongs to the project open when it was asked for: the
  // snapshot is taken then, and if another project is opened meanwhile the
  // chosen file is still written (it was asked for) but does not become the
  // new project's file, and nothing about it is shown in the new project.
  // Project basics B2: resolves true only when the file was written and the
  // project is still the one open (the unsaved-changes prompt goes ahead
  // only then); a dismissed dialog, a failure or a second save in flight is
  // false.
  const saveInFlight = useRef(false);
  const writeProject = useCallback(
    async (chooseFile: boolean): Promise<boolean> => {
      if (saveInFlight.current) return false;
      saveInFlight.current = true;
      const stillCurrent = captureProject();
      try {
        // Built inside the `try`: a throw here must not leave `saveInFlight`
        // stuck (that would silently turn every later save into nothing).
        const state = buildProjectState({
          mode,
          tracks,
          settingsMap,
          albumIntent,
          albumArcKind,
          albumIntensity,
          albumTitle,
          albumSampleRate,
          albumBitDepth,
          overrideAlbum,
          selectedTrackId,
          viewByTrackId,
        });
        let path = chooseFile ? null : currentProjectFile.current;
        if (path === null) {
          const defaultName =
            (selectedTrack?.display_name ?? "untitled-project").replace(
              /[^a-z0-9-_]+/gi,
              "_",
            ) + ".ams.json";
          path = await save({
            defaultPath: defaultName,
            filters: [
              {
                name: "YES Master project",
                extensions: ["ams.json", "json"],
              },
            ],
          });
          if (!path) {
            if (stillCurrent()) {
              setProjectFeedback({ tone: "info", message: "Save project canceled." });
            }
            return false;
          }
        }
        await api.saveProject(path, state);
        if (!stillCurrent()) return false;
        currentProjectFile.current = path;
        // Project basics B1: what was written is now what counts as saved.
        setProjectFile(path);
        setSavedContentKey(projectContentKey(state));
        setError(null);
        setProjectFeedback({
          tone: "ok",
          message: `Project saved to ${projectDisplayName(path)}.`,
        });
        return true;
      } catch (err) {
        // A failed save leaves the current file as it was.
        if (!stillCurrent()) return false;
        setProjectFeedback(null);
        setError(messageOf(err));
        return false;
      } finally {
        saveInFlight.current = false;
      }
    },
    [
      captureProject,
      selectedTrack,
      mode,
      tracks,
      settingsMap,
      albumIntent,
      albumArcKind,
      albumIntensity,
      albumTitle,
      albumSampleRate,
      albumBitDepth,
      overrideAlbum,
      selectedTrackId,
      viewByTrackId,
    ],
  );
  const saveProjectAs = useCallback(() => writeProject(true), [writeProject]);
  // Project basics B2: the Ctrl+S save, for the unsaved-changes prompt.
  const saveProject = useCallback(() => writeProject(false), [writeProject]);

  // Ctrl/Cmd+S saves (over the current project file, or asks like the Save
  // button when there is none); Ctrl/Cmd+Shift+S always asks. Unlike the
  // transport keys it also works while a text or number box has focus; like
  // Undo/Redo it is ignored while a modal dialog is open. The webview's own
  // Ctrl+S is always prevented, and a held key's repeats save nothing more.
  //
  // A number box (and the knobs' typed-value box) keeps what is typed as a
  // draft until Enter or leaving the box. So Ctrl+S first leaves the focused
  // box, which commits it through the box's own path, and saves once React
  // has applied the value: the value on screen is the value saved
  // (`leaveEntryField`, shared with App's Ctrl+O / Ctrl+N). Focus then goes
  // back to the box, so typing can continue where it was.
  const writeProjectRef = useRef(writeProject);
  writeProjectRef.current = writeProject;
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
      if ((e.key ?? "").toLowerCase() !== "s") return;
      e.preventDefault();
      if (e.repeat || isModalDialogOpen()) return;
      const chooseFile = e.shiftKey;
      const stillCurrent = captureProject();
      const typingIn = document.activeElement;
      if (leaveEntryField()) {
        window.setTimeout(() => {
          // Back into the box that was being typed in (if it is still there
          // and nothing else took focus), so further typing goes to the box
          // and not to the transport keys (A, L, Space).
          const nowFocused = document.activeElement;
          if (
            typingIn instanceof HTMLElement &&
            typingIn.isConnected &&
            (nowFocused === null || nowFocused === document.body)
          ) {
            typingIn.focus();
          }
          if (stillCurrent()) void writeProjectRef.current(chooseFile);
        }, 0);
        return;
      }
      void writeProjectRef.current(chooseFile);
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [captureProject]);

  const openProjectFromDisk = useCallback(async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "YES Master project",
            extensions: ["ams.json", "json"],
          },
        ],
      });
      if (!selected) {
        setProjectFeedback({ tone: "info", message: "Open project canceled." });
        return;
      }
      const path = Array.isArray(selected) ? selected[0] : selected;
      if (!path) {
        setProjectFeedback({ tone: "info", message: "Open project canceled." });
        return;
      }
      // Repair R3/R8: this open takes the next request number. Its read is
      // dropped only if a NEWER request has been adopted meanwhile; if this
      // open fails, it supersedes nothing (see `adoptedRequest`).
      const request = ++projectRequest.current;
      let state: ProjectState;
      try {
        state = await api.loadProject(path);
      } catch (err) {
        if (isSupersededRequest(request)) return;
        throw err;
      }
      if (isSupersededRequest(request)) return;
      if (state.schema_version !== 1) {
        setProjectFeedback(null);
        setError(`Unsupported project schema: v${state.schema_version}`);
        return;
      }
      // Beta-fix S2: one clean replacement (stops playback, clears Undo,
      // drops the old project's derived state), then re-analysis.
      // Repair R8: from here this request is the adopted one; older reads
      // that finish later are dropped.
      adoptedRequest.current = request;
      // Ctrl+S: from here the opened file is this project's file.
      const recovery = await adoptProject(state, undefined, path);
      // A later Open replaced this one before it finished: that one reports.
      if (recovery.superseded) return;
      const { analysisRecoveryFailed, missingAnalysis, waveformRecoveryFailures } = recovery;
      const recoveryNotes: string[] = [];
      if (analysisRecoveryFailed) {
        recoveryNotes.push("analysis could not be refreshed");
      }
      if (missingAnalysis.length > 0) {
        recoveryNotes.push(analysisGapSummary(missingAnalysis));
      }
      if (waveformRecoveryFailures > 0) {
        recoveryNotes.push(
          `${waveformRecoveryFailures} waveform${
            waveformRecoveryFailures === 1 ? "" : "s"
          } could not be rebuilt`,
        );
      }
      setError(null);
      setProjectFeedback({
        tone: recoveryNotes.length > 0 ? "warn" : "ok",
        message:
          recoveryNotes.length > 0
            ? `Project opened from ${projectDisplayName(path)}; ${recoveryNotes.join(
                "; ",
              )}.`
            : `Project opened from ${projectDisplayName(path)}.`,
      });
    } catch (err) {
      setProjectFeedback(null);
      setError(messageOf(err));
    }
  }, [adoptProject, isSupersededRequest]);

  // Project basics B4 (owner-approved 2026-12-01): New project. The same clean
  // replacement Open uses (adoptProject: playback stops, Undo empties, the old
  // project's derived state is dropped), with the empty state and no project
  // file. It is a project request like Open (R3/R8): an Open or restore still
  // reading when New is chosen is dropped when it finishes. A running export
  // keeps its existing behaviour on replacement. App asks about unsaved
  // changes before calling this.
  const newProject = useCallback(() => {
    const request = ++projectRequest.current;
    adoptedRequest.current = request;
    setProjectFeedback(null);
    void adoptProject(emptyProjectState(), undefined, null);
  }, [adoptProject]);

  const reorderTracks = useCallback((fromIndex: number, toIndex: number) => {
    setTracks((prev) => {
      if (
        fromIndex < 0 ||
        fromIndex >= prev.length ||
        toIndex < 0 ||
        toIndex >= prev.length ||
        fromIndex === toIndex
      ) {
        return prev;
      }
      const next = prev.slice();
      const [moved] = next.splice(fromIndex, 1);
      next.splice(toIndex, 0, moved);
      return next;
    });
  }, []);

  // Smart Match row and strip: settings decide the switch, the amount and the
  // reference; every number comes from the backend readout (plan M17).
  const freshSmartMatch = guardrailReadout ? guardrailReadout.smart_match ?? null : undefined;
  const lastSmartMatch =
    lastSmartMatchReadout && lastSmartMatchReadout.trackId === selectedTrackId
      ? lastSmartMatchReadout.value
      : null;
  const smartMatch: SmartMatchView = smartMatchView({
    settings: selectedSettings,
    readout: freshSmartMatch !== undefined ? freshSmartMatch : lastSmartMatch,
    pending: freshSmartMatch === undefined && lastSmartMatch !== null,
    album: mode === "album",
    measuring: selectedTrackId != null && smartMatchMeasuring.has(selectedTrackId),
    refusal:
      smartMatchRefusal && smartMatchRefusal.trackId === selectedTrackId
        ? smartMatchRefusal.reason
        : null,
    analysisReady: selectedAnalysis != null,
    analysisHasProfile: selectedAnalysis?.spectral_balance_6band != null,
  });

  // Reusing a reference: the recent list without the song's own reference
  // (offering it would do nothing), and what "Use for every song" would
  // touch. Track Master only.
  const ownReference = selectedSettings.advanced.smart_match?.reference ?? null;
  const recentSmartMatchReferences =
    mode === "album"
      ? []
      : recentReferences.filter((r) => !ownReference || !sameReference(r, ownReference));
  const otherTracks = tracks.filter((t) => t.id !== selectedTrackId);
  const smartMatchEverySong = {
    others: mode === "album" || !selectedTrackId ? 0 : otherTracks.length,
    withReference: otherTracks.filter((t) => !!settingsMap[t.id]?.advanced.smart_match?.reference)
      .length,
  };

  // The loaded Mastered song's live line wins: it is what the audio plays
  // now, `Measuring` while the chain holds pending gains (rule 8). Not while
  // the loaded audio is an older version of the file: see `liveGainStaging`
  // above, where it is defined for the readout request as well.
  const autoGainStaging: AutoGainStagingView = autoGainStagingView({
    settings: selectedSettings,
    readout:
      liveGainStaging ??
      (autoGainStagingReadout && autoGainStagingReadout.trackId === selectedTrackId
        ? autoGainStagingReadout.readout
        : null),
    album: mode === "album",
    // While the song plays in Mastered, its live line alone says whether the
    // sound is still measuring (it shows the estimate as soon as it plays).
    measuring: liveGainStaging
      ? liveGainStaging.state === "measuring"
      : autoGainStagingMeasuring,
    previewLufs: transport.exportLufsPreview || (forceWysiwyg && !transport.volumeMatch),
  });

  return {
    tracks,
    selectedTrackId,
    selectedTrack,
    selectedAnalysis,
    selectedWaveform,
    selectedSettings,
    previewStale,
    isAnalyzing,
    isAnyAnalyzing,
    analyzingTrackIds,
    analysisProgress,
    isLoadingWaveform,
    isRendering,
    isExporting,
    error,
    projectFeedback,
    playbackDeviceLost,
    transport,
    lastExportReceipt,
    renderProgress,
    renderFeedback,
    cancelRequestedJobId,
    landingPending: landingPending || previewPreparing,
    previewPreparing,
    hadPriorSession,
    undo,
    redo,
    canUndo,
    canRedo,

    openImportDialog,
    importFiles,
    importDemoTrack,
    reanalyzeTrack,
    reanalyzeAll,
    selectTrack,
    removeTrack,
    // F6 per-track view memory (Standard/Advanced).
    viewByTrackId,
    rememberTrackView,
    rememberedTrackView,
    setPreset,
    setIntensity,
    setEqBand,
    setEqBandPoint,
    resetToneControls,
    resetToStandardManaged,
    resetForStandardReturn,
    setAdvanced,
    setInputGain,
    setOutputGain,
    setDeliveryProfile,
    setLoudnessTarget,
    setLoudnessTargetProfile,
    setDeliveryBitDepth,
    setDeliverySampleRate,
    // Phase B — Album Master controls.
    albumArcKind,
    albumIntensity,
    albumTitle,
    albumRendering,
    albumExportReport,
    // U10: read-only inputs for the sidebar sequence overview.
    albumPlanPreview,
    analysisByTrackId: analysisMap,
    albumSampleRate,
    albumBitDepth,
    setAlbumArc,
    setAlbumIntensity,
    setAlbumTitle,
    setAlbumSampleRate,
    setAlbumBitDepth,
    exportAlbumPlan,
    exportEncoding: {format:exportFormat,bitrate:exportFormat === "mp3" ? mp3Bitrate : aacBitrate,quality:vorbisQuality,onFormat:setExportFormat,onBitrate:exportFormat === "mp3" ? setMp3Bitrate : setAacBitrate,onQuality:setVorbisQuality},
    updatePreview,
    guardrailReadout,
    autoWidthReadout,
    autoGainStaging,
    toggleAutoGainStaging,
    setLoudnessPriority,
    compressionPlan,
    smartMatch,
    chooseSmartMatchReference,
    measureSmartMatchReferenceAgain,
    applyReferenceLoudness,
    recentSmartMatchReferences,
    applyRecentSmartMatchReference,
    smartMatchEverySong,
    applySmartMatchReferenceToEverySong,
    toggleSmartMatch,
    removeSmartMatchReference,
    setSmartMatchAmount,
    exportMaster,
    exportStandardMaster,
    cancelActiveRender,
    togglePlay,
    seek,
    returnToStart,
    setPlaybackKind,
    toggleLoop,
    setVolumeMatch,
    setExportLufsPreview,
    setForceWysiwyg,
    selectedRegion,
    setRegion,
    clearRegion,
    disarmLoop,
    clearError,
    clearProjectFeedback,
    clearPlaybackDeviceLost,
    clearExportReceipt,
    mode,
    setMode,
    reorderTracks,
    albumIntent,
    overrideAlbum,
    selectedIsOverriding,
    followingAlbumIntent,
    toggleOverrideAlbum,
    userPresets,
    savingPreset,
    saveUserPreset,
    deleteUserPreset,
    applyUserPreset,
    isDragOver,
    saveProjectAs,
    openProjectFromDisk,
    // Project basics (owner-approved 2026-12-01): the Ctrl+S save (true when
    // written), New project, the current project file and the unsaved state.
    saveProject,
    newProject,
    projectFile,
    isUnsaved,
    // Repair R9: the project identity, for callers outside the hook that
    // wait and then change project state (App's Back to Standard save).
    captureProject,
  };
}
