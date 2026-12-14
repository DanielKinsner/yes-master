import { act, StrictMode } from "react";
import { createRoot, type Root } from "react-dom/client";
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
  type Mock,
} from "vitest";

import type {
  AutoGainStagingGains,
  AutoGainStagingReadout,
  AutoGainStagingStatus,
  AnalysisResult,
  AlbumPlan,
  CompressionPlan,
  GuardrailReadout,
  ImportedTrack,
  MasteringSettings,
  ProjectState,
  RenderJob,
  SmartMatchReadout,
  SmartMatchReference,
  SmartMatchReferenceMeasurement,
  TrackId,
  WaveformPeaks,
} from "../bindings";
import { NumberField } from "../components/fields";
import { lastExportDirectory } from "../lib/export-location";
import { NO_RECENT_SESSION, restoredSession } from "../lib/recent-session";
import { SUPPORTED_FORMATS_COPY } from "../lib/supported-formats";
import {
  playbackErrorMessage,
  shouldPushLiveChainForSettingsEdit,
  useTrackMaster,
} from "./useTrackMaster";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean })
  .IS_REACT_ACT_ENVIRONMENT = true;

const mocks = vi.hoisted(() => {
  const api = {
    importTracks: vi.fn(),
    analyzeTracks: vi.fn(),
    changedSources: vi.fn(),
    onWindowFocus: vi.fn(),
    renderTrackPreview: vi.fn(),
    prepareDemoTrack: vi.fn(),
    renderTrackMaster: vi.fn(),
    prepareWaveform: vi.fn(),
    runExportChecks: vi.fn(),
    suggestExportFilename: vi.fn(),
    openOutput: vi.fn(),
    saveProject: vi.fn(),
    autosaveSession: vi.fn(),
    loadRecentSession: vi.fn(),
    loadProject: vi.fn(),
    saveUserPreset: vi.fn(),
    listUserPresets: vi.fn(),
    deleteUserPreset: vi.fn(),
    evictSourceProfile: vi.fn(),
    playTrack: vi.fn(),
    playMaster: vi.fn(),
    updateChain: vi.fn(),
    prewarmDecode: vi.fn(),
    preparePreviewLevel: vi.fn(),
    cancelPreviewPreparation: vi.fn(),
    autoGainStagingReadout: vi.fn(),
    cancelAutoGainStagingReadout: vi.fn(),
    onAutoGainStagingStatus: vi.fn(),
    onAnalysisReady: vi.fn(),
    pausePlayback: vi.fn(),
    resumePlayback: vi.fn(),
    stopPlayback: vi.fn(),
    seekPlayback: vi.fn(),
    setLoopRegion: vi.fn(),
    clearDeviceLost: vi.fn(),
    guardrailReadout: vi.fn(),
    resolveCompressionPlan: vi.fn(),
    adaptiveCompressionEnabled: vi.fn(),
    planAlbum: vi.fn(),
    renderAlbumPlan: vi.fn(),
    cancelRender: vi.fn(),
    measureSmartMatchReference: vi.fn(),
  };
  return {
    api,
    onPlaybackTick: vi.fn(),
    onPlaybackDeviceLost: vi.fn(),
    onRenderProgress: vi.fn(),
    onLandingStatus: vi.fn(),
    onAnalysisProgress: vi.fn(),
    open: vi.fn(),
    save: vi.fn(),
    onDragDropEvent: vi.fn(),
  };
});

vi.mock("../lib/api", () => ({
  ADAPTIVE_COMPRESSION_GATE_EVENT: "yes-master:adaptive-compression-gate",
  api: mocks.api,
  onPlaybackTick: mocks.onPlaybackTick,
  onPlaybackDeviceLost: mocks.onPlaybackDeviceLost,
  onRenderProgress: mocks.onRenderProgress,
  onLandingStatus: mocks.onLandingStatus,
  onAnalysisProgress: mocks.onAnalysisProgress,
}));

vi.mock("../lib/tauri-runtime", () => ({
  open: mocks.open,
  save: mocks.save,
  getCurrentWebview: () => ({
    onDragDropEvent: mocks.onDragDropEvent,
  }),
}));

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
  },
};

function makeTrack(id: string, path: string): ImportedTrack {
  return {
    id,
    path,
    display_name: `${id}.wav`,
    source_format: "wav",
    duration_seconds: 10,
    sample_rate: 44_100,
    channels: 2,
  };
}

function makeProjectState(track: ImportedTrack): ProjectState {
  return {
    schema_version: 1,
    mode: "track",
    tracks: [track],
    track_order: [track.id],
    track_settings: { [track.id]: DEFAULT_SETTINGS },
    album_intent: DEFAULT_SETTINGS,
    track_override_album: [],
    last_saved_iso: "2026-05-17T00:00:00.000Z",
  };
}

function makeWaveform(trackId: string): WaveformPeaks {
  return {
    track_id: trackId,
    channels: [[], []],
    samples_per_pixel: 512,
    total_samples: 0,
    sample_rate: 44_100,
  };
}

function makeAnalysis(trackId: string): AnalysisResult {
  return {
    track_id: trackId,
    lufs_integrated: -14,
    lufs_short_term_max: -10,
    true_peak_dbtp: -1,
    dynamic_range_lu: 8,
    spectral_balance: { low: 0.33, mid: 0.34, high: 0.33 },
    transient_density: 0.5,
    stereo_width: 0.5,
    recommended_universal: DEFAULT_SETTINGS,
    measured_at_iso: "2026-05-17T00:00:00.000Z",
    inferred_role: null,
    role_confidence: null,
    inferred_character: null,
    character_confidence: null,
    spectral_balance_6band: null,
    transient_flux: null,
    stereo_correlation: null,
    dynamic_range_p95_p10_db: null,
    lufs_short_term_max_3s: null,
    energy_density_score: null,
  };
}

function makeRenderJob(
  path: string,
  measurementOverrides: Partial<NonNullable<RenderJob["measurements"]>> = {},
): RenderJob {
  return {
    id: "render-1",
    job_id: "render-1",
    kind: "master",
    target_tracks: ["export-1"],
    status: { status: "done" },
    progress: 1,
    started_at_iso: "2026-05-17T00:00:00.000Z",
    output_paths: [path],
    measurements: {
      lufs_integrated: -14,
      true_peak_dbtp: -1,
      dynamic_range_lu: 8,
      sample_rate: 44_100,
      bit_depth: 24,
      ...measurementOverrides,
    },
  };
}

function makeAlbumPlan(trackIds: string[]): AlbumPlan {
  return {
    title: "Desk Check",
    arc: { kind: "preset", preset: "cinematic" },
    tracks: trackIds.map((trackId, index) => ({
      track_id: trackId,
      position: index,
      role: index === 0 ? "opener" : "closer",
      role_locked: false,
      arc_lufs_offset_db: 0,
      intensity_scale: 1,
    })),
    transitions: trackIds.map(() => ({
      kind: "direct",
      duration_seconds: 0,
    })),
    intensity: 1,
  };
}

function makeCompressionPlan(active: boolean, digest: string): CompressionPlan {
  const band = {
    threshold_db: -10,
    ratio: 1.2,
    density_mult: 0.9,
    threshold_lift_db: active ? 1 : 0,
    ratio_mult: active ? 0.9 : 1,
    adaptive: active,
  };
  return {
    active,
    low: band,
    mid: band,
    high: band,
    reasons: active
      ? [{ code: "low_band_dense", message: "Low band is already dense." }]
      : [],
    guidance: active ? "Low band is already dense." : null,
    digest,
  };
}

function makeGuardrailReadout(active: boolean): GuardrailReadout {
  return {
    active,
    strength: 0.5,
    bright_trim: active ? 0.2 : 0,
    low_trim: 0,
    density_trim: 0,
    width_trim: 0,
    brightness_share: active ? 0.42 : 0.2,
    low_share: 0.3,
    dynamic_range_db: 8,
    bright_deadband: 0.3,
    low_deadband: 0.42,
    width_corr_deadband: 0.5,
    stereo_correlation: 0.8,
    confidence: null,
  };
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<T>((innerResolve, innerReject) => {
    resolve = innerResolve;
    reject = innerReject;
  });
  return { promise, resolve, reject };
}

function HookHarness({
  onRender,
}: {
  onRender: (value: ReturnType<typeof useTrackMaster>) => void;
}) {
  onRender(useTrackMaster());
  return null;
}

async function renderHookHarness(): Promise<{
  current: () => ReturnType<typeof useTrackMaster>;
  root: Root;
  container: HTMLDivElement;
}> {
  const container = document.createElement("div");
  document.body.appendChild(container);
  let current: ReturnType<typeof useTrackMaster> | null = null;
  const root = createRoot(container);
  await act(async () => {
    root.render(<HookHarness onRender={(value) => { current = value; }} />);
  });
  return {
    current: () => {
      if (current === null) throw new Error("hook has not rendered");
      return current;
    },
    root,
    container,
  };
}

async function waitFor(
  assertion: () => void,
  timeoutMs = 1500,
): Promise<void> {
  const startedAt = Date.now();
  let lastError: unknown;
  while (Date.now() - startedAt < timeoutMs) {
    try {
      assertion();
      return;
    } catch (error) {
      lastError = error;
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 10));
      });
    }
  }
  throw lastError;
}

function resetApiMocks() {
  for (const fn of Object.values(mocks.api)) {
    (fn as Mock).mockReset();
    (fn as Mock).mockResolvedValue(null);
  }
  mocks.open.mockReset();
  mocks.save.mockReset();
  mocks.onDragDropEvent.mockReset();
  mocks.onPlaybackTick.mockReset();
  mocks.onPlaybackDeviceLost.mockReset();
  mocks.onRenderProgress.mockReset();
  mocks.onLandingStatus.mockReset();
  mocks.onAnalysisProgress.mockReset();

  mocks.api.listUserPresets.mockResolvedValue([]);
  mocks.api.loadRecentSession.mockResolvedValue(NO_RECENT_SESSION);
  mocks.api.importTracks.mockResolvedValue([]);
  mocks.api.analyzeTracks.mockImplementation(
    (tracks: Array<{ id: TrackId }>) =>
      Promise.resolve((tracks ?? []).map((track) => makeAnalysis(track.id))),
  );
  mocks.api.prepareWaveform.mockImplementation((trackId: string) =>
    Promise.resolve(makeWaveform(trackId)),
  );
  mocks.api.prewarmDecode.mockResolvedValue(null);
  mocks.api.preparePreviewLevel.mockResolvedValue(null);
  mocks.api.cancelPreviewPreparation.mockResolvedValue(null);
  mocks.api.autoGainStagingReadout.mockResolvedValue(null);
  mocks.api.cancelAutoGainStagingReadout.mockResolvedValue(null);
  mocks.api.onAutoGainStagingStatus.mockResolvedValue(() => {});
  mocks.api.onAnalysisReady.mockResolvedValue(() => {});
  mocks.api.setLoopRegion.mockResolvedValue(null);
  mocks.api.stopPlayback.mockResolvedValue(null);
  mocks.api.playMaster.mockResolvedValue(null);
  mocks.api.updateChain.mockResolvedValue(null);
  mocks.api.guardrailReadout.mockResolvedValue(null);
  mocks.api.resolveCompressionPlan.mockResolvedValue(null);
  mocks.api.adaptiveCompressionEnabled.mockResolvedValue(false);
  mocks.onPlaybackTick.mockResolvedValue(() => {});
  mocks.onPlaybackDeviceLost.mockResolvedValue(() => {});
  mocks.onRenderProgress.mockResolvedValue(() => {});
  mocks.onLandingStatus.mockResolvedValue(() => {});
  mocks.onAnalysisProgress.mockResolvedValue(() => {});
  mocks.onDragDropEvent.mockResolvedValue(() => {});
}

function installTestLocalStorage() {
  const values = new Map<string, string>();
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: {
      getItem: (key: string) => values.get(key) ?? null,
      setItem: (key: string, value: string) => {
        values.set(key, String(value));
      },
      removeItem: (key: string) => {
        values.delete(key);
      },
      clear: () => {
        values.clear();
      },
    },
  });
}

beforeEach(() => {
  installTestLocalStorage();
  localStorage.clear();
  resetApiMocks();
});

afterEach(() => {
  document.body.innerHTML = "";
});

describe("live-chain push predicate", () => {
  it("pushes direct track edits only when the selected track is loaded as Mastered", () => {
    const trackId = "track-a" as TrackId;

    expect(
      shouldPushLiveChainForSettingsEdit({
        trackId,
        editingAlbumIntent: false,
        loadedTrackId: null,
        loadedKindByTrack: { [trackId]: "master" },
        overrideAlbum: new Set(),
      }),
    ).toBe(true);
    expect(
      shouldPushLiveChainForSettingsEdit({
        trackId,
        editingAlbumIntent: false,
        loadedTrackId: trackId,
        loadedKindByTrack: { [trackId]: "source" },
        overrideAlbum: new Set(),
      }),
    ).toBe(false);
    expect(
      shouldPushLiveChainForSettingsEdit({
        trackId,
        editingAlbumIntent: false,
        loadedTrackId: trackId,
        loadedKindByTrack: {},
        overrideAlbum: new Set(),
      }),
    ).toBe(true);
  });

  it("pushes album-intent edits for loaded following tracks but skips overrides", () => {
    const first = "album-a" as TrackId;
    const second = "album-b" as TrackId;

    expect(
      shouldPushLiveChainForSettingsEdit({
        trackId: first,
        editingAlbumIntent: true,
        loadedTrackId: first,
        loadedKindByTrack: { [first]: "master", [second]: "source" },
        overrideAlbum: new Set([second]),
      }),
    ).toBe(true);
    expect(
      shouldPushLiveChainForSettingsEdit({
        trackId: second,
        editingAlbumIntent: true,
        loadedTrackId: second,
        loadedKindByTrack: { [second]: "master" },
        overrideAlbum: new Set([second]),
      }),
    ).toBe(false);
  });
});

describe("playback error messages", () => {
  it("turns Mastered preview timeouts into a recoverable user message", () => {
    expect(playbackErrorMessage("audio thread reply timeout", "master")).toBe(
      "Mastered preview is still preparing for this file. Wait a moment and try Mastered again, or export the master directly.",
    );
    expect(
      playbackErrorMessage(
        "Mastered preview did not become ready within 15 seconds; the file may still be decoding",
        "master",
      ),
    ).toBe(
      "Mastered preview is still preparing for this file. Wait a moment and try Mastered again, or export the master directly.",
    );
  });

  it("leaves source playback errors untouched", () => {
    expect(playbackErrorMessage("audio thread reply timeout", "source")).toBe(
      "audio thread reply timeout",
    );
  });
});

describe("useTrackMaster integration dispatches", () => {
  it("defaults export LUFS preview off so live settings edits stay responsive", async () => {
    const harness = await renderHookHarness();

    expect(harness.current().transport.exportLufsPreview).toBe(false);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("defaults a fresh track's Volume Match OFF (non-negotiable: VM off by default)", async () => {
    const harness = await renderHookHarness();

    // With no track edited, selectedSettings falls back to the production
    // DEFAULT_SETTINGS literal; this pins volume_match:false there so a flip of
    // the default would be caught.
    expect(harness.current().selectedSettings.volume_match).toBe(false);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("keeps Volume Match and Preview LUFS mutually exclusive", async () => {
    const harness = await renderHookHarness();

    await act(async () => {
      harness.current().setVolumeMatch(true);
    });
    expect(harness.current().transport.volumeMatch).toBe(true);
    expect(harness.current().transport.exportLufsPreview).toBe(false);

    await act(async () => {
      harness.current().setExportLufsPreview(true);
    });
    expect(harness.current().transport.volumeMatch).toBe(false);
    expect(harness.current().transport.exportLufsPreview).toBe(true);

    await act(async () => {
      harness.current().setVolumeMatch(true);
    });
    expect(harness.current().transport.volumeMatch).toBe(true);
    expect(harness.current().transport.exportLufsPreview).toBe(false);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("prewarms the auto-selected track when restoring the recent session", async () => {
    const track = makeTrack("restored-1", "C:/audio/restored.wav");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeProjectState(track)));

    const harness = await renderHookHarness();

    await waitFor(() => {
      expect(mocks.api.prewarmDecode).toHaveBeenCalledWith(track.path);
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("restores the persisted selected track instead of defaulting to the first (owner smoke F5)", async () => {
    const first = makeTrack("restored-first", "C:/audio/first.wav");
    const second = makeTrack("restored-second", "C:/audio/second.wav");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession({
      ...makeProjectState(first),
      tracks: [first, second],
      track_order: [first.id, second.id],
      selected_track_id: second.id,
    }));

    const harness = await renderHookHarness();

    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(second.id);
    });
    // The prewarm follows the restored selection, not track 0.
    expect(mocks.api.prewarmDecode).toHaveBeenCalledWith(second.path);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("falls back to the first track when the persisted selection is stale", async () => {
    const track = makeTrack("restored-only", "C:/audio/only.wav");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession({
      ...makeProjectState(track),
      selected_track_id: "gone-track-id",
    }));

    const harness = await renderHookHarness();

    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("prewarms the first imported track when import auto-selects it", async () => {
    const track = makeTrack("imported-1", "C:/audio/imported.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });

    expect(mocks.api.prewarmDecode).toHaveBeenCalledWith(track.path);
    await act(async () => {
      harness.root.unmount();
    });
  });

  // 2026-09-22 review: the backend emits a tick every 50 ms whenever audio is
  // loaded, including while paused. Each unchanged tick re-rendered the whole
  // app 20 times a second. The hook returns a fresh object on every render,
  // so an unchanged object proves the repeat tick caused no render.
  it("ignores repeated identical ticks but still applies changed ones", async () => {
    let playbackHandler: ((tick: Record<string, unknown>) => void) | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const track = makeTrack("idle-tick", "C:/audio/idle.wav");
    mocks.api.importTracks.mockResolvedValueOnce([track]);
    const harness = await renderHookHarness();
    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => expect(playbackHandler).toBeDefined());
    // Paused: the payload repeats exactly, but arrives as new objects/arrays.
    const pausedTick = () => ({
      track_id: track.id,
      position_sec: 12,
      is_playing: false,
      is_loaded: true,
      peak_dbfs: -120,
      peak_left_dbfs: -120,
      peak_right_dbfs: -120,
      gr_low_db: -120,
      gr_mid_db: -120,
      gr_high_db: -120,
      lufs_momentary: -120,
      lufs_integrated: -14.2,
      spectrum_db: [-120, -120, -120],
    });
    await act(async () => { playbackHandler?.(pausedTick()); });
    expect(harness.current().transport.currentTimeSec).toBe(12);
    expect(harness.current().transport.lufsIntegrated).toBe(-14.2);

    // React may run the hook once more on the first repeat before bailing
    // out (its documented eager-state caveat); every repeat after that must
    // be skipped outright.
    await act(async () => { playbackHandler?.(pausedTick()); });
    const settled = harness.current();
    for (let i = 0; i < 5; i++) {
      await act(async () => { playbackHandler?.(pausedTick()); });
      expect(harness.current()).toBe(settled);
    }

    // Control: any changed value (here one spectrum bin) still renders.
    await act(async () => {
      playbackHandler?.({ ...pausedTick(), spectrum_db: [-120, -60, -120] });
    });
    expect(harness.current()).not.toBe(settled);
    expect(harness.current().transport.spectrumDb).toEqual([-120, -60, -120]);
    await act(async () => { harness.root.unmount(); });
  });

  it("auto-selects a fresh import and resets stale playing/meter state from the prior track", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const first = makeTrack("import-reset-first", "C:/audio/first.wav");
    const second = makeTrack("import-reset-second", "C:/audio/second.wav");
    mocks.api.importTracks.mockResolvedValueOnce([first]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(first.id);
      expect(playbackHandler).toBeDefined();
    });

    // Establish "playing" transport plus live (non-sentinel) meter readings on
    // the first track, as a real playback tick would.
    await act(async () => {
      playbackHandler?.({
        track_id: first.id,
        position_sec: 4,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -6,
        gr_low_db: -3,
        gr_mid_db: -4,
        gr_high_db: -2,
        lufs_momentary: -11,
        lufs_integrated: -12,
        spectrum_db: [-20, -18, -16],
      });
    });
    await waitFor(() => {
      expect(harness.current().transport.isPlaying).toBe(true);
      expect(harness.current().transport.peakDbfs).toBe(-6);
    });

    // Import a second track. It must jump to the new import AND clear the stale
    // playing/meter state so no phantom transport or moving meters leak.
    mocks.api.importTracks.mockResolvedValueOnce([second]);
    await act(async () => {
      await harness.current().importFiles([second.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(second.id);
    });

    const transport = harness.current().transport;
    expect(transport.isPlaying).toBe(false);
    expect(transport.currentTimeSec).toBe(0);
    expect(transport.loop).toBe(false);
    expect(transport.peakDbfs).toBe(-120);
    expect(transport.peakLeftDbfs).toBe(-120);
    expect(transport.peakRightDbfs).toBe(-120);
    expect(transport.compressionGr).toEqual({ low: -120, mid: -120, high: -120 });
    expect(transport.lufsMomentary).toBe(-120);
    expect(transport.lufsIntegrated).toBe(-120);
    expect(transport.spectrumDb).toEqual([]);

    // A late tick for the PREVIOUS track (the backend's 50ms loop can emit one
    // right after import) must be rejected by the selection guard — not
    // re-paint the old track's playing state. importFiles syncs
    // selectedTrackIdRef synchronously so the guard sees the new selection even
    // before React commits.
    await act(async () => {
      playbackHandler?.({
        track_id: first.id,
        position_sec: 9,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -4,
        gr_low_db: -5,
        gr_mid_db: -6,
        gr_high_db: -3,
        lufs_momentary: -9,
        lufs_integrated: -10,
        spectrum_db: [-12, -10, -8],
      });
    });
    const afterStaleTick = harness.current().transport;
    expect(afterStaleTick.isPlaying).toBe(false);
    expect(afterStaleTick.peakDbfs).toBe(-120);
    expect(afterStaleTick.lufsIntegrated).toBe(-120);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("surfaces playback device loss and clears stale playing meters", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          device_lost?: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    let deviceLostHandler:
      | ((event: { track_id: string | null; position_sec: number }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    mocks.onPlaybackDeviceLost.mockImplementation((handler) => {
      deviceLostHandler = handler;
      return Promise.resolve(() => {});
    });
    const track = makeTrack("device-loss-track", "C:/audio/device-loss.wav");
    mocks.api.importTracks.mockResolvedValueOnce([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(playbackHandler).toBeDefined();
      expect(deviceLostHandler).toBeDefined();
    });

    await act(async () => {
      playbackHandler?.({
        track_id: track.id,
        position_sec: 14,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -5,
        gr_low_db: -3,
        gr_mid_db: -4,
        gr_high_db: -2,
        lufs_momentary: -10,
        lufs_integrated: -11,
        spectrum_db: [-18, -16, -14],
      });
    });
    expect(harness.current().transport.isPlaying).toBe(true);
    expect(harness.current().transport.peakDbfs).toBe(-5);

    await act(async () => {
      deviceLostHandler?.({ track_id: track.id, position_sec: 14.25 });
    });

    expect(harness.current().playbackDeviceLost).toEqual({
      track_id: track.id,
      position_sec: 14.25,
    });
    expect(harness.current().transport.isPlaying).toBe(false);
    expect(harness.current().transport.deviceLost).toBe(true);
    expect(harness.current().transport.currentTimeSec).toBe(14.25);
    expect(harness.current().transport.peakDbfs).toBe(-120);
    expect(harness.current().transport.lufsIntegrated).toBe(-120);
    expect(harness.current().transport.spectrumDb).toEqual([]);

    await act(async () => {
      harness.current().clearPlaybackDeviceLost();
    });
    expect(harness.current().playbackDeviceLost).toBeNull();
    expect(harness.current().transport.deviceLost).toBe(false);
    // Owner smoke F7: Dismiss must clear the BACKEND latch too. Without the
    // clear_device_lost invoke, the audio thread keeps device_lost=true and
    // the next 50 ms tick revives the banner — dismiss was a no-op.
    expect(mocks.api.clearDeviceLost).toHaveBeenCalledTimes(1);

    // A post-dismiss tick mirrors the now-cleared backend latch; it must
    // NOT re-arm the banner (this is the tick that used to revive it).
    await act(async () => {
      playbackHandler?.({
        track_id: track.id,
        position_sec: 14.25,
        is_playing: false,
        is_loaded: true,
        peak_dbfs: -120,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -120,
        lufs_integrated: -120,
        spectrum_db: [],
      });
    });
    expect(harness.current().playbackDeviceLost).toBeNull();
    expect(harness.current().transport.deviceLost).toBe(false);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("selectTrack resets stale playing and meter state from the prior track", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const first = makeTrack("select-reset-first", "C:/audio/select-first.wav");
    const second = makeTrack("select-reset-second", "C:/audio/select-second.wav");
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(first.id);
      expect(playbackHandler).toBeDefined();
    });

    await act(async () => {
      playbackHandler?.({
        track_id: first.id,
        position_sec: 5,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -5,
        gr_low_db: -3,
        gr_mid_db: -4,
        gr_high_db: -2,
        lufs_momentary: -10,
        lufs_integrated: -11,
        spectrum_db: [-24, -20, -16],
      });
    });
    await waitFor(() => {
      expect(harness.current().transport.peakDbfs).toBe(-5);
    });

    await act(async () => {
      harness.current().selectTrack(second.id);
    });

    expect(harness.current().selectedTrackId).toBe(second.id);
    const transport = harness.current().transport;
    expect(transport.isPlaying).toBe(false);
    expect(transport.currentTimeSec).toBe(0);
    expect(transport.loop).toBe(false);
    expect(transport.peakDbfs).toBe(-120);
    expect(transport.peakLeftDbfs).toBe(-120);
    expect(transport.peakRightDbfs).toBe(-120);
    expect(transport.compressionGr).toEqual({ low: -120, mid: -120, high: -120 });
    expect(transport.lufsMomentary).toBe(-120);
    expect(transport.lufsIntegrated).toBe(-120);
    expect(transport.spectrumDb).toEqual([]);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("selectTrack rejects stale old-track ticks before React commits selection", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const first = makeTrack("select-race-first", "C:/audio/race-first.wav");
    const second = makeTrack("select-race-second", "C:/audio/race-second.wav");
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(first.id);
      expect(playbackHandler).toBeDefined();
    });

    await act(async () => {
      harness.current().selectTrack(second.id);
      playbackHandler?.({
        track_id: first.id,
        position_sec: 9,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -4,
        gr_low_db: -5,
        gr_mid_db: -6,
        gr_high_db: -3,
        lufs_momentary: -9,
        lufs_integrated: -10,
        spectrum_db: [-12, -10, -8],
      });
    });

    expect(harness.current().selectedTrackId).toBe(second.id);
    const transport = harness.current().transport;
    expect(transport.isPlaying).toBe(false);
    expect(transport.currentTimeSec).toBe(0);
    expect(transport.peakDbfs).toBe(-120);
    expect(transport.lufsIntegrated).toBe(-120);
    expect(transport.spectrumDb).toEqual([]);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("surfaces unsupported drop feedback when every dropped file is rejected", async () => {
    let dragDropHandler:
      | ((event: { payload: { type: "drop"; paths: string[] } }) => void)
      | undefined;
    mocks.onDragDropEvent.mockImplementation((handler) => {
      dragDropHandler = handler;
      return Promise.resolve(() => {});
    });
    const harness = await renderHookHarness();
    await waitFor(() => {
      expect(dragDropHandler).toBeDefined();
    });

    await act(async () => {
      dragDropHandler?.({
        payload: { type: "drop", paths: ["C:/video/a.mp4"] },
      });
    });

    expect(mocks.api.importTracks).not.toHaveBeenCalled();
    expect(harness.current().error).toContain("MP4");
    expect(harness.current().error).toContain(SUPPORTED_FORMATS_COPY);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("evicts backend adaptive profile state when removing a track", async () => {
    const track = makeTrack("remove-1", "C:/audio/remove.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      harness.current().removeTrack(track.id);
    });

    expect(mocks.api.evictSourceProfile).toHaveBeenCalledWith(track.id);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("stops playback when removing the loaded track", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const track = makeTrack("remove-playing-1", "C:/audio/playing.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
      expect(playbackHandler).toBeDefined();
    });

    await act(async () => {
      playbackHandler?.({
        track_id: track.id,
        position_sec: 3,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -12,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -14,
        lufs_integrated: -14,
        spectrum_db: [],
      });
    });
    await waitFor(() => {
      expect(harness.current().transport.isPlaying).toBe(true);
    });

    mocks.api.stopPlayback.mockClear();
    await act(async () => {
      harness.current().removeTrack(track.id);
    });

    expect(mocks.api.stopPlayback).toHaveBeenCalledTimes(1);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("does not stop playback when removing a non-loaded track", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const loadedTrack = makeTrack("remove-loaded-1", "C:/audio/loaded.wav");
    const otherTrack = makeTrack("remove-other-1", "C:/audio/other.wav");
    mocks.api.importTracks.mockResolvedValue([loadedTrack, otherTrack]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([loadedTrack.path, otherTrack.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
      expect(playbackHandler).toBeDefined();
    });

    await act(async () => {
      playbackHandler?.({
        track_id: loadedTrack.id,
        position_sec: 3,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -12,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -14,
        lufs_integrated: -14,
        spectrum_db: [],
      });
    });
    await waitFor(() => {
      expect(harness.current().transport.isPlaying).toBe(true);
    });

    mocks.api.stopPlayback.mockClear();
    await act(async () => {
      harness.current().removeTrack(otherTrack.id);
    });

    expect(mocks.api.stopPlayback).not.toHaveBeenCalled();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("clears stale playing/meters off the auto-selected sibling when removing the loaded+playing track (§3)", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const playing = makeTrack("remove-sibling-A", "C:/audio/a.wav");
    const sibling = makeTrack("remove-sibling-B", "C:/audio/b.wav");
    mocks.api.importTracks.mockResolvedValue([playing, sibling]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([playing.path, sibling.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
      expect(harness.current().selectedTrackId).toBe(playing.id);
      expect(playbackHandler).toBeDefined();
    });

    // Drive a "playing" tick with live (non-silence) meters on the selected track.
    await act(async () => {
      playbackHandler?.({
        track_id: playing.id,
        position_sec: 3,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -6,
        gr_low_db: -2,
        gr_mid_db: -1,
        gr_high_db: -3,
        lufs_momentary: -10,
        lufs_integrated: -11,
        spectrum_db: [-30, -24],
      });
    });
    await waitFor(() => {
      expect(harness.current().transport.isPlaying).toBe(true);
      expect(harness.current().transport.peakDbfs).toBe(-6);
    });

    // Arm loop on the playing track so we can prove it is disarmed for the
    // sibling. Arming requires a drawn region (same rule as the loop button).
    await act(async () => {
      await harness.current().setRegion({ start_sec: 1, end_sec: 2 });
    });
    await act(async () => {
      await harness.current().toggleLoop();
    });
    expect(harness.current().transport.loop).toBe(true);
    mocks.api.setLoopRegion.mockClear();

    await act(async () => {
      harness.current().removeTrack(playing.id);
    });

    // The sibling is auto-selected and must NOT inherit a stale "playing"
    // indicator, frozen meter values, or an armed loop.
    const after = harness.current();
    expect(after.selectedTrackId).toBe(sibling.id);
    expect(after.transport.isPlaying).toBe(false);
    expect(after.transport.peakDbfs).toBe(-120);
    expect(after.transport.lufsIntegrated).toBe(-120);
    expect(after.transport.compressionGr).toEqual({ low: -120, mid: -120, high: -120 });
    expect(after.transport.loop).toBe(false);
    expect(mocks.api.setLoopRegion).toHaveBeenCalledWith(null);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("disarmLoop turns the armed loop off but keeps the region memory (owner smoke F3)", async () => {
    // Standard entry disarms the loop (Standard has no loop UI, so an armed
    // loop there wraps playback invisibly); the region itself is remembered
    // so re-entering Advanced shows it and re-arming stays explicit.
    const track = makeTrack("loop-standard", "C:/audio/loop-standard.wav");
    mocks.api.importTracks.mockResolvedValueOnce([track]);
    const harness = await renderHookHarness();
    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await act(async () => {
      await harness.current().setRegion({ start_sec: 10, end_sec: 20 });
    });
    await act(async () => {
      await harness.current().toggleLoop();
    });
    expect(harness.current().transport.loop).toBe(true);
    expect(mocks.api.setLoopRegion).toHaveBeenCalledWith({
      start_sec: 10,
      end_sec: 20,
    });
    mocks.api.setLoopRegion.mockClear();

    await act(async () => {
      await harness.current().disarmLoop();
    });
    expect(harness.current().transport.loop).toBe(false);
    expect(mocks.api.setLoopRegion).toHaveBeenCalledWith(null);
    expect(harness.current().selectedRegion).toEqual({
      start_sec: 10,
      end_sec: 20,
    });

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("bakes delivery profile defaults into editable Advanced fields and lets Custom inherit them", async () => {
    const track = makeTrack("profile-1", "C:/audio/profile.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      harness.current().setDeliveryProfile("loud-rock");
    });
    expect(harness.current().selectedSettings.delivery_profile).toBe("loud-rock");
    expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBe(-10.5);
    expect(harness.current().selectedSettings.advanced.ceiling_dbtp).toBe(-1);
    expect(harness.current().selectedSettings.advanced.bit_depth).toBe(24);

    await act(async () => {
      harness.current().setDeliveryProfile("cd");
    });
    expect(harness.current().selectedSettings.delivery_profile).toBe("cd");
    expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBe(-14);
    expect(harness.current().selectedSettings.advanced.ceiling_dbtp).toBe(-1);
    expect(harness.current().selectedSettings.advanced.bit_depth).toBe(16);

    await act(async () => {
      harness.current().setDeliveryProfile("custom");
    });
    expect(harness.current().selectedSettings.delivery_profile).toBe("custom");
    expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBe(-14);
    expect(harness.current().selectedSettings.advanced.ceiling_dbtp).toBe(-1);
    expect(harness.current().selectedSettings.advanced.bit_depth).toBe(16);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("routes center and right-rail loudness target edits through one Custom transition", async () => {
    const track = makeTrack("loudness-1", "C:/audio/loudness.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      harness.current().setLoudnessTargetProfile("off");
    });
    expect(harness.current().selectedSettings.delivery_profile).toBe("custom");
    expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBeNull();

    await act(async () => {
      harness.current().setDeliveryProfile("streaming-universal");
    });
    expect(harness.current().selectedSettings.delivery_profile).toBe(
      "streaming-universal",
    );

    await act(async () => {
      harness.current().setLoudnessTarget(-12);
    });
    expect(harness.current().selectedSettings.delivery_profile).toBe("custom");
    expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBe(-12);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("prewarms the first track when opening a project from disk", async () => {
    const track = makeTrack("project-1", "C:/audio/project.wav");
    mocks.open.mockResolvedValue("C:/projects/test.ams.json");
    mocks.api.loadProject.mockResolvedValue(makeProjectState(track));
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().openProjectFromDisk();
    });

    expect(mocks.api.prewarmDecode).toHaveBeenCalledWith(track.path);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("reports project save success and cancellation without using the error channel", async () => {
    mocks.save.mockResolvedValue("C:/projects/release.ams.json");
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().saveProjectAs();
    });

    expect(mocks.api.saveProject).toHaveBeenCalledWith(
      "C:/projects/release.ams.json",
      expect.objectContaining({ schema_version: 1 }),
    );
    expect(harness.current().projectFeedback).toEqual({
      tone: "ok",
      message: "Project saved to release.ams.json.",
    });
    expect(harness.current().error).toBeNull();

    mocks.save.mockResolvedValue(null);
    mocks.api.saveProject.mockClear();
    await act(async () => {
      await harness.current().saveProjectAs();
    });

    expect(mocks.api.saveProject).not.toHaveBeenCalled();
    expect(harness.current().projectFeedback).toEqual({
      tone: "info",
      message: "Save project canceled.",
    });
    expect(harness.current().error).toBeNull();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("round-trips album panel choices through Save and Open Project", async () => {
    const track = makeTrack("album-project", "C:/audio/album-project.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.save.mockResolvedValue("C:/projects/album.ams.json");
    const firstHarness = await renderHookHarness();

    await act(async () => {
      await firstHarness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(firstHarness.current().selectedTrackId).toBe(track.id);
    });
    await act(async () => {
      firstHarness.current().setMode("album");
      firstHarness.current().setAlbumArc("club-peak");
      firstHarness.current().setAlbumIntensity(1.65);
      firstHarness.current().setAlbumTitle("Late Night Sequence");
      firstHarness.current().setAlbumSampleRate(96_000);
      firstHarness.current().setAlbumBitDepth(16);
    });

    await act(async () => {
      await firstHarness.current().saveProjectAs();
    });
    const savedState = mocks.api.saveProject.mock.calls.at(-1)?.[1] as ProjectState;
    expect(savedState).toMatchObject({
      mode: "album",
      album_arc_kind: "club-peak",
      album_intensity: 1.65,
      album_title: "Late Night Sequence",
      album_sample_rate: 96_000,
      album_bit_depth: 16,
    });
    await act(async () => {
      firstHarness.root.unmount();
    });

    mocks.open.mockResolvedValue("C:/projects/album.ams.json");
    mocks.api.loadProject.mockResolvedValue(savedState);
    const secondHarness = await renderHookHarness();

    await act(async () => {
      await secondHarness.current().openProjectFromDisk();
    });

    expect(secondHarness.current().mode).toBe("album");
    expect(secondHarness.current().albumArcKind).toBe("club-peak");
    expect(secondHarness.current().albumIntensity).toBe(1.65);
    expect(secondHarness.current().albumTitle).toBe("Late Night Sequence");
    expect(secondHarness.current().albumSampleRate).toBe(96_000);
    expect(secondHarness.current().albumBitDepth).toBe(16);

    await act(async () => {
      secondHarness.root.unmount();
    });
  });

  it("reports open cancellation without loading or mutating project state", async () => {
    mocks.open.mockResolvedValue(null);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().openProjectFromDisk();
    });

    expect(mocks.api.loadProject).not.toHaveBeenCalled();
    expect(harness.current().projectFeedback).toEqual({
      tone: "info",
      message: "Open project canceled.",
    });
    expect(harness.current().error).toBeNull();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("surfaces open-project recovery failures as project feedback", async () => {
    const track = makeTrack("project-2", "C:/audio/moved.wav");
    mocks.open.mockResolvedValue("C:/projects/moved.ams.json");
    mocks.api.loadProject.mockResolvedValue(makeProjectState(track));
    mocks.api.analyzeTracks.mockRejectedValue(new Error("missing source"));
    mocks.api.prepareWaveform.mockRejectedValue(new Error("missing source"));
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        await harness.current().openProjectFromDisk();
      });

      expect(harness.current().projectFeedback).toEqual({
        tone: "warn",
        message:
          "Project opened from moved.ams.json; analysis could not be refreshed; 1 waveform could not be rebuilt.",
      });
      expect(harness.current().error).toBeNull();
    } finally {
      warn.mockRestore();
    }
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("surfaces partial-success open-project analysis gaps as project feedback", async () => {
    const first = makeTrack("project-partial-ok", "C:/audio/project-partial-ok.wav");
    const second = makeTrack("project-partial-missing", "C:/audio/project-partial-missing.wav");
    const state = {
      ...makeProjectState(first),
      tracks: [first, second],
      track_order: [first.id, second.id],
      track_settings: {
        [first.id]: DEFAULT_SETTINGS,
        [second.id]: DEFAULT_SETTINGS,
      },
    };
    mocks.open.mockResolvedValue("C:/projects/partial.ams.json");
    mocks.api.loadProject.mockResolvedValue(state);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(first.id)]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().openProjectFromDisk();
    });

    expect(harness.current().selectedAnalysis?.track_id).toBe(first.id);
    await act(async () => {
      harness.current().selectTrack(second.id);
    });
    expect(harness.current().selectedAnalysis).toBeUndefined();
    expect(harness.current().projectFeedback).toEqual({
      tone: "warn",
      message:
        "Project opened from partial.ams.json; 1 track still needs analysis: project-partial-missing.wav.",
    });
    expect(harness.current().error).toBeNull();

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("reanalyzes a failed-restore track and merges the recovered analysis", async () => {
    const track = makeTrack("project-retry", "C:/audio/moved-retry.wav");
    mocks.open.mockResolvedValue("C:/projects/moved-retry.ams.json");
    mocks.api.loadProject.mockResolvedValue(makeProjectState(track));
    mocks.api.analyzeTracks.mockRejectedValueOnce(new Error("missing source"));
    mocks.api.prepareWaveform.mockRejectedValueOnce(new Error("missing source"));
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        await harness.current().openProjectFromDisk();
      });
      expect(harness.current().selectedTrackId).toBe(track.id);
      expect(harness.current().selectedAnalysis).toBeUndefined();

      mocks.api.analyzeTracks.mockClear();
      mocks.api.prepareWaveform.mockClear();
      mocks.api.analyzeTracks.mockResolvedValueOnce([makeAnalysis(track.id)]);
      mocks.api.prepareWaveform.mockResolvedValueOnce(makeWaveform(track.id));

      await act(async () => {
        await harness.current().reanalyzeTrack(track.id);
      });

      expect(mocks.api.analyzeTracks).toHaveBeenCalledWith(
        [{ id: track.id, path: track.path }],
        expect.stringMatching(/^analysis-\d+-\d+$/),
      );
      expect(mocks.api.prepareWaveform).toHaveBeenCalledWith(track.id, track.path, 1200);
      expect(harness.current().selectedAnalysis?.track_id).toBe(track.id);
      expect(harness.current().isAnalyzing).toBe(false);
    } finally {
      warn.mockRestore();
    }
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("keeps moved-project recovery feedback visible when reanalysis still cannot find the source", async () => {
    const track = makeTrack("project-retry-missing", "C:/audio/still-missing.wav");
    mocks.open.mockResolvedValue("C:/projects/still-missing.ams.json");
    mocks.api.loadProject.mockResolvedValue(makeProjectState(track));
    mocks.api.analyzeTracks.mockRejectedValue(new Error("missing source"));
    mocks.api.prepareWaveform.mockRejectedValue(new Error("missing source"));
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        await harness.current().openProjectFromDisk();
      });
      const recoveryFeedback = harness.current().projectFeedback;
      expect(recoveryFeedback).toEqual({
        tone: "warn",
        message:
          "Project opened from still-missing.ams.json; analysis could not be refreshed; 1 waveform could not be rebuilt.",
      });

      await act(async () => {
        await harness.current().reanalyzeTrack(track.id);
      });

      expect(harness.current().projectFeedback).toEqual(recoveryFeedback);
      expect(harness.current().error).toContain("missing source");
      expect(harness.current().selectedAnalysis).toBeUndefined();
    } finally {
      warn.mockRestore();
    }
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("marks a recovered preview stale when reanalysis loses the source again", async () => {
    const track = makeTrack("reanalyze-stale", "C:/audio/reanalyze-stale.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.renderTrackPreview.mockResolvedValue(makeRenderJob("C:/out/reanalyze-stale.wav"));
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });
    await act(async () => {
      await harness.current().updatePreview();
    });
    expect(harness.current().previewStale).toBe(false);

    mocks.api.analyzeTracks.mockRejectedValueOnce(new Error("missing source"));
    await act(async () => {
      await harness.current().reanalyzeTrack(track.id);
    });

    expect(harness.current().error).toContain("missing source");
    expect(harness.current().previewStale).toBe(true);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("surfaces partial-success import analysis gaps in the error channel", async () => {
    const first = makeTrack("import-partial-ok", "C:/audio/import-partial-ok.wav");
    const second = makeTrack("import-partial-missing", "C:/audio/import-partial-missing.wav");
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(first.id)]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });

    expect(harness.current().selectedAnalysis?.track_id).toBe(first.id);
    await act(async () => {
      harness.current().selectTrack(second.id);
    });
    expect(harness.current().selectedAnalysis).toBeUndefined();
    expect(harness.current().error).toBe(
      "1 track still needs analysis: import-partial-missing.wav.",
    );

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("keeps the current compression plan visible while refetching for the same track", async () => {
    const track = makeTrack("compression-plan-refetch", "C:/audio/plan-refetch.wav");
    const firstPlan = makeCompressionPlan(true, "first plan");
    const nextPlan = makeCompressionPlan(true, "next plan");
    const pendingPlan = deferred<CompressionPlan>();
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.resolveCompressionPlan.mockResolvedValue(firstPlan);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().compressionPlan).toEqual(firstPlan);
    });

    const callsBefore = mocks.api.resolveCompressionPlan.mock.calls.length;
    mocks.api.resolveCompressionPlan.mockReturnValue(pendingPlan.promise);
    await act(async () => {
      harness.current().setIntensity(0.73);
    });
    await waitFor(() => {
      expect(mocks.api.resolveCompressionPlan.mock.calls.length).toBeGreaterThan(callsBefore);
    });

    expect(harness.current().compressionPlan).toEqual(firstPlan);

    await act(async () => {
      pendingPlan.resolve(nextPlan);
      await pendingPlan.promise;
    });
    await waitFor(() => {
      expect(harness.current().compressionPlan).toEqual(nextPlan);
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("fetches adaptive readouts when the adaptive compression gate reader is unavailable", async () => {
    const track = makeTrack("adaptive-gate-unavailable", "C:/audio/gate-unavailable.wav");
    const readout = makeGuardrailReadout(true);
    const plan = makeCompressionPlan(false, "fallback gate");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.adaptiveCompressionEnabled.mockResolvedValue(null);
    mocks.api.guardrailReadout.mockResolvedValue(readout);
    mocks.api.resolveCompressionPlan.mockResolvedValue(plan);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });

    await waitFor(() => {
      expect(mocks.api.guardrailReadout).toHaveBeenCalledWith(
        expect.any(Object),
        track.id,
        false,
      );
      expect(mocks.api.resolveCompressionPlan).toHaveBeenCalledWith(
        expect.any(Object),
        track.id,
        false,
      );
    });
    await waitFor(() => {
      expect(harness.current().guardrailReadout).toEqual(readout);
      expect(harness.current().compressionPlan).toEqual(plan);
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("clears stale guardrail readout when the latest backend read returns null", async () => {
    const track = makeTrack("guardrail-null", "C:/audio/guardrail-null.wav");
    const readout = makeGuardrailReadout(true);
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.guardrailReadout.mockResolvedValue(readout);
    mocks.api.resolveCompressionPlan.mockResolvedValue(null);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().guardrailReadout).toEqual(readout);
    });

    const callsBefore = mocks.api.guardrailReadout.mock.calls.length;
    mocks.api.guardrailReadout.mockResolvedValue(null);
    await act(async () => {
      harness.current().setIntensity(0.66);
    });

    await waitFor(() => {
      expect(mocks.api.guardrailReadout.mock.calls.length).toBeGreaterThan(callsBefore);
      expect(harness.current().guardrailReadout).toBeNull();
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("does not display a previous processing readout while changed settings are pending", async () => {
    const track = makeTrack("readout-pending", "C:/audio/readout-pending.wav");
    const readout = { ...makeGuardrailReadout(true), effective_auto_width: 1.09 };
    const pending = deferred<GuardrailReadout>();
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.guardrailReadout.mockResolvedValue(readout);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    await waitFor(() => expect(harness.current().guardrailReadout).toEqual(readout));
    mocks.api.guardrailReadout.mockReturnValue(pending.promise);
    await act(async () => { harness.current().setIntensity(0.8); });
    expect(harness.current().guardrailReadout).toBeNull();
    expect(harness.current().autoWidthReadout).toEqual({ value: readout.effective_auto_width, updating: true });
    await act(async () => { pending.resolve(readout); await pending.promise; });
    await waitFor(() => expect(harness.current().guardrailReadout).toEqual(readout));
    expect(harness.current().autoWidthReadout).toEqual({ value: readout.effective_auto_width, updating: false });
    await act(async () => harness.root.unmount());
  });

  it("holds Width through both mode switches while rejecting an obsolete mode reply", async () => {
    const track = makeTrack("width-modes", "C:/audio/modes.wav");
    const readout = { ...makeGuardrailReadout(true), effective_auto_width: 1.09 };
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.guardrailReadout.mockResolvedValue(readout);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    await waitFor(() => expect(harness.current().autoWidthReadout?.value).toBe(1.09));

    const album = deferred<GuardrailReadout>();
    mocks.api.guardrailReadout.mockReturnValue(album.promise);
    await act(async () => harness.current().setMode("album"));
    expect(harness.current().guardrailReadout).toBeNull();
    expect(harness.current().autoWidthReadout).toEqual({ value: 1.09, updating: true });
    await act(async () => album.resolve({ ...readout, effective_auto_width: 1.2 }));
    expect(harness.current().autoWidthReadout).toEqual({ value: 1.2, updating: false });

    const back = deferred<GuardrailReadout>();
    mocks.api.guardrailReadout.mockReturnValue(back.promise);
    await act(async () => harness.current().setMode("track"));
    expect(harness.current().autoWidthReadout).toEqual({ value: 1.2, updating: true });
    const latest = deferred<GuardrailReadout>();
    mocks.api.guardrailReadout.mockReturnValue(latest.promise);
    await act(async () => harness.current().setMode("album"));
    await act(async () => back.resolve({ ...readout, effective_auto_width: 0.8 }));
    expect(harness.current().autoWidthReadout).toEqual({ value: 1.2, updating: true });
    await act(async () => latest.resolve({ ...readout, effective_auto_width: 1.15 }));
    expect(harness.current().autoWidthReadout).toEqual({ value: 1.15, updating: false });
    await act(async () => harness.root.unmount());
  });

  it("ignores obsolete Width replies and clears Width across track contexts", async () => {
    const a = makeTrack("width-a", "C:/audio/a.wav");
    const b = makeTrack("width-b", "C:/audio/b.wav");
    const old = deferred<GuardrailReadout>();
    const latest = deferred<GuardrailReadout>();
    const readout = { ...makeGuardrailReadout(true), effective_auto_width: 1.09 };
    mocks.api.importTracks.mockResolvedValue([a, b]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(a.id), makeAnalysis(b.id)]);
    mocks.api.guardrailReadout.mockResolvedValue(readout);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([a.path, b.path]); });
    await waitFor(() => expect(harness.current().autoWidthReadout?.value).toBe(1.09));
    mocks.api.guardrailReadout.mockReturnValue(old.promise);
    await act(async () => harness.current().setIntensity(0.6));
    mocks.api.guardrailReadout.mockReturnValue(latest.promise);
    await act(async () => harness.current().setIntensity(0.7));
    await act(async () => { latest.resolve({ ...readout, effective_auto_width: 1.15 }); });
    await act(async () => { old.resolve({ ...readout, effective_auto_width: 0.8 }); });
    expect(harness.current().autoWidthReadout).toEqual({ value: 1.15, updating: false });
    mocks.api.guardrailReadout.mockReturnValue(new Promise(() => {}));
    await act(async () => harness.current().selectTrack(b.id));
    expect(harness.current().autoWidthReadout).toBeNull();
    await act(async () => harness.root.unmount());
  });

  it("refetches the compression plan when the adaptive compression gate changes", async () => {
    const track = makeTrack("compression-plan-gate", "C:/audio/plan-gate.wav");
    const gateOffPlan = makeCompressionPlan(false, "gate off");
    const gateOnPlan = makeCompressionPlan(true, "gate on");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.resolveCompressionPlan.mockResolvedValue(gateOffPlan);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().compressionPlan).toEqual(gateOffPlan);
    });

    const callsBefore = mocks.api.resolveCompressionPlan.mock.calls.length;
    mocks.api.resolveCompressionPlan.mockResolvedValue(gateOnPlan);
    await act(async () => {
      window.dispatchEvent(
        new CustomEvent("yes-master:adaptive-compression-gate", { detail: true }),
      );
    });

    await waitFor(() => {
      expect(mocks.api.resolveCompressionPlan.mock.calls.length).toBeGreaterThan(callsBefore);
    });
    await waitFor(() => {
      expect(harness.current().compressionPlan).toEqual(gateOnPlan);
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("uses the error channel for unsupported project schemas", async () => {
    const track = makeTrack("project-3", "C:/audio/project.wav");
    mocks.open.mockResolvedValue("C:/projects/old.ams.json");
    mocks.api.loadProject.mockResolvedValue({
      ...makeProjectState(track),
      schema_version: 99,
    });
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().openProjectFromDisk();
    });

    expect(harness.current().error).toBe("Unsupported project schema: v99");
    expect(harness.current().projectFeedback).toBeNull();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("dispatches updateChain with the current export-LUFS preview flag", async () => {
    const track = makeTrack("mastered-1", "C:/audio/mastered.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await waitFor(() => {
      expect(harness.current().transport.playbackKind).toBe("master");
    });

    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setExportLufsPreview(false);
    });

    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalledWith(
        expect.objectContaining({ volume_match: false }),
        false,
        false, // album flag — Track mode
      );
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("keeps an earlier analysis batch's progress after a later batch finishes first (§6)", async () => {
    let progressHandler:
      | ((evt: { batch_id: string; label: string; fraction: number }) => void)
      | undefined;
    mocks.onAnalysisProgress.mockImplementation((handler) => {
      progressHandler = handler;
      return Promise.resolve(() => {});
    });

    const batchIds: string[] = [];
    const resolvers: Record<string, (v: AnalysisResult[]) => void> = {};
    mocks.api.analyzeTracks.mockImplementation(
      (_tracks: Array<{ id: TrackId }>, batchId: string) => {
        batchIds.push(batchId);
        const d = deferred<AnalysisResult[]>();
        resolvers[batchId] = d.resolve;
        return d.promise;
      },
    );

    const trackA = makeTrack("batch-a", "C:/audio/batch-a.wav");
    const trackB = makeTrack("batch-b", "C:/audio/batch-b.wav");
    mocks.api.importTracks.mockImplementation((paths: string[]) =>
      Promise.resolve([paths[0].includes("batch-a") ? trackA : trackB]),
    );

    const harness = await renderHookHarness();

    // Two analysis batches in flight (neither analyzeTracks promise resolved).
    let importA: Promise<void> | undefined;
    await act(async () => {
      importA = harness.current().importFiles([trackA.path]);
    });
    await waitFor(() => expect(batchIds).toHaveLength(1));
    let importB: Promise<void> | undefined;
    await act(async () => {
      importB = harness.current().importFiles([trackB.path]);
    });
    await waitFor(() => expect(batchIds).toHaveLength(2));

    const [batchA, batchB] = batchIds;

    // The LATER batch (B) finishes first.
    await act(async () => {
      resolvers[batchB]([]);
      await importB;
    });

    // A progress event for the still-running EARLIER batch (A) must still be
    // tracked. Since 2026-08-19 the flag is per track: it is SHOWN for track
    // A (selected) and not for the finished B — so select A first.
    await act(async () => {
      progressHandler?.({ batch_id: batchA, label: "Reading tonal balance", fraction: 0.42 });
    });
    expect(harness.current().analysisProgress).toBeNull(); // B selected, B done
    await act(async () => {
      harness.current().selectTrack(trackA.id);
    });
    expect(harness.current().analysisProgress?.label).toBe("Reading tonal balance");
    expect(harness.current().analysisProgress?.progress).toBe(0.42);

    await act(async () => {
      resolvers[batchA]([]);
      await importA;
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  // 2026-08-19 (owner stuck-analysis report): "analyzing" is per TRACK, not
  // app-wide. With two tracks' batches in flight, the SELECTED track's flag
  // follows its own batch; another track's batch must not light the pill or
  // the Insight card over a finished result.
  it("isAnalyzing follows the selected track's own batch, not any batch anywhere", async () => {
    const batchIds: string[] = [];
    const resolvers: Record<string, (v: AnalysisResult[]) => void> = {};
    mocks.api.analyzeTracks.mockImplementation(
      (_tracks: Array<{ id: TrackId }>, batchId: string) => {
        batchIds.push(batchId);
        const d = deferred<AnalysisResult[]>();
        resolvers[batchId] = d.resolve;
        return d.promise;
      },
    );
    const trackA = makeTrack("pt-a", "C:/audio/pt-a.wav");
    const trackB = makeTrack("pt-b", "C:/audio/pt-b.wav");
    mocks.api.importTracks.mockImplementation((paths: string[]) =>
      Promise.resolve([paths[0].includes("pt-a") ? trackA : trackB]),
    );
    const harness = await renderHookHarness();

    let importA: Promise<void> | undefined;
    await act(async () => {
      importA = harness.current().importFiles([trackA.path]);
    });
    await waitFor(() => expect(batchIds).toHaveLength(1));
    let importB: Promise<void> | undefined;
    await act(async () => {
      importB = harness.current().importFiles([trackB.path]);
    });
    await waitFor(() => expect(batchIds).toHaveLength(2));
    const [batchA, batchB] = batchIds;

    // B is selected (latest import) and its batch is running.
    expect(harness.current().selectedTrackId).toBe(trackB.id);
    expect(harness.current().isAnalyzing).toBe(true);
    expect(harness.current().isAnyAnalyzing).toBe(true);

    // B's batch finishes while A's is still running: B (selected) is DONE.
    await act(async () => {
      resolvers[batchB]([makeAnalysis(trackB.id)]);
      await importB;
    });
    expect(harness.current().isAnalyzing).toBe(false);
    expect(harness.current().isAnyAnalyzing).toBe(true);

    // Selecting A shows A's own in-flight state.
    await act(async () => {
      harness.current().selectTrack(trackA.id);
    });
    expect(harness.current().isAnalyzing).toBe(true);

    await act(async () => {
      resolvers[batchA]([makeAnalysis(trackA.id)]);
      await importA;
    });
    expect(harness.current().isAnalyzing).toBe(false);
    expect(harness.current().isAnyAnalyzing).toBe(false);
    await act(async () => {
      harness.root.unmount();
    });
  });

  // Root cause of the 2026-08-19 "analysis running for minutes on one small
  // file" report: the session-restore path skipped finishAnalysis when its
  // effect had been cancelled mid-flight (Fast Refresh re-running App's
  // effects in `tauri dev` does exactly that), so the batch stayed in the
  // in-flight set for the life of the session and the pill/card said
  // "analyzing" over a finished result. A begun batch is ALWAYS finished.
  it("every beginAnalysis() is paired with an unconditional finishAnalysis (source pin)", async () => {
    const { readFileSync } = await import("node:fs");
    const { resolve } = await import("node:path");
    const src = readFileSync(resolve(process.cwd(), "src/hooks/useTrackMaster.ts"), "utf8");
    expect(src).not.toMatch(/if\s*\(\s*!cancelled\s*\)\s*finishAnalysis/);
    // Call sites only: the definition is `const beginAnalysis = useCallback(`.
    const begins = (src.match(/beginAnalysis\(/g) ?? []).length;
    const finishes = (src.match(/finishAnalysis\(batchId\)/g) ?? []).length;
    expect(begins).toBeGreaterThan(0);
    expect(finishes).toBe(begins);
  });

  // Pass 4 (2026-08-19): transport keys beyond Space. Arrows seek, A flips
  // Original/Mastered, L toggles the loop (Advanced only), and every one of
  // them yields to text entry and to focused value controls.
  describe("transport keyboard shortcuts", () => {
    function key(init: KeyboardEventInit & { target?: HTMLElement }) {
      const { target, ...rest } = init;
      const ev = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...rest });
      (target ?? window).dispatchEvent(ev);
      return ev;
    }

    async function importOne() {
      // 120 s so the ±30 s seeks do not clamp at the end (clamping IS a
      // behaviour; it is covered by the "never below zero" step).
      const track = { ...makeTrack("kb-1", "C:/audio/kb.wav"), duration_seconds: 120 };
      mocks.api.importTracks.mockResolvedValue([track]);
      const harness = await renderHookHarness();
      await act(async () => {
        await harness.current().importFiles([track.path]);
      });
      await waitFor(() => expect(harness.current().selectedAnalysis).toBeTruthy());
      return { harness, track };
    }

    it("ArrowRight / ArrowLeft seek by 5 s (Shift: 30 s), Home jumps to 0", async () => {
      const { harness } = await importOne();
      expect(harness.current().transport.currentTimeSec).toBe(0);
      await act(async () => { key({ key: "ArrowRight" }); });
      expect(harness.current().transport.currentTimeSec).toBeCloseTo(5, 3);
      await act(async () => { key({ key: "ArrowRight", shiftKey: true }); });
      expect(harness.current().transport.currentTimeSec).toBeCloseTo(35, 3);
      await act(async () => { key({ key: "ArrowLeft" }); });
      expect(harness.current().transport.currentTimeSec).toBeCloseTo(30, 3);
      await act(async () => { key({ key: "Home" }); });
      expect(harness.current().transport.currentTimeSec).toBe(0);
      // Never below zero.
      await act(async () => { key({ key: "ArrowLeft" }); });
      expect(harness.current().transport.currentTimeSec).toBe(0);
      await act(async () => { harness.root.unmount(); });
    });

    it("A flips Original <-> Mastered once analysis exists", async () => {
      const { harness } = await importOne();
      expect(harness.current().transport.playbackKind).toBe("source");
      await act(async () => { key({ key: "a" }); });
      expect(harness.current().transport.playbackKind).toBe("master");
      await act(async () => { key({ key: "A" }); });
      expect(harness.current().transport.playbackKind).toBe("source");
      await act(async () => { harness.root.unmount(); });
    });

    it("L cannot arm a loop without a region; with one it toggles in Advanced and is ignored in Standard", async () => {
      const { harness } = await importOne();
      expect(harness.current().transport.loop).toBe(false);
      // No region drawn: L is a no-op. The loop button is disabled in this
      // state and the keyboard path obeys the same rule — otherwise L arms an
      // invisible loop that springs to life when a region is drawn later
      // (2026-08-20 adversarial review).
      mocks.api.setLoopRegion.mockClear();
      await act(async () => { key({ key: "l" }); });
      expect(harness.current().transport.loop).toBe(false);
      expect(mocks.api.setLoopRegion).not.toHaveBeenCalled();
      // Drawing a region does not arm the loop by itself…
      await act(async () => { await harness.current().setRegion({ start_sec: 5, end_sec: 15 }); });
      expect(harness.current().transport.loop).toBe(false);
      // …but L now toggles it, both ways.
      await act(async () => { key({ key: "l" }); });
      expect(harness.current().transport.loop).toBe(true);
      expect(mocks.api.setLoopRegion).toHaveBeenCalledWith({ start_sec: 5, end_sec: 15 });
      await act(async () => { key({ key: "l" }); });
      expect(harness.current().transport.loop).toBe(false);
      // Standard = forced WYSIWYG; L must not arm a hidden loop there.
      await act(async () => { harness.current().setForceWysiwyg(true); });
      await act(async () => { key({ key: "l" }); });
      expect(harness.current().transport.loop).toBe(false);
      await act(async () => { harness.root.unmount(); });
    });

    it("rolls the optimistic loop flag back when the backend rejects the change", async () => {
      const { harness } = await importOne();
      await act(async () => { await harness.current().setRegion({ start_sec: 5, end_sec: 15 }); });
      mocks.api.setLoopRegion.mockRejectedValueOnce(new Error("sink gone"));
      await act(async () => { await harness.current().toggleLoop(); });
      // The backend refused to arm; the UI must not claim a loop that is not
      // running.
      expect(harness.current().transport.loop).toBe(false);
      expect(harness.current().error).toContain("sink gone");
      await act(async () => { harness.root.unmount(); });
    });

    it("all of them yield to text entry and to focused value controls", async () => {
      const { harness } = await importOne();
      const text = document.createElement("input");
      text.type = "text";
      document.body.appendChild(text);
      const range = document.createElement("input");
      range.type = "range";
      document.body.appendChild(range);
      await act(async () => {
        key({ key: "ArrowRight", target: text });
        key({ key: "a", target: text });
        key({ key: "ArrowRight", target: range });
        key({ key: "a", target: range });
      });
      expect(harness.current().transport.currentTimeSec).toBe(0);
      expect(harness.current().transport.playbackKind).toBe("source");
      await act(async () => { harness.root.unmount(); });
    });

    // Owner decision 2026-08-25 (2026-08-20 review follow-up): Space is the
    // ONLY keyboard way to toggle a checkbox or radio, so on those two input
    // types the native toggle wins and the transport handler stays out of it
    // (no preventDefault, no play). Everywhere else Space remains transport.
    it("Space yields to checkboxes and radios but still drives transport elsewhere", async () => {
      const { harness } = await importOne();
      const checkbox = document.createElement("input");
      checkbox.type = "checkbox";
      document.body.appendChild(checkbox);
      const radio = document.createElement("input");
      radio.type = "radio";
      document.body.appendChild(radio);

      mocks.api.playTrack.mockClear();
      let onCheckbox!: KeyboardEvent;
      let onRadio!: KeyboardEvent;
      await act(async () => {
        onCheckbox = key({ key: " ", code: "Space", target: checkbox });
        onRadio = key({ key: " ", code: "Space", target: radio });
      });
      // Native toggle path untouched: not claimed, no playback started.
      expect(onCheckbox.defaultPrevented).toBe(false);
      expect(onRadio.defaultPrevented).toBe(false);
      expect(mocks.api.playTrack).not.toHaveBeenCalled();

      // Control: the same key with no special focus still starts playback and
      // claims the event (page must not scroll). Without this, the two
      // assertions above would pass vacuously if Space broke entirely.
      let onWindow!: KeyboardEvent;
      await act(async () => {
        onWindow = key({ key: " ", code: "Space" });
      });
      await waitFor(() => expect(mocks.api.playTrack).toHaveBeenCalled());
      expect(onWindow.defaultPrevented).toBe(true);

      checkbox.remove();
      radio.remove();
      await act(async () => { harness.root.unmount(); });
    });

    // 2026-09-22 review: with Help open, Space started playback, A flipped
    // Original/Mastered and → seeked the track behind the dialog. An
    // aria-modal dialog makes the workspace inert; its keys must be too.
    it("transport and history keys do nothing behind an open modal dialog", async () => {
      const { harness } = await importOne();
      await act(async () => { harness.current().setIntensity(0.82); });
      await waitFor(() => expect(harness.current().selectedSettings.intensity).toBe(0.82));

      const dialog = document.createElement("div");
      dialog.setAttribute("role", "dialog");
      dialog.setAttribute("aria-modal", "true");
      const inside = document.createElement("button");
      dialog.appendChild(inside);
      document.body.appendChild(dialog);

      mocks.api.playTrack.mockClear();
      let space!: KeyboardEvent;
      await act(async () => {
        space = key({ key: " ", code: "Space", target: inside });
        key({ key: "ArrowRight", target: inside });
        key({ key: "Home", target: inside });
        key({ key: "a", target: inside });
        key({ key: "z", ctrlKey: true, target: inside });
        // Focus can also sit outside the dialog (e.g. after a backdrop click).
        key({ key: "ArrowRight" });
        key({ key: "a" });
      });
      // Space stays with the dialog's focused button (native activation).
      expect(space.defaultPrevented).toBe(false);
      expect(mocks.api.playTrack).not.toHaveBeenCalled();
      expect(harness.current().transport.currentTimeSec).toBe(0);
      expect(harness.current().transport.playbackKind).toBe("source");
      expect(harness.current().selectedSettings.intensity).toBe(0.82);

      // Control: once the dialog closes the same keys work again, so the
      // assertions above cannot pass vacuously.
      dialog.remove();
      await act(async () => { key({ key: "ArrowRight" }); });
      expect(harness.current().transport.currentTimeSec).toBeCloseTo(5, 3);
      await act(async () => { key({ key: "z", ctrlKey: true }); });
      await waitFor(() => expect(harness.current().selectedSettings.intensity).toBe(0.5));
      await act(async () => { harness.root.unmount(); });
    });
  });

  it("re-pushes the live chain when switching Album<->Track during Mastered playback (§5)", async () => {
    const track = makeTrack("mode-switch-1", "C:/audio/modeswitch.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await waitFor(() => {
      expect(harness.current().transport.playbackKind).toBe("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    // Switch to Album mode mid-audition — the live chain must re-push with the
    // album flag so the stale Track-mode chain does not keep playing until an
    // unrelated edit.
    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setMode("album");
    });
    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenLastCalledWith(
        expect.any(Object),
        expect.any(Boolean),
        true, // album flag — now Album mode
      );
    });

    // And switching back to Track mode re-pushes with album:false.
    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setMode("track");
    });
    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenLastCalledWith(
        expect.any(Object),
        expect.any(Boolean),
        false,
      );
    });

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("requires analysis before Mastered audition or audit render, but still allows Original playback", async () => {
    const track = makeTrack("unanalyzed-1", "C:/audio/unanalyzed.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });
    expect(harness.current().selectedAnalysis).toBeUndefined();

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    expect(harness.current().transport.playbackKind).toBe("source");
    expect(harness.current().error).toBe(
      "Analyze this track before using Mastered playback.",
    );
    expect(mocks.api.playMaster).not.toHaveBeenCalled();

    await act(async () => {
      await harness.current().updatePreview();
    });
    expect(mocks.api.renderTrackPreview).not.toHaveBeenCalled();
    expect(harness.current().error).toBe(
      "Analyze this track before using Mastered playback.",
    );

    await act(async () => {
      await harness.current().togglePlay();
    });
    expect(mocks.api.playTrack).toHaveBeenCalledWith(track.id, track.path, 0);
    expect(mocks.api.playMaster).not.toHaveBeenCalled();

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("routes the export-LUFS preview live push through the EFFECTIVE landing (Standard WYSIWYG survives toggling the user flag off)", async () => {
    // Guard: in Standard (forceWysiwyg on, Volume Match off), toggling the
    // user-facing Preview LUFS flag OFF must NOT drop the live landing — the
    // forced-WYSIWYG flag still demands landing=true. setExportLufsPreview
    // must push effectivePreviewLanding() (= true here), not the raw `on`
    // (= false). Pushing raw `on` would silently un-land Standard playback.
    const track = makeTrack("eff-landing-1", "C:/audio/eff-landing.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await waitFor(() => {
      expect(harness.current().transport.playbackKind).toBe("master");
    });

    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    // Enter Standard: forceWysiwyg on (Volume Match stays off). This itself
    // fires a re-land push; let it fully drain before clearing so the only
    // push we assert on below is the one from setExportLufsPreview (both
    // sites carry identical settings, so we discriminate by timing, not args).
    await act(async () => {
      harness.current().setForceWysiwyg(true);
    });
    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalled();
    });

    mocks.api.updateChain.mockClear();
    // Drive the USER toggle OFF. Effective landing is still true (forced).
    await act(async () => {
      harness.current().setExportLufsPreview(false);
    });

    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalled();
    });
    // The push from setExportLufsPreview must carry the EFFECTIVE landing
    // (true — forced WYSIWYG), NOT the raw `on` (false). Assert on the most
    // recent call so a stray coalesced earlier push can't mask a regression.
    expect(mocks.api.updateChain).toHaveBeenLastCalledWith(
      expect.objectContaining({ volume_match: false }),
      true, // EFFECTIVE landing — forced WYSIWYG, not the raw `on` (false)
      false, // album flag — Track mode
    );
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("reflects a Track<->Album mode switch mid-Mastered-audition in the next updateChain (F2)", async () => {
    // F2 regression: switching mode is a bare state change that does NOT
    // re-prime playback, and update_chain previously reused the album flag
    // cached at the last playMaster. A live edit after the switch must carry
    // the CURRENT mode so the backend resolves album audition as non-adaptive
    // (album=true) and Track audition as adaptive again on the way back.
    const track = makeTrack("mode-switch-1", "C:/audio/mode-switch.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    // Load + play Mastered in Track mode (backend caches album=false).
    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    // Switch to Album mode WITHOUT re-priming, then make a live edit.
    await act(async () => {
      harness.current().setMode("album");
    });
    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setIntensity(0.42);
    });
    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalledWith(
        expect.objectContaining({ intensity: 0.42 }),
        expect.any(Boolean),
        true, // album flag follows the CURRENT mode, not the stale play cache
      );
    });

    // Switch back to Track mode and edit again: adaptive context restored.
    await act(async () => {
      harness.current().setMode("track");
    });
    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setIntensity(0.43);
    });
    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalledWith(
        expect.objectContaining({ intensity: 0.43 }),
        expect.any(Boolean),
        false,
      );
    });

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("pushes export-LUFS preview to the live album master when a following track is selected", async () => {
    // Regression for the hardcoded editingAlbumIntent:false in
    // setExportLufsPreview. In album mode, track A plays as the album master
    // while a *different* following track (B) is selected. Toggling export-LUFS
    // preview must still reach the live chain via the album-intent branch —
    // the per-track branch can't see B (it isn't the loaded track).
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const trackA = makeTrack("album-master-a", "C:/audio/a.wav");
    const trackB = makeTrack("album-follow-b", "C:/audio/b.wav");
    mocks.api.importTracks.mockResolvedValue([trackA, trackB]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([trackA.path, trackB.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(trackA.id);
    });

    await act(async () => {
      harness.current().setMode("album");
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    // Backend reports track A loaded and playing as the album master.
    await act(async () => {
      playbackHandler?.({
        track_id: trackA.id,
        position_sec: 3,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -12,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -14,
        lufs_integrated: -14,
        spectrum_db: [],
      });
    });

    // Select the following track B (not overriding the album intent).
    await act(async () => {
      harness.current().selectTrack(trackB.id);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(trackB.id);
    });

    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setExportLufsPreview(true);
    });

    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalled();
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("does not dispatch updateChain for direct edits while Original playback is loaded", async () => {
    const track = makeTrack("source-live-1", "C:/audio/source-live.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playTrack).toHaveBeenCalled();
    });

    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setIntensity(0.62);
      await new Promise((resolve) => setTimeout(resolve, 30));
    });

    expect(mocks.api.updateChain).not.toHaveBeenCalled();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("surfaces Mastered preview timeout as recoverable playback guidance", async () => {
    const track = makeTrack("long-master-1", "C:/audio/long-master.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.playMaster.mockRejectedValue(new Error("audio thread reply timeout"));
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });

    expect(harness.current().error).toBe(
      "Mastered preview is still preparing for this file. Wait a moment and try Mastered again, or export the master directly.",
    );
    expect(mocks.api.playMaster).toHaveBeenCalled();
    expect(harness.current().transport.isPlaying).toBe(false);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("estimates the live playhead when switching original/mastered", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const nowSpy = vi.spyOn(Date, "now");
    const track = makeTrack("switch-1", "C:/audio/switch.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    nowSpy.mockReturnValue(1_000);
    await act(async () => {
      playbackHandler?.({
        track_id: track.id,
        position_sec: 6,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -12,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -14,
        lufs_integrated: -14,
        spectrum_db: [],
      });
    });
    await waitFor(() => {
      expect(harness.current().transport.currentTimeSec).toBe(6);
    });

    mocks.api.playMaster.mockClear();
    nowSpy.mockReturnValue(1_250);
    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });

    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });
    expect(mocks.api.playMaster.mock.calls.at(-1)?.[3]).toBeCloseTo(6.25, 3);

    nowSpy.mockRestore();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("ignores a superseded A/B timeout after the newest switch succeeds", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const track = makeTrack("frantic-switch-1", "C:/audio/frantic-switch.wav");
    mocks.api.importTracks.mockResolvedValue([track]);

    let rejectStaleMaster!: (reason: unknown) => void;
    mocks.api.playMaster.mockImplementationOnce(
      () =>
        new Promise<void>((_resolve, reject) => {
          rejectStaleMaster = reject;
        }),
    );
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });
    await act(async () => {
      playbackHandler?.({
        track_id: track.id,
        position_sec: 3,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -12,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -14,
        lufs_integrated: -14,
        spectrum_db: [],
      });
    });

    let staleSwitch!: Promise<void>;
    await act(async () => {
      staleSwitch = harness.current().setPlaybackKind("master");
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalledTimes(1);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("source");
    });
    expect(harness.current().transport.playbackKind).toBe("source");
    expect(harness.current().error).toBeNull();

    await act(async () => {
      rejectStaleMaster(
        new Error(
          "Mastered preview did not become ready within 15 seconds; the file may still be decoding",
        ),
      );
      await staleSwitch;
    });

    expect(harness.current().transport.playbackKind).toBe("source");
    expect(harness.current().error).toBeNull();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("does not autoplay on a paused kind switch and resumes at the same playhead", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const track = {
      ...makeTrack("paused-switch-1", "C:/audio/paused switch.wav"),
      duration_seconds: 120,
    };
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      playbackHandler?.({
        track_id: track.id,
        position_sec: 42,
        is_playing: false,
        is_loaded: true,
        peak_dbfs: -120,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -120,
        lufs_integrated: -120,
        spectrum_db: [],
      });
    });
    await waitFor(() => {
      expect(harness.current().transport.currentTimeSec).toBe(42);
    });

    mocks.api.playMaster.mockClear();
    mocks.api.playTrack.mockClear();
    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });

    expect(harness.current().transport.playbackKind).toBe("master");
    expect(harness.current().transport.isPlaying).toBe(false);
    expect(mocks.api.playMaster).not.toHaveBeenCalled();
    expect(mocks.api.playTrack).not.toHaveBeenCalled();

    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });
    expect(mocks.api.playMaster.mock.calls.at(-1)?.[3]).toBeCloseTo(42, 1);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("resumes instead of restarting when paused in the final half-second", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const track = {
      ...makeTrack("paused-switch-end", "C:/audio/paused switch end.wav"),
      duration_seconds: 120,
    };
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      playbackHandler?.({
        track_id: track.id,
        position_sec: 119.75,
        is_playing: false,
        is_loaded: true,
        peak_dbfs: -120,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -120,
        lufs_integrated: -120,
        spectrum_db: [],
      });
    });
    await waitFor(() => {
      expect(harness.current().transport.currentTimeSec).toBe(119.75);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });

    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });
    expect(mocks.api.playMaster.mock.calls.at(-1)?.[3]).toBeCloseTo(119.75, 3);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("resumes a loaded sub-half-second source from zero instead of reloading it", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const track = {
      ...makeTrack("short-loaded", "C:/audio/short-loaded.wav"),
      duration_seconds: 0.4,
    };
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playTrack).toHaveBeenCalledWith(track.id, track.path, 0);
    });
    await act(async () => {
      playbackHandler?.({
        track_id: track.id,
        position_sec: 0,
        is_playing: false,
        is_loaded: true,
        peak_dbfs: -120,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -120,
        lufs_integrated: -120,
        spectrum_db: [],
      });
    });

    mocks.api.playTrack.mockClear();
    await act(async () => {
      await harness.current().togglePlay();
    });

    expect(mocks.api.playTrack).not.toHaveBeenCalled();
    expect(mocks.api.resumePlayback).toHaveBeenCalled();

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("honors enabled LUFS preview on subsequent live settings edits", async () => {
    const track = makeTrack("live-preview-1", "C:/audio/live preview.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    await act(async () => {
      harness.current().setExportLufsPreview(true);
    });

    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setIntensity(0.72);
    });
    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalledWith(
        expect.objectContaining({ intensity: 0.72 }),
        true,
        false, // album flag — Track mode
      );
    });

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("coalesces rapid live-edit updateChain calls into a single latest-wins IPC", async () => {
    // Fix B: sendUpdateChain is rAF-gated single-in-flight. A burst of
    // synchronous setIntensity calls within one frame must collapse to
    // exactly one api.updateChain call carrying the LAST intensity —
    // not three calls, not the first value.
    const track = makeTrack("coalesce-1", "C:/audio/coalesce.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().setIntensity(0.11);
      harness.current().setIntensity(0.55);
      harness.current().setIntensity(0.93);
    });

    // Wait for the rAF + microtask flush to actually call updateChain.
    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalled();
    });
    // Exactly one IPC for the burst — latest wins.
    expect(mocks.api.updateChain).toHaveBeenCalledTimes(1);
    expect(mocks.api.updateChain).toHaveBeenLastCalledWith(
      expect.objectContaining({ intensity: 0.93 }),
      expect.any(Boolean),
      expect.any(Boolean), // album flag
    );

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("pushes undo and redo restorations to the live chain during Mastered playback", async () => {
    const track = makeTrack("undo-redo-live-1", "C:/audio/undo-redo-live.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    await act(async () => {
      harness.current().setIntensity(0.82);
    });
    await waitFor(() => {
      expect(harness.current().selectedSettings.intensity).toBe(0.82);
      expect(mocks.api.updateChain).toHaveBeenCalledWith(
        expect.objectContaining({ intensity: 0.82 }),
        expect.any(Boolean),
        false,
      );
    });

    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().undo();
    });
    await waitFor(() => {
      expect(harness.current().selectedSettings.intensity).toBe(0.5);
      expect(mocks.api.updateChain).toHaveBeenCalledWith(
        expect.objectContaining({ intensity: 0.5 }),
        expect.any(Boolean),
        false,
      );
    });

    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().redo();
    });
    await waitFor(() => {
      expect(harness.current().selectedSettings.intensity).toBe(0.82);
      expect(mocks.api.updateChain).toHaveBeenCalledWith(
        expect.objectContaining({ intensity: 0.82 }),
        expect.any(Boolean),
        false,
      );
    });

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("asks where to save a track master and passes that path to render", async () => {
    const track = makeTrack("export-1", "C:/audio/export source.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue("/Users/daniel/Desktop/exported-master");
    mocks.api.renderTrackMaster.mockResolvedValue(
      makeRenderJob("/Users/daniel/Desktop/exported-master.wav"),
    );
    mocks.api.runExportChecks.mockResolvedValue([]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().exportMaster();
    });

    expect(mocks.save).toHaveBeenCalledWith({
      defaultPath: "export-1_mastered.wav",
      filters: [{ name: "WAV audio", extensions: ["wav"] }],
    });
    expect(mocks.api.renderTrackMaster).toHaveBeenCalledWith(
      track.id,
      track.path,
      DEFAULT_SETTINGS,
      "/Users/daniel/Desktop/exported-master.wav",
    );
    expect(harness.current().lastExportReceipt?.outputPath).toBe(
      "/Users/daniel/Desktop/exported-master.wav",
    );
    expect(lastExportDirectory(localStorage, "track")).toBe("/Users/daniel/Desktop");
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("records the chosen name when the engine diverted to a __n sibling, and nothing otherwise", async () => {
    // S6.4 (2026-09-01): never-overwrite is the engine's guard; the receipt
    // must say when it fired, so the user does not hunt for the name typed.
    const track = makeTrack("export-1", "C:/audio/export source.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.runExportChecks.mockResolvedValue([]);
    mocks.save.mockResolvedValue("C:/renders/Song Master.wav");
    mocks.api.renderTrackMaster.mockResolvedValue(
      makeRenderJob("C:/renders/Song Master__1.wav"),
    );
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().exportMaster();
    });
    expect(harness.current().lastExportReceipt?.outputPath).toBe(
      "C:/renders/Song Master__1.wav",
    );
    expect(harness.current().lastExportReceipt?.divertedFrom).toBe(
      "C:/renders/Song Master.wav",
    );

    // Same NAME back, even with the directory spelled differently → no
    // divert is recorded (the compare is on the file name on purpose).
    mocks.api.renderTrackMaster.mockResolvedValue(
      makeRenderJob("C:\\renders\\Song Master.wav"),
    );
    await act(async () => {
      await harness.current().exportMaster();
    });
    expect(harness.current().lastExportReceipt?.divertedFrom).toBeUndefined();

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("suggests a collision-free filename when the remembered export dir has a prior render", async () => {
    // Owner finding 2026-07-08: a second export of the same track pre-filled
    // the SAME name, so the only overwrite guard was the OS replace prompt.
    // With a remembered export dir, the suggestion must come from the
    // backend's collision check (first free of name.wav / name-2.wav / …).
    const track = makeTrack("export-1", "C:/audio/export source.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(null); // user cancels — we only care about the suggestion
    localStorage.setItem("yes-master:last-track-export-dir", "/Users/daniel/Desktop");
    mocks.api.suggestExportFilename.mockResolvedValue("export-1_mastered-2.wav");
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });
    await act(async () => {
      await harness.current().exportMaster();
    });

    expect(mocks.api.suggestExportFilename).toHaveBeenCalledWith(
      "/Users/daniel/Desktop",
      "export-1_mastered.wav",
    );
    expect(mocks.save).toHaveBeenCalledWith({
      defaultPath: "/Users/daniel/Desktop/export-1_mastered-2.wav",
      filters: [{ name: "WAV audio", extensions: ["wav"] }],
    });

    // Backend failure degrades to the base suggestion — never blocks export.
    mocks.save.mockClear();
    mocks.api.suggestExportFilename.mockRejectedValue(new Error("io"));
    await act(async () => {
      await harness.current().exportMaster();
    });
    expect(mocks.save).toHaveBeenCalledWith({
      defaultPath: "/Users/daniel/Desktop/export-1_mastered.wav",
      filters: [{ name: "WAV audio", extensions: ["wav"] }],
    });

    localStorage.removeItem("yes-master:last-track-export-dir");
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("captures export encoding before the save dialog and preserves settings across choices", async () => {
    const track = makeTrack("format-capture", "C:/audio/source.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.runExportChecks.mockResolvedValue([]);
    let resolveSave!: (value: string) => void;
    mocks.save.mockImplementation(() => new Promise<string>(resolve => { resolveSave = resolve; }));
    mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob("C:/exports/master.m4a"));
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    await waitFor(() => { expect(harness.current().selectedTrackId).toBe(track.id); });
    await act(async () => { harness.current().exportEncoding.onFormat("m4a"); });
    await act(async () => { harness.current().exportEncoding.onBitrate(192); });
    let exporting!: Promise<void>;
    await act(async () => { exporting = harness.current().exportMaster(); });
    await waitFor(() => { expect(mocks.save).toHaveBeenCalled(); });
    await act(async () => { harness.current().exportEncoding.onFormat("flac"); });
    await act(async () => { resolveSave("C:/exports/master.wav"); await exporting; });
    expect(mocks.api.renderTrackMaster).toHaveBeenCalledWith(track.id, track.path, DEFAULT_SETTINGS,
      "C:/exports/master.m4a", undefined, { format: "m4a", bitrate_kbps: 192 });
    await act(async () => { harness.current().exportEncoding.onFormat("m4a"); });
    expect(harness.current().exportEncoding.bitrate).toBe(192);
    await act(async () => { harness.current().exportEncoding.onFormat("mp3"); });
    expect(harness.current().exportEncoding.bitrate).toBe(320);
    await act(async () => { harness.root.unmount(); });
  });

  it("accepts an existing track master path returned by the save dialog", async () => {
    const track = makeTrack("export-overwrite", "C:/audio/export overwrite.wav");
    const outputPath = "/Users/daniel/Desktop/existing-master.wav";
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(outputPath);
    mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob(outputPath));
    mocks.api.runExportChecks.mockResolvedValue([]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().exportMaster();
    });

    expect(mocks.api.renderTrackMaster).toHaveBeenCalledWith(
      track.id,
      track.path,
      DEFAULT_SETTINGS,
      outputPath,
    );
    expect(harness.current().lastExportReceipt?.outputPath).toBe(outputPath);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("sends identical raw settings to preview and export — the backend owns profile injection (B2 WYSIWYG parity)", async () => {
    // B2: the FE no longer injects source_profile. render_track_preview and
    // render_track_master each resolve + inject the backend-derived profile
    // (keyed by track id) via the SAME apply_resolved_profile helper, so WYSIWYG
    // parity is now guaranteed server-side. At the FE boundary we assert the two
    // payloads are identical and carry no FE-injected profile.
    const track = makeTrack("export-adaptive", "C:/audio/adaptive.wav");
    const outputPath = "/Users/daniel/Desktop/adaptive-master.wav";
    const analysis: AnalysisResult = {
      ...makeAnalysis(track.id),
      spectral_balance_6band: {
        sub: 0.1,
        low: 0.25,
        low_mid: 0.2,
        mid: 0.2,
        presence: 0.15,
        air: 0.1,
      },
      dynamic_range_p95_p10_db: 6,
    };
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([analysis]);
    mocks.save.mockResolvedValue(outputPath);
    mocks.api.renderTrackPreview.mockResolvedValue(makeRenderJob(outputPath));
    mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob(outputPath));
    mocks.api.runExportChecks.mockResolvedValue([]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().updatePreview();
    });
    await act(async () => {
      await harness.current().exportMaster();
    });

    const previewSettings = mocks.api.renderTrackPreview.mock.calls.at(-1)?.[2];
    const exportSettings = mocks.api.renderTrackMaster.mock.calls.at(-1)?.[2];
    // FE no longer injects the profile — that is the backend's job now.
    expect(previewSettings?.advanced?.source_profile ?? null).toBeNull();
    expect(exportSettings?.advanced?.source_profile ?? null).toBeNull();
    // Same settings object reaches both render paths → backend derives the same
    // profile for each (WYSIWYG parity).
    expect(previewSettings).toEqual(exportSettings);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("passes backend adaptive traceability through the export report contract", async () => {
    const track = makeTrack("export-confidence", "C:/audio/confidence.wav");
    const outputPath = "/Users/daniel/Desktop/confidence-master.wav";
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(outputPath);
    mocks.api.renderTrackMaster.mockResolvedValue(
      makeRenderJob(outputPath, {
        effective_adaptive_strength: 0.5,
        source_profile_digest: "bright 0.50 / low 0.20 / density 0.10 / width 0.00",
        confidence_digest: "bright 0.80 / low 0.10 / density 0.40 / width 0.90",
      }),
    );
    mocks.api.runExportChecks.mockResolvedValue([]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().exportMaster();
    });

    expect(mocks.api.runExportChecks).toHaveBeenCalledWith(
      expect.objectContaining({
        effective_adaptive_strength: 0.5,
        source_profile_digest: "bright 0.50 / low 0.20 / density 0.10 / width 0.00",
        confidence_digest: "bright 0.80 / low 0.10 / density 0.40 / width 0.90",
      }),
      expect.any(Object),
      expect.any(Object),
    );

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("passes Windows-style picker paths through to track rendering unchanged", async () => {
    const track = makeTrack("export-windows", "C:\\audio\\export windows.wav");
    const outputPath = "C:\\Users\\Dan\\Desktop\\existing-master.wav";
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(outputPath);
    mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob(outputPath));
    mocks.api.runExportChecks.mockResolvedValue([]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().exportMaster();
    });

    expect(mocks.api.renderTrackMaster).toHaveBeenCalledWith(
      track.id,
      track.path,
      DEFAULT_SETTINGS,
      outputPath,
    );
    expect(lastExportDirectory(localStorage, "track")).toBe("C:\\Users\\Dan\\Desktop");
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("does not render when the export save dialog is cancelled", async () => {
    const track = makeTrack("export-cancel", "C:/audio/export cancel.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(null);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().exportMaster();
    });

    expect(mocks.save).toHaveBeenCalled();
    expect(mocks.api.renderTrackMaster).not.toHaveBeenCalled();
    expect(harness.current().isExporting).toBe(false);
    expect(harness.current().lastExportReceipt).toBeNull();
    expect(lastExportDirectory(localStorage, "track")).toBeNull();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("uses the last track export folder as the next save default", async () => {
    const track = makeTrack("export-repeat", "C:/audio/export repeat.wav");
    localStorage.setItem("yes-master:last-track-export-dir", "/Users/daniel/Desktop");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue("/Users/daniel/Desktop/repeated-master.wav");
    mocks.api.renderTrackMaster.mockResolvedValue(
      makeRenderJob("/Users/daniel/Desktop/repeated-master.wav"),
    );
    mocks.api.runExportChecks.mockResolvedValue([]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().exportMaster();
    });

    expect(mocks.save).toHaveBeenCalledWith({
      defaultPath: "/Users/daniel/Desktop/export-repeat_mastered.wav",
      filters: [{ name: "WAV audio", extensions: ["wav"] }],
    });
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("asks where to save an album plan export and passes that folder to render", async () => {
    const first = makeTrack("album-1", "C:/audio/album one.wav");
    const second = makeTrack("album-2", "C:/audio/album two.wav");
    const plan = makeAlbumPlan([first.id, second.id]);
    const outputDir = "/Users/daniel/Desktop/Album Masters";
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    mocks.open.mockResolvedValue(outputDir);
    mocks.api.planAlbum.mockResolvedValue(plan);
    mocks.api.renderAlbumPlan.mockResolvedValue({
      job_id: "album-render-job",
      status: { status: "done" },
      album_wav_path: `${outputDir}/album_continuous_1.wav`,
      manifest_path: `${outputDir}/manifest.json`,
      tracks: [
        {
          track_id: first.id,
          position: 0,
          output_path: `${outputDir}/album-1_mastered.wav`,
          measured_lufs: -14,
        },
        {
          track_id: second.id,
          position: 1,
          output_path: `${outputDir}/album-2_mastered.wav`,
          measured_lufs: -14,
        },
      ],
    });
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
    });

    await act(async () => {
      await harness.current().exportAlbumPlan();
    });

    expect(mocks.open).toHaveBeenCalledWith({
      directory: true,
      defaultPath: undefined,
      multiple: false,
      title: "Choose album export folder",
    });
    expect(mocks.api.renderAlbumPlan).toHaveBeenCalledWith(
      plan,
      expect.arrayContaining([
        expect.objectContaining({
          track_id: first.id,
          source_path: first.path,
        }),
        expect.objectContaining({
          track_id: second.id,
          source_path: second.path,
        }),
      ]),
      outputDir,
    );
    expect(harness.current().albumExportReport?.album_wav_path).toBe(
      `${outputDir}/album_continuous_1.wav`,
    );
    expect(lastExportDirectory(localStorage, "album")).toBe(outputDir);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("renders album-following tracks with album intent rather than stale per-track settings", async () => {
    const first = makeTrack("album-intent-1", "C:/audio/album intent one.wav");
    const second = makeTrack("album-intent-2", "C:/audio/album intent two.wav");
    const plan = makeAlbumPlan([first.id, second.id]);
    const outputDir = "/Users/daniel/Desktop/Album Masters";
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    mocks.open.mockResolvedValue(outputDir);
    mocks.api.planAlbum.mockResolvedValue(plan);
    mocks.api.renderAlbumPlan.mockResolvedValue({
      job_id: "album-render-job",
      status: { status: "done" },
      album_wav_path: `${outputDir}/album_continuous_1.wav`,
      manifest_path: `${outputDir}/manifest.json`,
      tracks: [],
    });
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
    });

    await act(async () => {
      harness.current().setMode("album");
    });
    await act(async () => {
      harness.current().setDeliveryProfile("cd");
    });
    expect(harness.current().followingAlbumIntent).toBe(true);
    expect(harness.current().selectedSettings.delivery_profile).toBe("cd");

    await act(async () => {
      await harness.current().exportAlbumPlan();
    });

    const renderTracks = mocks.api.renderAlbumPlan.mock.calls.at(-1)?.[1] as
      | import("../lib/api").AlbumTrackRenderInput[]
      | undefined;
    expect(renderTracks).toEqual(
      expect.arrayContaining([
        expect.objectContaining({
          track_id: first.id,
          settings: expect.objectContaining({
            delivery_profile: "cd",
            advanced: expect.objectContaining({
              lufs_offset_db: -14,
              ceiling_dbtp: -1,
              bit_depth: 16,
            }),
          }),
        }),
        expect.objectContaining({
          track_id: second.id,
          settings: expect.objectContaining({
            delivery_profile: "cd",
            advanced: expect.objectContaining({
              lufs_offset_db: -14,
              ceiling_dbtp: -1,
              bit_depth: 16,
            }),
          }),
        }),
      ]),
    );

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("uses fresh album intent after an album override is toggled back off", async () => {
    const first = makeTrack("album-fresh-1", "C:/audio/album fresh one.wav");
    const second = makeTrack("album-fresh-2", "C:/audio/album fresh two.wav");
    const plan = makeAlbumPlan([first.id, second.id]);
    const outputDir = "/Users/daniel/Desktop/Album Masters";
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    mocks.open.mockResolvedValue(outputDir);
    mocks.api.planAlbum.mockResolvedValue(plan);
    mocks.api.renderAlbumPlan.mockResolvedValue({
      job_id: "album-render-job",
      status: { status: "done" },
      album_wav_path: `${outputDir}/album_continuous_1.wav`,
      manifest_path: `${outputDir}/manifest.json`,
      tracks: [],
    });
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
    });

    await act(async () => {
      harness.current().setMode("album");
    });
    await act(async () => {
      harness.current().setDeliveryProfile("cd");
    });
    await act(async () => {
      harness.current().selectTrack(second.id);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(second.id);
    });

    await act(async () => {
      harness.current().toggleOverrideAlbum(second.id);
    });
    expect(harness.current().selectedIsOverriding).toBe(true);
    await act(async () => {
      harness.current().setPreset({ kind: "oomph" });
    });
    expect(harness.current().selectedSettings.preset).toEqual({ kind: "oomph" });
    await act(async () => {
      harness.current().toggleOverrideAlbum(second.id);
    });
    expect(harness.current().followingAlbumIntent).toBe(true);

    const albumIntent = harness.current().albumIntent;
    const divergentSettings: MasteringSettings = {
      ...albumIntent,
      preset: { kind: "oomph" },
    };

    await act(async () => {
      await harness.current().exportAlbumPlan();
    });

    const renderTracks =
      (mocks.api.renderAlbumPlan.mock.calls.at(-1)?.[1] as
        | import("../lib/api").AlbumTrackRenderInput[]
        | undefined) ?? [];
    const secondRenderInput = renderTracks.find(
      (track) => track.track_id === second.id,
    );
    expect(secondRenderInput?.settings).toEqual(albumIntent);
    expect(secondRenderInput?.settings).not.toEqual(divergentSettings);
    expect(secondRenderInput?.override_album).toBe(false);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("marks overridden tracks for full sound exemption in the render payload", async () => {
    // D9 (2026-07-03): the Override toggle promises "its own settings will
    // be applied at export" — the backend needs the flag to skip arc offset
    // + character bias, so the payload must carry it per track.
    const first = makeTrack("album-ovr-1", "C:/audio/album ovr one.wav");
    const second = makeTrack("album-ovr-2", "C:/audio/album ovr two.wav");
    const plan = makeAlbumPlan([first.id, second.id]);
    const outputDir = "/Users/daniel/Desktop/Album Masters";
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    mocks.open.mockResolvedValue(outputDir);
    mocks.api.planAlbum.mockResolvedValue(plan);
    mocks.api.renderAlbumPlan.mockResolvedValue({
      job_id: "album-render-job",
      status: { status: "done" },
      album_wav_path: `${outputDir}/album_continuous_1.wav`,
      manifest_path: `${outputDir}/manifest.json`,
      tracks: [],
    });
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
    });

    await act(async () => {
      harness.current().setMode("album");
    });
    await act(async () => {
      harness.current().selectTrack(second.id);
    });
    await act(async () => {
      harness.current().toggleOverrideAlbum(second.id);
    });
    expect(harness.current().selectedIsOverriding).toBe(true);

    await act(async () => {
      await harness.current().exportAlbumPlan();
    });

    const renderTracks =
      (mocks.api.renderAlbumPlan.mock.calls.at(-1)?.[1] as
        | import("../lib/api").AlbumTrackRenderInput[]
        | undefined) ?? [];
    expect(
      renderTracks.find((track) => track.track_id === first.id)?.override_album,
    ).toBe(false);
    expect(
      renderTracks.find((track) => track.track_id === second.id)
        ?.override_album,
    ).toBe(true);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("accepts an existing album export folder selected by the folder picker", async () => {
    const first = makeTrack("album-existing-1", "C:/audio/album existing one.wav");
    const second = makeTrack("album-existing-2", "C:/audio/album existing two.wav");
    const plan = makeAlbumPlan([first.id, second.id]);
    const outputDir = "/Users/daniel/Desktop/Album Masters";
    localStorage.setItem("yes-master:last-album-export-dir", outputDir);
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    mocks.open.mockResolvedValue(outputDir);
    mocks.api.planAlbum.mockResolvedValue(plan);
    mocks.api.renderAlbumPlan.mockResolvedValue({
      job_id: "album-render-job",
      status: { status: "done" },
      album_wav_path: `${outputDir}/album_continuous_1.wav`,
      manifest_path: `${outputDir}/manifest.json`,
      tracks: [],
    });
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
    });

    await act(async () => {
      await harness.current().exportAlbumPlan();
    });

    expect(mocks.open).toHaveBeenCalledWith({
      directory: true,
      defaultPath: outputDir,
      multiple: false,
      title: "Choose album export folder",
    });
    expect(mocks.api.renderAlbumPlan).toHaveBeenCalledWith(
      plan,
      expect.any(Array),
      outputDir,
    );
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("passes Windows-style album folders through to album rendering unchanged", async () => {
    const first = makeTrack("album-windows-1", "C:\\audio\\album one.wav");
    const second = makeTrack("album-windows-2", "C:\\audio\\album two.wav");
    const plan = makeAlbumPlan([first.id, second.id]);
    const outputDir = "C:\\Users\\Dan\\Desktop\\Album Masters";
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    mocks.open.mockResolvedValue(outputDir);
    mocks.api.planAlbum.mockResolvedValue(plan);
    mocks.api.renderAlbumPlan.mockResolvedValue({
      job_id: "album-render-job",
      status: { status: "done" },
      album_wav_path: `${outputDir}\\album_continuous_1.wav`,
      manifest_path: `${outputDir}\\manifest.json`,
      tracks: [],
    });
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
    });

    await act(async () => {
      await harness.current().exportAlbumPlan();
    });

    expect(mocks.api.renderAlbumPlan).toHaveBeenCalledWith(
      plan,
      expect.any(Array),
      outputDir,
    );
    expect(lastExportDirectory(localStorage, "album")).toBe(outputDir);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("replaces a cancelled Album receipt when a new export actually starts", async () => {
    const track = makeTrack("album-retry", "C:/audio/album retry.wav");
    const cancelledReport = {
      job_id: "cancelled-album",
      status: { status: "cancelled" },
      album_wav_path: "",
      manifest_path: "",
      tracks: [],
    };
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.planAlbum.mockResolvedValue(makeAlbumPlan([track.id]));
    mocks.open.mockResolvedValue("/exports");
    mocks.api.renderAlbumPlan.mockResolvedValueOnce(cancelledReport);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    await act(async () => { await harness.current().exportAlbumPlan(); });
    expect(harness.current().albumExportReport?.status.status).toBe("cancelled");

    // Dismissing the folder picker has not started a replacement export.
    mocks.open.mockResolvedValueOnce(null);
    await act(async () => { await harness.current().exportAlbumPlan(); });
    expect(harness.current().albumExportReport?.status.status).toBe("cancelled");

    let finish!: (report: typeof cancelledReport) => void;
    mocks.api.renderAlbumPlan.mockImplementationOnce(() => new Promise(resolve => { finish = resolve; }));
    let exporting!: Promise<void>;
    await act(async () => { exporting = harness.current().exportAlbumPlan(); });
    expect(harness.current().albumRendering).toBe(true);
    expect(harness.current().albumExportReport).toBeNull();
    expect(harness.current().renderFeedback).toBeNull();
    await act(async () => {
      finish({ ...cancelledReport, job_id: "finished-album", status: { status: "done" }, album_wav_path: "/exports/album.wav" });
      await exporting;
    });
    expect(harness.current().albumExportReport?.status.status).toBe("done");
    expect(harness.current().albumRendering).toBe(false);
    await act(async () => { harness.root.unmount(); });
  });

  it("does not render an album plan when the folder picker is cancelled", async () => {
    const first = makeTrack("album-cancel-1", "C:/audio/album cancel one.wav");
    const second = makeTrack("album-cancel-2", "C:/audio/album cancel two.wav");
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    mocks.open.mockResolvedValue(null);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(2);
    });

    await act(async () => {
      await harness.current().exportAlbumPlan();
    });

    expect(mocks.open).toHaveBeenCalled();
    expect(mocks.api.planAlbum).not.toHaveBeenCalled();
    expect(mocks.api.renderAlbumPlan).not.toHaveBeenCalled();
    expect(harness.current().albumRendering).toBe(false);
    expect(harness.current().albumExportReport).toBeNull();
    expect(lastExportDirectory(localStorage, "album")).toBeNull();
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("does not expose the legacy album export hook action", async () => {
    const harness = await renderHookHarness();

    expect("exportAlbum" in harness.current()).toBe(false);
    expect("isExportingAlbum" in harness.current()).toBe(false);
    await act(async () => {
      harness.root.unmount();
    });
  });

  it("exposes hadPriorSession=false when there is no restorable session", async () => {
    mocks.api.loadRecentSession.mockResolvedValue(NO_RECENT_SESSION);
    const harness = await renderHookHarness();
    await waitFor(() => {
      expect(harness.current().hadPriorSession).toBe(false);
    });
    await act(async () => harness.root.unmount());
  });

  it("resetToStandardManaged clears manual EQ but keeps preset/intensity", async () => {
    const track = makeTrack("reset-managed-1", "C:/audio/r.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    await waitFor(() => { expect(harness.current().selectedTrackId).toBe(track.id); });

    // Separate act blocks: updateSettings reads settingsMap from the
    // current-render closure (by design — see the hook), so batching these
    // into one act would have all three compute from the same stale base and
    // clobber each other. The established suite style (see resetToneControls)
    // is one edit per act.
    await act(async () => { harness.current().setPreset({ kind: "oomph" }); });
    await act(async () => { harness.current().setIntensity(0.8); });
    await act(async () => { harness.current().setEqBand("low", 4); });
    await waitFor(() => { expect(harness.current().selectedSettings.eq_low_db).toBe(4); });

    await act(async () => { harness.current().resetToStandardManaged(); });
    await waitFor(() => {
      const s = harness.current().selectedSettings;
      expect(s.eq_low_db).toBe(0);
      expect(s.preset).toEqual({ kind: "oomph" });
      expect(s.intensity).toBe(0.8);
    });
    await act(async () => harness.root.unmount());
  });

  it("exportStandardMaster renders with the fixed 44.1k/24-bit/-1 dBTP wrap", async () => {
    const track = makeTrack("std-export-1", "C:/audio/e.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue("C:/out/e.wav");
    mocks.api.renderTrackMaster.mockResolvedValue({
      id: "std-export-job",
      job_id: "std-export-job",
      kind: "master",
      target_tracks: [track.id],
      status: { status: "done" },
      progress: 1,
      started_at_iso: "2026-05-17T00:00:00.000Z",
      output_paths: ["C:/out/e.wav"],
      measurements: null,
    });
    mocks.api.runExportChecks.mockResolvedValue([]);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    await waitFor(() => { expect(harness.current().selectedTrackId).toBe(track.id); });

    await act(async () => { await harness.current().exportStandardMaster(); });
    await waitFor(() => { expect(mocks.api.renderTrackMaster).toHaveBeenCalled(); });

    const sent = mocks.api.renderTrackMaster.mock.calls[0][2] as { delivery_profile: string; advanced: { target_sample_rate: number; bit_depth: number; ceiling_dbtp: number } };
    expect(sent.delivery_profile).toBe("custom");
    expect(sent.advanced.target_sample_rate).toBe(44_100);
    expect(sent.advanced.bit_depth).toBe(24);
    expect(sent.advanced.ceiling_dbtp).toBe(-1);
    await act(async () => harness.root.unmount());
  });

  it("setForceWysiwyg never mutates the user-facing Preview LUFS toggle", async () => {
    const harness = await renderHookHarness();
    expect(harness.current().transport.exportLufsPreview).toBe(false);
    await act(async () => { harness.current().setForceWysiwyg(true); });
    // The internal flag drives landing; the visible Advanced toggle is untouched.
    expect(harness.current().transport.exportLufsPreview).toBe(false);
    await act(async () => { harness.current().setForceWysiwyg(false); });
    expect(harness.current().transport.exportLufsPreview).toBe(false);
    await act(async () => harness.root.unmount());
  });

  it("saveUserPreset resolves true on success and false on failure", async () => {
    const track = makeTrack("save-preset-1", "C:/audio/p.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    await waitFor(() => { expect(harness.current().selectedTrackId).toBe(track.id); });

    mocks.api.saveUserPreset.mockResolvedValueOnce({ id: "p1", name: "Mine", kind: "track", settings: {} });
    let ok: boolean | undefined;
    await act(async () => { ok = await harness.current().saveUserPreset("Mine"); });
    expect(ok).toBe(true);

    mocks.api.saveUserPreset.mockRejectedValueOnce(new Error("disk full"));
    let ok2: boolean | undefined;
    await act(async () => { ok2 = await harness.current().saveUserPreset("Other"); });
    expect(ok2).toBe(false);
    await act(async () => harness.root.unmount());
  });
});

describe("tone reset", () => {
  it("flattens intensity and every EQ band via resetToneControls", async () => {
    const track = makeTrack("reset-1", "C:/audio/reset.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    // Dirty the tone area: a couple of EQ bands + a non-default intensity.
    await act(async () => {
      harness.current().setEqBand("mid", 4);
    });
    await act(async () => {
      harness.current().setEqBand("sparkle", -2.5);
    });
    await act(async () => {
      harness.current().setIntensity(0.82);
    });
    await waitFor(() => {
      const s = harness.current().selectedSettings;
      expect(s.eq_mid_db).toBe(4);
      expect(s.eq_sparkle_db).toBe(-2.5);
      expect(s.intensity).toBe(0.82);
    });

    await act(async () => {
      harness.current().resetToneControls();
    });

    await waitFor(() => {
      const s = harness.current().selectedSettings;
      expect(s.intensity).toBe(0.5);
      expect(s.eq_sub_db).toBe(0);
      expect(s.eq_low_db).toBe(0);
      expect(s.eq_low_mid_db).toBe(0);
      expect(s.eq_mid_db).toBe(0);
      expect(s.eq_high_mid_db).toBe(0);
      expect(s.eq_high_db).toBe(0);
      expect(s.eq_sparkle_db).toBe(0);
    });

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("pushes the flattened tone to the live chain while a master is playing", async () => {
    const track = makeTrack("reset-live-1", "C:/audio/reset-live.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
    });

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => {
      expect(mocks.api.playMaster).toHaveBeenCalled();
    });

    await act(async () => {
      harness.current().setEqBand("mid", 6);
    });

    mocks.api.updateChain.mockClear();
    await act(async () => {
      harness.current().resetToneControls();
    });
    await waitFor(() => {
      expect(mocks.api.updateChain).toHaveBeenCalledWith(
        expect.objectContaining({ intensity: 0.5, eq_mid_db: 0 }),
        expect.any(Boolean),
        false, // Track mode → album flag false
      );
    });

    await act(async () => {
      harness.root.unmount();
    });
  });
});

describe("staged analysis progress", () => {
  it("keeps overlapping imports analyzing and ignores stale batch progress", async () => {
    let emitAnalysisProgress:
      | ((event: { batch_id: string; fraction: number; label: string }) => void)
      | undefined;
    mocks.onAnalysisProgress.mockImplementation((handler) => {
      emitAnalysisProgress = handler;
      return Promise.resolve(() => {});
    });

    const first = makeTrack("batch-a", "C:/audio/batch-a.wav");
    const second = makeTrack("batch-b", "C:/audio/batch-b.wav");
    mocks.api.importTracks.mockImplementation(async (paths: string[]) =>
      paths[0] === first.path ? [first] : [second],
    );
    const analyzeResolvers: Array<(value: AnalysisResult[]) => void> = [];
    mocks.api.analyzeTracks.mockImplementation(
      () =>
        new Promise<AnalysisResult[]>((resolve) => {
          analyzeResolvers.push(resolve);
        }),
    );

    const harness = await renderHookHarness();
    let firstImport!: Promise<void>;
    await act(async () => {
      firstImport = harness.current().importFiles([first.path]);
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(harness.current().isAnalyzing).toBe(true);
      expect(analyzeResolvers).toHaveLength(1);
    });

    let secondImport!: Promise<void>;
    await act(async () => {
      secondImport = harness.current().importFiles([second.path]);
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(harness.current().isAnalyzing).toBe(true);
      expect(analyzeResolvers).toHaveLength(2);
      expect(emitAnalysisProgress).toBeDefined();
    });

    const firstBatch = mocks.api.analyzeTracks.mock.calls[0]?.[1] as string;
    const secondBatch = mocks.api.analyzeTracks.mock.calls[1]?.[1] as string;
    expect(firstBatch).toBeTruthy();
    expect(secondBatch).toBeTruthy();
    expect(firstBatch).not.toBe(secondBatch);

    await act(async () => {
      emitAnalysisProgress?.({
        batch_id: secondBatch,
        fraction: 0.25,
        label: "Import B",
      });
    });
    expect(harness.current().analysisProgress).toEqual({
      label: "Import B",
      progress: 0.25,
    });

    await act(async () => {
      analyzeResolvers[0]([makeAnalysis(first.id)]);
      await firstImport;
    });
    expect(harness.current().isAnalyzing).toBe(true);

    await act(async () => {
      emitAnalysisProgress?.({
        batch_id: firstBatch,
        fraction: 0.95,
        label: "Late import A",
      });
    });
    expect(harness.current().analysisProgress).toEqual({
      label: "Import B",
      progress: 0.25,
    });

    await act(async () => {
      analyzeResolvers[1]([makeAnalysis(second.id)]);
      await secondImport;
    });
    await waitFor(() => {
      expect(harness.current().isAnalyzing).toBe(false);
    });

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("merges a late session-restore analysis without evicting imported analysis", async () => {
    const restored = makeTrack("restore-late", "C:/audio/restore-late.wav");
    const imported = makeTrack("import-during-restore", "C:/audio/import-during-restore.wav");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeProjectState(restored)));
    mocks.api.importTracks.mockResolvedValue([imported]);

    const analyzeResolvers: Array<(value: AnalysisResult[]) => void> = [];
    mocks.api.analyzeTracks.mockImplementation(
      () =>
        new Promise<AnalysisResult[]>((resolve) => {
          analyzeResolvers.push(resolve);
        }),
    );

    const harness = await renderHookHarness();
    await waitFor(() => {
      expect(harness.current().tracks.map((track) => track.id)).toContain(restored.id);
      expect(analyzeResolvers).toHaveLength(1);
    });

    let importDone!: Promise<void>;
    await act(async () => {
      importDone = harness.current().importFiles([imported.path]);
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(analyzeResolvers).toHaveLength(2);
    });

    await act(async () => {
      analyzeResolvers[1]([makeAnalysis(imported.id)]);
      await importDone;
    });
    await act(async () => {
      harness.current().selectTrack(imported.id);
    });
    expect(harness.current().selectedAnalysis?.track_id).toBe(imported.id);

    await act(async () => {
      analyzeResolvers[0]([makeAnalysis(restored.id)]);
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(mocks.api.prepareWaveform).toHaveBeenCalledWith(restored.id, restored.path, 1200);
    });
    await act(async () => {
      harness.current().selectTrack(imported.id);
    });
    expect(harness.current().selectedAnalysis?.track_id).toBe(imported.id);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("shows analyzing state while session restore analysis is pending", async () => {
    const restored = makeTrack("restore-pending", "C:/audio/restore-pending.wav");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeProjectState(restored)));
    let resolveRestore!: (value: AnalysisResult[]) => void;
    mocks.api.analyzeTracks.mockReturnValue(
      new Promise<AnalysisResult[]>((resolve) => {
        resolveRestore = resolve;
      }),
    );

    const harness = await renderHookHarness();
    await waitFor(() => {
      expect(harness.current().isAnalyzing).toBe(true);
      expect(harness.current().analysisProgress?.label).toBe("Waiting to analyze");
    });

    await act(async () => {
      resolveRestore([makeAnalysis(restored.id)]);
      await Promise.resolve();
    });
    await waitFor(() => {
      expect(harness.current().isAnalyzing).toBe(false);
    });

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("ignores playback ticks for a non-selected track", async () => {
    let playbackHandler:
      | ((tick: {
          track_id: string | null;
          position_sec: number;
          is_playing: boolean;
          is_loaded: boolean;
          peak_dbfs: number;
          gr_low_db: number;
          gr_mid_db: number;
          gr_high_db: number;
          lufs_momentary: number;
          lufs_integrated: number;
          spectrum_db: number[];
        }) => void)
      | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const first = makeTrack("tick-a", "C:/audio/tick-a.wav");
    const second = makeTrack("tick-b", "C:/audio/tick-b.wav");
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await act(async () => {
      harness.current().selectTrack(second.id);
    });
    expect(harness.current().transport.currentTimeSec).toBe(0);

    await act(async () => {
      playbackHandler?.({
        track_id: first.id,
        position_sec: 17,
        is_playing: true,
        is_loaded: true,
        peak_dbfs: -6,
        gr_low_db: -120,
        gr_mid_db: -120,
        gr_high_db: -120,
        lufs_momentary: -12,
        lufs_integrated: -14,
        spectrum_db: [-30],
      });
    });
    expect(harness.current().transport.currentTimeSec).toBe(0);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("ignores landing status events for a non-selected track", async () => {
    let landingHandler:
      | ((
          pending: boolean,
          event: { track_id: string | null; pending: boolean },
        ) => void)
      | undefined;
    mocks.onLandingStatus.mockImplementation((handler) => {
      landingHandler = handler;
      return Promise.resolve(() => {});
    });
    const first = makeTrack("landing-a", "C:/audio/landing-a.wav");
    const second = makeTrack("landing-b", "C:/audio/landing-b.wav");
    mocks.api.importTracks.mockResolvedValue([first, second]);
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis(first.id),
      makeAnalysis(second.id),
    ]);
    const harness = await renderHookHarness();

    await act(async () => {
      await harness.current().importFiles([first.path, second.path]);
    });
    await act(async () => {
      harness.current().selectTrack(second.id);
    });

    await act(async () => {
      landingHandler?.(true, { track_id: first.id, pending: true });
    });
    expect(harness.current().landingPending).toBe(false);

    await act(async () => {
      landingHandler?.(true, { track_id: second.id, pending: true });
    });
    expect(harness.current().landingPending).toBe(true);

    await act(async () => {
      harness.root.unmount();
    });
  });

  it("waits for real analysis progress instead of advancing stages on a timer", async () => {
    const track=makeTrack("track-a","/in/a.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const pending=deferred<AnalysisResult[]>();
    mocks.api.analyzeTracks.mockReturnValue(pending.promise);
    const harness=await renderHookHarness();
    let importDone!:Promise<void>;
    await act(async()=>{importDone=harness.current().importFiles([track.path]);});
    const batchId=mocks.api.analyzeTracks.mock.calls[0][1];
    expect(harness.current().analysisProgress).toEqual({label:"Waiting to analyze",progress:0});
    const progress=mocks.onAnalysisProgress.mock.calls[0][0];
    await act(async()=>{progress({batch_id:batchId,track_id:track.id,label:"Reading tonal balance",fraction:0.4});});
    expect(harness.current().analysisProgress).toMatchObject({label:"Reading tonal balance",progress:0.4});
    await act(async()=>{pending.resolve([makeAnalysis(track.id)]);await importDone;});
    expect(harness.current().analysisProgress).toBeNull();
    await act(async()=>harness.root.unmount());
  });

  it("clears staged progress when analysis fails", async () => {
    const track = makeTrack("track-a", "/in/a.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    let rejectAnalyze!: (reason?: unknown) => void;
    mocks.api.analyzeTracks.mockReturnValue(
      new Promise<AnalysisResult[]>((_, reject) => {
        rejectAnalyze = reject;
      }),
    );

    const harness = await renderHookHarness();
    try {
      let importDone!: Promise<void>;
      await act(async () => {
        importDone = harness.current().importFiles([track.path]);
      });
      expect(harness.current().isAnalyzing).toBe(true);
      expect(harness.current().analysisProgress?.label).toBe("Waiting to analyze");

      await act(async () => {
        rejectAnalyze(new Error("analyze boom"));
        await importDone;
      });
      expect(harness.current().isAnalyzing).toBe(false);
      expect(harness.current().analysisProgress).toBeNull();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });
});

describe("render progress timer", () => {
  function captureRenderProgress() {
    let emitRenderProgress!: (evt: {
      job_id?: string;
      fraction: number;
      kind: "preview" | "master" | "album";
    }) => void;
    mocks.onRenderProgress.mockImplementation((cb) => {
      emitRenderProgress = (evt) =>
        cb({ job_id: evt.job_id ?? "test-render-job", ...evt });
      return Promise.resolve(() => {});
    });
    return () => emitRenderProgress;
  }

  it("a previous render's completion clear does not wipe a newly-started render", async () => {
    const getEmitRenderProgress = captureRenderProgress();

    const harness = await renderHookHarness();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      // Render A completes -> schedules the 600ms "clear the bar" timer.
      await act(async () => {
        getEmitRenderProgress()({ fraction: 1.0, kind: "master" });
      });
      // Render B starts <600ms later (a fresh, non-completion event).
      await act(async () => {
        vi.advanceTimersByTime(100);
        getEmitRenderProgress()({ fraction: 0.1, kind: "master" });
      });
      // Past A's 600ms window: its stale clear must NOT have fired.
      await act(async () => {
        vi.advanceTimersByTime(600);
      });
      expect(harness.current().renderProgress).toEqual({
        job_id: "test-render-job",
        fraction: 0.1,
        kind: "master",
      });
    } finally {
      vi.useRealTimers();
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("clears incomplete preview progress when preview rendering fails", async () => {
    const getEmitRenderProgress = captureRenderProgress();
    const track = makeTrack("preview-error", "C:/audio/preview-error.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.api.renderTrackPreview.mockImplementation(async () => {
      getEmitRenderProgress()({ fraction: 0.42, kind: "preview" });
      throw new Error("preview render failed");
    });
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        await harness.current().importFiles([track.path]);
      });
      await waitFor(() => {
        expect(harness.current().selectedTrackId).toBe(track.id);
      });

      await act(async () => {
        await harness.current().updatePreview();
      });

      expect(harness.current().error).toContain("preview render failed");
      expect(harness.current().isRendering).toBe(false);
      expect(harness.current().renderProgress).toBeNull();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("clears incomplete master progress when master rendering fails", async () => {
    const getEmitRenderProgress = captureRenderProgress();
    const track = makeTrack("master-error", "C:/audio/master-error.wav");
    const outputPath = "/Users/daniel/Desktop/master-error.wav";
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(outputPath);
    mocks.api.renderTrackMaster.mockImplementation(async () => {
      getEmitRenderProgress()({ fraction: 0.53, kind: "master" });
      throw new Error("master render failed");
    });
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        await harness.current().importFiles([track.path]);
      });
      await waitFor(() => {
        expect(harness.current().selectedTrackId).toBe(track.id);
      });

      await act(async () => {
        await harness.current().exportMaster();
      });

      expect(harness.current().error).toContain("master render failed");
      expect(harness.current().isExporting).toBe(false);
      expect(harness.current().renderProgress).toBeNull();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("cancels the active render by job id", async () => {
    const getEmitRenderProgress = captureRenderProgress();
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        getEmitRenderProgress()({
          job_id: "render-job-cancel-me",
          fraction: 0.24,
          kind: "master",
        });
      });

      await act(async () => {
        await harness.current().cancelActiveRender();
      });

      expect(mocks.api.cancelRender).toHaveBeenCalledWith("render-job-cancel-me");
      expect(harness.current().cancelRequestedJobId).toBe("render-job-cancel-me");
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("treats a cancelled master export as user-visible state, not an error", async () => {
    const getEmitRenderProgress = captureRenderProgress();
    const track = makeTrack("master-cancelled", "C:/audio/master-cancelled.wav");
    const outputPath = "/Users/daniel/Desktop/master-cancelled.wav";
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(outputPath);
    mocks.api.renderTrackMaster.mockImplementation(async () => {
      getEmitRenderProgress()({
        job_id: "cancelled-master-job",
        fraction: 0.53,
        kind: "master",
      });
      return {
        ...makeRenderJob(outputPath),
        id: "cancelled-master-job",
        job_id: "cancelled-master-job",
        status: { status: "cancelled" },
        progress: 0.53,
        output_paths: [],
        measurements: null,
      } satisfies RenderJob;
    });
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        await harness.current().importFiles([track.path]);
      });
      await waitFor(() => {
        expect(harness.current().selectedTrackId).toBe(track.id);
      });

      await act(async () => {
        await harness.current().exportMaster();
      });

      expect(mocks.api.runExportChecks).not.toHaveBeenCalled();
      expect(harness.current().lastExportReceipt).toBeNull();
      expect(harness.current().error).toBeNull();
      expect(harness.current().renderFeedback?.message).toBe(
        "Export cancelled. No file was written.",
      );
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("clears stale master progress when export is cancelled before rendering", async () => {
    const getEmitRenderProgress = captureRenderProgress();
    const track = makeTrack("master-cancel", "C:/audio/master-cancel.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(null);
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        await harness.current().importFiles([track.path]);
      });
      await waitFor(() => {
        expect(harness.current().selectedTrackId).toBe(track.id);
      });
      await act(async () => {
        getEmitRenderProgress()({ fraction: 0.31, kind: "master" });
      });
      expect(harness.current().renderProgress).toEqual({
        job_id: "test-render-job",
        fraction: 0.31,
        kind: "master",
      });

      await act(async () => {
        await harness.current().exportMaster();
      });

      expect(mocks.api.renderTrackMaster).not.toHaveBeenCalled();
      expect(harness.current().renderProgress).toBeNull();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  // U10(b) — retry. Cancel was proven not to claim success; a FAILED export
  // had no equivalent proof that the app comes back from it. A dead end after
  // a transient write failure is the difference between "try again" and "this
  // app is broken", and it is exactly the state a beta tester hits first.
  it("recovers from a failed export and lets the next attempt through", async () => {
    const track = makeTrack("master-retry", "C:/audio/master-retry.wav");
    const outputPath = "/Users/daniel/Desktop/master-retry.wav";
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis(track.id)]);
    mocks.save.mockResolvedValue(outputPath);
    mocks.api.renderTrackMaster.mockRejectedValueOnce(
      new Error("io error: The process cannot access the file"),
    );
    const harness = await renderHookHarness();

    try {
      await act(async () => {
        await harness.current().importFiles([track.path]);
      });
      await waitFor(() => {
        expect(harness.current().selectedTrackId).toBe(track.id);
      });

      await act(async () => {
        await harness.current().exportMaster();
      });

      // The failure is reported in plain language with the raw cause kept for
      // diagnosis, and it does NOT masquerade as a receipt.
      expect(harness.current().lastExportReceipt).toBeNull();
      expect(harness.current().error).toContain(
        "Couldn't access the file. It may be moved, locked, or in use.",
      );
      expect(harness.current().error).toContain("io error");
      // Crucially, the in-flight latch is released — a stuck `isExporting`
      // would leave Export permanently disabled with an accurate-sounding
      // "an export is already running" reason and no way out.
      expect(harness.current().isExporting).toBe(false);

      await act(async () => {
        harness.current().clearError();
      });
      expect(harness.current().error).toBeNull();

      // Retry: same action, now succeeding, produces a real receipt.
      mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob(outputPath));
      mocks.api.runExportChecks.mockResolvedValue([]);
      await act(async () => {
        await harness.current().exportMaster();
      });

      expect(harness.current().error).toBeNull();
      expect(harness.current().lastExportReceipt?.outputPath).toBe(outputPath);
      expect(mocks.api.renderTrackMaster).toHaveBeenCalledTimes(2);
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });
});

describe("Cancel stays available until the render command settles (beta-fix S7)", () => {
  type ProgressEvent = { job_id: string; fraction: number; kind: "preview" | "master" | "album" };
  function captureProgress() {
    let emit: ((evt: ProgressEvent) => void) | undefined;
    mocks.onRenderProgress.mockImplementation((cb) => {
      emit = cb;
      return Promise.resolve(() => {});
    });
    return (evt: ProgressEvent) => emit!(evt);
  }
  function deferredJob() {
    let resolve!: (job: RenderJob) => void;
    const promise = new Promise<RenderJob>((res) => {
      resolve = res;
    });
    return { promise, resolve };
  }
  function job(status: RenderJob["status"], paths: string[] = []): RenderJob {
    return {
      id: "job-7",
      job_id: "job-7",
      kind: "master",
      target_tracks: ["s7"],
      status,
      progress: 1,
      started_at_iso: "2026-12-01T00:00:00Z",
      output_paths: paths,
      measurements: null,
    };
  }
  async function exportInFlight() {
    const emit = captureProgress();
    const track = makeTrack("s7", "C:/audio/s7.wav");
    mocks.api.importTracks.mockResolvedValueOnce([track]);
    mocks.save.mockResolvedValue("C:/exports/s7.wav");
    mocks.api.runExportChecks.mockResolvedValue([]);
    const reply = deferredJob();
    mocks.api.renderTrackMaster.mockReturnValueOnce(reply.promise);
    const harness = await renderHookHarness();
    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    let done!: Promise<void>;
    await act(async () => {
      done = harness.current().exportMaster();
    });
    await waitFor(() => {
      expect(mocks.api.renderTrackMaster).toHaveBeenCalled();
    });
    return { harness, emit, reply, done: () => done };
  }

  it("keeps the job and Cancel through the work after 100%, and clears them when the command settles", async () => {
    const { harness, emit, reply, done } = await exportInFlight();
    try {
      await act(async () => {
        emit({ job_id: "job-7", fraction: 0.5, kind: "master" });
        emit({ job_id: "job-7", fraction: 1, kind: "master" });
      });
      // Well past the old 600 ms clear: still converting, verifying, writing.
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 800));
      });
      expect(harness.current().renderProgress).toEqual({
        job_id: "job-7",
        fraction: 1,
        kind: "master",
      });
      expect(harness.current().isExporting).toBe(true);

      await act(async () => {
        await harness.current().cancelActiveRender();
      });
      expect(mocks.api.cancelRender).toHaveBeenCalledWith("job-7");
      expect(harness.current().cancelRequestedJobId).toBe("job-7");

      await act(async () => {
        reply.resolve(job({ status: "cancelled" }));
        await done();
      });
      expect(harness.current().renderProgress).toBeNull();
      expect(harness.current().cancelRequestedJobId).toBeNull();
      expect(harness.current().isExporting).toBe(false);
      expect(harness.current().renderFeedback?.kind).toBe("master");
      expect(harness.current().lastExportReceipt).toBeNull();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  }, 10_000);

  it("clears the bar the moment a finished export settles", async () => {
    const { harness, emit, reply, done } = await exportInFlight();
    try {
      await act(async () => {
        emit({ job_id: "job-7", fraction: 1, kind: "master" });
      });
      await act(async () => {
        reply.resolve(job({ status: "done" }, ["C:/exports/s7.wav"]));
        await done();
      });
      expect(harness.current().renderProgress).toBeNull();
      expect(harness.current().lastExportReceipt?.outputPath).toBe("C:/exports/s7.wav");
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("leaves no stuck bar or Cancel when a project is opened while an export runs (with S2's guard)", async () => {
    const { harness, emit, reply, done } = await exportInFlight();
    try {
      await act(async () => {
        emit({ job_id: "job-7", fraction: 0.4, kind: "master" });
      });
      const next = makeTrack("s7-next", "C:/audio/s7-next.wav");
      mocks.open.mockResolvedValueOnce("C:/projects/next.ams.json");
      mocks.api.loadProject.mockResolvedValueOnce(makeProjectState(next));
      await act(async () => {
        await harness.current().openProjectFromDisk();
      });
      expect(harness.current().selectedTrackId).toBe(next.id);
      // The old project's export keeps running and can still be cancelled.
      expect(harness.current().renderProgress?.job_id).toBe("job-7");
      await act(async () => {
        emit({ job_id: "job-7", fraction: 1, kind: "master" });
      });
      await act(async () => {
        reply.resolve(job({ status: "done" }, ["C:/exports/s7.wav"]));
        await done();
      });
      expect(harness.current().renderProgress).toBeNull();
      expect(harness.current().cancelRequestedJobId).toBeNull();
      expect(harness.current().isExporting).toBe(false);
      expect(harness.current().lastExportReceipt).toBeNull();
      // And it stays that way: no late timer brings it back.
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 700));
      });
      expect(harness.current().renderProgress).toBeNull();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  }, 10_000);

  it("keeps an album render's bar through its final assembly too", async () => {
    const emit = captureProgress();
    const tracks = [makeTrack("al-1", "C:/audio/al-1.wav"), makeTrack("al-2", "C:/audio/al-2.wav")];
    mocks.api.importTracks.mockResolvedValueOnce(tracks);
    mocks.open.mockResolvedValue("C:/exports/album");
    mocks.api.planAlbum.mockResolvedValue({
      title: "A",
      tracks: tracks.map((t, i) => ({ track_id: t.id, position: i + 1 })),
      transitions: [],
    } as unknown as AlbumPlan);
    let resolveAlbum!: (report: unknown) => void;
    mocks.api.renderAlbumPlan.mockReturnValueOnce(
      new Promise((resolve) => {
        resolveAlbum = resolve;
      }),
    );
    const harness = await renderHookHarness();
    try {
      await act(async () => {
        await harness.current().importFiles(tracks.map((t) => t.path));
      });
      await act(async () => {
        harness.current().setMode("album");
      });
      let done!: Promise<void>;
      await act(async () => {
        done = harness.current().exportAlbumPlan();
      });
      await waitFor(() => {
        expect(mocks.api.renderAlbumPlan).toHaveBeenCalled();
      });
      await act(async () => {
        emit({ job_id: "album-7", fraction: 1, kind: "album" });
      });
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 800));
      });
      expect(harness.current().renderProgress?.job_id).toBe("album-7");
      expect(harness.current().albumRendering).toBe(true);
      await act(async () => {
        resolveAlbum({
          job_id: "album-7",
          status: { status: "done" },
          album_wav_path: "C:/exports/album/A.wav",
          manifest_path: "C:/exports/album/metadata/manifest.json",
          tracks: [],
        });
        await done;
      });
      expect(harness.current().renderProgress).toBeNull();
      expect(harness.current().albumRendering).toBe(false);
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  }, 10_000);
});

describe("Standard auditions the recipe it exports (beta-fix S3)", () => {
  type Sent = MasteringSettings;
  const recipe = (s: Sent) => ({
    profile: s.delivery_profile,
    target: s.advanced.lufs_offset_db,
    ceiling: s.advanced.ceiling_dbtp,
  });

  for (const profile of ["broadcast-us", "apple-music"] as const) {
    it(`${profile} chosen in Advanced: preparation, playback, live edits and export agree in Standard`, async () => {
      let playbackHandler: ((tick: Record<string, unknown>) => void) | undefined;
      mocks.onPlaybackTick.mockImplementation((handler) => {
        playbackHandler = handler;
        return Promise.resolve(() => {});
      });
      const track = makeTrack(`std-${profile}`, `C:/audio/${profile}.wav`);
      mocks.api.importTracks.mockResolvedValueOnce([track]);
      mocks.save.mockResolvedValue(`C:/exports/${profile}.wav`);
      mocks.api.renderTrackMaster.mockResolvedValue({
        id: "job",
        job_id: "job",
        kind: "master",
        target_tracks: [track.id],
        status: { status: "done" },
        progress: 1,
        started_at_iso: "2026-12-01T00:00:00Z",
        output_paths: [`C:/exports/${profile}.wav`],
        measurements: null,
      } satisfies RenderJob);
      mocks.api.runExportChecks.mockResolvedValue([]);
      const harness = await renderHookHarness();
      try {
        await act(async () => {
          await harness.current().importFiles([track.path]);
        });
        // Advanced: pick the profile.
        await act(async () => {
          harness.current().setDeliveryProfile(profile);
        });
        expect(harness.current().selectedSettings.delivery_profile).toBe(profile);

        // Standard view.
        await act(async () => {
          harness.current().setForceWysiwyg(true);
        });
        await waitFor(() => {
          expect(mocks.api.preparePreviewLevel).toHaveBeenCalled();
        });
        const prepared = (mocks.api.preparePreviewLevel as Mock).mock.calls.at(-1)![3] as Sent;
        const expected = { profile: "custom", target: -14, ceiling: -1 };
        expect(recipe(prepared)).toEqual(expected);
        // The format stays what the stored profile resolves to (48 kHz / 24-bit).
        expect(prepared.advanced.target_sample_rate).toBe(48_000);
        expect(prepared.advanced.bit_depth).toBe(24);

        // Playback.
        await act(async () => {
          await harness.current().setPlaybackKind("master");
        });
        await act(async () => {
          await harness.current().togglePlay();
        });
        const played = (mocks.api.playMaster as Mock).mock.calls.at(-1)![2] as Sent;
        expect(recipe(played)).toEqual(expected);
        expect(played.advanced.target_sample_rate).toBe(48_000);

        // A live edit while the master plays.
        await act(async () => {
          playbackHandler?.({
            track_id: track.id,
            position_sec: 1,
            is_playing: true,
            is_loaded: true,
            peak_dbfs: -6,
            gr_low_db: -120,
            gr_mid_db: -120,
            gr_high_db: -120,
            lufs_momentary: -14,
            lufs_integrated: -14,
          });
        });
        (mocks.api.updateChain as Mock).mockClear();
        await act(async () => {
          harness.current().setIntensity(0.7);
        });
        await waitFor(() => {
          expect(mocks.api.updateChain).toHaveBeenCalled();
        });
        const updated = (mocks.api.updateChain as Mock).mock.calls.at(-1)![0] as Sent;
        expect(recipe(updated)).toEqual(expected);
        expect(updated.intensity).toBe(0.7);

        // Export (Standard's Create Master).
        await act(async () => {
          await harness.current().exportStandardMaster();
        });
        const rendered = (mocks.api.renderTrackMaster as Mock).mock.calls.at(-1)![2] as Sent;
        expect(recipe(rendered)).toEqual(expected);

        // Stored settings untouched; back in Advanced the profile is audible again.
        expect(harness.current().selectedSettings.delivery_profile).toBe(profile);
        (mocks.api.updateChain as Mock).mockClear();
        await act(async () => {
          harness.current().setForceWysiwyg(false);
        });
        await waitFor(() => {
          expect(mocks.api.updateChain).toHaveBeenCalled();
        });
        const advanced = (mocks.api.updateChain as Mock).mock.calls.at(-1)![0] as Sent;
        expect(advanced.delivery_profile).toBe(profile);
        expect(harness.current().selectedSettings.delivery_profile).toBe(profile);
      } finally {
        await act(async () => {
          harness.root.unmount();
        });
      }
    });
  }
});

describe("useTrackMaster project replacement (beta-fix S2)", () => {
  function deferredValue<T>() {
    let resolve!: (value: T) => void;
    let reject!: (err: unknown) => void;
    const promise = new Promise<T>((res, rej) => {
      resolve = res;
      reject = rej;
    });
    return { promise, resolve, reject };
  }

  function projectWith(
    track: ImportedTrack,
    settings: Partial<MasteringSettings> = {},
  ): ProjectState {
    return {
      ...makeProjectState(track),
      track_settings: { [track.id]: { ...DEFAULT_SETTINGS, ...settings } },
    };
  }

  async function openProject(
    harness: Awaited<ReturnType<typeof renderHookHarness>>,
    state: ProjectState,
    path = "C:/projects/next.ams.json",
  ) {
    mocks.open.mockResolvedValueOnce(path);
    mocks.api.loadProject.mockResolvedValueOnce(state);
    await act(async () => {
      await harness.current().openProjectFromDisk();
    });
  }

  it("clears Undo: after opening B, Undo cannot bring back A's settings", async () => {
    const a = makeTrack("project-a", "C:/audio/a.wav");
    const b = makeTrack("project-b", "C:/audio/b.wav");
    const harness = await renderHookHarness();
    try {
      await openProject(harness, projectWith(a, { intensity: 0.3 }));
      await act(async () => {
        harness.current().setIntensity(0.9);
      });
      expect(harness.current().canUndo).toBe(true);

      await openProject(harness, projectWith(b, { intensity: 0.6 }));
      expect(harness.current().canUndo).toBe(false);
      expect(harness.current().canRedo).toBe(false);
      await act(async () => {
        harness.current().undo();
      });
      expect(harness.current().tracks.map((t) => t.id)).toEqual([b.id]);
      expect(harness.current().selectedSettings.intensity).toBe(0.6);

      // The first edit after the switch is its own undo step (the coalescing
      // window was reset), and it undoes to B, never to A.
      await act(async () => {
        harness.current().setIntensity(0.2);
      });
      await act(async () => {
        harness.current().undo();
      });
      expect(harness.current().selectedSettings.intensity).toBe(0.6);
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("stops the old project's playback when a project is opened mid-play", async () => {
    let playbackHandler: ((tick: Record<string, unknown>) => void) | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    const a = makeTrack("playing-a", "C:/audio/playing-a.wav");
    const b = makeTrack("playing-b", "C:/audio/playing-b.wav");
    const harness = await renderHookHarness();
    try {
      await openProject(harness, projectWith(a));
      await act(async () => {
        await harness.current().togglePlay();
      });
      expect(mocks.api.playTrack).toHaveBeenCalledWith(a.id, a.path, 0);
      await act(async () => {
        playbackHandler?.({
          track_id: a.id,
          position_sec: 4,
          is_playing: true,
          is_loaded: true,
          peak_dbfs: -6,
          gr_low_db: -120,
          gr_mid_db: -120,
          gr_high_db: -120,
          lufs_momentary: -14,
          lufs_integrated: -14,
        });
      });
      expect(harness.current().transport.isPlaying).toBe(true);
      mocks.api.stopPlayback.mockClear();

      await openProject(harness, projectWith(b));
      expect(mocks.api.stopPlayback).toHaveBeenCalled();
      expect(harness.current().transport.isPlaying).toBe(false);
      expect(harness.current().transport.currentTimeSec).toBe(0);
      expect(harness.current().selectedTrackId).toBe(b.id);
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("drops the old analysis, waveform and native profile when a repeated track id fails to re-analyse", async () => {
    const shared = makeTrack("repeated-id", "C:/audio/repeated.wav");
    const harness = await renderHookHarness();
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    try {
      await openProject(harness, projectWith(shared));
      expect(harness.current().selectedAnalysis?.track_id).toBe(shared.id);
      expect(harness.current().selectedWaveform?.track_id).toBe(shared.id);

      mocks.api.analyzeTracks.mockRejectedValueOnce(new Error("source moved"));
      mocks.api.prepareWaveform.mockRejectedValueOnce(new Error("source moved"));
      await openProject(harness, projectWith({ ...shared, path: "C:/moved/repeated.wav" }));

      expect(harness.current().selectedTrackId).toBe(shared.id);
      expect(harness.current().selectedAnalysis).toBeUndefined();
      expect(harness.current().selectedWaveform).toBeUndefined();
      expect(harness.current().analysisByTrackId).toEqual({});
      expect(mocks.api.evictSourceProfile).toHaveBeenCalledWith(shared.id);
      // The eviction lands before the new project's analysis starts.
      const evictOrder = (mocks.api.evictSourceProfile as Mock).mock.invocationCallOrder.at(-1)!;
      const analyzeOrder = (mocks.api.analyzeTracks as Mock).mock.invocationCallOrder.at(-1)!;
      expect(evictOrder).toBeLessThan(analyzeOrder);
    } finally {
      warn.mockRestore();
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("clears the old project's receipt and loop region", async () => {
    const a = makeTrack("receipt-a", "C:/audio/receipt-a.wav");
    const b = makeTrack("receipt-b", "C:/audio/receipt-b.wav");
    mocks.save.mockResolvedValue("C:/exports/receipt-a.wav");
    mocks.api.renderTrackMaster.mockResolvedValue({
      id: "job-a",
      job_id: "job-a",
      kind: "master",
      target_tracks: [a.id],
      status: { status: "done" },
      progress: 1,
      started_at_iso: "2026-12-01T00:00:00Z",
      output_paths: ["C:/exports/receipt-a.wav"],
      measurements: null,
    } satisfies RenderJob);
    mocks.api.runExportChecks.mockResolvedValue([]);
    const harness = await renderHookHarness();
    try {
      await openProject(harness, projectWith(a));
      await act(async () => {
        await harness.current().exportMaster();
      });
      expect(harness.current().lastExportReceipt?.trackId).toBe(a.id);
      await act(async () => {
        await harness.current().setRegion({ start_sec: 1, end_sec: 2 });
      });
      expect(harness.current().selectedRegion).not.toBeNull();

      await openProject(harness, projectWith(b));
      expect(harness.current().lastExportReceipt).toBeNull();
      expect(harness.current().selectedRegion).toBeNull();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("keeps late completions from the old project out of the new one", async () => {
    const a = makeTrack("late-a", "C:/audio/late-a.wav");
    const b = makeTrack("late-b", "C:/audio/late-b.wav");
    const lateImport = makeTrack("late-import", "C:/audio/late-import.wav");
    const harness = await renderHookHarness();
    try {
      await openProject(harness, projectWith(a));

      // An import and an export of project A are still in flight...
      const importReply = deferredValue<ImportedTrack[]>();
      mocks.api.importTracks.mockReturnValueOnce(importReply.promise);
      let importDone!: Promise<void>;
      await act(async () => {
        importDone = harness.current().importFiles([lateImport.path]);
      });
      const renderReply = deferredValue<RenderJob>();
      mocks.save.mockResolvedValueOnce("C:/exports/late-a.wav");
      mocks.api.renderTrackMaster.mockReturnValueOnce(renderReply.promise);
      let exportDone!: Promise<void>;
      await act(async () => {
        exportDone = harness.current().exportMaster();
      });

      // ...when project B is opened.
      await openProject(harness, projectWith(b));
      expect(harness.current().tracks.map((t) => t.id)).toEqual([b.id]);

      await act(async () => {
        importReply.resolve([lateImport]);
        renderReply.resolve({
          id: "job-late",
          job_id: "job-late",
          kind: "master",
          target_tracks: [a.id],
          status: { status: "done" },
          progress: 1,
          started_at_iso: "2026-12-01T00:00:00Z",
          output_paths: ["C:/exports/late-a.wav"],
          measurements: null,
        });
        await importDone;
        await exportDone;
      });

      expect(harness.current().tracks.map((t) => t.id)).toEqual([b.id]);
      expect(harness.current().selectedTrackId).toBe(b.id);
      expect(Object.keys(harness.current().analysisByTrackId)).toEqual([b.id]);
      expect(harness.current().lastExportReceipt).toBeNull();
      expect(mocks.api.runExportChecks).not.toHaveBeenCalled();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("lets only the newest of two overlapping opens report and populate", async () => {
    const a = makeTrack("overlap-a", "C:/audio/overlap-a.wav");
    const b = makeTrack("overlap-b", "C:/audio/overlap-b.wav");
    const harness = await renderHookHarness();
    const slowAnalysis = deferredValue<AnalysisResult[]>();
    try {
      mocks.api.analyzeTracks.mockReturnValueOnce(slowAnalysis.promise);
      mocks.open.mockResolvedValueOnce("C:/projects/a.ams.json");
      mocks.api.loadProject.mockResolvedValueOnce(projectWith(a));
      let firstOpen!: Promise<void>;
      await act(async () => {
        firstOpen = harness.current().openProjectFromDisk();
      });
      await openProject(harness, projectWith(b), "C:/projects/b.ams.json");
      await act(async () => {
        slowAnalysis.resolve([makeAnalysis(a.id)]);
        await firstOpen;
      });
      expect(harness.current().tracks.map((t) => t.id)).toEqual([b.id]);
      expect(Object.keys(harness.current().analysisByTrackId)).toEqual([b.id]);
      expect(harness.current().projectFeedback).toEqual({
        tone: "ok",
        message: "Project opened from b.ams.json.",
      });
      expect(harness.current().isAnyAnalyzing).toBe(false);
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("still restores the startup session, with nothing to undo", async () => {
    const restored = makeTrack("startup", "C:/audio/startup.wav");
    mocks.api.loadRecentSession.mockResolvedValue(
      restoredSession(projectWith(restored, { intensity: 0.7 })),
    );
    const harness = await renderHookHarness();
    try {
      await waitFor(() => {
        expect(harness.current().selectedAnalysis?.track_id).toBe(restored.id);
      });
      expect(harness.current().selectedSettings.intensity).toBe(0.7);
      expect(harness.current().hadPriorSession).toBe(true);
      expect(harness.current().canUndo).toBe(false);
      expect(mocks.api.prewarmDecode).toHaveBeenCalledWith(restored.path);
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });
});

describe("useTrackMaster unreadable autosave (beta-fix S1)", () => {
  // The native side has already moved an unreadable autosave aside (or failed
  // to) before `load_recent_session` returns; these pin what the hook does
  // with that answer.
  async function importAndIdle(harness: Awaited<ReturnType<typeof renderHookHarness>>) {
    const track = makeTrack("after-unreadable", "C:/audio/after.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().isAnalyzing).toBe(false);
    });
    await act(async () => {
      harness.current().setIntensity(0.8);
    });
    // Well past the 1.5 s autosave debounce.
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 1800));
    });
  }

  it("keeps autosave off for the run when no copy could be made, and says so once", async () => {
    mocks.api.loadRecentSession.mockResolvedValue({
      status: "unreadable",
      state: null,
      kept_as: null,
      autosave_enabled: false,
    });
    const harness = await renderHookHarness();
    try {
      await waitFor(() => {
        expect(harness.current().projectFeedback).toEqual({
          tone: "warn",
          message:
            "Your last session could not be reopened, and a copy could not be made. Autosave is off until you restart the app, so the file is not overwritten.",
        });
      });
      expect(harness.current().tracks).toEqual([]);
      await importAndIdle(harness);
      expect(mocks.api.autosaveSession).not.toHaveBeenCalled();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  }, 10_000);

  it("says a copy was kept and keeps autosaving (the copy is a different file)", async () => {
    mocks.api.loadRecentSession.mockResolvedValue({
      status: "unreadable",
      state: null,
      kept_as: "session.unreadable-20261201T120000Z.json",
      autosave_enabled: true,
    });
    const harness = await renderHookHarness();
    try {
      await waitFor(() => {
        expect(harness.current().projectFeedback).toEqual({
          tone: "warn",
          message:
            "Your last session could not be reopened. A copy was kept so it is not lost.",
        });
      });
      expect(harness.current().tracks).toEqual([]);
      await importAndIdle(harness);
      expect(mocks.api.autosaveSession).toHaveBeenCalled();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  }, 10_000);

  it("treats an unsupported schema the same way and restores nothing from it", async () => {
    mocks.api.loadRecentSession.mockResolvedValue({
      status: "unsupported_schema",
      state: null,
      kept_as: "session.unreadable-20261201T120000Z.json",
      autosave_enabled: true,
    });
    const harness = await renderHookHarness();
    try {
      await waitFor(() => {
        expect(harness.current().projectFeedback?.message).toBe(
          "Your last session could not be reopened. A copy was kept so it is not lost.",
        );
      });
      expect(harness.current().tracks).toEqual([]);
      expect(harness.current().hadPriorSession).toBe(false);
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("shows no notice for a first run or a restored session", async () => {
    const harness = await renderHookHarness();
    try {
      await waitFor(() => {
        expect(harness.current().hadPriorSession).toBe(false);
      });
      expect(harness.current().projectFeedback).toBeNull();
    } finally {
      await act(async () => {
        harness.root.unmount();
      });
    }
  });

  it("keeps the notice and the autosave stop under StrictMode's double start", async () => {
    // StrictMode runs the mount effect twice. The native side moves the file
    // on the first call, so the second call honestly reports "none": the
    // first (cancelled) run is the only one that knows what happened.
    mocks.api.loadRecentSession
      .mockResolvedValueOnce({
        status: "unreadable",
        state: null,
        kept_as: null,
        autosave_enabled: false,
      })
      .mockResolvedValue(NO_RECENT_SESSION);
    const container = document.createElement("div");
    document.body.appendChild(container);
    let current: ReturnType<typeof useTrackMaster> | null = null;
    const root = createRoot(container);
    await act(async () => {
      root.render(
        <StrictMode>
          <HookHarness onRender={(value) => { current = value; }} />
        </StrictMode>,
      );
    });
    const harness = {
      current: () => current!,
      root,
      container,
    };
    try {
      expect(mocks.api.loadRecentSession).toHaveBeenCalledTimes(2);
      await waitFor(() => {
        expect(harness.current().projectFeedback?.tone).toBe("warn");
      });
      await importAndIdle(harness);
      expect(mocks.api.autosaveSession).not.toHaveBeenCalled();
    } finally {
      await act(async () => {
        root.unmount();
      });
    }
  }, 10_000);
});

describe("useTrackMaster analysis-complete autosave (Q29)", () => {
  it("fires an explicit autosave on the analysis-complete edge, not just via the debounce", async () => {
    const track = makeTrack("analyzed-1", "C:/audio/analyzed.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    // Gate analysis so the isAnalyzing true->false edge actually commits — an
    // immediate resolve can collapse both state updates into one render.
    let resolveAnalyze!: (v: ReturnType<typeof makeAnalysis>[]) => void;
    const analyzeGate = new Promise<ReturnType<typeof makeAnalysis>[]>((resolve) => {
      resolveAnalyze = resolve;
    });
    mocks.api.analyzeTracks.mockReturnValue(analyzeGate);

    const harness = await renderHookHarness();
    await act(async () => {
      void harness.current().importFiles([track.path]);
    });

    // Analysis is in flight; the explicit save has not fired yet.
    await waitFor(() => {
      expect(harness.current().isAnalyzing).toBe(true);
    });
    const callsWhileAnalyzing = (mocks.api.autosaveSession as Mock).mock.calls.length;

    // Completing analysis fires the explicit save synchronously on the edge —
    // it appears immediately, long before the 1.5 s debounce could add one.
    await act(async () => {
      resolveAnalyze([makeAnalysis(track.id)]);
      await analyzeGate;
    });
    await waitFor(() => {
      expect(harness.current().isAnalyzing).toBe(false);
      expect((mocks.api.autosaveSession as Mock).mock.calls.length).toBeGreaterThan(
        callsWhileAnalyzing,
      );
    }, 500);

    const savedState = (mocks.api.autosaveSession as Mock).mock.calls.at(-1)?.[0] as {
      tracks: Array<{ id: string }>;
    };
    expect(savedState.tracks.map((t) => t.id)).toContain(track.id);

    await act(async () => {
      harness.root.unmount();
    });
  });
});

describe("listening follow-through", () => {
  it("reports a conversion failure once per playback attempt and ignores another track", async () => {
    const track = makeTrack("conversion", "/in/conversion.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    const tick = mocks.onPlaybackTick.mock.calls[0][0];
    const failed = { track_id: track.id, is_loaded: false, is_playing: false,
      position_sec: 12, peak_dbfs: -120, gr_low_db: -120, gr_mid_db: -120,
      gr_high_db: -120, lufs_momentary: -120, lufs_integrated: -120, spectrum_db: [],
      playback_error: { generation: 3, message: "Playback stopped while processing audio." } };
    await act(async () => tick({ ...failed, track_id: "old-track" }));
    expect(harness.current().error).toBeNull();
    await act(async () => tick(failed));
    expect(harness.current().error).toBe(failed.playback_error.message);
    expect(harness.current().transport.isPlaying).toBe(false);
    expect(harness.current().playbackDeviceLost).toBeNull();
    await act(async () => harness.current().clearError());
    await act(async () => tick(failed));
    expect(harness.current().error).toBeNull();
    await act(async () => tick({ ...failed,
      playback_error: { ...failed.playback_error, generation: 4 } }));
    expect(harness.current().error).toBe(failed.playback_error.message);
    mocks.api.resumePlayback.mockClear();
    mocks.api.playTrack.mockClear();
    await act(async () => { await harness.current().togglePlay(); });
    expect(mocks.api.resumePlayback).not.toHaveBeenCalled();
    expect(mocks.api.playTrack).toHaveBeenCalled();
    await act(async () => harness.root.unmount());
  });

  it("returns a finished loaded track to zero without restarting playback", async () => {
    const track = { ...makeTrack("finished", "/in/finished.wav"), duration_seconds: 120 };
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    const tick = mocks.onPlaybackTick.mock.calls[0][0];
    await act(async () => tick({ track_id: track.id, is_loaded: true, is_playing: false,
      position_sec: 120, peak_dbfs: -120, gr_low_db: -120, gr_mid_db: -120,
      gr_high_db: -120, lufs_momentary: -120, lufs_integrated: -120, spectrum_db: [] }));
    mocks.api.stopPlayback.mockClear();
    mocks.api.playTrack.mockClear();
    await act(async () => { await harness.current().returnToStart(); });
    expect(mocks.api.stopPlayback).toHaveBeenCalledOnce();
    expect(mocks.api.playTrack).not.toHaveBeenCalled();
    expect(harness.current().transport).toMatchObject({ currentTimeSec: 0, isPlaying: false });
    await act(async () => harness.root.unmount());
  });

  it("publishes the first ready track while the rest of its batch remains pending", async () => {
    const tracks=[makeTrack("short","/in/short.wav"),makeTrack("long","/in/long.wav")];
    mocks.api.importTracks.mockResolvedValue(tracks);
    const pending=deferred<AnalysisResult[]>();
    mocks.api.analyzeTracks.mockReturnValue(pending.promise);
    const harness=await renderHookHarness();
    let done!:Promise<void>;
    await act(async()=>{done=harness.current().importFiles(tracks.map(t=>t.path));});
    const batchId=mocks.api.analyzeTracks.mock.calls[0][1];
    const ready=mocks.api.onAnalysisReady.mock.calls[0][0];
    await act(async()=>{ready({batch_id:batchId,result:makeAnalysis(tracks[0].id)});});
    expect(harness.current().analysisByTrackId[tracks[0].id]).toBeTruthy();
    expect(harness.current().analyzingTrackIds).toEqual([tracks[1].id]);
    expect(harness.current().selectedAnalysis).toBeTruthy();
    await waitFor(()=>expect(mocks.api.prepareWaveform).toHaveBeenCalledWith(tracks[0].id,tracks[0].path,1200));
    await act(async()=>{pending.resolve(tracks.map(t=>makeAnalysis(t.id)));await done;});
    expect(harness.current().analyzingTrackIds).toEqual([]);
    expect(mocks.api.prepareWaveform.mock.calls.filter(call=>call[0]===tracks[0].id)).toHaveLength(1);
    await act(async()=>harness.root.unmount());
  });

  it.each([true,false])("returns to zero with an armed loop and preserves playing=%s", async (playing) => {
    const track={...makeTrack("transport","/in/transport.wav"),duration_seconds:120};
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness=await renderHookHarness();
    await act(async()=>{await harness.current().importFiles([track.path]);});
    await act(async()=>{await harness.current().setRegion({start_sec:10,end_sec:20});});
    await act(async()=>{await harness.current().toggleLoop();});
    const tick=mocks.onPlaybackTick.mock.calls[0][0];
    await act(async()=>tick({track_id:track.id,is_loaded:true,is_playing:playing,position_sec:15,peak_dbfs:-120,gr_low_db:-120,gr_mid_db:-120,gr_high_db:-120,lufs_momentary:-120,lufs_integrated:-120,spectrum_db:[]}));
    const settings=harness.current().selectedSettings;
    mocks.api.setLoopRegion.mockClear(); mocks.api.seekPlayback.mockClear();
    await act(async()=>{await harness.current().returnToStart();});
    expect(mocks.api.setLoopRegion).toHaveBeenCalledWith(null);
    expect(mocks.api.seekPlayback).toHaveBeenCalledWith(0);
    expect(mocks.api.setLoopRegion.mock.invocationCallOrder[0]).toBeLessThan(mocks.api.seekPlayback.mock.invocationCallOrder[0]);
    expect(harness.current().transport).toMatchObject({currentTimeSec:0,isPlaying:playing,loop:false,playbackKind:"source"});
    expect(harness.current().selectedSettings).toEqual(settings);
    expect(harness.current().selectedRegion).toEqual({start_sec:10,end_sec:20});
    await act(async()=>harness.root.unmount());
  });

  it("keeps requested settings while format changes replace preview preparation and update the loaded master", async () => {
    const track=makeTrack("codec-preview","C:/audio/codec-preview.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness=await renderHookHarness();
    await act(async()=>{await harness.current().importFiles([track.path]);});
    await act(async()=>harness.current().setExportLufsPreview(true));
    await waitFor(()=>expect(mocks.api.preparePreviewLevel).toHaveBeenCalled());
    const originalRequest=mocks.api.preparePreviewLevel.mock.calls.at(-1)![0];
    const settingsBefore=JSON.stringify(harness.current().selectedSettings);
    await act(async()=>harness.current().exportEncoding.onFormat("mp3"));
    await waitFor(()=>expect(mocks.api.preparePreviewLevel.mock.calls.at(-1)?.[5]).toEqual({format:"mp3",bitrate_kbps:320}));
    expect(mocks.api.cancelPreviewPreparation).toHaveBeenCalledWith(originalRequest);
    await act(async()=>{await harness.current().setPlaybackKind("master");});
    await act(async()=>{await harness.current().togglePlay();});
    expect(mocks.api.playMaster.mock.calls.at(-1)?.[6]).toEqual({format:"mp3",bitrate_kbps:320});
    mocks.api.updateChain.mockClear();
    await act(async()=>harness.current().exportEncoding.onFormat("m4a"));
    await waitFor(()=>expect(mocks.api.updateChain.mock.calls.at(-1)?.[3]).toEqual({format:"m4a",bitrate_kbps:256}));
    expect(JSON.stringify(harness.current().selectedSettings)).toBe(settingsBefore);
    expect(harness.current().exportEncoding.format).toBe("m4a");
    await act(async()=>harness.root.unmount());
  });

  it("prepares only the selected ready track when Preview LUFS is enabled, cancelling obsolete work", async () => {
    const tracks=[makeTrack("a","/in/a.wav"),makeTrack("b","/in/b.wav")];
    mocks.api.importTracks.mockResolvedValue(tracks);
    const pending=deferred<void>();mocks.api.preparePreviewLevel.mockReturnValue(pending.promise);
    const harness=await renderHookHarness();
    await act(async()=>{await harness.current().importFiles(tracks.map(t=>t.path));});
    expect(mocks.api.preparePreviewLevel).not.toHaveBeenCalled();
    await act(async()=>harness.current().setExportLufsPreview(true));
    await waitFor(()=>expect(mocks.api.preparePreviewLevel).toHaveBeenCalledTimes(1));
    const oldRequest=mocks.api.preparePreviewLevel.mock.calls[0][0];
    expect(mocks.api.preparePreviewLevel.mock.calls[0][1]).toBe(tracks[0].id);
    expect(harness.current().previewPreparing).toBe(true);
    await act(async()=>harness.current().selectTrack(tracks[1].id));
    expect(mocks.api.cancelPreviewPreparation).toHaveBeenCalledWith(oldRequest);
    await waitFor(()=>expect(mocks.api.preparePreviewLevel).toHaveBeenCalledTimes(2));
    expect(mocks.api.preparePreviewLevel.mock.calls[1][1]).toBe(tracks[1].id);
    expect(mocks.api.playMaster).not.toHaveBeenCalled();
    expect(mocks.api.playTrack).not.toHaveBeenCalled();
    await act(async()=>{pending.resolve();});
    await act(async()=>harness.root.unmount());
  });
});

describe("Auto gain staging (plan Slices 5 and 6)", () => {
  const settled = (
    overrides: Partial<Extract<AutoGainStagingReadout, { state: "settled" }>> = {},
  ): AutoGainStagingReadout => ({
    state: "settled",
    level_in_db: 2.1,
    limiter_drive_db: 4.5,
    limiter_load_db: 3.1,
    stopped_at_clean_limit: false,
    stopped_by_peak_check: false,
    delivered_lufs: -9,
    target_lufs: -9,
    ...overrides,
  });

  it("reads Measuring from the switch until the backend answers, and never shows a superseded answer", async () => {
    const tracks = [makeTrack("ags-a", "/in/ags-a.wav")];
    mocks.api.importTracks.mockResolvedValue(tracks);
    const first = deferred<AutoGainStagingReadout | null>();
    const second = deferred<AutoGainStagingReadout | null>();
    mocks.api.autoGainStagingReadout
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles(tracks.map((t) => t.path)); });
    expect(harness.current().autoGainStaging.state).toBe("off");
    expect(mocks.api.autoGainStagingReadout).not.toHaveBeenCalled();

    await act(async () => harness.current().toggleAutoGainStaging());
    expect(harness.current().selectedSettings.advanced.auto_gain_staging).toEqual({
      enabled: true,
      priority: "clean",
    });
    expect(harness.current().autoGainStaging.state).toBe("measuring");
    expect(harness.current().autoGainStaging.line).toBe("Measuring this song…");
    await waitFor(() => expect(mocks.api.autoGainStagingReadout).toHaveBeenCalledTimes(1));
    const [firstRequest, trackId, trackPath, sent, album] =
      mocks.api.autoGainStagingReadout.mock.calls[0];
    expect([trackId, trackPath, album]).toEqual([tracks[0].id, tracks[0].path, false]);
    expect(sent.advanced.auto_gain_staging).toEqual({ enabled: true, priority: "clean" });

    // A new edit supersedes the request in flight.
    await act(async () => harness.current().setLoudnessPriority("reach_target"));
    expect(mocks.api.cancelAutoGainStagingReadout).toHaveBeenCalledWith(firstRequest);
    await waitFor(() => expect(mocks.api.autoGainStagingReadout).toHaveBeenCalledTimes(2));
    await act(async () => {
      second.resolve(settled({ stopped_by_peak_check: true, delivered_lufs: -11.3 }));
    });
    await waitFor(() => expect(harness.current().autoGainStaging.state).toBe("stopped_by_peak_check"));
    // The superseded answer arrives last and is discarded.
    await act(async () => { first.resolve(settled({ limiter_drive_db: 1.0 })); });
    expect(harness.current().autoGainStaging.state).toBe("stopped_by_peak_check");
    expect(harness.current().autoGainStaging.line).toBe(
      "Reached −11.3 LUFS of −9.0. This song's peaks stop it going louder under your ceiling.",
    );
    expect(harness.current().autoGainStaging.priority).toBe("reach_target");

    // Off: the readout is not asked for, and the line describes the switch.
    await act(async () => harness.current().toggleAutoGainStaging());
    expect(harness.current().autoGainStaging.state).toBe("off");
    await act(async () => harness.root.unmount());
  });

  // V10 (since-beta verification): a failed readout for the current settings
  // never leaves the previous settings' numbers labelled settled.
  it("shows the no-usable-measurement line after a failed readout, and tries again on the next change (V10)", async () => {
    const track = makeTrack("ags-fail", "/in/ags-fail.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.autoGainStagingReadout.mockResolvedValue(settled());
    const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
    try {
      const harness = await renderHookHarness();
      await act(async () => { await harness.current().importFiles([track.path]); });
      await act(async () => harness.current().toggleAutoGainStaging());
      await waitFor(() => expect(harness.current().autoGainStaging.state).toBe("limiting"));
      expect(harness.current().autoGainStaging.line).toBe(
        "Level in +2.1 dB · limiter drive +4.5 dB · limiting up to 3.1 dB.",
      );

      // The next settings' readout fails (the file moved, or would not decode).
      const failed = deferred<AutoGainStagingReadout | null>();
      mocks.api.autoGainStagingReadout.mockReturnValueOnce(failed.promise);
      await act(async () => harness.current().setLoudnessPriority("reach_target"));
      await waitFor(() => expect(mocks.api.autoGainStagingReadout).toHaveBeenCalledTimes(2));
      expect(harness.current().autoGainStaging.state).toBe("measuring");
      await act(async () => {
        failed.reject(new Error("source file missing"));
      });
      await waitFor(() => expect(harness.current().autoGainStaging.state).toBe("unusable"));
      expect(harness.current().autoGainStaging.line).toBe("Not enough audio to measure this track.");
      expect(harness.current().autoGainStaging.pending).toBe(false);
      expect(harness.current().autoGainStaging.line).not.toContain("+2.1");

      // The next settings change tries again.
      mocks.api.autoGainStagingReadout.mockResolvedValue(settled({ level_in_db: 1.4 }));
      await act(async () => harness.current().setLoudnessPriority("clean"));
      await waitFor(() => expect(harness.current().autoGainStaging.state).toBe("limiting"));
      expect(harness.current().autoGainStaging.line).toBe(
        "Level in +1.4 dB · limiter drive +4.5 dB · limiting up to 3.1 dB.",
      );
      await act(async () => harness.root.unmount());
    } finally {
      warn.mockRestore();
    }
  });

  it("prefers the loaded Mastered song's live line, which reads Measuring while the chain is pending", async () => {
    let playbackHandler: ((tick: unknown) => void) | undefined;
    mocks.onPlaybackTick.mockImplementation((handler: (tick: unknown) => void) => {
      playbackHandler = handler;
      return Promise.resolve(() => {});
    });
    let statusHandler: ((status: AutoGainStagingStatus) => void) | undefined;
    mocks.api.onAutoGainStagingStatus.mockImplementation(
      (handler: (status: AutoGainStagingStatus) => void) => {
        statusHandler = handler;
        return Promise.resolve(() => {});
      },
    );
    const track = makeTrack("ags-live", "/in/ags-live.wav");
    mocks.api.importTracks.mockResolvedValueOnce([track]);
    mocks.api.autoGainStagingReadout.mockResolvedValue(settled({ limiter_drive_db: 4.5 }));
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles([track.path]); });
    await waitFor(() => expect(playbackHandler).toBeDefined());
    await waitFor(() => expect(statusHandler).toBeDefined());
    await act(async () => harness.current().toggleAutoGainStaging());
    await waitFor(() => expect(harness.current().autoGainStaging.state).toBe("limiting"));

    // The song is loaded and Mastered plays it.
    await act(async () => {
      playbackHandler?.({
        track_id: track.id, position_sec: 3, is_playing: true, is_loaded: true,
        peak_dbfs: -6, peak_left_dbfs: -6, peak_right_dbfs: -6,
        gr_low_db: -120, gr_mid_db: -120, gr_high_db: -120,
        lufs_momentary: -10, lufs_integrated: -10, spectrum_db: [-120],
      });
    });
    await act(async () => { statusHandler?.({ track_id: track.id, readout: { state: "measuring" } }); });
    expect(harness.current().autoGainStaging.state).toBe("measuring");
    expect(harness.current().autoGainStaging.pending).toBe(true);

    // While the live chain is busy on this song, an edit sends no request of
    // its own (perf-3): the live chain resolves the edit and reports the line.
    const callsBefore = mocks.api.autoGainStagingReadout.mock.calls.length;
    await act(async () => harness.current().setLoudnessPriority("reach_target"));
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 260));
    });
    expect(mocks.api.autoGainStagingReadout.mock.calls.length).toBe(callsBefore);
    // Slice 8: the estimate plays first, with its numbers and refining….
    await act(async () => {
      statusHandler?.({
        track_id: track.id,
        readout: ({ ...(settled({ level_in_db: -3.3, limiter_drive_db: 1.4, limiter_load_db: 2.0 }) as AutoGainStagingGains), state: "estimated" } as AutoGainStagingReadout),
      });
    });
    expect(harness.current().autoGainStaging.state).toBe("refining");
    expect(harness.current().autoGainStaging.line).toBe(
      "Level in −3.3 dB · limiter drive +1.4 dB · limiting up to 2.0 dB · refining…",
    );
    expect(mocks.api.autoGainStagingReadout.mock.calls.length).toBe(callsBefore);

    // Settled: the line is asked for now. The engine reads the answer from
    // the cache it shares with the live chain; it is what shows when the
    // live line goes away.
    await act(async () => {
      statusHandler?.({ track_id: track.id, readout: settled({ limiter_drive_db: 0, limiter_load_db: 0, level_in_db: -3.3 }) });
    });
    expect(harness.current().autoGainStaging.line).toBe(
      "Level in −3.3 dB · limiter drive 0.0 dB · no limiting needed.",
    );
    await waitFor(() =>
      expect(mocks.api.autoGainStagingReadout.mock.calls.length).toBe(callsBefore + 1),
    );
    expect(mocks.api.autoGainStagingReadout.mock.calls.at(-1)?.[3].advanced.auto_gain_staging).toEqual({
      enabled: true,
      priority: "reach_target",
    });
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 0));
    });
    // Another song's line never paints this one: this song's own answer shows.
    await act(async () => {
      statusHandler?.({ track_id: "other" as TrackId, readout: { state: "unusable" } });
    });
    expect(harness.current().autoGainStaging.state).toBe("limiting");
    await act(async () => harness.root.unmount());
  });

  // The 2026-12-08 review's `perf-3`: the line's own request and the live
  // chain share one worker ticket, so the request stands down while the live
  // line reports.
  describe("the line's request and the live line (perf-3)", () => {
    const loadedTick = (trackId: string) => ({
      track_id: trackId, position_sec: 3, is_playing: true, is_loaded: true,
      peak_dbfs: -6, peak_left_dbfs: -6, peak_right_dbfs: -6,
      gr_low_db: -120, gr_mid_db: -120, gr_high_db: -120,
      lufs_momentary: -10, lufs_integrated: -10, spectrum_db: [-120],
    });

    async function switchedOn(id: string) {
      let playbackHandler: ((tick: unknown) => void) | undefined;
      mocks.onPlaybackTick.mockImplementation((handler: (tick: unknown) => void) => {
        playbackHandler = handler;
        return Promise.resolve(() => {});
      });
      let statusHandler: ((status: AutoGainStagingStatus) => void) | undefined;
      mocks.api.onAutoGainStagingStatus.mockImplementation(
        (handler: (status: AutoGainStagingStatus) => void) => {
          statusHandler = handler;
          return Promise.resolve(() => {});
        },
      );
      const track = makeTrack(id, `/in/${id}.wav`);
      mocks.api.importTracks.mockResolvedValueOnce([track]);
      const harness = await renderHookHarness();
      await act(async () => { await harness.current().importFiles([track.path]); });
      await waitFor(() => expect(statusHandler).toBeDefined());
      return {
        harness,
        track,
        load: () => act(async () => playbackHandler?.(loadedTick(track.id))),
        live: (readout: AutoGainStagingReadout | null) =>
          act(async () => statusHandler?.({ track_id: track.id, readout })),
      };
    }

    it("lets a request in flight finish when the live chain takes over for the same settings", async () => {
      const { harness, load, live } = await switchedOn("ags-takeover");
      const inFlight = deferred<AutoGainStagingReadout | null>();
      mocks.api.autoGainStagingReadout.mockReturnValueOnce(inFlight.promise);
      await act(async () => harness.current().toggleAutoGainStaging());
      await waitFor(() => expect(mocks.api.autoGainStagingReadout).toHaveBeenCalledTimes(1));
      const requestId = mocks.api.autoGainStagingReadout.mock.calls[0][0];

      // Mastered starts playing the song: the live line reports Measuring.
      await load();
      await live({ state: "measuring" });
      expect(harness.current().autoGainStaging.state).toBe("measuring");
      // The same question is still being answered: not cancelled, not asked again.
      expect(mocks.api.cancelAutoGainStagingReadout).not.toHaveBeenCalledWith(requestId);
      expect(mocks.api.autoGainStagingReadout).toHaveBeenCalledTimes(1);

      // Its answer is this question's answer. The live chain reads the same
      // cache and settles; nothing is asked twice, and the answer shows the
      // moment the live line goes away (Original).
      await act(async () => { inFlight.resolve(settled({ level_in_db: 0.7 })); });
      await live(settled({ level_in_db: 0.7 }));
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 260));
      });
      expect(mocks.api.autoGainStagingReadout).toHaveBeenCalledTimes(1);
      await live(null);
      expect(harness.current().autoGainStaging.line).toBe(
        "Level in +0.7 dB · limiter drive +4.5 dB · limiting up to 3.1 dB.",
      );
      await act(async () => harness.root.unmount());
    });

    it("stops a request in flight once the settings change under a busy live chain", async () => {
      const { harness, load, live } = await switchedOn("ags-superseded");
      const inFlight = deferred<AutoGainStagingReadout | null>();
      mocks.api.autoGainStagingReadout.mockReturnValueOnce(inFlight.promise);
      await act(async () => harness.current().toggleAutoGainStaging());
      await waitFor(() => expect(mocks.api.autoGainStagingReadout).toHaveBeenCalledTimes(1));
      const requestId = mocks.api.autoGainStagingReadout.mock.calls[0][0];
      await load();
      await live({ state: "measuring" });

      // That request answers a question nobody asks now, and it holds the
      // one worker ticket the live chain needs for the new settings.
      await act(async () => harness.current().setLoudnessPriority("reach_target"));
      expect(mocks.api.cancelAutoGainStagingReadout).toHaveBeenCalledWith(requestId);
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 260));
      });
      expect(mocks.api.autoGainStagingReadout).toHaveBeenCalledTimes(1);
      // Its late answer is not this question's answer.
      await act(async () => { inFlight.resolve(settled({ level_in_db: 9.9 })); });
      await live(null);
      expect(harness.current().autoGainStaging.state).toBe("measuring");
      expect(harness.current().autoGainStaging.line).not.toContain("+9.9");
      await act(async () => harness.root.unmount());
    });

    it("asks for the line when the live line goes away mid-measurement, never showing the old numbers", async () => {
      const { harness, load, live } = await switchedOn("ags-back-to-original");
      mocks.api.autoGainStagingReadout.mockResolvedValue(settled());
      await act(async () => harness.current().toggleAutoGainStaging());
      await waitFor(() => expect(harness.current().autoGainStaging.state).toBe("limiting"));
      await load();
      await live(settled({ level_in_db: 1.0 }));
      expect(harness.current().autoGainStaging.line).toContain("Level in +1.0 dB");

      // An edit; the live chain goes to work on it. No request from here.
      const calls = mocks.api.autoGainStagingReadout.mock.calls.length;
      const answer = deferred<AutoGainStagingReadout | null>();
      mocks.api.autoGainStagingReadout.mockReturnValueOnce(answer.promise);
      await act(async () => {
        harness.current().setLoudnessPriority("reach_target");
      });
      await live({ state: "measuring" });
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 260));
      });
      expect(mocks.api.autoGainStagingReadout.mock.calls.length).toBe(calls);

      // Original before it settled: no live chain, so no live line. The line
      // reads Measuring at once (not the previous settings' numbers) and is
      // asked for.
      await live(null);
      expect(harness.current().autoGainStaging.state).toBe("measuring");
      await waitFor(() =>
        expect(mocks.api.autoGainStagingReadout.mock.calls.length).toBe(calls + 1),
      );
      await act(async () => { answer.resolve(settled({ level_in_db: 2.5 })); });
      await waitFor(() =>
        expect(harness.current().autoGainStaging.line).toContain("Level in +2.5 dB"),
      );
      await act(async () => harness.root.unmount());
    });
  });

  it("is disabled in Album mode and the switch does nothing there", async () => {
    const tracks = [makeTrack("ags-album", "/in/ags-album.wav")];
    mocks.api.importTracks.mockResolvedValue(tracks);
    const harness = await renderHookHarness();
    await act(async () => { await harness.current().importFiles(tracks.map((t) => t.path)); });
    await act(async () => harness.current().setMode("album"));
    expect(harness.current().autoGainStaging.state).toBe("album_disabled");
    expect(harness.current().autoGainStaging.disabled).toBe(true);
    await act(async () => harness.current().toggleAutoGainStaging());
    expect(harness.current().selectedSettings.advanced.auto_gain_staging ?? null).toBeNull();
    await act(async () => harness.root.unmount());
  });
});

describe("Smart Match (plan Slice 7)", () => {
  const SHARES = { sub: 0.2, low: 0.28, low_mid: 0.2, mid: 0.16, presence: 0.1, air: 0.06 };
  const REF_A: SmartMatchReference = { name: "Reference A", spectral_6: SHARES };
  const REF_B: SmartMatchReference = { name: "Reference B", spectral_6: { ...SHARES, air: 0.08 } };

  function smartMatchReadout(
    state: SmartMatchReadout["state"],
    corrections: number[] = [0, 0, 0, 0, 0, 0],
    partial = false,
  ): SmartMatchReadout {
    return {
      state,
      amount: 0.5,
      partial,
      bands: corrections.map((correction_db) => ({
        gap_db: correction_db * 2,
        correction_db,
        capped: false,
      })),
    };
  }

  // The real readout answers for the settings it is given; this stand-in
  // does the same for the Smart Match section, so every test sees the
  // backend state that matches its edits.
  function answerReadouts(
    applied: SmartMatchReadout = smartMatchReadout("applied", [0, 0, -1.2, 0, 0, 0.8]),
  ) {
    mocks.api.guardrailReadout.mockImplementation(
      (settings: MasteringSettings, _id: TrackId, album: boolean) => {
        const sm = settings.advanced.smart_match;
        const base = makeGuardrailReadout(false);
        if (album) return Promise.resolve({ ...base, smart_match: smartMatchReadout("album_disabled") });
        if (!sm?.reference) return Promise.resolve({ ...base, smart_match: smartMatchReadout("no_reference") });
        if (!sm.enabled) return Promise.resolve({ ...base, smart_match: smartMatchReadout("switched_off") });
        if (sm.amount <= 0) return Promise.resolve({ ...base, smart_match: smartMatchReadout("zero_amount") });
        return Promise.resolve({ ...base, smart_match: applied });
      },
    );
  }

  function measured(reference: SmartMatchReference): SmartMatchReferenceMeasurement {
    return { status: "measured", reference };
  }

  async function importWithProfile(id: string) {
    const track = makeTrack(id, `C:/audio/${id}.wav`);
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.analyzeTracks.mockImplementation((tracks: Array<{ id: TrackId }>) =>
      Promise.resolve(
        (tracks ?? []).map((t) => ({ ...makeAnalysis(t.id), spectral_balance_6band: SHARES })),
      ),
    );
    const harness = await renderHookHarness();
    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
      expect(harness.current().selectedAnalysis).not.toBeNull();
    });
    return harness;
  }

  // Edits closer together than the undo coalescing window become one step;
  // a person's clicks are further apart than that.
  async function pastCoalesceWindow() {
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 320));
    });
  }

  async function pickReference(
    harness: Awaited<ReturnType<typeof importWithProfile>>,
    reference: SmartMatchReference,
  ) {
    mocks.open.mockResolvedValue(`C:/refs/${reference.name}.wav`);
    mocks.api.measureSmartMatchReference.mockResolvedValueOnce(measured(reference));
    await act(async () => {
      await harness.current().chooseSmartMatchReference();
    });
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("applied"));
  }

  it("prompts for a reference, measures the pick and applies it switched on", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-pick");
    expect(harness.current().smartMatch.state).toBe("no_reference");
    expect(harness.current().smartMatch.line).toBe(
      "Pick a song you want this track to sit next to.",
    );

    const measurement = deferred<SmartMatchReferenceMeasurement>();
    mocks.open.mockResolvedValue("C:/refs/Reference A.wav");
    mocks.api.measureSmartMatchReference.mockReturnValue(measurement.promise);
    let pick: Promise<void> | undefined;
    await act(async () => {
      pick = harness.current().chooseSmartMatchReference();
    });
    await waitFor(() => {
      expect(harness.current().smartMatch.state).toBe("measuring");
    });
    expect(harness.current().smartMatch.measuring).toBe(true);
    expect(harness.current().smartMatch.line).toBe("Listening to your reference…");
    expect(mocks.open).toHaveBeenCalledWith(
      expect.objectContaining({ multiple: false, title: "Choose a reference song" }),
    );
    expect(mocks.api.measureSmartMatchReference).toHaveBeenCalledWith("C:/refs/Reference A.wav");

    await act(async () => {
      measurement.resolve(measured(REF_A));
      await pick;
    });
    await waitFor(() => {
      expect(harness.current().selectedSettings.advanced.smart_match).toEqual({
        reference: REF_A,
        enabled: true,
        amount: 0.5,
      });
      expect(harness.current().smartMatch.state).toBe("applied");
    });
    expect(harness.current().smartMatch.line).toBe(
      'Matching "Reference A": cleared 1.2 dB of mud, added 0.8 dB of air.',
    );
    await act(async () => harness.root.unmount());
  });

  it("does nothing when the file dialog is cancelled", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-cancel");
    mocks.open.mockResolvedValue(null);
    await act(async () => {
      await harness.current().chooseSmartMatchReference();
    });
    expect(mocks.api.measureSmartMatchReference).not.toHaveBeenCalled();
    expect(harness.current().selectedSettings.advanced.smart_match).toBeUndefined();
    expect(harness.current().smartMatch.state).toBe("no_reference");
    await act(async () => harness.root.unmount());
  });

  it("lets a newer pick supersede an older one still being measured", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-supersede");
    const first = deferred<SmartMatchReferenceMeasurement>();
    const second = deferred<SmartMatchReferenceMeasurement>();
    mocks.open.mockResolvedValueOnce("C:/refs/a.wav").mockResolvedValueOnce("C:/refs/b.wav");
    mocks.api.measureSmartMatchReference
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    let pickA: Promise<void> | undefined;
    let pickB: Promise<void> | undefined;
    await act(async () => {
      pickA = harness.current().chooseSmartMatchReference();
    });
    await waitFor(() => expect(mocks.api.measureSmartMatchReference).toHaveBeenCalledTimes(1));
    await act(async () => {
      pickB = harness.current().chooseSmartMatchReference();
    });
    await waitFor(() => expect(mocks.api.measureSmartMatchReference).toHaveBeenCalledTimes(2));

    // The newer pick lands first; the older one's late answer is ignored.
    await act(async () => {
      second.resolve(measured(REF_B));
      await pickB;
    });
    await act(async () => {
      first.resolve(measured(REF_A));
      await pickA;
    });
    await waitFor(() => {
      expect(harness.current().selectedSettings.advanced.smart_match?.reference).toEqual(REF_B);
      expect(harness.current().smartMatch.measuring).toBe(false);
    });
    await act(async () => harness.root.unmount());
  });

  // V8 (since-beta verification): a pick belongs to the song it was started
  // for, in that song's own Track settings, whatever mode shows when it lands.
  describe("a pick lands on its own song (V8)", () => {
    async function importTwoWithProfile() {
      const a = makeTrack("sm-own-a", "C:/audio/sm-own-a.wav");
      const b = makeTrack("sm-own-b", "C:/audio/sm-own-b.wav");
      mocks.api.importTracks.mockResolvedValue([a, b]);
      mocks.api.analyzeTracks.mockImplementation((tracks: Array<{ id: TrackId }>) =>
        Promise.resolve(
          (tracks ?? []).map((t) => ({ ...makeAnalysis(t.id), spectral_balance_6band: SHARES })),
        ),
      );
      const harness = await renderHookHarness();
      await act(async () => {
        await harness.current().importFiles([a.path, b.path]);
      });
      await act(async () => harness.current().selectTrack(a.id));
      await waitFor(() => {
        expect(harness.current().selectedTrackId).toBe(a.id);
        expect(harness.current().selectedAnalysis).not.toBeNull();
      });
      return { harness, a, b };
    }

    async function savedTrackSettings(harness: Awaited<ReturnType<typeof importWithProfile>>) {
      mocks.save.mockResolvedValue("C:/projects/v8.ams.json");
      await act(async () => {
        await harness.current().saveProjectAs();
      });
      return (mocks.api.saveProject.mock.calls.at(-1)?.[1] as ProjectState).track_settings;
    }

    it("goes into the song's Track settings, never the Album settings, after a switch to Album", async () => {
      answerReadouts();
      const harness = await importWithProfile("sm-album-landing");
      const trackId = harness.current().selectedTrackId!;
      const measurement = deferred<SmartMatchReferenceMeasurement>();
      mocks.open.mockResolvedValue("C:/refs/Reference A.wav");
      mocks.api.measureSmartMatchReference.mockReturnValue(measurement.promise);
      let pick: Promise<void> | undefined;
      await act(async () => {
        pick = harness.current().chooseSmartMatchReference();
      });
      await waitFor(() => expect(mocks.api.measureSmartMatchReference).toHaveBeenCalledTimes(1));
      await act(async () => harness.current().setMode("album"));
      await act(async () => {
        measurement.resolve(measured(REF_A));
        await pick;
      });
      // In Album the shown settings are the Album settings: untouched.
      expect(harness.current().selectedSettings.advanced.smart_match).toBeUndefined();
      expect((await savedTrackSettings(harness))[trackId]?.advanced.smart_match).toEqual({
        reference: REF_A,
        enabled: true,
        amount: 0.5,
      });
      const saved = mocks.api.saveProject.mock.calls.at(-1)?.[1] as ProjectState;
      expect(saved.album_intent).not.toBeNull();
      expect(saved.album_intent?.advanced.smart_match).toBeUndefined();
      await act(async () => harness.current().setMode("track"));
      await waitFor(() => {
        expect(harness.current().selectedSettings.advanced.smart_match?.reference).toEqual(REF_A);
        expect(harness.current().smartMatch.state).toBe("applied");
      });
      await act(async () => harness.root.unmount());
    });

    it("is dropped when its song was removed before it landed", async () => {
      answerReadouts();
      const { harness, a, b } = await importTwoWithProfile();
      const measurement = deferred<SmartMatchReferenceMeasurement>();
      mocks.open.mockResolvedValue("C:/refs/Reference A.wav");
      mocks.api.measureSmartMatchReference.mockReturnValue(measurement.promise);
      let pick: Promise<void> | undefined;
      await act(async () => {
        pick = harness.current().chooseSmartMatchReference();
      });
      await waitFor(() => expect(mocks.api.measureSmartMatchReference).toHaveBeenCalledTimes(1));
      await act(async () => harness.current().removeTrack(a.id));
      await act(async () => {
        measurement.resolve(measured(REF_A));
        await pick;
      });
      const settings = await savedTrackSettings(harness);
      expect(Object.keys(settings)).not.toContain(a.id);
      expect(settings[b.id]?.advanced.smart_match ?? null).toBeNull();
      await act(async () => harness.root.unmount());
    });

    it("does not cancel a pending pick on another song", async () => {
      answerReadouts();
      const { harness, a, b } = await importTwoWithProfile();
      const pickOnA = deferred<SmartMatchReferenceMeasurement>();
      const pickOnB = deferred<SmartMatchReferenceMeasurement>();
      mocks.open.mockResolvedValueOnce("C:/refs/a.wav").mockResolvedValueOnce("C:/refs/b.wav");
      mocks.api.measureSmartMatchReference
        .mockReturnValueOnce(pickOnA.promise)
        .mockReturnValueOnce(pickOnB.promise);
      let landA: Promise<void> | undefined;
      let landB: Promise<void> | undefined;
      await act(async () => {
        landA = harness.current().chooseSmartMatchReference();
      });
      await waitFor(() => expect(harness.current().smartMatch.measuring).toBe(true));
      await act(async () => harness.current().selectTrack(b.id));
      // Song B is not the one being measured.
      await waitFor(() => expect(harness.current().selectedTrackId).toBe(b.id));
      expect(harness.current().smartMatch.measuring).toBe(false);
      await act(async () => {
        landB = harness.current().chooseSmartMatchReference();
      });
      await waitFor(() => expect(harness.current().smartMatch.measuring).toBe(true));
      // B lands first; A is still measuring and still its own.
      await act(async () => {
        pickOnB.resolve(measured(REF_B));
        await landB;
      });
      await waitFor(() => expect(harness.current().smartMatch.measuring).toBe(false));
      await act(async () => harness.current().selectTrack(a.id));
      await waitFor(() => expect(harness.current().selectedTrackId).toBe(a.id));
      expect(harness.current().smartMatch.measuring).toBe(true);
      await act(async () => {
        pickOnA.resolve(measured(REF_A));
        await landA;
      });
      await waitFor(() => {
        expect(harness.current().selectedSettings.advanced.smart_match?.reference).toEqual(REF_A);
        expect(harness.current().smartMatch.measuring).toBe(false);
      });
      const settings = await savedTrackSettings(harness);
      expect(settings[a.id]?.advanced.smart_match?.reference).toEqual(REF_A);
      expect(settings[b.id]?.advanced.smart_match?.reference).toEqual(REF_B);
      await act(async () => harness.root.unmount());
    });
  });

  // Merge of the release line (2026-12-08): a pick also belongs to the project
  // it started in (repair R3's project identity). Two saved copies of one
  // project share their song IDs, so the per-song request number and "the ID
  // exists" are not enough to keep an old project's pick out of the new one.
  describe("a pick stays in the project it started in", () => {
    async function openCopy(
      harness: Awaited<ReturnType<typeof importWithProfile>>,
      track: ImportedTrack,
    ) {
      mocks.open.mockResolvedValueOnce("C:/projects/copy.ams.json");
      mocks.api.loadProject.mockResolvedValueOnce(makeProjectState(track));
      await act(async () => {
        await harness.current().openProjectFromDisk();
      });
      await waitFor(() => {
        expect(harness.current().projectFile).toBe("C:/projects/copy.ams.json");
        expect(harness.current().selectedTrackId).toBe(track.id);
        expect(harness.current().selectedAnalysis).not.toBeNull();
      });
    }

    it("drops a measured pick when another project with the same song ID was opened meanwhile", async () => {
      answerReadouts();
      const harness = await importWithProfile("sm-shared");
      const track = harness.current().tracks[0];
      const measurement = deferred<SmartMatchReferenceMeasurement>();
      mocks.open.mockResolvedValueOnce("C:/refs/Reference A.wav");
      mocks.api.measureSmartMatchReference.mockReturnValueOnce(measurement.promise);
      let pick: Promise<void> | undefined;
      await act(async () => {
        pick = harness.current().chooseSmartMatchReference();
      });
      await waitFor(() => expect(harness.current().smartMatch.measuring).toBe(true));

      await openCopy(harness, track);
      // The new project is not measuring anything, though its song has the ID
      // of the one the old pick was started on.
      expect(harness.current().smartMatch.measuring).toBe(false);
      expect(harness.current().smartMatch.state).toBe("no_reference");

      await act(async () => {
        measurement.resolve(measured(REF_A));
        await pick;
      });
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 50));
      });
      expect(harness.current().selectedSettings.advanced.smart_match).toBeUndefined();
      expect(harness.current().smartMatch.state).toBe("no_reference");
      expect(harness.current().smartMatch.measuring).toBe(false);
      // Nothing was written into the opened project: it still reads as saved,
      // and there is no edit to undo.
      expect(harness.current().isUnsaved).toBe(false);
      expect(harness.current().canUndo).toBe(false);
      await act(async () => harness.root.unmount());
    });

    it("shows no refusal from the old project's pick in the new project", async () => {
      answerReadouts();
      const harness = await importWithProfile("sm-shared-refused");
      const track = harness.current().tracks[0];
      const measurement = deferred<SmartMatchReferenceMeasurement>();
      mocks.open.mockResolvedValueOnce("C:/refs/short.wav");
      mocks.api.measureSmartMatchReference.mockReturnValueOnce(measurement.promise);
      let pick: Promise<void> | undefined;
      await act(async () => {
        pick = harness.current().chooseSmartMatchReference();
      });
      await waitFor(() => expect(harness.current().smartMatch.measuring).toBe(true));

      await openCopy(harness, track);
      await act(async () => {
        measurement.resolve({ status: "refused", reason: "too_short" });
        await pick;
      });
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 50));
      });
      expect(harness.current().smartMatch.state).toBe("no_reference");
      expect(harness.current().smartMatch.line).toBe(
        "Pick a song you want this track to sit next to.",
      );
      expect(harness.current().selectedSettings.advanced.smart_match).toBeUndefined();
      await act(async () => harness.root.unmount());
    });

    it("measures nothing when the project was replaced while the file dialog was open", async () => {
      answerReadouts();
      const harness = await importWithProfile("sm-shared-dialog");
      const track = harness.current().tracks[0];
      const dialog = deferred<string | null>();
      mocks.open.mockReturnValueOnce(dialog.promise);
      let pick: Promise<void> | undefined;
      await act(async () => {
        pick = harness.current().chooseSmartMatchReference();
      });

      await openCopy(harness, track);
      await act(async () => {
        dialog.resolve("C:/refs/Reference A.wav");
        await pick;
      });
      expect(mocks.api.measureSmartMatchReference).not.toHaveBeenCalled();
      expect(harness.current().smartMatch.measuring).toBe(false);
      expect(harness.current().selectedSettings.advanced.smart_match).toBeUndefined();
      await act(async () => harness.root.unmount());
    });

    it("still lands a pick made in the project that is open", async () => {
      answerReadouts();
      const harness = await importWithProfile("sm-shared-after");
      const track = harness.current().tracks[0];
      await openCopy(harness, track);
      await pickReference(harness, REF_B);
      expect(harness.current().selectedSettings.advanced.smart_match?.reference).toEqual(REF_B);
      await act(async () => harness.root.unmount());
    });
  });

  it("keeps the previous reference when a pick is refused, and says why", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-refuse");
    await pickReference(harness, REF_A);

    mocks.open.mockResolvedValue("C:/refs/short.wav");
    mocks.api.measureSmartMatchReference.mockResolvedValueOnce({
      status: "refused",
      reason: "too_short",
    });
    await act(async () => {
      await harness.current().chooseSmartMatchReference();
    });
    await waitFor(() => {
      expect(harness.current().smartMatch.line).toBe(
        "That file can't be used as a reference: it is shorter than 30 seconds.",
      );
    });
    expect(harness.current().selectedSettings.advanced.smart_match?.reference).toEqual(REF_A);
    expect(harness.current().smartMatch.name).toBe("Reference A");

    // A measurement that fails outright reads as unreadable.
    mocks.api.measureSmartMatchReference.mockRejectedValueOnce(new Error("decode failed"));
    await act(async () => {
      await harness.current().chooseSmartMatchReference();
    });
    await waitFor(() => {
      expect(harness.current().smartMatch.line).toBe(
        "That file can't be used as a reference: it could not be read.",
      );
    });

    // The next action clears the refusal line.
    await pastCoalesceWindow();
    await act(async () => harness.current().toggleSmartMatch());
    await waitFor(() => {
      expect(harness.current().smartMatch.line).toBe('Match to "Reference A" is off.');
    });
    await act(async () => harness.root.unmount());
  });

  it("switches off and on, and removes the reference, one undo step each", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-toggle");
    await pickReference(harness, REF_A);

    await pastCoalesceWindow();
    await act(async () => harness.current().toggleSmartMatch());
    await waitFor(() => {
      expect(harness.current().selectedSettings.advanced.smart_match?.enabled).toBe(false);
      expect(harness.current().smartMatch.state).toBe("switched_off");
    });
    expect(harness.current().smartMatch.line).toBe('Match to "Reference A" is off.');

    await pastCoalesceWindow();
    await act(async () => harness.current().toggleSmartMatch());
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("applied"));

    await pastCoalesceWindow();
    await act(async () => harness.current().removeSmartMatchReference());
    await waitFor(() => {
      expect(harness.current().selectedSettings.advanced.smart_match).toBeUndefined();
      expect(harness.current().smartMatch.state).toBe("no_reference");
    });

    // Undo walks back one action at a time: remove, switch on, switch off, pick.
    await act(async () => harness.current().undo());
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("applied"));
    await act(async () => harness.current().undo());
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("switched_off"));
    await act(async () => harness.current().undo());
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("applied"));
    await act(async () => harness.current().undo());
    await waitFor(() => {
      expect(harness.current().selectedSettings.advanced.smart_match).toBeUndefined();
      expect(harness.current().smartMatch.state).toBe("no_reference");
    });
    await act(async () => harness.root.unmount());
  });

  // 2026-12-11, follow-ups step 7a: the reference's own loudness.
  it("\"Use reference loudness\" sets the song's target as one undo step; a pick alone never does", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-loudness");
    const before = harness.current().selectedSettings;
    await pickReference(harness, { ...REF_A, loudness_lufs: -8.27 });
    // Picking a reference matches tone and nothing else.
    expect(harness.current().selectedSettings.delivery_profile).toBe(before.delivery_profile);
    expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBe(before.advanced.lufs_offset_db);
    expect(harness.current().smartMatch.referenceLoudness).toBe(-8.27);
    expect(harness.current().smartMatch.atReferenceLoudness).toBe(false);

    await pastCoalesceWindow();
    await act(async () => harness.current().applyReferenceLoudness());
    await waitFor(() => {
      expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBe(-8.3);
    });
    expect(harness.current().selectedSettings.delivery_profile).toBe("custom");
    expect(harness.current().smartMatch.atReferenceLoudness).toBe(true);
    // The reference and its switch are as they were.
    expect(harness.current().selectedSettings.advanced.smart_match).toEqual({
      reference: { ...REF_A, loudness_lufs: -8.27 },
      enabled: true,
      amount: 0.5,
    });

    await act(async () => harness.current().undo());
    await waitFor(() => {
      expect(harness.current().selectedSettings.delivery_profile).toBe(before.delivery_profile);
    });
    expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBe(before.advanced.lufs_offset_db);
    expect(harness.current().smartMatch.referenceLoudness).toBe(-8.27);
    await act(async () => harness.root.unmount());
  });

  it("\"Use reference loudness\" does nothing for a reference with no loudness", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-loudness-none");
    await pickReference(harness, REF_A);
    expect(harness.current().smartMatch.referenceLoudness).toBe("unmeasured");
    const settings = harness.current().selectedSettings;
    await pastCoalesceWindow();
    await act(async () => harness.current().applyReferenceLoudness());
    expect(harness.current().selectedSettings).toBe(settings);
    await act(async () => harness.root.unmount());
  });

  it("\"Measure again\" measures the file once more and leaves the switch as it was", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-measure-again");
    await pickReference(harness, REF_A);
    await pastCoalesceWindow();
    await act(async () => harness.current().toggleSmartMatch());
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("switched_off"));
    expect(harness.current().smartMatch.referenceLoudness).toBe("unmeasured");
    const target = harness.current().selectedSettings.advanced.lufs_offset_db;

    mocks.open.mockResolvedValue("C:/refs/Reference A.wav");
    mocks.api.measureSmartMatchReference.mockResolvedValueOnce(
      measured({ ...REF_A, loudness_lufs: -8.27 }),
    );
    await pastCoalesceWindow();
    await act(async () => {
      await harness.current().measureSmartMatchReferenceAgain();
    });
    await waitFor(() => expect(harness.current().smartMatch.referenceLoudness).toBe(-8.27));
    expect(harness.current().selectedSettings.advanced.smart_match).toEqual({
      reference: { ...REF_A, loudness_lufs: -8.27 },
      enabled: false,
      amount: 0.5,
    });
    expect(harness.current().smartMatch.state).toBe("switched_off");
    // Measuring again sets no target either.
    expect(harness.current().selectedSettings.advanced.lufs_offset_db).toBe(target);
    await act(async () => harness.root.unmount());
  });

  // 2026-12-11, follow-ups step 7b: reusing a reference.
  const RECENT_KEY = "yes-master:smart-match-recent-references";

  async function importSongs(ids: string[]) {
    const tracks = ids.map((id) => makeTrack(id, `C:/audio/${id}.wav`));
    mocks.api.importTracks.mockResolvedValue(tracks);
    mocks.api.analyzeTracks.mockImplementation((asked: Array<{ id: TrackId }>) =>
      Promise.resolve(
        (asked ?? []).map((t) => ({ ...makeAnalysis(t.id), spectral_balance_6band: SHARES })),
      ),
    );
    const harness = await renderHookHarness();
    await act(async () => {
      await harness.current().importFiles(tracks.map((t) => t.path));
    });
    await waitFor(() => {
      expect(harness.current().tracks).toHaveLength(ids.length);
      expect(harness.current().selectedAnalysis).not.toBeNull();
    });
    return harness;
  }

  async function matchOf(harness: Awaited<ReturnType<typeof importSongs>>, id: string) {
    await act(async () => harness.current().selectTrack(id as TrackId));
    await waitFor(() => expect(harness.current().selectedTrackId).toBe(id));
    return harness.current().selectedSettings.advanced.smart_match;
  }

  it("remembers a measured pick on this computer, and does not offer a song its own reference", async () => {
    localStorage.removeItem(RECENT_KEY);
    answerReadouts();
    const harness = await importWithProfile("sm-recent");
    expect(harness.current().recentSmartMatchReferences).toEqual([]);
    await pickReference(harness, REF_A);
    // Stored, outside any project, with nothing but the reference.
    expect(JSON.parse(localStorage.getItem(RECENT_KEY)!)).toEqual([REF_A]);
    expect(harness.current().recentSmartMatchReferences).toEqual([]);

    await pastCoalesceWindow();
    await act(async () => harness.current().removeSmartMatchReference());
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("no_reference"));
    expect(harness.current().recentSmartMatchReferences).toEqual([REF_A]);

    await pickReference(harness, REF_B);
    expect(JSON.parse(localStorage.getItem(RECENT_KEY)!)).toEqual([REF_B, REF_A]);
    expect(harness.current().recentSmartMatchReferences).toEqual([REF_A]);
    await act(async () => harness.root.unmount());
  });

  it("applies a recent reference without a file, switched on, as one undo step", async () => {
    localStorage.setItem(RECENT_KEY, JSON.stringify([REF_B, REF_A]));
    answerReadouts();
    const harness = await importWithProfile("sm-recent-use");
    expect(harness.current().recentSmartMatchReferences).toEqual([REF_B, REF_A]);
    mocks.open.mockClear();
    mocks.api.measureSmartMatchReference.mockClear();

    await act(async () => harness.current().applyRecentSmartMatchReference(REF_A));
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("applied"));
    expect(harness.current().selectedSettings.advanced.smart_match).toEqual({
      reference: REF_A,
      enabled: true,
      amount: 0.5,
    });
    expect(mocks.open).not.toHaveBeenCalled();
    expect(mocks.api.measureSmartMatchReference).not.toHaveBeenCalled();
    // Used again: it moves to the top of the list.
    expect(JSON.parse(localStorage.getItem(RECENT_KEY)!)).toEqual([REF_A, REF_B]);
    expect(harness.current().recentSmartMatchReferences).toEqual([REF_B]);

    await act(async () => harness.current().undo());
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("no_reference"));
    expect(harness.current().selectedSettings.advanced.smart_match).toBeUndefined();
    await act(async () => harness.root.unmount());
    localStorage.removeItem(RECENT_KEY);
  });

  it("\"Use for every song\" copies the reference to every other song as one undo step", async () => {
    localStorage.removeItem(RECENT_KEY);
    answerReadouts();
    const harness = await importSongs(["every-1", "every-2", "every-3"]);
    // Song 2 has its own Match amount, set before it has a reference.
    await act(async () => harness.current().selectTrack("every-2" as TrackId));
    await waitFor(() => expect(harness.current().selectedTrackId).toBe("every-2"));
    await act(async () => harness.current().setSmartMatchAmount(0.8));
    await act(async () => harness.current().selectTrack("every-1" as TrackId));
    await waitFor(() => expect(harness.current().selectedTrackId).toBe("every-1"));
    await pickReference(harness, { ...REF_A, loudness_lufs: -8.27 });
    const own = { ...REF_A, loudness_lufs: -8.27 };
    expect(harness.current().smartMatchEverySong).toEqual({ others: 2, withReference: 0 });
    const targets = async () => {
      const seen: Array<number | null> = [];
      for (const id of ["every-1", "every-2", "every-3"]) {
        await act(async () => harness.current().selectTrack(id as TrackId));
        await waitFor(() => expect(harness.current().selectedTrackId).toBe(id));
        seen.push(harness.current().selectedSettings.advanced.lufs_offset_db);
      }
      await act(async () => harness.current().selectTrack("every-1" as TrackId));
      await waitFor(() => expect(harness.current().selectedTrackId).toBe("every-1"));
      return seen;
    };
    const before = await targets();

    await pastCoalesceWindow();
    await act(async () => harness.current().applySmartMatchReferenceToEverySong());

    // Each other song has its own copy: switched on, its own amount kept.
    expect(await matchOf(harness, "every-2")).toEqual({ reference: own, enabled: true, amount: 0.8 });
    expect(harness.current().smartMatchEverySong).toEqual({ others: 2, withReference: 2 });
    expect(await matchOf(harness, "every-3")).toEqual({ reference: own, enabled: true, amount: 0.5 });
    expect(await matchOf(harness, "every-1")).toEqual({ reference: own, enabled: true, amount: 0.5 });
    // Nothing else of any song moved: no loudness target was set.
    expect(await targets()).toEqual(before);

    // One Undo takes it back from every song; the first song keeps its pick.
    await act(async () => harness.current().undo());
    expect(await matchOf(harness, "every-2")).toEqual({ reference: null, enabled: true, amount: 0.8 });
    expect(await matchOf(harness, "every-3")).toBeUndefined();
    expect(await matchOf(harness, "every-1")).toEqual({ reference: own, enabled: true, amount: 0.5 });
    await act(async () => harness.root.unmount());
    localStorage.removeItem(RECENT_KEY);
  });

  it("\"Use for every song\" does nothing without a reference, and nothing is offered in Album", async () => {
    localStorage.setItem(RECENT_KEY, JSON.stringify([REF_A]));
    answerReadouts();
    const harness = await importSongs(["album-a", "album-b"]);
    const untouched = harness.current().selectedSettings;
    await act(async () => harness.current().applySmartMatchReferenceToEverySong());
    expect(harness.current().selectedSettings).toBe(untouched);
    expect(await matchOf(harness, "album-b")).toBeUndefined();

    await act(async () => harness.current().setMode("album"));
    await waitFor(() => expect(harness.current().mode).toBe("album"));
    expect(harness.current().recentSmartMatchReferences).toEqual([]);
    expect(harness.current().smartMatchEverySong.others).toBe(0);
    await act(async () => harness.current().applyRecentSmartMatchReference(REF_A));
    await act(async () => harness.current().setMode("track"));
    await waitFor(() => expect(harness.current().mode).toBe("track"));
    expect(await matchOf(harness, "album-a")).toBeUndefined();
    expect(await matchOf(harness, "album-b")).toBeUndefined();
    await act(async () => harness.root.unmount());
    localStorage.removeItem(RECENT_KEY);
  });

  it("sets the match amount, and says so when it is at 0", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-amount");
    await pickReference(harness, REF_A);

    await act(async () => harness.current().setSmartMatchAmount(0));
    await waitFor(() => {
      expect(harness.current().selectedSettings.advanced.smart_match?.amount).toBe(0);
      expect(harness.current().smartMatch.state).toBe("zero_amount");
    });
    expect(harness.current().smartMatch.line).toBe(
      "Match amount is at 0, so Smart Match is idle.",
    );
    await act(async () => harness.root.unmount());
  });

  // V9 (since-beta verification): coming back from an idle state, the held
  // readout is the idle one; the row waits for the fresh readout instead of
  // flashing "Already close… Nothing to change."
  it("waits for the fresh readout when Smart Match comes back from idle (V9)", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-from-idle");
    await pickReference(harness, REF_A);
    const answer = mocks.api.guardrailReadout.getMockImplementation()!;

    const comeBack = async (
      what: string,
      goIdle: () => void,
      idleState: string,
      goOn: () => void,
    ) => {
      mocks.api.guardrailReadout.mockImplementation(answer);
      await pastCoalesceWindow();
      await act(async () => goIdle());
      await waitFor(() => expect(harness.current().smartMatch.state, what).toBe(idleState));
      // Let the idle readout land, so it is the one held.
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 50));
      });
      const fresh = deferred<GuardrailReadout>();
      const pendingArgs: Parameters<typeof answer>[] = [];
      mocks.api.guardrailReadout.mockImplementation((...args: Parameters<typeof answer>) => {
        pendingArgs.push(args);
        return fresh.promise;
      });
      await pastCoalesceWindow();
      await act(async () => goOn());
      await waitFor(() => expect(pendingArgs.length, what).toBeGreaterThan(0));
      expect(harness.current().smartMatch.state, what).toBe("track_not_ready");
      expect(harness.current().smartMatch.line, what).toBe("Listening to your track…");
      await act(async () => {
        fresh.resolve(await answer(...pendingArgs.at(-1)!));
      });
      await waitFor(() => expect(harness.current().smartMatch.state, what).toBe("applied"));
    };

    await comeBack(
      "switched back on",
      () => harness.current().toggleSmartMatch(),
      "switched_off",
      () => harness.current().toggleSmartMatch(),
    );
    await comeBack(
      "amount raised from 0",
      () => harness.current().setSmartMatchAmount(0),
      "zero_amount",
      () => harness.current().setSmartMatchAmount(0.5),
    );
    await comeBack(
      "back from Album",
      () => harness.current().setMode("album"),
      "album_disabled",
      () => harness.current().setMode("track"),
    );
    await act(async () => harness.root.unmount());
  });

  it("keeps the last numbers on screen, marked pending, while a fresh readout is on its way", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-stale");
    await pickReference(harness, REF_A);
    const appliedLine = harness.current().smartMatch.line;
    expect(harness.current().smartMatch.pending).toBe(false);

    const fresh = deferred<GuardrailReadout>();
    mocks.api.guardrailReadout.mockReturnValue(fresh.promise);
    await act(async () => harness.current().setIntensity(0.7));
    await waitFor(() => expect(harness.current().smartMatch.pending).toBe(true));
    expect(harness.current().smartMatch.line).toBe(appliedLine);
    expect(harness.current().smartMatch.bands?.[2].correction_db).toBe(-1.2);

    await act(async () => {
      fresh.resolve({
        ...makeGuardrailReadout(false),
        smart_match: smartMatchReadout("applied", [0, 0, -1.4, 0, 0, 0.8]),
      });
    });
    await waitFor(() => {
      expect(harness.current().smartMatch.pending).toBe(false);
      expect(harness.current().smartMatch.line).toBe(
        'Matching "Reference A": cleared 1.4 dB of mud, added 0.8 dB of air.',
      );
    });
    await act(async () => harness.root.unmount());
  });

  it("says the track has too little audio when its analysis has no six-band profile", async () => {
    // Without a six-band profile the backend cannot decide: track_not_ready.
    mocks.api.guardrailReadout.mockResolvedValue({
      ...makeGuardrailReadout(false),
      smart_match: smartMatchReadout("track_not_ready"),
    });
    const track = makeTrack("sm-no-profile", "C:/audio/sm-no-profile.wav");
    mocks.api.importTracks.mockResolvedValue([track]);
    const harness = await renderHookHarness();
    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => expect(harness.current().selectedAnalysis).not.toBeNull());
    mocks.open.mockResolvedValue("C:/refs/a.wav");
    mocks.api.measureSmartMatchReference.mockResolvedValue(measured(REF_A));
    await act(async () => {
      await harness.current().chooseSmartMatchReference();
    });
    await waitFor(() => {
      expect(harness.current().smartMatch.state).toBe("no_profile");
    });
    expect(harness.current().smartMatch.line).toBe("Not enough audio to analyze this track.");
    await act(async () => harness.root.unmount());
  });

  it("is disabled in Album mode and ignores its actions there", async () => {
    answerReadouts();
    const harness = await importWithProfile("sm-album");
    await act(async () => harness.current().setMode("album"));
    await waitFor(() => expect(harness.current().smartMatch.state).toBe("album_disabled"));
    expect(harness.current().smartMatch.line).toBe(
      "Smart Match applies to Track Master, not Album renders.",
    );

    const before = harness.current().selectedSettings;
    await act(async () => {
      await harness.current().chooseSmartMatchReference();
    });
    await act(async () => harness.current().toggleSmartMatch());
    await act(async () => harness.current().setSmartMatchAmount(0.9));
    expect(mocks.open).not.toHaveBeenCalled();
    expect(mocks.api.measureSmartMatchReference).not.toHaveBeenCalled();
    expect(harness.current().selectedSettings).toEqual(before);
    await act(async () => harness.root.unmount());
  });
});

// Repair R3: the user's latest action wins, and old work never lands in the
// new project. These began as the independent re-audit's six ordering probes
// (test-output/reaudit-probes-86cef198/probes.txt), which asserted the faulty
// behaviour and passed; here each asserts the correct behaviour.
describe("project replacement: the user's latest action wins (repair R3)", () => {
  const a = makeTrack("old", "C:/a.wav");
  const b = makeTrack("new", "C:/b.wav");

  async function open(
    h: Awaited<ReturnType<typeof renderHookHarness>>,
    track: ImportedTrack,
    state: ProjectState = makeProjectState(track),
  ) {
    mocks.open.mockResolvedValueOnce(`${track.id}.ams.json`);
    mocks.api.loadProject.mockResolvedValueOnce(state);
    await act(async () => {
      await h.current().openProjectFromDisk();
    });
  }

  async function clean(h: Awaited<ReturnType<typeof renderHookHarness>>) {
    await act(async () => {
      h.root.unmount();
    });
  }


  it("review regression: a failed open during startup cannot erase a healthy autosave", async () => {
    const restore = deferred<ReturnType<typeof restoredSession>>();
    mocks.api.loadRecentSession.mockReturnValueOnce(restore.promise);
    const h = await renderHookHarness();
    try {
      mocks.open.mockResolvedValueOnce("B.ams.json");
      mocks.api.loadProject.mockRejectedValueOnce(new Error("B is no longer on disk"));
      await act(async () => { await h.current().openProjectFromDisk(); });
      await act(async () => { restore.resolve(restoredSession(makeProjectState(a))); });
      await act(async () => { await new Promise(resolve => setTimeout(resolve, 1650)); });
      const writes = mocks.api.autosaveSession.mock.calls.map(([state]) =>
        state.tracks.map((track: ImportedTrack) => track.id));
      expect(writes).not.toContainEqual([]);
    } finally {
      await clean(h);
    }
  });

  it("repair R8: a failed open after the startup restore resolved leaves the restored session, and nothing empty is autosaved", async () => {
    const restore = deferred<ReturnType<typeof restoredSession>>();
    mocks.api.loadRecentSession.mockReturnValueOnce(restore.promise);
    const h = await renderHookHarness();
    try {
      const readingB = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("B.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(readingB.promise);
      let openB!: Promise<void>;
      await act(async () => {
        openB = h.current().openProjectFromDisk();
      });
      // The restore lands while B's read is still pending; then B fails.
      await act(async () => {
        restore.resolve(restoredSession(makeProjectState(a)));
      });
      await act(async () => {
        readingB.promise.catch(() => {});
        (readingB as unknown as { resolve: (v: unknown) => void }).resolve(Promise.reject(new Error("B is gone")));
        await openB;
      });
      expect(h.current().tracks.map((t) => t.id)).toEqual([a.id]);
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 1650));
      });
      const writes = mocks.api.autosaveSession.mock.calls.map(([state]) =>
        state.tracks.map((track: ImportedTrack) => track.id),
      );
      expect(writes).not.toContainEqual([]);
    } finally {
      await clean(h);
    }
  });

  it("repair R8: Open A pending, Open B fails before A resolves: A loads", async () => {
    const h = await renderHookHarness();
    try {
      const slowA = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("old.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(slowA.promise);
      let openA!: Promise<void>;
      await act(async () => {
        openA = h.current().openProjectFromDisk();
      });
      mocks.open.mockResolvedValueOnce("new.ams.json");
      mocks.api.loadProject.mockRejectedValueOnce(new Error("B is gone"));
      await act(async () => {
        await h.current().openProjectFromDisk();
      });
      await act(async () => {
        slowA.resolve(makeProjectState(a));
        await openA;
      });
      expect(h.current().tracks.map((t) => t.id)).toEqual([a.id]);
      expect(h.current().selectedTrackId).toBe(a.id);
    } finally {
      await clean(h);
    }
  });

  it("repair R8: Open A resolves while Open B is pending, then B succeeds: B is the final project", async () => {
    const h = await renderHookHarness();
    try {
      const readingA = deferred<ProjectState>();
      const readingB = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("old.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(readingA.promise);
      let openA!: Promise<void>;
      await act(async () => {
        openA = h.current().openProjectFromDisk();
      });
      mocks.open.mockResolvedValueOnce("new.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(readingB.promise);
      let openB!: Promise<void>;
      await act(async () => {
        openB = h.current().openProjectFromDisk();
      });
      await act(async () => {
        readingA.resolve(makeProjectState(a));
        await openA;
      });
      await act(async () => {
        readingB.resolve(makeProjectState(b));
        await openB;
      });
      expect(h.current().tracks.map((t) => t.id)).toEqual([b.id]);
      expect(h.current().projectFeedback?.message).toContain("new.ams.json");
    } finally {
      await clean(h);
    }
  });

  it("repair R8: Open A resolves while Open B is pending, then B fails: A stays and nothing empty is autosaved", async () => {
    const h = await renderHookHarness();
    try {
      const readingA = deferred<ProjectState>();
      const readingB = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("old.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(readingA.promise);
      let openA!: Promise<void>;
      await act(async () => {
        openA = h.current().openProjectFromDisk();
      });
      mocks.open.mockResolvedValueOnce("new.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(readingB.promise);
      let openB!: Promise<void>;
      await act(async () => {
        openB = h.current().openProjectFromDisk();
      });
      await act(async () => {
        readingA.resolve(makeProjectState(a));
        await openA;
      });
      await act(async () => {
        readingB.promise.catch(() => {});
        (readingB as unknown as { resolve: (v: unknown) => void }).resolve(Promise.reject(new Error("B is gone")));
        await openB;
      });
      expect(h.current().tracks.map((t) => t.id)).toEqual([a.id]);
      await act(async () => {
        await new Promise((resolve) => setTimeout(resolve, 1650));
      });
      const writes = mocks.api.autosaveSession.mock.calls.map(([state]) =>
        state.tracks.map((track: ImportedTrack) => track.id),
      );
      expect(writes).not.toContainEqual([]);
    } finally {
      await clean(h);
    }
  });

  it("repair R8: an Open with an unsupported schema does not supersede an earlier pending Open", async () => {
    const h = await renderHookHarness();
    try {
      const slowA = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("old.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(slowA.promise);
      let openA!: Promise<void>;
      await act(async () => {
        openA = h.current().openProjectFromDisk();
      });
      mocks.open.mockResolvedValueOnce("new.ams.json");
      mocks.api.loadProject.mockResolvedValueOnce({ ...makeProjectState(b), schema_version: 99 });
      await act(async () => {
        await h.current().openProjectFromDisk();
      });
      await act(async () => {
        slowA.resolve(makeProjectState(a));
        await openA;
      });
      expect(h.current().tracks.map((t) => t.id)).toEqual([a.id]);
    } finally {
      await clean(h);
    }
  });


  it("review regression: a file picked for A cannot be appended to B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const loadingB = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("new.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(loadingB.promise);
      let openB!: Promise<void>;
      await act(async () => { openB = h.current().openProjectFromDisk(); });

      const picker = deferred<string[]>();
      const extra = makeTrack("from-A-picker", "C:/from-A.wav");
      mocks.open.mockReturnValueOnce(picker.promise);
      mocks.api.importTracks.mockResolvedValueOnce([extra]);
      let importing!: Promise<void>;
      await act(async () => { importing = h.current().openImportDialog(); });
      await act(async () => { loadingB.resolve(makeProjectState(b)); await openB; });
      expect(h.current().tracks.map(track => track.id)).toEqual([b.id]);
      await act(async () => { picker.resolve([extra.path]); await importing; });
      expect(h.current().tracks.map(track => track.id)).toEqual([b.id]);
    } finally {
      await clean(h);
    }
  });


  it("review regression: a late playback failure from A cannot set B's error", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const reply = deferred<void>();
      mocks.api.playTrack.mockReturnValueOnce(reply.promise.then(() => {
        throw new Error("could not play A");
      }));
      let play!: Promise<void>;
      await act(async () => { play = h.current().togglePlay(); });
      expect(mocks.api.playTrack).toHaveBeenCalledWith(a.id, a.path, 0);
      await open(h, b);
      expect(h.current().error).toBeNull();
      await act(async () => { reply.resolve(); await play; });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("repair R9: an import dropped because another project opened says so in one info line", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const picker = deferred<string[]>();
      mocks.open.mockReturnValueOnce(picker.promise);
      let importing!: Promise<void>;
      await act(async () => {
        importing = h.current().openImportDialog();
      });
      await open(h, b);
      await act(async () => {
        picker.resolve(["C:/from-A.wav"]);
        await importing;
      });
      expect(mocks.api.importTracks).not.toHaveBeenCalled();
      expect(h.current().projectFeedback).toEqual({
        tone: "info",
        message: "Import canceled: a different project was opened.",
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("a project opened later is never replaced by one requested earlier", async () => {
    const h = await renderHookHarness();
    try {
      const slowA = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("old.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(slowA.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().openProjectFromDisk();
      });
      await open(h, b);
      expect(h.current().selectedTrackId).toBe("new");
      await act(async () => {
        slowA.resolve(makeProjectState(a));
        await job;
      });
      expect(h.current().selectedTrackId).toBe("new");
      expect(h.current().tracks.map((t) => t.id)).toEqual(["new"]);
      expect(h.current().projectFeedback?.message).toContain("new.ams.json");
    } finally {
      await clean(h);
    }
  });

  it("owner's case: open A, open B, A's load finishes last: B stays, with its own settings", async () => {
    const h = await renderHookHarness();
    try {
      const aState: ProjectState = {
        ...makeProjectState(a),
        mode: "album",
        track_settings: { [a.id]: { ...DEFAULT_SETTINGS, intensity: 0.9 } },
        album_title: "Project A",
      };
      const bState: ProjectState = {
        ...makeProjectState(b),
        track_settings: { [b.id]: { ...DEFAULT_SETTINGS, intensity: 0.3 } },
        selected_track_id: b.id,
      };
      const slowA = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("project-a.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(slowA.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().openProjectFromDisk();
      });
      mocks.open.mockResolvedValueOnce("project-b.ams.json");
      mocks.api.loadProject.mockResolvedValueOnce(bState);
      await act(async () => {
        await h.current().openProjectFromDisk();
      });
      // Force A's read to finish last.
      await act(async () => {
        slowA.resolve(aState);
        await job;
      });
      const now = h.current();
      expect(now.selectedTrackId).toBe(b.id);
      expect(now.selectedSettings.intensity).toBe(0.3);
      expect(now.mode).toBe("track");
      expect(now.albumTitle).toBe("");
      expect(now.projectFeedback?.message).toContain("project-b.ams.json");
      expect(now.projectFeedback?.message).not.toContain("project-a");
      expect(now.tracks.map((t) => t.id)).toEqual([b.id]);
      expect(Object.keys(now.analysisByTrackId)).not.toContain(a.id);
    } finally {
      await clean(h);
    }
  });

  it("a slow startup restore never replaces a project the user opened", async () => {
    const restore = deferred<ReturnType<typeof restoredSession>>();
    mocks.api.loadRecentSession.mockReturnValueOnce(restore.promise);
    const h = await renderHookHarness();
    try {
      await open(h, b);
      await act(async () => {
        restore.resolve(restoredSession(makeProjectState(a)));
      });
      expect(h.current().selectedTrackId).toBe("new");
      expect(h.current().tracks.map((t) => t.id)).toEqual(["new"]);
      expect(h.current().projectFeedback?.message).toContain("new.ams.json");
    } finally {
      await clean(h);
    }
  });

  it("a dismissed Open dialog does not invalidate work in the current project", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const render = deferred<RenderJob>();
      mocks.save.mockResolvedValueOnce("C:/out/old.wav");
      mocks.api.renderTrackMaster.mockReturnValueOnce(render.promise);
      mocks.api.runExportChecks.mockResolvedValueOnce([]);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().exportMaster();
      });
      mocks.open.mockResolvedValueOnce(null);
      await act(async () => {
        await h.current().openProjectFromDisk();
      });
      await act(async () => {
        render.resolve(makeRenderJob("C:/out/old.wav"));
        await job;
      });
      expect(h.current().lastExportReceipt?.trackId).toBe("old");
    } finally {
      await clean(h);
    }
  });

  it("an Album export whose plan returns after a replacement is not rendered or reported", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const plan = deferred<AlbumPlan>();
      mocks.open.mockResolvedValueOnce("C:/out");
      mocks.api.planAlbum.mockReturnValueOnce(plan.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().exportAlbumPlan();
      });
      expect(mocks.api.planAlbum).toHaveBeenCalled();
      await open(h, b);
      await act(async () => {
        plan.resolve(makeAlbumPlan([a.id]));
        await job;
      });
      expect(h.current().selectedTrackId).toBe("new");
      expect(mocks.api.renderAlbumPlan).not.toHaveBeenCalled();
      expect(h.current().albumExportReport).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("a Track export whose save dialog returns after a replacement is not rendered or reported", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const picked = deferred<string | null>();
      mocks.save.mockReturnValueOnce(picked.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().exportMaster();
      });
      expect(mocks.save).toHaveBeenCalled();
      await open(h, b);
      await act(async () => {
        picked.resolve("C:/out/old.wav");
        await job;
      });
      expect(h.current().selectedTrackId).toBe("new");
      expect(mocks.api.renderTrackMaster).not.toHaveBeenCalled();
      expect(h.current().lastExportReceipt).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("a late play acknowledgement from the old project does not stop the new project", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const ack = deferred<null>();
      mocks.api.playTrack.mockReturnValueOnce(ack.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().togglePlay();
      });
      await open(h, b);
      await act(async () => {
        await h.current().togglePlay();
      });
      expect(mocks.api.playTrack).toHaveBeenCalledWith(b.id, b.path, 0);
      mocks.api.stopPlayback.mockClear();
      await act(async () => {
        ack.resolve(null);
        await job;
      });
      expect(mocks.api.stopPlayback).not.toHaveBeenCalled();
    } finally {
      await clean(h);
    }
  });

  it("an old re-analysis never draws its waveform under a reused id in the new project", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const analysis = deferred<AnalysisResult[]>();
      mocks.api.analyzeTracks.mockReturnValueOnce(analysis.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().reanalyzeAll();
      });
      mocks.api.analyzeTracks.mockRejectedValueOnce(new Error("missing B"));
      mocks.api.prepareWaveform.mockRejectedValueOnce(new Error("missing B"));
      await open(h, { ...a, path: "C:/missing.wav" });
      expect(h.current().selectedWaveform).toBeUndefined();
      mocks.api.prepareWaveform.mockClear();
      mocks.api.prepareWaveform.mockResolvedValueOnce({ ...makeWaveform(a.id), samples_per_pixel: 222 });
      await act(async () => {
        analysis.resolve([makeAnalysis(a.id)]);
        await job;
      });
      expect(h.current().selectedTrack?.path).toBe("C:/missing.wav");
      expect(h.current().selectedWaveform).toBeUndefined();
      expect(mocks.api.prepareWaveform).not.toHaveBeenCalledWith(a.id, a.path, 1200);
    } finally {
      await clean(h);
    }
  });
});

// Repair R4: one export at a time, owned from the click until its render
// command settles (owner decision: one active job across Track and Album).
// The first two began as the planning session's probes
// (test-output/planning-recheck-20261201/export-ownership-probes.txt), which
// asserted the faulty behaviour; here they assert the correct one.
describe("one export owner from click to settle (repair R4)", () => {
  const a = makeTrack("old", "C:/a.wav");
  type ProgressEvent = { job_id: string; fraction: number; kind: "preview" | "master" | "album" };

  async function open(h: Awaited<ReturnType<typeof renderHookHarness>>) {
    mocks.open.mockResolvedValueOnce("old.ams.json");
    mocks.api.loadProject.mockResolvedValueOnce(makeProjectState(a));
    await act(async () => {
      await h.current().openProjectFromDisk();
    });
  }

  async function clean(h: Awaited<ReturnType<typeof renderHookHarness>>) {
    await act(async () => {
      h.root.unmount();
    });
  }

  it("a double click opens one save dialog, and only the owning export clears the busy state", async () => {
    const h = await renderHookHarness();
    try {
      await open(h);
      const first = deferred<string | null>();
      const render = deferred<RenderJob>();
      mocks.save.mockReturnValueOnce(first.promise);
      mocks.api.renderTrackMaster.mockReturnValueOnce(render.promise);
      mocks.api.runExportChecks.mockResolvedValueOnce([]);
      let j1!: Promise<void>;
      let j2!: Promise<void>;
      await act(async () => {
        j1 = h.current().exportMaster();
        j2 = h.current().exportMaster();
      });
      expect(mocks.save).toHaveBeenCalledTimes(1);
      await act(async () => {
        first.resolve("C:/out/old.wav");
      });
      expect(mocks.api.renderTrackMaster).toHaveBeenCalledTimes(1);
      expect(h.current().isExporting).toBe(true);
      await act(async () => {
        await j2;
      });
      // The first render has not settled, so the app still says it is exporting.
      expect(h.current().isExporting).toBe(true);
      await act(async () => {
        render.resolve(makeRenderJob("C:/out/old.wav"));
        await j1;
      });
      expect(h.current().isExporting).toBe(false);
      expect(mocks.api.renderTrackMaster).toHaveBeenCalledTimes(1);
    } finally {
      await clean(h);
    }
  });

  it("an Album export cannot start while a Track export is still running", async () => {
    const h = await renderHookHarness();
    try {
      await open(h);
      const render = deferred<RenderJob>();
      mocks.save.mockResolvedValueOnce("C:/out/old.wav");
      mocks.api.renderTrackMaster.mockReturnValueOnce(render.promise);
      mocks.api.runExportChecks.mockResolvedValueOnce([]);
      let j1!: Promise<void>;
      await act(async () => {
        j1 = h.current().exportMaster();
      });
      expect(mocks.api.renderTrackMaster).toHaveBeenCalledTimes(1);
      await act(async () => {
        h.current().setMode("album");
      });
      mocks.open.mockClear();
      mocks.open.mockResolvedValueOnce("C:/out");
      mocks.api.planAlbum.mockResolvedValueOnce(makeAlbumPlan([a.id]));
      await act(async () => {
        await h.current().exportAlbumPlan();
      });
      expect(mocks.open).not.toHaveBeenCalled();
      expect(mocks.api.planAlbum).not.toHaveBeenCalled();
      expect(mocks.api.renderAlbumPlan).not.toHaveBeenCalled();
      expect(h.current().albumRendering).toBe(false);
      expect(h.current().isExporting).toBe(true);
      await act(async () => {
        render.resolve(makeRenderJob("C:/out/old.wav"));
        await j1;
      });
      expect(h.current().isExporting).toBe(false);
    } finally {
      await clean(h);
    }
  });

  it("a Track export cannot start while an Album export is still running", async () => {
    const h = await renderHookHarness();
    try {
      await open(h);
      await act(async () => {
        h.current().setMode("album");
      });
      const albumRender = deferred<Awaited<ReturnType<typeof mocks.api.renderAlbumPlan>>>();
      mocks.open.mockResolvedValueOnce("C:/out");
      mocks.api.planAlbum.mockResolvedValueOnce(makeAlbumPlan([a.id]));
      mocks.api.renderAlbumPlan.mockReturnValueOnce(albumRender.promise);
      let j1!: Promise<void>;
      await act(async () => {
        j1 = h.current().exportAlbumPlan();
      });
      expect(mocks.api.renderAlbumPlan).toHaveBeenCalledTimes(1);
      await act(async () => {
        h.current().setMode("track");
      });
      await act(async () => {
        await h.current().exportMaster();
      });
      expect(mocks.save).not.toHaveBeenCalled();
      expect(mocks.api.renderTrackMaster).not.toHaveBeenCalled();
      expect(h.current().albumRendering).toBe(true);
      await act(async () => {
        albumRender.resolve({
          status: { status: "done" },
          job_id: "album",
          album_wav_path: "C:/out/album.wav",
          tracks: [{ track_id: a.id }],
        } as never);
        await j1;
      });
      expect(h.current().albumRendering).toBe(false);
    } finally {
      await clean(h);
    }
  });


  it("review regression: a delayed 100 percent event cannot reopen cancellation for a written file", async () => {
    let emit!: (evt: ProgressEvent) => void;
    mocks.onRenderProgress.mockImplementation((cb: typeof emit) => {
      emit = cb;
      return Promise.resolve(() => {});
    });
    const h = await renderHookHarness();
    try {
      await open(h);
      const render = deferred<RenderJob>();
      const checks = deferred<unknown[]>();
      mocks.save.mockResolvedValueOnce("C:/out/old.wav");
      mocks.api.renderTrackMaster.mockReturnValueOnce(render.promise);
      mocks.api.runExportChecks.mockReturnValueOnce(checks.promise as never);
      let job!: Promise<void>;
      await act(async () => { job = h.current().exportMaster(); });
      await act(async () => { emit({ job_id: "render-1", fraction: 0.8, kind: "master" }); });
      await act(async () => { render.resolve(makeRenderJob("C:/out/old.wav")); });
      expect(h.current().renderProgress?.finishing).toBe(true);
      await act(async () => { emit({ job_id: "render-1", fraction: 1, kind: "master" }); });
      await act(async () => { await h.current().cancelActiveRender(); });
      await act(async () => { checks.resolve([]); await job; });
      expect(mocks.api.cancelRender).not.toHaveBeenCalled();
    } finally {
      await clean(h);
    }
  });

  it("repair R10: a late progress event for a returned render never brings back a bar or Cancel, even as its first event", async () => {
    let emit!: (evt: ProgressEvent) => void;
    mocks.onRenderProgress.mockImplementation((cb: typeof emit) => {
      emit = cb;
      return Promise.resolve(() => {});
    });
    const h = await renderHookHarness();
    try {
      await open(h);
      const render = deferred<RenderJob>();
      const checks = deferred<unknown[]>();
      mocks.save.mockResolvedValueOnce("C:/out/old.wav");
      mocks.api.renderTrackMaster.mockReturnValueOnce(render.promise);
      mocks.api.runExportChecks.mockReturnValueOnce(checks.promise as never);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().exportMaster();
      });
      // The command returns before any progress message was delivered.
      await act(async () => {
        render.resolve(makeRenderJob("C:/out/old.wav"));
      });
      await act(async () => {
        emit({ job_id: "render-1", fraction: 1, kind: "master" });
      });
      expect(h.current().renderProgress).toBeNull();
      await act(async () => {
        await h.current().cancelActiveRender();
      });
      expect(mocks.api.cancelRender).not.toHaveBeenCalled();
      await act(async () => {
        checks.resolve([]);
        await job;
      });
    } finally {
      await clean(h);
    }
  });

  it("repair R10: a new export after a finished one shows progress and Cancel normally", async () => {
    let emit!: (evt: ProgressEvent) => void;
    mocks.onRenderProgress.mockImplementation((cb: typeof emit) => {
      emit = cb;
      return Promise.resolve(() => {});
    });
    const h = await renderHookHarness();
    try {
      await open(h);
      mocks.save.mockResolvedValueOnce("C:/out/old.wav");
      mocks.api.renderTrackMaster.mockResolvedValueOnce(makeRenderJob("C:/out/old.wav"));
      mocks.api.runExportChecks.mockResolvedValueOnce([]);
      await act(async () => {
        await h.current().exportMaster();
      });
      const second = deferred<RenderJob>();
      mocks.save.mockResolvedValueOnce("C:/out/old-2.wav");
      mocks.api.renderTrackMaster.mockReturnValueOnce(second.promise);
      mocks.api.runExportChecks.mockResolvedValueOnce([]);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().exportMaster();
      });
      await act(async () => {
        emit({ job_id: "render-2", fraction: 0.5, kind: "master" });
      });
      expect(h.current().renderProgress).toEqual({ job_id: "render-2", fraction: 0.5, kind: "master" });
      await act(async () => {
        await h.current().cancelActiveRender();
      });
      expect(mocks.api.cancelRender).toHaveBeenCalledWith("render-2");
      await act(async () => {
        second.resolve({ ...makeRenderJob("C:/out/old-2.wav"), id: "render-2", job_id: "render-2", status: { status: "cancelled" } });
        await job;
      });
    } finally {
      await clean(h);
    }
  });

  it("once the file is written and only the report checks remain, Cancel is no longer offered", async () => {
    let emit: ((evt: ProgressEvent) => void) | undefined;
    mocks.onRenderProgress.mockImplementation((cb: (evt: ProgressEvent) => void) => {
      emit = cb;
      return Promise.resolve(() => {});
    });
    const h = await renderHookHarness();
    try {
      await open(h);
      const render = deferred<RenderJob>();
      const checks = deferred<unknown[]>();
      mocks.save.mockResolvedValueOnce("C:/out/old.wav");
      mocks.api.renderTrackMaster.mockReturnValueOnce(render.promise);
      mocks.api.runExportChecks.mockReturnValueOnce(checks.promise as never);
      let j1!: Promise<void>;
      await act(async () => {
        j1 = h.current().exportMaster();
      });
      await act(async () => {
        emit!({ job_id: "render-1", fraction: 1, kind: "master" });
      });
      // Still writing: Cancel can still stop the file.
      expect(h.current().renderProgress?.finishing).toBeFalsy();
      await act(async () => {
        render.resolve(makeRenderJob("C:/out/old.wav"));
      });
      // Written; only the report checks remain.
      expect(h.current().renderProgress?.finishing).toBe(true);
      expect(h.current().isExporting).toBe(true);
      await act(async () => {
        await h.current().cancelActiveRender();
      });
      expect(mocks.api.cancelRender).not.toHaveBeenCalled();
      expect(h.current().cancelRequestedJobId).toBeNull();
      await act(async () => {
        checks.resolve([]);
        await j1;
      });
      expect(h.current().renderProgress).toBeNull();
      expect(h.current().lastExportReceipt?.outputPath).toBe("C:/out/old.wav");
    } finally {
      await clean(h);
    }
  });
});

// Repair R9 (the sweep): every wait in the hook is followed by a guarded
// write. Each test below is one wait that, before the sweep, wrote into a
// project that replaced the one the action belonged to. The full list of
// waits and their guards is the table in docs/reviews/2026-12-01-beta-fixes.md.
describe("every wait is followed by a guarded write (repair R9 sweep)", () => {
  const a = makeTrack("old", "C:/a.wav");
  const b = makeTrack("new", "C:/b.wav");
  const region = { start_sec: 1, end_sec: 3 };

  async function open(h: Awaited<ReturnType<typeof renderHookHarness>>, track: ImportedTrack) {
    mocks.open.mockResolvedValueOnce(`${track.id}.ams.json`);
    mocks.api.loadProject.mockResolvedValueOnce(makeProjectState(track));
    await act(async () => {
      await h.current().openProjectFromDisk();
    });
  }

  async function clean(h: Awaited<ReturnType<typeof renderHookHarness>>) {
    await act(async () => {
      h.root.unmount();
    });
  }

  /** A native call that fails later, after the test has opened B. */
  function lateFailure() {
    let fail!: () => void;
    const promise = new Promise<never>((_, reject) => {
      fail = () => reject(new Error("late failure from A"));
    });
    promise.catch(() => {});
    return { promise, fail };
  }

  async function armLoop(h: Awaited<ReturnType<typeof renderHookHarness>>) {
    await act(async () => {
      await h.current().setRegion(region);
    });
    await act(async () => {
      await h.current().toggleLoop();
    });
    expect(h.current().transport.loop).toBe(true);
  }

  it("the demo track prepared for A is not imported into B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const demo = deferred<string>();
      mocks.api.prepareDemoTrack.mockReturnValueOnce(demo.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().importDemoTrack();
      });
      await open(h, b);
      mocks.api.importTracks.mockClear();
      await act(async () => {
        demo.resolve("C:/demo.wav");
        await job;
      });
      expect(mocks.api.importTracks).not.toHaveBeenCalled();
      expect(h.current().tracks.map((t) => t.id)).toEqual([b.id]);
      expect(h.current().projectFeedback).toEqual({
        tone: "info",
        message: "Import canceled: a different project was opened.",
      });
    } finally {
      await clean(h);
    }
  });

  it("a preview render of A that fails late sets no error in B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const render = lateFailure();
      mocks.api.renderTrackPreview.mockReturnValueOnce(render.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().updatePreview();
      });
      expect(mocks.api.renderTrackPreview).toHaveBeenCalled();
      await open(h, b);
      await act(async () => {
        render.fail();
        await job;
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("a Cancel for A's render that fails late sets no error in B", async () => {
    let emit!: (evt: { job_id: string; fraction: number; kind: "preview" | "master" | "album" }) => void;
    mocks.onRenderProgress.mockImplementation((cb: typeof emit) => {
      emit = cb;
      return Promise.resolve(() => {});
    });
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const render = deferred<RenderJob>();
      mocks.save.mockResolvedValueOnce("C:/out/old.wav");
      mocks.api.renderTrackMaster.mockReturnValueOnce(render.promise);
      mocks.api.runExportChecks.mockResolvedValue([]);
      let exporting!: Promise<void>;
      await act(async () => {
        exporting = h.current().exportMaster();
      });
      await act(async () => {
        emit({ job_id: "render-1", fraction: 0.4, kind: "master" });
      });
      const cancel = lateFailure();
      mocks.api.cancelRender.mockReturnValueOnce(cancel.promise);
      let cancelling!: Promise<void>;
      await act(async () => {
        cancelling = h.current().cancelActiveRender();
      });
      await open(h, b);
      await act(async () => {
        cancel.fail();
        await cancelling;
      });
      expect(h.current().error).toBeNull();
      await act(async () => {
        render.resolve(makeRenderJob("C:/out/old.wav"));
        await exporting;
      });
    } finally {
      await clean(h);
    }
  });

  it("a seek in A that fails late sets no error in B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      await act(async () => {
        await h.current().togglePlay();
      });
      await act(async () => {
        mocks.onPlaybackTick.mock.calls.at(-1)?.[0]?.({
          track_id: a.id, is_loaded: true, is_playing: true, position_sec: 1, peak_dbfs: -120,
          gr_low_db: -120, gr_mid_db: -120, gr_high_db: -120, lufs_momentary: -120,
          lufs_integrated: -120, spectrum_db: [],
        });
      });
      const seek = lateFailure();
      mocks.api.seekPlayback.mockReturnValueOnce(seek.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().seek(4);
      });
      expect(mocks.api.seekPlayback).toHaveBeenCalledWith(4);
      await open(h, b);
      await act(async () => {
        seek.fail();
        await job;
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("Return to start in A that fails late sets no error in B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      await armLoop(h);
      const disarm = lateFailure();
      mocks.api.setLoopRegion.mockReturnValueOnce(disarm.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().returnToStart();
      });
      await open(h, b);
      await act(async () => {
        disarm.fail();
        await job;
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("a Loop toggle in A that fails late does not flip B's loop or set an error", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      await armLoop(h);
      const disarm = lateFailure();
      mocks.api.setLoopRegion.mockReturnValueOnce(disarm.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().toggleLoop();
      });
      await open(h, b);
      expect(h.current().transport.loop).toBe(false);
      await act(async () => {
        disarm.fail();
        await job;
      });
      expect(h.current().transport.loop).toBe(false);
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("disarming A's loop, failing late, sets no error in B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      const disarm = lateFailure();
      mocks.api.setLoopRegion.mockReturnValueOnce(disarm.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().disarmLoop();
      });
      await open(h, b);
      await act(async () => {
        disarm.fail();
        await job;
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("moving A's loop region, failing late, sets no error in B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      await armLoop(h);
      const move = lateFailure();
      mocks.api.setLoopRegion.mockReturnValueOnce(move.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().setRegion({ start_sec: 2, end_sec: 5 });
      });
      await open(h, b);
      await act(async () => {
        move.fail();
        await job;
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("clearing A's loop region, failing late, sets no error in B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      await armLoop(h);
      const clear = lateFailure();
      mocks.api.setLoopRegion.mockReturnValueOnce(clear.promise);
      let job!: Promise<void>;
      await act(async () => {
        job = h.current().clearRegion();
      });
      await open(h, b);
      await act(async () => {
        clear.fail();
        await job;
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("a live-chain update for A that fails late sets no error in B", async () => {
    const h = await renderHookHarness();
    try {
      await open(h, a);
      await act(async () => {
        await h.current().setPlaybackKind("master");
      });
      await act(async () => {
        await h.current().togglePlay();
      });
      await waitFor(() => {
        expect(mocks.api.playMaster).toHaveBeenCalled();
      });
      const update = lateFailure();
      mocks.api.updateChain.mockClear();
      mocks.api.updateChain.mockReturnValueOnce(update.promise);
      await act(async () => {
        h.current().setIntensity(0.66);
      });
      await waitFor(() => {
        expect(mocks.api.updateChain).toHaveBeenCalled();
      });
      await open(h, b);
      await act(async () => {
        update.fail();
        await new Promise((resolve) => setTimeout(resolve, 0));
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });
});

// Ctrl+S (owner request, 2026-12-01: "ctrl s should definitely save and i
// dont think it does"). The app remembers the project file a project was
// opened from or last saved to, for this run only. Ctrl/Cmd+S saves over it
// with no dialog, or asks like the Save button when there is none;
// Ctrl/Cmd+Shift+S always asks. A save belongs to the project open at the key
// press.
describe("Ctrl+S saves the project (owner request 2026-12-01)", () => {
  const a = makeTrack("song-a", "C:/audio/a.wav");
  const b = makeTrack("song-b", "C:/audio/b.wav");

  function press(
    target: EventTarget = window,
    init: { shift?: boolean; meta?: boolean } = {},
  ): KeyboardEvent {
    const event = new KeyboardEvent("keydown", {
      key: init.shift ? "S" : "s",
      ctrlKey: !init.meta,
      metaKey: init.meta ?? false,
      shiftKey: init.shift ?? false,
      bubbles: true,
      cancelable: true,
    });
    target.dispatchEvent(event);
    return event;
  }

  async function pressSave(
    target: EventTarget = window,
    init: { shift?: boolean; meta?: boolean } = {},
  ): Promise<KeyboardEvent> {
    let event!: KeyboardEvent;
    await act(async () => {
      event = press(target, init);
    });
    return event;
  }

  async function settle() {
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 20));
    });
  }

  async function openFile(
    h: Awaited<ReturnType<typeof renderHookHarness>>,
    path: string,
    track: ImportedTrack,
  ) {
    mocks.open.mockResolvedValueOnce(path);
    mocks.api.loadProject.mockResolvedValueOnce(makeProjectState(track));
    await act(async () => {
      await h.current().openProjectFromDisk();
    });
  }

  async function clean(h: Awaited<ReturnType<typeof renderHookHarness>>) {
    await act(async () => {
      h.root.unmount();
    });
  }

  it("asks for a file the first time, then saves over it with no dialog, naming the file every time", async () => {
    mocks.save.mockResolvedValue("C:/projects/first.ams.json");
    const h = await renderHookHarness();
    try {
      const first = await pressSave();
      expect(first.defaultPrevented).toBe(true);
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      expect(mocks.save).toHaveBeenCalledTimes(1);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/first.ams.json",
        expect.objectContaining({ schema_version: 1 }),
      );
      await waitFor(() => {
        expect(h.current().projectFeedback).toEqual({
          tone: "ok",
          message: "Project saved to first.ams.json.",
        });
      });

      await act(async () => {
        h.current().clearProjectFeedback();
      });
      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      });
      expect(mocks.save).toHaveBeenCalledTimes(1);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/first.ams.json",
        expect.objectContaining({ schema_version: 1 }),
      );
      await waitFor(() => {
        expect(h.current().projectFeedback).toEqual({
          tone: "ok",
          message: "Project saved to first.ams.json.",
        });
      });
      expect(h.current().error).toBeNull();
    } finally {
      await clean(h);
    }
  });

  it("after Open Project, saves over the opened file with no dialog (Cmd+S too)", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/opened.ams.json", a);
      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      expect(mocks.save).not.toHaveBeenCalled();
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/opened.ams.json",
        expect.objectContaining({
          tracks: [expect.objectContaining({ id: a.id })],
        }),
      );
      await waitFor(() => {
        expect(h.current().projectFeedback).toEqual({
          tone: "ok",
          message: "Project saved to opened.ams.json.",
        });
      });

      await pressSave(window, { meta: true });
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      });
      expect(mocks.save).not.toHaveBeenCalled();
    } finally {
      await clean(h);
    }
  });

  it("a restored session did not come from a file: Ctrl+S asks", async () => {
    mocks.api.loadRecentSession.mockResolvedValue(
      restoredSession(makeProjectState(a)),
    );
    mocks.save.mockResolvedValue("C:/projects/named.ams.json");
    const h = await renderHookHarness();
    try {
      await waitFor(() => {
        expect(h.current().tracks.map((t) => t.id)).toEqual([a.id]);
      });
      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      expect(mocks.save).toHaveBeenCalledTimes(1);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/named.ams.json",
        expect.objectContaining({
          tracks: [expect.objectContaining({ id: a.id })],
        }),
      );
    } finally {
      await clean(h);
    }
  });

  it("Ctrl+Shift+S always asks and the chosen file becomes the current one; the Save button stays Save As", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", a);

      mocks.save.mockResolvedValueOnce("C:/projects/b.ams.json");
      const shifted = await pressSave(window, { shift: true });
      expect(shifted.defaultPrevented).toBe(true);
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      expect(mocks.save).toHaveBeenCalledTimes(1);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/b.ams.json",
        expect.anything(),
      );

      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      });
      expect(mocks.save).toHaveBeenCalledTimes(1);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/b.ams.json",
        expect.anything(),
      );

      mocks.save.mockResolvedValueOnce("C:/projects/c.ams.json");
      await pressSave(window, { shift: true });
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(3);
      });
      expect(mocks.save).toHaveBeenCalledTimes(2);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/c.ams.json",
        expect.anything(),
      );

      // The floppy button is Save As: it asks even with a current file, and
      // the file it saves to becomes the current one.
      mocks.save.mockResolvedValueOnce("C:/projects/d.ams.json");
      await act(async () => {
        await h.current().saveProjectAs();
      });
      expect(mocks.save).toHaveBeenCalledTimes(3);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/d.ams.json",
        expect.anything(),
      );
      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(5);
      });
      expect(mocks.save).toHaveBeenCalledTimes(3);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/d.ams.json",
        expect.anything(),
      );
    } finally {
      await clean(h);
    }
  });

  it("works with focus in a number or text box, and does nothing behind a modal dialog", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", a);

      const numberBox = document.createElement("input");
      numberBox.type = "number";
      document.body.appendChild(numberBox);
      numberBox.focus();
      const fromNumber = await pressSave(numberBox);
      expect(fromNumber.defaultPrevented).toBe(true);
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });

      const textBox = document.createElement("input");
      textBox.type = "text";
      document.body.appendChild(textBox);
      textBox.focus();
      await pressSave(textBox);
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      });
      expect(mocks.save).not.toHaveBeenCalled();

      const dialog = document.createElement("div");
      dialog.setAttribute("role", "dialog");
      dialog.setAttribute("aria-modal", "true");
      document.body.appendChild(dialog);
      const behindModal = await pressSave();
      const shiftedBehindModal = await pressSave(window, { shift: true });
      await settle();
      expect(behindModal.defaultPrevented).toBe(true);
      expect(shiftedBehindModal.defaultPrevented).toBe(true);
      expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      expect(mocks.save).not.toHaveBeenCalled();
    } finally {
      await clean(h);
    }
  });

  it("opening B while A's save is in flight: B keeps B's file and nothing from A's save shows in B", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", a);
      const write = deferred<null>();
      mocks.api.saveProject.mockReturnValueOnce(write.promise);
      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/a.ams.json",
        expect.objectContaining({
          tracks: [expect.objectContaining({ id: a.id })],
        }),
      );

      await openFile(h, "C:/projects/b.ams.json", b);
      expect(h.current().projectFeedback).toEqual({
        tone: "ok",
        message: "Project opened from b.ams.json.",
      });
      await act(async () => {
        write.resolve(null);
        await new Promise((resolve) => setTimeout(resolve, 0));
      });
      expect(h.current().projectFeedback).toEqual({
        tone: "ok",
        message: "Project opened from b.ams.json.",
      });
      expect(h.current().error).toBeNull();

      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      });
      expect(mocks.save).not.toHaveBeenCalled();
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/b.ams.json",
        expect.objectContaining({
          tracks: [expect.objectContaining({ id: b.id })],
        }),
      );
    } finally {
      await clean(h);
    }
  });

  it("a save of A that fails after B opened sets no error in B", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", a);
      let fail!: () => void;
      const failing = new Promise<never>((_, reject) => {
        fail = () => reject(new Error("disk full (A)"));
      });
      failing.catch(() => {});
      mocks.api.saveProject.mockReturnValueOnce(failing);
      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      await openFile(h, "C:/projects/b.ams.json", b);
      await act(async () => {
        fail();
        await new Promise((resolve) => setTimeout(resolve, 0));
      });
      expect(h.current().error).toBeNull();
      expect(h.current().projectFeedback).toEqual({
        tone: "ok",
        message: "Project opened from b.ams.json.",
      });
    } finally {
      await clean(h);
    }
  });

  it("two quick presses make one write, and open one dialog", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", a);
      const write = deferred<null>();
      mocks.api.saveProject.mockReturnValueOnce(write.promise);
      await act(async () => {
        press();
        press();
      });
      await settle();
      expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      await act(async () => {
        write.resolve(null);
        await new Promise((resolve) => setTimeout(resolve, 0));
      });
      await settle();
      expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);

      // The same with the dialog open: a second Ctrl+Shift+S asks nothing.
      const chosen = deferred<string | null>();
      mocks.save.mockReturnValueOnce(chosen.promise);
      await act(async () => {
        press(window, { shift: true });
        press(window, { shift: true });
      });
      await settle();
      expect(mocks.save).toHaveBeenCalledTimes(1);
      await act(async () => {
        chosen.resolve("C:/projects/b.ams.json");
        await new Promise((resolve) => setTimeout(resolve, 0));
      });
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      });
      await settle();
      expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      expect(mocks.save).toHaveBeenCalledTimes(1);
    } finally {
      await clean(h);
    }
  });

  it("a failed save reports through the error path and keeps the current file", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", a);
      mocks.save.mockResolvedValueOnce("C:/projects/b.ams.json");
      mocks.api.saveProject.mockRejectedValueOnce(new Error("disk full"));
      await pressSave(window, { shift: true });
      await waitFor(() => {
        expect(h.current().error).toContain("disk full");
      });
      expect(h.current().projectFeedback).toBeNull();

      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(2);
      });
      expect(mocks.save).toHaveBeenCalledTimes(1);
      expect(mocks.api.saveProject).toHaveBeenLastCalledWith(
        "C:/projects/a.ams.json",
        expect.anything(),
      );
    } finally {
      await clean(h);
    }
  });
});

// Ctrl+S with a number still being typed: a number box keeps what is typed as
// a draft until Enter or leaving the box. Ctrl+S commits the focused box
// first, so the value on screen is the value saved.
describe("Ctrl+S commits the number being typed before saving", () => {
  const a = makeTrack("song-a", "C:/audio/a.wav");

  function FieldHarness({
    onRender,
  }: {
    onRender: (value: ReturnType<typeof useTrackMaster>) => void;
  }) {
    const tm = useTrackMaster();
    onRender(tm);
    return (
      <NumberField
        label="Output gain"
        value={tm.selectedSettings.output_gain_db}
        min={-12}
        max={12}
        step={0.1}
        format={(v) => v.toFixed(1)}
        onChange={(v) => {
          if (v !== null) tm.setOutputGain(v);
        }}
      />
    );
  }

  it("saves the typed value, not the one before it", async () => {
    const container = document.createElement("div");
    document.body.appendChild(container);
    let current: ReturnType<typeof useTrackMaster> | null = null;
    const root = createRoot(container);
    await act(async () => {
      root.render(<FieldHarness onRender={(value) => { current = value; }} />);
    });
    const h = {
      current: () => {
        if (current === null) throw new Error("hook has not rendered");
        return current;
      },
      root,
      container,
    };
    try {
      mocks.open.mockResolvedValueOnce("C:/projects/a.ams.json");
      mocks.api.loadProject.mockResolvedValueOnce(makeProjectState(a));
      await act(async () => {
        await h.current().openProjectFromDisk();
      });
      expect(h.current().selectedTrackId).toBe(a.id);
      expect(h.current().selectedSettings.output_gain_db).toBe(0);

      const input = container.querySelector<HTMLInputElement>('input[type="number"]')!;
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
      await act(async () => {
        input.focus();
      });
      await act(async () => {
        setter.call(input, "-3.5");
        input.dispatchEvent(new Event("input", { bubbles: true }));
      });
      // Still a draft: nothing committed yet.
      expect(h.current().selectedSettings.output_gain_db).toBe(0);

      await act(async () => {
        input.dispatchEvent(
          new KeyboardEvent("keydown", {
            key: "s",
            ctrlKey: true,
            bubbles: true,
            cancelable: true,
          }),
        );
      });
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      const saved = mocks.api.saveProject.mock.calls[0][1] as ProjectState;
      expect(saved.track_settings[a.id].output_gain_db).toBe(-3.5);
      expect(h.current().selectedSettings.output_gain_db).toBe(-3.5);
      expect(mocks.save).not.toHaveBeenCalled();
      // Focus is back in the box: typing on goes to the box, not to the
      // transport keys (A, L, Space).
      expect(document.activeElement).toBe(input);
    } finally {
      await act(async () => {
        root.unmount();
      });
    }
  });
});

// Project basics (owner-approved 2026-12-01, after Ctrl+S). B1: the app knows
// whether the project has unsaved changes: what a save would write differs
// from what was last saved or opened (the track selection and per-track view
// are not changes). A project with tracks and no file is unsaved; the empty
// app never is. B4: New project replaces the project with the empty state
// through the same clean replacement Open uses and clears the current file.
describe("project basics: unsaved changes and New project", () => {
  const a = makeTrack("song-a", "C:/audio/a.wav");
  const b = makeTrack("song-b", "C:/audio/b.wav");

  function twoTrackProject(): ProjectState {
    return {
      ...makeProjectState(a),
      tracks: [a, b],
      track_order: [a.id, b.id],
      track_settings: { [a.id]: DEFAULT_SETTINGS, [b.id]: DEFAULT_SETTINGS },
    };
  }

  async function openFile(
    h: Awaited<ReturnType<typeof renderHookHarness>>,
    path: string,
    state: ProjectState,
  ) {
    mocks.open.mockResolvedValueOnce(path);
    mocks.api.loadProject.mockResolvedValueOnce(state);
    await act(async () => {
      await h.current().openProjectFromDisk();
    });
  }

  async function pressSave(shift = false) {
    await act(async () => {
      window.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: shift ? "S" : "s",
          ctrlKey: true,
          shiftKey: shift,
          bubbles: true,
          cancelable: true,
        }),
      );
    });
  }

  async function clean(h: Awaited<ReturnType<typeof renderHookHarness>>) {
    await act(async () => {
      h.root.unmount();
    });
  }

  it("the empty app is not unsaved; once it has tracks and no file, it is", async () => {
    mocks.api.importTracks.mockResolvedValueOnce([a]);
    const h = await renderHookHarness();
    try {
      expect(h.current().isUnsaved).toBe(false);
      expect(h.current().projectFile).toBeNull();
      await act(async () => {
        await h.current().importFiles([a.path]);
      });
      await waitFor(() => {
        expect(h.current().tracks.map((t) => t.id)).toEqual([a.id]);
      });
      expect(h.current().projectFile).toBeNull();
      expect(h.current().isUnsaved).toBe(true);
    } finally {
      await clean(h);
    }
  });

  it("a restored session has tracks and no file, so it is unsaved", async () => {
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeProjectState(a)));
    const h = await renderHookHarness();
    try {
      await waitFor(() => {
        expect(h.current().tracks.map((t) => t.id)).toEqual([a.id]);
      });
      expect(h.current().projectFile).toBeNull();
      expect(h.current().isUnsaved).toBe(true);
    } finally {
      await clean(h);
    }
  });

  it("open is saved; an edit is unsaved; Undo back is saved; Redo is unsaved; Ctrl+S is saved", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", twoTrackProject());
      expect(h.current().projectFile).toBe("C:/projects/a.ams.json");
      expect(h.current().isUnsaved).toBe(false);

      await act(async () => {
        h.current().setIntensity(0.66);
      });
      expect(h.current().isUnsaved).toBe(true);
      await act(async () => {
        h.current().undo();
      });
      expect(h.current().isUnsaved).toBe(false);
      await act(async () => {
        h.current().redo();
      });
      expect(h.current().isUnsaved).toBe(true);

      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      await waitFor(() => {
        expect(h.current().isUnsaved).toBe(false);
      });
    } finally {
      await clean(h);
    }
  });

  it("selecting another track is not a change", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", twoTrackProject());
      await act(async () => {
        h.current().selectTrack(b.id);
      });
      expect(h.current().selectedTrackId).toBe(b.id);
      expect(h.current().isUnsaved).toBe(false);
    } finally {
      await clean(h);
    }
  });

  it("Save As of a project with no file makes it saved, under that file", async () => {
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeProjectState(a)));
    mocks.save.mockResolvedValue("C:/projects/named.ams.json");
    const h = await renderHookHarness();
    try {
      await waitFor(() => {
        expect(h.current().isUnsaved).toBe(true);
      });
      await act(async () => {
        await h.current().saveProjectAs();
      });
      expect(h.current().projectFile).toBe("C:/projects/named.ams.json");
      expect(h.current().isUnsaved).toBe(false);
    } finally {
      await clean(h);
    }
  });

  it("A's save finishing after B opened does not mark B saved", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", makeProjectState(a));
      await act(async () => {
        h.current().setIntensity(0.66);
      });
      const write = deferred<null>();
      mocks.api.saveProject.mockReturnValueOnce(write.promise);
      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      await openFile(h, "C:/projects/b.ams.json", makeProjectState(b));
      await act(async () => {
        h.current().setIntensity(0.4);
      });
      expect(h.current().isUnsaved).toBe(true);
      await act(async () => {
        write.resolve(null);
        await new Promise((resolve) => setTimeout(resolve, 0));
      });
      expect(h.current().projectFile).toBe("C:/projects/b.ams.json");
      expect(h.current().isUnsaved).toBe(true);
    } finally {
      await clean(h);
    }
  });

  it("New project: the empty state, no current file, Undo emptied, playback stopped, Ctrl+S asks", async () => {
    const h = await renderHookHarness();
    try {
      await openFile(h, "C:/projects/a.ams.json", makeProjectState(a));
      await act(async () => {
        h.current().setIntensity(0.66);
      });
      expect(h.current().canUndo).toBe(true);
      mocks.api.stopPlayback.mockClear();

      await act(async () => {
        h.current().newProject();
      });
      await waitFor(() => {
        expect(h.current().tracks).toEqual([]);
      });
      expect(h.current().projectFile).toBeNull();
      expect(h.current().isUnsaved).toBe(false);
      expect(h.current().canUndo).toBe(false);
      expect(h.current().selectedTrackId).toBeNull();
      expect(h.current().mode).toBe("track");
      expect(h.current().projectFeedback).toBeNull();
      expect(mocks.api.stopPlayback).toHaveBeenCalled();

      mocks.save.mockResolvedValueOnce("C:/projects/fresh.ams.json");
      await pressSave();
      await waitFor(() => {
        expect(mocks.api.saveProject).toHaveBeenCalledTimes(1);
      });
      expect(mocks.save).toHaveBeenCalledTimes(1);
    } finally {
      await clean(h);
    }
  });

  it("New project wins over an Open that is still reading (the latest action wins)", async () => {
    const h = await renderHookHarness();
    try {
      const read = deferred<ProjectState>();
      mocks.open.mockResolvedValueOnce("C:/projects/a.ams.json");
      mocks.api.loadProject.mockReturnValueOnce(read.promise);
      let opening!: Promise<void>;
      await act(async () => {
        opening = h.current().openProjectFromDisk();
      });
      await waitFor(() => {
        expect(mocks.api.loadProject).toHaveBeenCalledTimes(1);
      });
      await act(async () => {
        h.current().newProject();
      });
      await act(async () => {
        read.resolve(makeProjectState(a));
        await opening;
      });
      expect(h.current().tracks).toEqual([]);
      expect(h.current().projectFile).toBeNull();
      expect(h.current().projectFeedback).toBeNull();
    } finally {
      await clean(h);
    }
  });
});

// A fixed mix bounced over the same file while the project is open
// (owner-approved fix, 2026-12-08). The engine records which version of the
// file each analysis measured and answers `changedSources`; the hook asks
// when the window becomes active again and before it plays or exports, and
// analyses a changed song again without the user doing anything.
describe("a new bounce over the same file is noticed (2026-12-08)", () => {
  type Tick = {
    track_id: string | null;
    position_sec: number;
    is_playing: boolean;
    is_loaded: boolean;
    peak_dbfs: number;
    gr_low_db: number;
    gr_mid_db: number;
    gr_high_db: number;
    lufs_momentary: number;
    lufs_integrated: number;
    spectrum_db: number[];
  };

  function tickFor(trackId: string, positionSec: number, isPlaying: boolean): Tick {
    return {
      track_id: trackId,
      position_sec: positionSec,
      is_playing: isPlaying,
      is_loaded: true,
      peak_dbfs: -120,
      gr_low_db: -120,
      gr_mid_db: -120,
      gr_high_db: -120,
      lufs_momentary: -120,
      lufs_integrated: -120,
      spectrum_db: [],
    };
  }

  /** The old mix analyses at -14 LUFS; the bounce over it at -9. */
  function bounced(trackId: string): AnalysisResult {
    return { ...makeAnalysis(trackId), lufs_integrated: -9 };
  }

  async function importOne(id: string) {
    let tick: ((tick: Tick) => void) | undefined;
    mocks.onPlaybackTick.mockImplementation((handler) => {
      tick = handler;
      return Promise.resolve(() => {});
    });
    const track = { ...makeTrack(id, `C:/audio/${id}.wav`), duration_seconds: 120 };
    mocks.api.importTracks.mockResolvedValue([track]);
    mocks.api.changedSources.mockResolvedValue([]);
    const harness = await renderHookHarness();
    await act(async () => {
      await harness.current().importFiles([track.path]);
    });
    await waitFor(() => {
      expect(harness.current().selectedTrackId).toBe(track.id);
      expect(harness.current().isAnalyzing).toBe(false);
      expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-14);
    });
    mocks.api.analyzeTracks.mockClear();
    return { harness, track, tick: (value: Tick) => act(async () => tick?.(value)) };
  }

  /** From now on the file on disk is the new bounce. */
  function bounceOver(track: ImportedTrack) {
    mocks.api.changedSources.mockResolvedValueOnce([track.id]);
    mocks.api.analyzeTracks.mockResolvedValueOnce([bounced(track.id)]);
  }

  async function windowBecomesActive() {
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });
  }

  it("analyses the song again when the window becomes active, with nothing clicked", async () => {
    const { harness, track } = await importOne("rebounce-focus");
    bounceOver(track);
    await windowBecomesActive();

    await waitFor(() => {
      expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-9);
    });
    expect(mocks.api.changedSources).toHaveBeenCalledWith([{ id: track.id, path: track.path }]);
    expect(mocks.api.analyzeTracks).toHaveBeenCalledTimes(1);
    expect(mocks.api.analyzeTracks.mock.calls[0][0]).toEqual([{ id: track.id, path: track.path }]);
    expect(harness.current().error).toBeNull();

    // Active again with nothing changed: asked, and nothing is analysed.
    await windowBecomesActive();
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    expect(mocks.api.analyzeTracks).toHaveBeenCalledTimes(1);
    await act(async () => harness.root.unmount());
  });

  it("analyses nothing when the window becomes active and no file changed", async () => {
    const { harness } = await importOne("rebounce-unchanged");
    await windowBecomesActive();
    await waitFor(() => expect(mocks.api.changedSources).toHaveBeenCalled());
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    expect(mocks.api.analyzeTracks).not.toHaveBeenCalled();
    expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-14);
    await act(async () => harness.root.unmount());
  });

  it("loads the new file on Play and does not resume the old mix", async () => {
    const { harness, track, tick } = await importOne("rebounce-play");
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => expect(mocks.api.playTrack).toHaveBeenCalledWith(track.id, track.path, 0));
    await tick(tickFor(track.id, 42, false));

    // Bounced over while paused, and the window never lost focus: the Play
    // click itself asks.
    bounceOver(track);
    mocks.api.playTrack.mockClear();
    await act(async () => {
      await harness.current().togglePlay();
    });

    expect(mocks.api.resumePlayback).not.toHaveBeenCalled();
    expect(mocks.api.analyzeTracks).toHaveBeenCalledTimes(1);
    expect(mocks.api.playTrack).toHaveBeenCalledTimes(1);
    expect(mocks.api.playTrack).toHaveBeenCalledWith(track.id, track.path, 42);
    expect(mocks.api.analyzeTracks.mock.invocationCallOrder[0]).toBeLessThan(
      mocks.api.playTrack.mock.invocationCallOrder[0],
    );
    expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-9);
    await act(async () => harness.root.unmount());
  });

  it("still resumes when the file is the one that is loaded", async () => {
    const { harness, track, tick } = await importOne("rebounce-resume");
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => expect(mocks.api.playTrack).toHaveBeenCalled());
    await tick(tickFor(track.id, 42, false));
    mocks.api.playTrack.mockClear();
    await act(async () => {
      await harness.current().togglePlay();
    });
    expect(mocks.api.resumePlayback).toHaveBeenCalledTimes(1);
    expect(mocks.api.playTrack).not.toHaveBeenCalled();
    expect(mocks.api.analyzeTracks).not.toHaveBeenCalled();
    await act(async () => harness.root.unmount());
  });

  it("a paused song found changed on focus is loaded again by the next Play", async () => {
    const { harness, track, tick } = await importOne("rebounce-focus-paused");
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => expect(mocks.api.playTrack).toHaveBeenCalled());
    await tick(tickFor(track.id, 42, false));

    bounceOver(track);
    await windowBecomesActive();
    await waitFor(() => {
      expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-9);
    });
    // Paused stays paused: the focus check starts nothing.
    mocks.api.playTrack.mockClear();
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    expect(mocks.api.playTrack).not.toHaveBeenCalled();

    await act(async () => {
      await harness.current().togglePlay();
    });
    expect(mocks.api.resumePlayback).not.toHaveBeenCalled();
    expect(mocks.api.playTrack).toHaveBeenCalledWith(track.id, track.path, 42);
    await act(async () => harness.root.unmount());
  });

  it("a song playing its old file switches to the new one at the same spot", async () => {
    const { harness, track, tick } = await importOne("rebounce-focus-playing");
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => expect(mocks.api.playTrack).toHaveBeenCalled());
    await tick(tickFor(track.id, 42, true));
    expect(harness.current().transport.isPlaying).toBe(true);

    bounceOver(track);
    mocks.api.playTrack.mockClear();
    await windowBecomesActive();

    await waitFor(() => expect(mocks.api.playTrack).toHaveBeenCalledTimes(1));
    const [id, path, position] = mocks.api.playTrack.mock.calls[0];
    expect([id, path]).toEqual([track.id, track.path]);
    expect(position).toBeGreaterThanOrEqual(42);
    expect(position).toBeLessThan(45);
    expect(mocks.api.analyzeTracks.mock.invocationCallOrder[0]).toBeLessThan(
      mocks.api.playTrack.mock.invocationCallOrder[0],
    );
    await act(async () => harness.root.unmount());
  });

  it("Mastered playback of a bounced-over song starts from its fresh analysis", async () => {
    const { harness, track, tick } = await importOne("rebounce-master");
    await act(async () => {
      harness.current().setVolumeMatch(true);
    });
    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => expect(mocks.api.playMaster).toHaveBeenCalledTimes(1));
    expect(mocks.api.playMaster.mock.calls[0][2].source_lufs_integrated).toBe(-14);
    await tick(tickFor(track.id, 42, false));

    bounceOver(track);
    await act(async () => {
      await harness.current().togglePlay();
    });
    expect(mocks.api.resumePlayback).not.toHaveBeenCalled();
    expect(mocks.api.playMaster).toHaveBeenCalledTimes(2);
    const [id, path, settings, position] = mocks.api.playMaster.mock.calls[1];
    expect([id, path, position]).toEqual([track.id, track.path, 42]);
    // Volume Match's "match the source" level is the new mix's, in the very
    // call that loads it.
    expect(settings.source_lufs_integrated).toBe(-9);
    await act(async () => harness.root.unmount());
  });

  it("an export analyses the new file first and reports against it", async () => {
    const { harness, track } = await importOne("rebounce-export");
    mocks.save.mockResolvedValue("C:/out/master.wav");
    mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob("C:/out/master.wav"));
    mocks.api.runExportChecks.mockResolvedValue([]);

    bounceOver(track);
    await act(async () => {
      await harness.current().exportMaster();
    });

    expect(mocks.api.analyzeTracks).toHaveBeenCalledTimes(1);
    expect(mocks.api.renderTrackMaster).toHaveBeenCalledTimes(1);
    expect(mocks.api.analyzeTracks.mock.invocationCallOrder[0]).toBeLessThan(
      mocks.api.renderTrackMaster.mock.invocationCallOrder[0],
    );
    // The check comes after the save dialog, which can stay open a long time.
    expect(mocks.save.mock.invocationCallOrder[0]).toBeLessThan(
      mocks.api.changedSources.mock.invocationCallOrder.at(-1)!,
    );
    expect(mocks.api.runExportChecks.mock.calls[0][1].lufs_integrated).toBe(-9);
    expect(harness.current().lastExportReceipt?.analysis.lufs_integrated).toBe(-9);
    expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-9);
    await act(async () => harness.root.unmount());
  });

  it("a file that cannot be analysed (a bounce still being written) is not exported or played as Mastered", async () => {
    const { harness, track } = await importOne("rebounce-unreadable");
    mocks.save.mockResolvedValue("C:/out/master.wav");
    mocks.api.changedSources.mockResolvedValue([track.id]);
    mocks.api.analyzeTracks.mockRejectedValue("analyze failed for all tracks: decode error");
    mocks.api.prepareWaveform.mockClear();

    await act(async () => {
      await harness.current().exportMaster();
    });
    expect(mocks.api.renderTrackMaster).not.toHaveBeenCalled();
    // Nothing is drawn from a file that could not be read.
    expect(mocks.api.prepareWaveform).not.toHaveBeenCalled();
    expect(harness.current().error).toContain("decode error");
    expect(harness.current().isExporting).toBe(false);

    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    expect(mocks.api.playMaster).not.toHaveBeenCalled();
    await act(async () => harness.root.unmount());
  });

  it("an album is planned from the fresh analysis of a bounced-over song", async () => {
    const { harness, track } = await importOne("rebounce-album");
    mocks.open.mockResolvedValue("C:/out/album");
    mocks.api.planAlbum.mockResolvedValue(makeAlbumPlan([track.id]));
    mocks.api.renderAlbumPlan.mockResolvedValue({
      job_id: "album-1",
      status: { status: "done" },
      tracks: [],
    });
    await act(async () => {
      harness.current().setMode("album");
    });

    bounceOver(track);
    await act(async () => {
      await harness.current().exportAlbumPlan();
    });

    expect(mocks.api.planAlbum).toHaveBeenCalledTimes(1);
    expect(mocks.api.planAlbum.mock.calls[0][1].map((a: AnalysisResult) => a.lufs_integrated)).toEqual([-9]);
    expect(mocks.api.analyzeTracks.mock.invocationCallOrder[0]).toBeLessThan(
      mocks.api.planAlbum.mock.invocationCallOrder[0],
    );
    await act(async () => harness.root.unmount());
  });

  it("a check answered after another project was opened changes nothing there", async () => {
    const { harness, track } = await importOne("rebounce-shared");
    const answer = deferred<TrackId[]>();
    mocks.api.changedSources.mockReturnValueOnce(answer.promise);
    await windowBecomesActive();
    await waitFor(() => expect(mocks.api.changedSources).toHaveBeenCalled());

    // A copy of the project (the same song ID) is opened meanwhile.
    mocks.open.mockResolvedValueOnce("C:/projects/copy.ams.json");
    mocks.api.loadProject.mockResolvedValueOnce(makeProjectState(track));
    await act(async () => {
      await harness.current().openProjectFromDisk();
    });
    await waitFor(() => {
      expect(harness.current().projectFile).toBe("C:/projects/copy.ams.json");
      expect(harness.current().isAnalyzing).toBe(false);
    });
    mocks.api.analyzeTracks.mockClear();

    await act(async () => {
      answer.resolve([track.id]);
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    expect(mocks.api.analyzeTracks).not.toHaveBeenCalled();
    expect(harness.current().isUnsaved).toBe(false);
    await act(async () => harness.root.unmount());
  });

  // Codex review 2026-12-11, findings 2, 3 and 5. One check runs at a time,
  // so a caller that was already waiting when another caller's check found
  // the change gets an empty answer from its own, and what it captured
  // before waiting is from before the change.

  it("a Play pressed while the window-focus check is analysing loads the new file, not the paused old mix", async () => {
    const { harness, track, tick } = await importOne("rebounce-queued-play");
    await act(async () => {
      await harness.current().togglePlay();
    });
    await tick(tickFor(track.id, 42, false));
    mocks.api.playTrack.mockClear();

    // The focus check has found the change and its analysis is running...
    const analysis = deferred<AnalysisResult[]>();
    mocks.api.changedSources.mockResolvedValueOnce([track.id]);
    mocks.api.analyzeTracks.mockReturnValueOnce(analysis.promise);
    await windowBecomesActive();
    await waitFor(() => expect(mocks.api.analyzeTracks).toHaveBeenCalledTimes(1));

    // ...when Play is pressed. Its own check waits behind that one and then
    // finds nothing left to do.
    await act(async () => {
      const play = harness.current().togglePlay();
      analysis.resolve([bounced(track.id)]);
      await play;
    });

    expect(mocks.api.resumePlayback).not.toHaveBeenCalled();
    expect(mocks.api.playTrack).toHaveBeenCalledWith(track.id, track.path, 42);
    expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-9);
    await act(async () => harness.root.unmount());
  });

  it("a Mastered Play that waited behind a failed analysis does not resume the old mix", async () => {
    const { harness, track, tick } = await importOne("rebounce-queued-failed");
    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => expect(mocks.api.playMaster).toHaveBeenCalledTimes(1));
    await tick(tickFor(track.id, 42, false));
    mocks.api.playMaster.mockClear();

    const analysis = deferred<AnalysisResult[]>();
    mocks.api.changedSources.mockResolvedValueOnce([track.id]);
    mocks.api.analyzeTracks.mockReturnValueOnce(analysis.promise);
    await windowBecomesActive();
    await waitFor(() => expect(mocks.api.analyzeTracks).toHaveBeenCalledTimes(1));
    await act(async () => {
      const play = harness.current().togglePlay();
      analysis.reject("analyze failed for all tracks: decode error");
      await play;
    });

    expect(mocks.api.resumePlayback).not.toHaveBeenCalled();
    expect(mocks.api.playMaster).not.toHaveBeenCalled();
    expect(harness.current().error).toContain("decode error");
    await act(async () => harness.root.unmount());
  });

  it("an export whose save dialog was open when the change was found reports against the new file", async () => {
    const { harness, track } = await importOne("rebounce-export-dialog");
    const save = deferred<string>();
    mocks.save.mockReturnValueOnce(save.promise);
    mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob("C:/out/master.wav"));
    mocks.api.runExportChecks.mockResolvedValue([]);

    let exporting: Promise<unknown> | undefined;
    await act(async () => {
      exporting = harness.current().exportMaster();
    });
    await waitFor(() => expect(mocks.save).toHaveBeenCalled());

    // The dialog is open; the window-focus check finds the bounce (another
    // length) and analyses it. The export's own check then finds nothing
    // left to do.
    bounceOver(track);
    mocks.api.importTracks.mockResolvedValueOnce([{ ...track, duration_seconds: 95 }]);
    await windowBecomesActive();
    await waitFor(() => {
      expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-9);
    });
    await act(async () => {
      save.resolve("C:/out/master.wav");
      await exporting;
    });

    expect(mocks.api.renderTrackMaster).toHaveBeenCalledTimes(1);
    expect(mocks.api.runExportChecks.mock.calls[0][1].lufs_integrated).toBe(-9);
    expect(harness.current().lastExportReceipt?.analysis.lufs_integrated).toBe(-9);
    // Found in the installed app, 2026-12-11: the receipt showed 3:29 for a
    // 4:04 file, the length the song had when Export was clicked.
    expect(harness.current().lastExportReceipt?.track.duration_seconds).toBe(95);
    await act(async () => harness.root.unmount());
  });

  // Found in the installed app, 2026-12-11. The engine keeps the old mix
  // loaded until the next Play, and its live line (level in and drive of
  // the loaded audio) was shown beside the new file's waveform and loudness:
  // "Level in +2.2 dB · limiter drive -6.5 dB" for a song whose export said
  // 0.0 and -6.7.
  it("after a bounce is found, the Auto gain staging line is the new file's until Play loads it", async () => {
    let status: ((status: AutoGainStagingStatus) => void) | undefined;
    mocks.api.onAutoGainStagingStatus.mockImplementation(
      (handler: (status: AutoGainStagingStatus) => void) => {
        status = handler;
        return Promise.resolve(() => {});
      },
    );
    const line = (level_in_db: number, limiter_drive_db: number): AutoGainStagingReadout => ({
      state: "settled",
      level_in_db,
      limiter_drive_db,
      limiter_load_db: 0,
      stopped_at_clean_limit: false,
      stopped_by_peak_check: false,
      delivered_lufs: -14,
      target_lufs: -14,
    });
    const { harness, track, tick } = await importOne("rebounce-ags-line");
    await waitFor(() => expect(status).toBeDefined());
    mocks.api.autoGainStagingReadout.mockResolvedValue(line(0, -6.7));
    await act(async () => harness.current().toggleAutoGainStaging());
    await act(async () => {
      await harness.current().setPlaybackKind("master");
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => expect(mocks.api.playMaster).toHaveBeenCalledTimes(1));
    await tick(tickFor(track.id, 30, false));
    await act(async () => {
      status?.({ track_id: track.id, readout: line(0, -6.7) });
    });
    expect(harness.current().autoGainStaging.line).toBe(
      "Level in 0.0 dB · limiter drive −6.7 dB · no limiting needed.",
    );

    // The bounce is found. The engine still holds the old mix and says so
    // again; the line for the file on disk answers with the new numbers.
    mocks.api.autoGainStagingReadout.mockResolvedValue(line(2.2, -6.5));
    bounceOver(track);
    await windowBecomesActive();
    await waitFor(() => {
      expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-9);
    });
    await act(async () => {
      status?.({ track_id: track.id, readout: line(0, -6.7) });
    });
    await waitFor(() =>
      expect(harness.current().autoGainStaging.line).toBe(
        "Level in +2.2 dB · limiter drive −6.5 dB · no limiting needed.",
      ),
    );

    // Play loads the new file; from then on its live line wins again.
    await act(async () => {
      await harness.current().togglePlay();
    });
    await waitFor(() => expect(mocks.api.playMaster).toHaveBeenCalledTimes(2));
    await act(async () => {
      status?.({ track_id: track.id, readout: line(2.2, -6.4) });
    });
    expect(harness.current().autoGainStaging.line).toBe(
      "Level in +2.2 dB · limiter drive −6.4 dB · no limiting needed.",
    );
    await act(async () => harness.root.unmount());
  });

  it("an album whose folder dialog was open when the change was found is planned from the new file", async () => {
    const { harness, track } = await importOne("rebounce-album-dialog");
    const folder = deferred<string>();
    mocks.open.mockReturnValueOnce(folder.promise);
    mocks.api.planAlbum.mockResolvedValue(makeAlbumPlan([track.id]));
    mocks.api.renderAlbumPlan.mockResolvedValue({
      job_id: "album-1",
      status: { status: "done" },
      tracks: [],
    });
    await act(async () => {
      harness.current().setMode("album");
    });

    let exporting: Promise<unknown> | undefined;
    await act(async () => {
      exporting = harness.current().exportAlbumPlan();
    });
    await waitFor(() => expect(mocks.open).toHaveBeenCalled());

    bounceOver(track);
    mocks.api.importTracks.mockResolvedValueOnce([{ ...track, duration_seconds: 95 }]);
    await windowBecomesActive();
    await waitFor(() => {
      expect(harness.current().selectedAnalysis?.lufs_integrated).toBe(-9);
    });
    await act(async () => {
      folder.resolve("C:/out/album");
      await exporting;
    });

    expect(mocks.api.planAlbum).toHaveBeenCalledTimes(1);
    expect(
      mocks.api.planAlbum.mock.calls[0][1].map((a: AnalysisResult) => a.lufs_integrated),
    ).toEqual([-9]);
    expect(mocks.api.planAlbum.mock.calls[0][2]).toEqual([95]);
    await act(async () => harness.root.unmount());
  });

  it("a shorter bounce takes its own length and format, and Play at its end starts it again", async () => {
    const { harness, track, tick } = await importOne("rebounce-shorter");
    bounceOver(track);
    mocks.api.importTracks.mockResolvedValueOnce([
      { ...track, id: "probe-only", duration_seconds: 30, sample_rate: 96000, channels: 1 },
    ]);
    await windowBecomesActive();
    await waitFor(() => {
      expect(harness.current().selectedTrack?.duration_seconds).toBe(30);
    });
    // The song keeps its identity; only what the file is has changed.
    expect(harness.current().selectedTrack?.id).toBe(track.id);
    expect(harness.current().selectedTrack?.sample_rate).toBe(96000);
    expect(harness.current().selectedTrack?.channels).toBe(1);

    await act(async () => {
      await harness.current().togglePlay();
    });
    await tick(tickFor(track.id, 30, false));
    mocks.api.playTrack.mockClear();
    await act(async () => {
      await harness.current().togglePlay();
    });
    expect(mocks.api.resumePlayback).not.toHaveBeenCalled();
    expect(mocks.api.playTrack).toHaveBeenCalledWith(track.id, track.path, 0);
    await act(async () => harness.root.unmount());
  });

  it("a song paused past the end of its shorter bounce plays the new file from the start", async () => {
    const { harness, track, tick } = await importOne("rebounce-past-end");
    await act(async () => {
      await harness.current().togglePlay();
    });
    await tick(tickFor(track.id, 42, false));
    mocks.api.playTrack.mockClear();

    bounceOver(track);
    mocks.api.importTracks.mockResolvedValueOnce([{ ...track, duration_seconds: 30 }]);
    await windowBecomesActive();
    await waitFor(() => {
      expect(harness.current().selectedTrack?.duration_seconds).toBe(30);
    });
    await act(async () => {
      await harness.current().togglePlay();
    });
    expect(mocks.api.resumePlayback).not.toHaveBeenCalled();
    expect(mocks.api.playTrack).toHaveBeenCalledWith(track.id, track.path, 0);
    await act(async () => harness.root.unmount());
  });

  it("a loop region past the end of a shorter bounce is dropped and the loop disarmed", async () => {
    const { harness, track } = await importOne("rebounce-loop");
    await act(async () => {
      await harness.current().setRegion({ start_sec: 40, end_sec: 100 });
    });
    await act(async () => {
      await harness.current().toggleLoop();
    });
    expect(harness.current().transport.loop).toBe(true);
    mocks.api.setLoopRegion.mockClear();

    bounceOver(track);
    mocks.api.importTracks.mockResolvedValueOnce([{ ...track, duration_seconds: 30 }]);
    await windowBecomesActive();
    await waitFor(() => {
      expect(harness.current().selectedTrack?.duration_seconds).toBe(30);
    });
    expect(harness.current().selectedRegion).toBeNull();
    expect(harness.current().transport.loop).toBe(false);
    expect(mocks.api.setLoopRegion).toHaveBeenCalledWith(null);
    await act(async () => harness.root.unmount());
  });

  it("a longer bounce keeps a loop region that still fits", async () => {
    const { harness, track } = await importOne("rebounce-loop-kept");
    await act(async () => {
      await harness.current().setRegion({ start_sec: 40, end_sec: 100 });
    });
    bounceOver(track);
    mocks.api.importTracks.mockResolvedValueOnce([{ ...track, duration_seconds: 200 }]);
    await windowBecomesActive();
    await waitFor(() => {
      expect(harness.current().selectedTrack?.duration_seconds).toBe(200);
    });
    expect(harness.current().selectedRegion).toEqual({ start_sec: 40, end_sec: 100 });
    await act(async () => harness.root.unmount());
  });
});
