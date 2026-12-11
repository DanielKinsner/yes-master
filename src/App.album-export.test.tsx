import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import App from "./App";
import type {
  AnalysisResult,
  ImportedTrack,
  MasteringSettings,
  QualityCheck,
  RenderJob,
} from "./bindings";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean })
  .IS_REACT_ACT_ENVIRONMENT = true;

const mocks = vi.hoisted(() => ({
  tm: null as Record<string, unknown> | null,
  api: {
    listAudioOutputDevices: vi.fn(() => Promise.resolve([])),
    setAudioOutputDevice: vi.fn(() => Promise.resolve(null)),
    availableUpdateVersion: vi.fn(() => Promise.resolve<string | null>(null)),
    installUpdate: vi.fn(() => Promise.resolve(null)),
    openReleasePage: vi.fn(() => Promise.resolve(null)),
    openOutput: vi.fn(() => Promise.resolve(null)),
  },
  onUpdaterAvailable: vi.fn(() => Promise.resolve(() => {})),
}));

vi.mock("./hooks/useTrackMaster", () => ({
  useTrackMaster: () => {
    if (!mocks.tm) throw new Error("mock tm not configured");
    return mocks.tm;
  },
}));

// The updater toast guards read tm busy flags in App's own JSX — this file's
// mocked-hook seam is the one place a busy state is a plain field rather
// than a full driven flow, so the three-flag guard matrix is tested here.
vi.mock("./lib/api", () => ({
  api: mocks.api,
  onUpdaterAvailable: mocks.onUpdaterAvailable,
}));

const track: ImportedTrack = {
  id: "album-track-1",
  path: "/audio/album-track-1.wav",
  display_name: "album-track-1.wav",
  source_format: "wav",
  duration_seconds: 120,
  sample_rate: 44_100,
  channels: 2,
};

const secondTrack: ImportedTrack = {
  ...track,
  id: "album-track-2",
  path: "/audio/album-track-2.wav",
  display_name: "album-track-2.wav",
};

const settings: MasteringSettings = {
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

const hotAnalysis: AnalysisResult = {
  track_id: track.id,
  lufs_integrated: -10.5,
  lufs_short_term_max: -8.8,
  true_peak_dbtp: 0.2,
  dynamic_range_lu: 3.3,
  spectral_balance: { low: 0.3, mid: 0.4, high: 0.3 },
  transient_density: 0.5,
  stereo_width: 0.5,
  recommended_universal: settings,
  measured_at_iso: "2026-05-26T00:00:00.000Z",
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

const cleanCheck: QualityCheck = {
  level: "info",
  code: "export_ok",
  message: "No export issues detected.",
};

const warningCheck: QualityCheck = {
  level: "warning",
  code: "streaming_headroom_low",
  message: "Streaming headroom is tight.",
};

function renderJob(outputPaths: string[]): RenderJob {
  return {
    id: "render-job-1",
    job_id: "render-job-1",
    kind: "master",
    target_tracks: [track.id],
    status: { status: "done" },
    progress: 1,
    started_at_iso: "2026-05-19T00:00:00Z",
    output_paths: outputPaths,
  };
}

function baseTrackMasterState(): Record<string, unknown> {
  return {
    mode: "album",
    setMode: vi.fn(),
    saveProjectAs: vi.fn(),
    openProjectFromDisk: vi.fn(),
    tracks: [track],
    selectedTrackId: null,
    selectedTrack: null,
    selectedAnalysis: undefined,
    selectedWaveform: undefined,
    selectedSettings: undefined,
    selectedRegion: null,
    selectTrack: vi.fn(),
    removeTrack: vi.fn(),
    openImportDialog: vi.fn(),
    isAnalyzing: false,
    isLoadingWaveform: false,
    isDragOver: false,
    isExporting: false,
    isRendering: false,
    previewStale: false,
    updatePreview: vi.fn(),
    exportMaster: vi.fn(),
    error: null,
    clearError: vi.fn(),
    lastExportReceipt: null,
    clearExportReceipt: vi.fn(),
    // Smart Match (plan Slice 7): the real hook always supplies a view.
    smartMatch: {
      state: "no_reference", name: null, enabled: true, amount: 0.5,
      line: "Pick a song you want this track to sit next to.",
      partial: false, measuring: false, pending: false, bands: null,
    },
    chooseSmartMatchReference: vi.fn(),
    toggleSmartMatch: vi.fn(),
    removeSmartMatchReference: vi.fn(),
    setSmartMatchAmount: vi.fn(),
    // Auto gain staging (plan Slice 6): the real hook always supplies a view.
    autoGainStaging: {
      state: "off", enabled: false, priority: "clean",
      line: "Sets the level for this song automatically, so it is limited only as much as your loudness needs.",
      pending: false, disabled: false, showPriority: false,
    },
    toggleAutoGainStaging: vi.fn(),
    setLoudnessPriority: vi.fn(),
    reorderTracks: vi.fn(),
    overrideAlbum: new Set(),
    albumArcKind: "cinematic",
    albumIntensity: 1,
    albumTitle: "",
    albumRendering: false,
    albumExportReport: null,
    albumSampleRate: null,
    albumBitDepth: null,
    setAlbumArc: vi.fn(),
    setAlbumIntensity: vi.fn(),
    setAlbumTitle: vi.fn(),
    setAlbumSampleRate: vi.fn(),
    setAlbumBitDepth: vi.fn(),
    exportAlbumPlan: vi.fn(),
    transport: {
      isPlaying: false,
      currentTimeSec: 0,
      playbackKind: "source",
      loop: false,
      volumeMatch: false,
      exportLufsPreview: false,
      peakDbfs: -120,
      compressionGr: { low: -120, mid: -120, high: -120 },
      lufsMomentary: -120,
      lufsIntegrated: -120,
      spectrumDb: [],
    },
    renderProgress: null,
    undo: vi.fn(),
    redo: vi.fn(),
    canUndo: false,
    canRedo: false,
    setPreset: vi.fn(),
    setIntensity: vi.fn(),
    setEqBand: vi.fn(),
    setAdvanced: vi.fn(),
    setInputGain: vi.fn(),
    setOutputGain: vi.fn(),
    setDeliveryProfile: vi.fn(),
    setLoudnessTarget: vi.fn(),
    setDeliveryBitDepth: vi.fn(),
    setDeliverySampleRate: vi.fn(),
    togglePlay: vi.fn(),
    seek: vi.fn(),
    setPlaybackKind: vi.fn(),
    toggleLoop: vi.fn(),
    setVolumeMatch: vi.fn(),
    setExportLufsPreview: vi.fn(),
    setRegion: vi.fn(),
    clearRegion: vi.fn(),
    albumIntent: null,
    selectedIsOverriding: false,
    followingAlbumIntent: false,
    toggleOverrideAlbum: vi.fn(),
    userPresets: [],
    savingPreset: false,
    saveCurrentPreset: vi.fn(),
    deleteUserPresetById: vi.fn(),
    // Standard-view wiring (Task 10): App reads/calls these on the hook.
    // `hadPriorSession: true` resolves useViewMode to Advanced so the desk
    // (the surface these tests assert on) renders as before.
    hadPriorSession: true,
    setForceWysiwyg: vi.fn(),
    resetToStandardManaged: vi.fn(),
    exportStandardMaster: vi.fn(),
    saveUserPreset: vi.fn(),
  };
}

async function renderApp(): Promise<{ container: HTMLDivElement; root: Root }> {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const root = createRoot(container);
  await act(async () => {
    root.render(<App />);
  });
  return { container, root };
}

afterEach(() => {
  document.body.innerHTML = "";
  mocks.tm = null;
});

describe("album export actions", () => {
  it("shows a single Album Export button in album mode", async () => {
    const exportAlbumPlan = vi.fn();
    const exportMaster = vi.fn();
    mocks.tm = {
      ...baseTrackMasterState(),
      exportAlbumPlan,
      exportMaster,
    };

    const { container, root } = await renderApp();

    const exportButtons = Array.from(container.querySelectorAll("button")).filter(
      (button) => button.textContent?.trim() === "Export Album",
    );
    expect(exportButtons).toHaveLength(1);
    await act(async () => {
      exportButtons[0].click();
    });
    expect(exportAlbumPlan).toHaveBeenCalledTimes(1);
    expect(exportMaster).not.toHaveBeenCalled();
    await act(async () => {
      root.unmount();
    });
  });

  it("puts Album delivery format in the Advanced right rail", async () => {
    const setAlbumSampleRate = vi.fn();
    const setAlbumBitDepth = vi.fn();
    const setDeliverySampleRate = vi.fn();
    mocks.tm = {
      ...baseTrackMasterState(),
      selectedTrackId: track.id,
      selectedTrack: track,
      selectedAnalysis: hotAnalysis,
      selectedSettings: settings,
      albumSampleRate: 44_100,
      albumBitDepth: 16,
      setAlbumSampleRate,
      setAlbumBitDepth,
      setDeliverySampleRate,
    };

    const { container, root } = await renderApp();

    expect(container.textContent).toContain("DELIVERY FORMAT");
    expect(container.querySelector("#album-rate-select")).toBeNull();
    const rate = container.querySelector<HTMLSelectElement>(
      'select[aria-label="Sample rate"]',
    );
    const depth = container.querySelector<HTMLSelectElement>(
      'select[aria-label="Bit depth"]',
    );
    expect(rate?.value).toBe("44100");
    expect(depth?.value).toBe("16");

    await act(async () => {
      if (!rate) throw new Error("sample-rate select missing");
      rate.value = "48000";
      rate.dispatchEvent(new Event("change", { bubbles: true }));
    });

    expect(setAlbumSampleRate).toHaveBeenCalledWith(48_000);
    expect(setDeliverySampleRate).not.toHaveBeenCalled();

    await act(async () => {
      root.unmount();
    });
  });

  it("shows the verified badge and clean result on completed exports", async () => {
    mocks.tm = {
      ...baseTrackMasterState(),
      selectedTrackId: track.id,
      selectedTrack: track,
      selectedSettings: settings,
      lastExportReceipt: {
        trackId: track.id,
        outputPath: "/Users/daniel/Masters/album-track-1__master.wav",
        checks: [cleanCheck],
        job: renderJob(["/Users/daniel/Masters/album-track-1__master.wav"]),
        kind: "track",
        // Beta-fix S4: the render-time snapshot the receipt card reads.
        settings,
        track,
        analysis: hotAnalysis,
      },
    };

    const { container, root } = await renderApp();

    expect(container.querySelector(".receipt-verified-clean")?.textContent).toContain(
      "File processed and verified",
    );
    expect(container.querySelector(".receipt-path-name")?.textContent).toBe(
      "album-track-1__master.wav",
    );

    await act(async () => {
      root.unmount();
    });
  });

  it("renders the delivered master's loudness/true-peak/dynamic-range from job.measurements", async () => {
    mocks.tm = {
      ...baseTrackMasterState(),
      selectedTrackId: track.id,
      selectedTrack: track,
      selectedSettings: settings,
      lastExportReceipt: {
        trackId: track.id,
        outputPath: "/Users/daniel/Masters/album-track-1__master.wav",
        checks: [cleanCheck],
        job: {
          ...renderJob(["/Users/daniel/Masters/album-track-1__master.wav"]),
          measurements: {
            lufs_integrated: -10.26,
            true_peak_dbtp: -0.97,
            dynamic_range_lu: 10.9,
            sample_rate: 96_000,
            bit_depth: 32,
            effective_adaptive_strength: 0.5,
            source_profile_digest:
              "bright 0.02 / low 0.37 / DR 22.2dB / LRA 13.6LU / corr 0.74",
          },
        },
        kind: "track",
        // Beta-fix S4: the render-time snapshot the receipt card reads.
        settings,
        track,
        analysis: hotAnalysis,
      },
    };

    const { container, root } = await renderApp();

    const results = container.querySelector('[aria-label="Results"]');
    expect(results?.textContent).toContain("Integrated loudness");
    expect(results?.textContent).toContain("-10.3 LUFS");
    expect(results?.textContent).toContain("True peak");
    expect(results?.textContent).toContain("-0.97 dBTP");
    // The engine's loudness_range() result must be labelled LRA.
    expect(results?.textContent).toContain("Loudness range (LRA)");
    expect(results?.textContent).toContain("10.9 LU");

    // The adaptive digest is SOURCE data — it must carry a visible label so
    // it can't read as master measurements next to the delivered chips.
    const adaptive = container.querySelector('[aria-label="Adaptive DSP"]');
    expect(adaptive?.textContent).toContain("Adaptive 50%");
    expect(adaptive?.textContent).toContain(
      "Source · bright 0.02 / low 0.37 / DR 22.2dB / LRA 13.6LU / corr 0.74",
    );

    await act(async () => {
      root.unmount();
    });
  });

  it("omits the delivered-measurements row when a render path supplies none", async () => {
    mocks.tm = {
      ...baseTrackMasterState(),
      selectedTrackId: track.id,
      selectedTrack: track,
      selectedSettings: settings,
      lastExportReceipt: {
        trackId: track.id,
        outputPath: "/Users/daniel/Masters/album-track-1__master.wav",
        checks: [cleanCheck],
        job: renderJob(["/Users/daniel/Masters/album-track-1__master.wav"]),
        kind: "track",
        // Beta-fix S4: the render-time snapshot the receipt card reads.
        settings,
        track,
        analysis: hotAnalysis,
      },
    };

    const { container, root } = await renderApp();

    expect(
      container.querySelector('[aria-label="Delivered master measurements"]'),
    ).toBeNull();

    await act(async () => {
      root.unmount();
    });
  });

  it("marks completed exports for review when quality checks warn", async () => {
    mocks.tm = {
      ...baseTrackMasterState(),
      selectedTrackId: track.id,
      selectedTrack: track,
      selectedSettings: settings,
      lastExportReceipt: {
        trackId: track.id,
        outputPath: "/Users/daniel/Masters/album-track-1__master.wav",
        checks: [warningCheck],
        job: renderJob(["/Users/daniel/Masters/album-track-1__master.wav"]),
        kind: "track",
        // Beta-fix S4: the render-time snapshot the receipt card reads.
        settings,
        track,
        analysis: hotAnalysis,
      },
    };

    const { container, root } = await renderApp();

    expect(container.querySelector(".receipt-verified-review")?.textContent).toContain(
      "Review",
    );
    expect(container.querySelector(".receipt-summary")?.textContent).toContain(
      "1 item to review",
    );

    await act(async () => {
      root.unmount();
    });
  });

  it("surfaces Export With Review from the app shell when selected source checks warn", async () => {
    mocks.tm = {
      ...baseTrackMasterState(),
      mode: "track",
      selectedTrackId: track.id,
      selectedTrack: track,
      selectedAnalysis: hotAnalysis,
      selectedSettings: settings,
    };

    const { container, root } = await renderApp();

    const exportButton = Array.from(container.querySelectorAll("button")).find(
      (button) => button.textContent?.trim() === "Export With Review",
    );

    expect(exportButton).toBeTruthy();

    await act(async () => {
      root.unmount();
    });
  });

  it("scopes Advanced export checks and receipt to the selected track", async () => {
    mocks.tm = {
      ...baseTrackMasterState(),
      mode: "track",
      tracks: [track, secondTrack],
      selectedTrackId: secondTrack.id,
      selectedTrack: secondTrack,
      selectedAnalysis: { ...hotAnalysis, track_id: secondTrack.id },
      selectedSettings: settings,
      lastExportReceipt: {
        trackId: track.id,
        outputPath: "/Users/daniel/Masters/album-track-1__master.wav",
        checks: [cleanCheck],
        job: renderJob(["/Users/daniel/Masters/album-track-1__master.wav"]),
        kind: "track",
        // Beta-fix S4: the render-time snapshot the receipt card reads.
        settings,
        track,
        analysis: hotAnalysis,
      },
    };

    const { container, root } = await renderApp();

    // 2026-08-18: the rail no longer carries a SOURCE CHECK card; source
    // analysis is the Insight row under the title. The export gate still
    // reads the same analysis.
    expect(container.textContent).not.toContain("SOURCE CHECK");
    expect(container.querySelector(".source-insight")).not.toBeNull();
    const exportButton = Array.from(container.querySelectorAll("button")).find(
      (button) => button.textContent?.trim() === "Export With Review",
    );
    expect(exportButton).toBeTruthy();
    expect(container.querySelector(".receipt-backdrop")).toBeNull();
    // Slice 13c: the footer no longer carries a quality summary at all —
    // the original guard here was "stale export checks must not leak into
    // the footer dot"; the stronger post-diet invariant is that the footer
    // left region stays empty (quality verdicts live in Source Check only).
    expect(
      container.querySelector(".bottom-status-left")?.textContent ?? "",
    ).toBe("");
    expect(container.textContent).not.toContain("Quality OK");

    await act(async () => {
      root.unmount();
    });
  });
});

// Advanced layout relocation (plan 2026-11-30): auto gain staging and Smart
// Match leave the right rail; each sits beside what it changes in the deck.
describe("Advanced layout relocation", () => {
  const AGS_ON = {
    state: "limiting", enabled: true, priority: "clean",
    line: "Level in −2.4 dB · limiter drive +2.6 dB · limiting up to 1.8 dB.",
    pending: false, disabled: false, showPriority: true,
  };
  const AGS_ALBUM = {
    state: "album_disabled", enabled: true, priority: "clean",
    line: "Auto gain staging applies to Track Master, not Album renders.",
    pending: false, disabled: true, showPriority: false,
  };

  function advancedState(overrides: Record<string, unknown>): Record<string, unknown> {
    return {
      ...baseTrackMasterState(),
      mode: "track",
      selectedTrackId: track.id,
      selectedTrack: track,
      selectedAnalysis: hotAnalysis,
      selectedSettings: settings,
      ...overrides,
    };
  }

  it("puts auto gain staging in the Loudness Target block, not the rail (L1, L2)", async () => {
    const toggleAutoGainStaging = vi.fn();
    const setLoudnessPriority = vi.fn();
    mocks.tm = advancedState({
      autoGainStaging: AGS_ON,
      toggleAutoGainStaging,
      setLoudnessPriority,
    });
    const { container, root } = await renderApp();

    const rail = container.querySelector(".right-rail")!;
    expect(rail).not.toBeNull();
    expect(rail.querySelector('[class*="ags-"]')).toBeNull();
    const block = container.querySelector(".loudness-target-block")!;
    const row = block.querySelector(".ags-row")!;
    expect(row).not.toBeNull();
    // Below the profile select (L2).
    const select = block.querySelector("select.loudness-profile-select")!;
    expect(select.compareDocumentPosition(row) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(row.querySelector('[role="status"]')!.textContent).toBe(AGS_ON.line);

    await act(async () => {
      row.querySelector<HTMLButtonElement>('[role="switch"]')!.click();
    });
    expect(toggleAutoGainStaging).toHaveBeenCalledTimes(1);
    await act(async () => {
      Array.from(row.querySelectorAll<HTMLButtonElement>('[role="radio"]'))
        .find((b) => b.textContent === "Push to target")!
        .click();
    });
    expect(setLoudnessPriority).toHaveBeenCalledWith("reach_target");

    await act(async () => {
      root.unmount();
    });
  });

  it("keeps the deck's gain staging row visible and disabled in Album (L12)", async () => {
    mocks.tm = advancedState({ mode: "album", autoGainStaging: AGS_ALBUM });
    const { container, root } = await renderApp();

    expect(container.querySelector('.right-rail [class*="ags-"]')).toBeNull();
    const toggle = container.querySelector<HTMLButtonElement>(
      '.loudness-target-block .ags-row [role="switch"]',
    )!;
    expect(toggle.disabled).toBe(true);
    expect(container.querySelector('.loudness-target-block [role="status"]')!.textContent).toBe(
      AGS_ALBUM.line,
    );

    await act(async () => {
      root.unmount();
    });
  });

  it("puts Smart Match in the Equalizer header as a pill, not the rail (L1, L8)", async () => {
    const chooseSmartMatchReference = vi.fn();
    mocks.tm = advancedState({ chooseSmartMatchReference });
    const { container, root } = await renderApp();

    expect(container.querySelector('.right-rail [class*="smart-match"]')).toBeNull();
    const head = container.querySelector(".equalizer-block-head")!;
    const parts = Array.from(head.children).map((el) => el.className);
    // Between the EQUALIZER label and the reset button.
    expect(parts[0]).toContain("section-label");
    expect(parts[1]).toContain("smart-match-pill-anchor");
    expect(parts[2]).toContain("panel-reset-button");
    const pill = head.querySelector<HTMLButtonElement>("#jump-smart-match")!;
    expect(pill.classList.contains("smart-match-pill")).toBe(true);
    await act(async () => {
      pill.click();
    });
    await act(async () => {
      // The popover is portalled to <body> (it must not be clipped by the deck).
      document.querySelector<HTMLButtonElement>(".smart-match-popover .smart-match-choose")!.click();
    });
    expect(chooseSmartMatchReference).toHaveBeenCalledTimes(1);

    await act(async () => {
      root.unmount();
    });
  });

  it("draws the bars on the deck's EQ from the table's numbers (R5)", async () => {
    const bands = [
      { gap_db: -0.6, correction_db: -0.3, capped: false },
      { gap_db: -2.4, correction_db: -1.2, capped: false },
      { gap_db: -2.6, correction_db: -1.3, capped: false },
      { gap_db: 0.4, correction_db: 0, capped: false },
      { gap_db: 7.8, correction_db: 3, capped: true },
      { gap_db: 1.6, correction_db: 0.8, capped: false },
    ];
    mocks.tm = advancedState({
      smartMatch: {
        state: "applied", name: "Warm Reference", enabled: true, amount: 0.5,
        line: 'Matching "Warm Reference": cleared 1.3 dB of mud, tamed 1.2 dB of boom, added 0.8 dB of air.',
        partial: true, measuring: false, pending: false, bands,
      },
    });
    const { container, root } = await renderApp();

    const layer = container.querySelector(".equalizer-block g.eq-sm-bars")!;
    expect(layer).not.toBeNull();
    const gaps = Array.from(layer.querySelectorAll("rect.eq-sm-gap")).map((r) => Number(r.getAttribute("data-db")));
    const closed = Array.from(layer.querySelectorAll("rect.eq-sm-closed")).map((r) => Number(r.getAttribute("data-db")));
    expect(gaps).toEqual(bands.map((b) => b.gap_db));
    expect(closed).toEqual(bands.map((b) => b.correction_db).filter((c) => c !== 0));
    expect(layer.querySelectorAll(".eq-sm-cap")).toHaveLength(1);

    // The popover's table prints the same numbers.
    await act(async () => {
      container.querySelector<HTMLButtonElement>("#jump-smart-match")!.click();
    });
    const rows = Array.from(document.querySelectorAll(".smart-match-popover tbody tr"));
    expect(Array.from(rows[0].querySelectorAll("td")).map((td) => td.textContent)).toEqual([
      "−0.6", "−2.4", "−2.6", "+0.4", "+7.8", "+1.6",
    ]);
    expect(Array.from(rows[1].querySelectorAll("td")).map((td) => td.textContent)).toEqual([
      "−0.3", "−1.2", "−1.3", "0.0", "+3.0", "+0.8",
    ]);

    await act(async () => {
      root.unmount();
    });
  });

  it("draws no bars without a reference or in Album", async () => {
    mocks.tm = advancedState({});
    const none = await renderApp();
    expect(none.container.querySelector("g.eq-sm-bars")).toBeNull();
    await act(async () => {
      none.root.unmount();
    });
  });

  it("keeps the Smart Match pill visible and disabled in Album (L12)", async () => {
    mocks.tm = advancedState({
      mode: "album",
      smartMatch: {
        state: "album_disabled", name: null, enabled: true, amount: 0.5,
        line: "Smart Match applies to Track Master, not Album renders.",
        partial: false, measuring: false, pending: false, bands: null,
      },
    });
    const { container, root } = await renderApp();

    expect(container.querySelector('.right-rail [class*="smart-match"]')).toBeNull();
    expect(container.querySelector<HTMLButtonElement>(".equalizer-block-head #jump-smart-match")!.disabled).toBe(true);
    expect(container.querySelector("g.eq-sm-bars")).toBeNull();

    await act(async () => {
      root.unmount();
    });
  });

  it("still turns auto gain staging off from Reset all (the Standard-managed reset)", async () => {
    // The effect of the reset is pinned in standard-managed.test.ts; this pins
    // that Reset all, now the only rail control that reaches the switch,
    // still runs it.
    const resetToStandardManaged = vi.fn();
    mocks.tm = advancedState({
      autoGainStaging: AGS_ON,
      resetToStandardManaged,
      selectedSettings: {
        ...settings,
        advanced: { ...settings.advanced, auto_gain_staging: { enabled: true, priority: "clean" } },
      },
    });
    const { container, root } = await renderApp();

    await act(async () => {
      container.querySelector<HTMLButtonElement>('button[aria-label="Reset all Advanced controls"]')!.click();
    });
    await act(async () => {
      document.querySelector<HTMLButtonElement>("button.rail-reset-all-confirm")!.click();
    });
    expect(resetToStandardManaged).toHaveBeenCalledTimes(1);

    await act(async () => {
      root.unmount();
    });
  });
});

describe("updater actions during busy renders (review #4)", () => {
  async function waitFor(assertion: () => void, timeoutMs = 2000): Promise<void> {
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

  afterEach(() => {
    mocks.api.availableUpdateVersion.mockReset();
    mocks.api.availableUpdateVersion.mockResolvedValue(null);
    mocks.api.installUpdate.mockReset();
    mocks.api.installUpdate.mockResolvedValue(null);
  });

  // Restart-to-update relaunches the app. Every busy flag that represents an
  // in-flight render must disable it: track export (isExporting), preview
  // render (isRendering), and album render (albumRendering) — the last one
  // is a SEPARATE flag on the hook and was originally omitted from the guard.
  for (const busyFlag of ["isExporting", "isRendering", "albumRendering"]) {
    it(`disables Restart to update while ${busyFlag} is true`, async () => {
      mocks.api.availableUpdateVersion.mockResolvedValue("9.9.9");
      mocks.tm = { ...baseTrackMasterState(), [busyFlag]: true };

      const { container, root } = await renderApp();
      await waitFor(() => {
        expect(container.querySelector(".toast-action")).not.toBeNull();
      });

      const action = container.querySelector<HTMLButtonElement>(".toast-action");
      expect(action?.textContent).toBe("Restart to update");
      expect(action?.disabled).toBe(true);
      expect(action?.title).toContain("Finishing your export first");

      await act(async () => {
        root.unmount();
      });
    });
  }

  it("disables Retry on the failed toast while an album render runs", async () => {
    mocks.api.availableUpdateVersion.mockResolvedValue("9.9.9");
    let rejectInstall!: (reason?: unknown) => void;
    mocks.api.installUpdate.mockReturnValue(
      new Promise<null>((_resolve, reject) => {
        rejectInstall = reject;
      }),
    );
    mocks.tm = { ...baseTrackMasterState() };

    const { container, root } = await renderApp();
    await waitFor(() => {
      expect(container.querySelector(".toast-action")).not.toBeNull();
    });

    // Idle at click time, so the install starts…
    const action = container.querySelector<HTMLButtonElement>(".toast-action");
    expect(action?.disabled).toBe(false);
    await act(async () => {
      action!.click();
    });

    // …then an album render begins before the failure lands. The re-render
    // triggered by the failed state re-reads the (mutated) hook value.
    mocks.tm.albumRendering = true;
    await act(async () => {
      rejectInstall(new Error("offline"));
    });
    await waitFor(() => {
      expect(container.textContent).toContain("Update couldn't install");
    });

    const retry = Array.from(
      container.querySelectorAll<HTMLButtonElement>(".toast-action"),
    ).find((button) => button.textContent?.trim() === "Retry");
    expect(retry).toBeTruthy();
    expect(retry?.disabled).toBe(true);

    await act(async () => {
      root.unmount();
    });
  });
});

// Repair R4 (owner decision: one active export across Track and Album). With
// a Track export running, the Album view must still show that job's progress
// and Cancel, and must not offer a second export. Before the repair App chose
// the busy flag by the mode on screen, so in Album mode the running Track
// job's progress and Cancel vanished and Export Album was enabled.
describe("one export across views (repair R4)", () => {
  it("in Album mode during a Track export, its progress and Cancel show and Export Album is disabled", async () => {
    const cancelActiveRender = vi.fn();
    const exportAlbumPlan = vi.fn();
    mocks.tm = {
      ...baseTrackMasterState(),
      mode: "album",
      isExporting: true,
      albumRendering: false,
      renderProgress: { job_id: "job-track", fraction: 0.4, kind: "master" },
      cancelRequestedJobId: null,
      cancelActiveRender,
      exportAlbumPlan,
    };
    const { container, root } = await renderApp();

    const exportAlbum = Array.from(container.querySelectorAll("button")).find(
      (button) => button.textContent?.trim() === "Export Album",
    ) as HTMLButtonElement | undefined;
    expect(exportAlbum).toBeTruthy();
    expect(exportAlbum!.disabled).toBe(true);
    expect(container.textContent).toContain("An export is already running");

    const progress = container.querySelector(".right-rail-render-progress");
    expect(progress?.textContent).toContain("Master render");
    const cancel = container.querySelector<HTMLButtonElement>(".right-rail-cancel-render");
    expect(cancel).toBeTruthy();
    expect(cancel!.disabled).toBe(false);
    await act(async () => {
      cancel!.click();
    });
    expect(cancelActiveRender).toHaveBeenCalledTimes(1);
    expect(exportAlbumPlan).not.toHaveBeenCalled();

    await act(async () => {
      root.unmount();
    });
  });

  it("in Album mode during an Album export, it still reads Rendering Album", async () => {
    mocks.tm = {
      ...baseTrackMasterState(),
      mode: "album",
      isExporting: false,
      albumRendering: true,
      renderProgress: { job_id: "job-album", fraction: 0.4, kind: "album" },
      cancelRequestedJobId: null,
      cancelActiveRender: vi.fn(),
    };
    const { container, root } = await renderApp();
    expect(container.textContent).toContain("Rendering Album...");
    expect(container.querySelector(".right-rail-cancel-render")).toBeTruthy();
    await act(async () => {
      root.unmount();
    });
  });
});
