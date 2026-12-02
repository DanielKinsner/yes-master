// src/App.transitions.test.tsx
//
// End-to-end integration tests that mount the REAL <App/> and exercise the
// Standard<->Advanced view-mode wiring landed in Task 10. These tests drive the
// view entirely through the two deterministic inputs the wiring reads:
//
//   * localStorage key `yes-master:view-mode` -> seeds useViewMode's initial
//     resolution (a `{migrated:true, lastView:…}` value resolves synchronously
//     on first render; its absence makes useViewMode wait for the session
//     signal before resolving).
//   * the `api.loadRecentSession` mock -> drives `hadPriorSession` (returning
//     vs new user) and, when it returns a track whose settings carry a
//     non-default field (`eq_low_db: 3`), makes `hasNonManagedEdits` true so
//     the always-clean entry guard forces Advanced.
//
// No DOM-driving of knobs is needed to set up the initial view. The only DOM
// interactions are the affordance buttons ("Advanced" / "‹ Back to Standard")
// and the confirm-modal action ("Reset & continue") — which is the actual
// surface a user touches. We assert on rendered DOM (affordance button text,
// presence/absence of the desk Sidebar, the confirm dialog) rather than on
// mock internals.
//
// Mounting harness + api-mock shape are copied from
// useTrackMaster.integration.test.tsx so <App/> mounts without throwing.

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from "vitest";

import App from "./App";
import { NO_RECENT_SESSION, restoredSession } from "./lib/recent-session";
import type {
  AnalysisResult,
  ImportedTrack,
  MasteringSettings,
  ProjectMode,
  ProjectState,
  RecentSessionLoad,
  RenderJob,
  WaveformPeaks,
} from "./bindings";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean })
  .IS_REACT_ACT_ENVIRONMENT = true;

const mocks = vi.hoisted(() => {
  const api = {
    importTracks: vi.fn(),
    analyzeTracks: vi.fn(),
    renderTrackPreview: vi.fn(),
    renderTrackMaster: vi.fn(),
    prepareWaveform: vi.fn(),
    listAudioOutputDevices: vi.fn(),
    setAudioOutputDevice: vi.fn(),
    clearDeviceLost: vi.fn(),
    installUpdate: vi.fn(),
    availableUpdateVersion: vi.fn(),
    openReleasePage: vi.fn(),
    runExportChecks: vi.fn(),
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
    pausePlayback: vi.fn(),
    resumePlayback: vi.fn(),
    stopPlayback: vi.fn(),
    seekPlayback: vi.fn(),
    setLoopRegion: vi.fn(),
    planAlbum: vi.fn(),
    renderAlbumPlan: vi.fn(),
  };
  return {
    api,
    onPlaybackTick: vi.fn(),
    onPlaybackDeviceLost: vi.fn(),
    onRenderProgress: vi.fn(),
    onLandingStatus: vi.fn(),
    onAnalysisProgress: vi.fn(),
    onUpdaterAvailable: vi.fn(),
    open: vi.fn(),
    save: vi.fn(),
    onDragDropEvent: vi.fn(),
  };
});

vi.mock("./lib/api", () => ({
  ADAPTIVE_COMPRESSION_GATE_EVENT: "yes-master:adaptive-compression-gate",
  api: mocks.api,
  onPlaybackTick: mocks.onPlaybackTick,
  onPlaybackDeviceLost: mocks.onPlaybackDeviceLost,
  onRenderProgress: mocks.onRenderProgress,
  onLandingStatus: mocks.onLandingStatus,
  onAnalysisProgress: mocks.onAnalysisProgress,
  onUpdaterAvailable: mocks.onUpdaterAvailable,
}));

vi.mock("./lib/tauri-runtime", () => ({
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

function makeWaveform(trackId: string): WaveformPeaks {
  return {
    track_id: trackId,
    channels: [[], []],
    samples_per_pixel: 512,
    total_samples: 0,
    sample_rate: 44_100,
  };
}

/// A restorable session whose single track carries `settings`. `mode` defaults
/// to "track"; pass "album" to seed Album mode (which forces Advanced).
function makeSession(
  settings: MasteringSettings,
  mode: ProjectMode = "track",
): ProjectState {
  const track = makeTrack("restored-1", "C:/audio/restored.wav");
  return {
    schema_version: 1,
    mode,
    tracks: [track],
    track_order: [track.id],
    track_settings: { [track.id]: settings },
    album_intent: null,
    track_override_album: [],
    last_saved_iso: null,
  };
}

const CLEAN_SETTINGS: MasteringSettings = DEFAULT_SETTINGS;
const DIRTY_SETTINGS: MasteringSettings = {
  ...DEFAULT_SETTINGS,
  // A non-default Tone Shape band -> hasNonManagedEdits() === true, so the
  // entry guard forces Advanced and the return door routes through confirm.
  eq_low_db: 3,
};

function seedViewMode(lastView: "standard" | "advanced") {
  localStorage.setItem(
    "yes-master:view-mode",
    JSON.stringify({ migrated: true, lastView }),
  );
}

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
  mocks.api.analyzeTracks.mockResolvedValue([]);
  mocks.api.prepareWaveform.mockImplementation((trackId: string) =>
    Promise.resolve(makeWaveform(trackId)),
  );
  mocks.api.listAudioOutputDevices.mockResolvedValue([]);
  mocks.api.setAudioOutputDevice.mockResolvedValue(null);
  mocks.api.prewarmDecode.mockResolvedValue(null);
  mocks.api.autosaveSession.mockResolvedValue(null);
  mocks.api.stopPlayback.mockResolvedValue(null);
  mocks.onPlaybackTick.mockResolvedValue(() => {});
  mocks.onPlaybackDeviceLost.mockResolvedValue(() => {});
  mocks.onRenderProgress.mockResolvedValue(() => {});
  mocks.onLandingStatus.mockResolvedValue(() => {});
  mocks.onAnalysisProgress.mockResolvedValue(() => {});
  mocks.onUpdaterAvailable.mockResolvedValue(() => {});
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

async function mountApp(): Promise<{ root: Root; container: HTMLDivElement }> {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const root = createRoot(container);
  await act(async () => {
    root.render(<App />);
  });
  return { root, container };
}

// ---- DOM queries (stable selectors only) -----------------------------------

/// The header affordance button. Its text discriminates the view:
/// "Advanced" in Standard, "‹ Back to Standard" in Advanced.
function affordance(container: HTMLElement): HTMLButtonElement | null {
  const buttons = Array.from(
    container.querySelectorAll<HTMLButtonElement>("button.top-advanced"),
  );
  return buttons[0] ?? null;
}

function affordanceText(container: HTMLElement): string {
  return (affordance(container)?.textContent ?? "").trim();
}

/// The desk Sidebar (<aside class="sidebar">) renders only in Advanced.
function hasSidebar(container: HTMLElement): boolean {
  return container.querySelector("aside.sidebar") !== null;
}

/// The Back-to-Standard confirm modal: role="dialog" aria-label="Back to Standard".
function confirmDialog(container: HTMLElement): HTMLElement | null {
  return container.querySelector<HTMLElement>(
    '[role="dialog"][aria-label="Back to Standard"]',
  );
}

function findButtonByText(
  container: HTMLElement,
  text: string,
): HTMLButtonElement {
  const button = Array.from(
    container.querySelectorAll<HTMLButtonElement>("button"),
  ).find((b) => (b.textContent ?? "").trim() === text);
  if (!button) throw new Error(`button with text "${text}" not found`);
  return button;
}

async function click(el: HTMLElement): Promise<void> {
  await act(async () => {
    el.dispatchEvent(new MouseEvent("click", { bubbles: true }));
  });
}

function deferred<T>() {
  let resolve!: (value: T | PromiseLike<T>) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

beforeEach(() => {
  installTestLocalStorage();
  localStorage.clear();
  resetApiMocks();
});

afterEach(() => {
  document.body.innerHTML = "";
});

describe("App Standard<->Advanced view transitions", () => {
  it("1) new user with no prior session lands in Standard (no Sidebar, Advanced affordance)", async () => {
    // No view-mode key, no restorable session -> resolveInitialViewMode picks
    // Standard for a brand-new user.
    mocks.api.loadRecentSession.mockResolvedValue(NO_RECENT_SESSION);
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(affordanceText(container)).toBe("Advanced");
    });
    expect(hasSidebar(container)).toBe(false);

    await act(async () => {
      root.unmount();
    });
  });

  it("1a) new user's FIRST committed frame does not flash the Advanced desk", async () => {
    // Regression guard for the unresolved-view flash (adversarial review): for a
    // brand-new user, `view` is null until the async loadRecentSession probe
    // settles AFTER first paint. The desk gate must NOT paint during that null
    // frame (null === "advanced" is false), so the first committed frame shows
    // chrome only — no Sidebar — then resolves to Standard.
    const sessionProbe = deferred<RecentSessionLoad>();
    mocks.api.loadRecentSession.mockReturnValue(sessionProbe.promise);

    const container = document.createElement("div");
    document.body.appendChild(container);
    const root = createRoot(container);

    // Synchronous render: flushes the synchronous render + initial effects but
    // NOT the async session probe (which resolves a microtask/tick later).
    // Deliberately NOT awaited and NOT followed by waitFor here.
    act(() => {
      root.render(<App />);
    });

    // First frame: view is still null, so the desk must be absent.
    expect(container.querySelector("aside.sidebar")).toBeNull();

    // Now let the probe settle inside act and confirm we resolve to Standard.
    await act(async () => {
      sessionProbe.resolve(NO_RECENT_SESSION);
      await sessionProbe.promise;
    });
    await waitFor(() => {
      expect(affordanceText(container)).toBe("Advanced");
    });
    expect(hasSidebar(container)).toBe(false);

    await act(async () => {
      root.unmount();
    });
  });

  it("2) returning user with a clean prior session lands in Advanced (Sidebar + Back affordance)", async () => {
    // No view-mode key but a restorable session with >=1 track ->
    // hadPriorSession=true -> Advanced.
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(CLEAN_SETTINGS)));
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");

    await act(async () => {
      root.unmount();
    });
  });

  it("3) migrated-last-Standard with a clean track stays Standard (no bounce)", async () => {
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(CLEAN_SETTINGS)));
    const { root, container } = await mountApp();

    // Let the session restore settle so the entry guard has the real track +
    // (clean) settings to evaluate; a clean track must NOT bounce to Advanced.
    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    expect(affordanceText(container)).toBe("Advanced");
    expect(hasSidebar(container)).toBe(false);

    await act(async () => {
      root.unmount();
    });
  });

  it("4) take control: clicking Advanced from Standard reveals the desk", async () => {
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(CLEAN_SETTINGS)));
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    expect(hasSidebar(container)).toBe(false);

    await click(affordance(container)!);

    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");

    await act(async () => {
      root.unmount();
    });
  });

  it("5) back to Standard with a clean track returns silently (no confirm modal)", async () => {
    // Reach Advanced via take-control on a clean track (scenario 4 state), then
    // return: spec §2a — with no non-managed edits the door switches straight
    // to Standard; the confirm modal is reserved for dirty returns (scenario 7).
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(CLEAN_SETTINGS)));
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    await click(affordance(container)!);
    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });

    // Return door — clean settings => no confirm.
    await click(affordance(container)!);

    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    expect(confirmDialog(container)).toBeNull();
    expect(affordanceText(container)).toBe("Advanced");
    expect(hasSidebar(container)).toBe(false);

    await act(async () => {
      root.unmount();
    });
  });

  it("5a) Standard entry disarms the loop (F3): entering Standard sends setLoopRegion(null)", async () => {
    // The F3 invariant — an Advanced-armed loop must not survive into
    // Standard, which has no loop UI to see or disarm it — is enforced by a
    // single App-level effect (view === "standard" → tm.disarmLoop()). Pin
    // the WIRING here: reaching Standard must hit the backend with
    // setLoopRegion(null). The disarm semantics (transport.loop cleared,
    // per-track region memory kept) are pinned at the hook level in
    // useTrackMaster.integration.test.tsx; the shift-drag gesture gate has
    // its own pins. Without this test, deleting the effect passed the whole
    // suite while resurrecting the owner-smoke hidden-loop bug (2026-07-06
    // audit).
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(CLEAN_SETTINGS)));
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    await click(affordance(container)!);
    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });

    // Re-enter Standard through the return door; only calls made by THIS
    // transition count.
    mocks.api.setLoopRegion.mockClear();
    await click(affordance(container)!);
    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    expect(mocks.api.setLoopRegion).toHaveBeenCalledWith(null);

    await act(async () => {
      root.unmount();
    });
  });

  it("6) dirty entry bounce: last-Standard but a dirty track forces Advanced", async () => {
    // localStorage seeds Standard, so useViewMode resolves "standard"
    // synchronously — but the entry guard sees the restored track's dirty
    // settings (eq_low_db !== 0) and forces Advanced.
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(DIRTY_SETTINGS)));
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");
    // Standard surface must NOT be on screen.
    expect(container.querySelector(".std-tiles")).toBeNull();

    await act(async () => {
      root.unmount();
    });
  });

  it("7) back to Standard with dirty edits opens the confirm modal; Reset & continue returns to Standard", async () => {
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(DIRTY_SETTINGS)));
    const { root, container } = await mountApp();

    // Forced into Advanced by the dirty entry guard.
    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");

    // Return door with dirty edits -> confirm modal appears.
    await click(affordance(container)!);
    await waitFor(() => {
      expect(confirmDialog(container)).not.toBeNull();
    });

    // Reset & continue -> modal closes, view returns to Standard.
    await click(findButtonByText(container, "Reset & continue"));

    await waitFor(() => {
      expect(confirmDialog(container)).toBeNull();
      expect(affordanceText(container)).toBe("Advanced");
    });
    expect(hasSidebar(container)).toBe(false);

    await act(async () => {
      root.unmount();
    });
  });

  it("7c) the confirm modal behaves like a dialog: focus in, Tab trapped, Escape stays in Advanced and returns focus (beta-fix S6)", async () => {
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(DIRTY_SETTINGS)));
    const { root, container } = await mountApp();
    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    const opener = affordance(container)!;
    const pressKey = async (key: string, shiftKey = false) => {
      await act(async () => {
        (document.activeElement ?? document.body).dispatchEvent(
          new KeyboardEvent("keydown", { key, shiftKey, bubbles: true, cancelable: true }),
        );
      });
    };

    for (const close of ["Escape", "Cancel"] as const) {
      await act(async () => {
        opener.focus();
      });
      await click(opener);
      await waitFor(() => {
        expect(confirmDialog(container)).not.toBeNull();
      });
      const dialog = confirmDialog(container)!;
      // Focus moved into the dialog.
      expect(dialog.contains(document.activeElement)).toBe(true);
      // Tab and Shift+Tab never reach the controls behind it.
      for (const [key, shift] of [
        ["Tab", false], ["Tab", false], ["Tab", false], ["Tab", false],
        ["Tab", false], ["Tab", true], ["Tab", true], ["Tab", true],
      ] as const) {
        await pressKey(key, shift);
        expect(dialog.contains(document.activeElement)).toBe(true);
      }
      if (close === "Escape") {
        await pressKey("Escape");
      } else {
        await click(findButtonByText(container, "Cancel"));
      }
      await waitFor(() => {
        expect(confirmDialog(container)).toBeNull();
      });
      // The safe choice: still in Advanced with the edits, opener focused.
      expect(hasSidebar(container)).toBe(true);
      expect(affordanceText(container)).toBe("‹ Back to Standard");
      await waitFor(() => {
        expect(document.activeElement).toBe(opener);
      });
    }

    await act(async () => {
      root.unmount();
    });
  });

  it("7e) a preset saved from the confirm modal never resets a project opened meanwhile (repair R9 sweep)", async () => {
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(DIRTY_SETTINGS)));
    const { root, container } = await mountApp();
    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });

    // Start opening another project; its read is slow.
    const reading = deferred<ProjectState>();
    mocks.open.mockResolvedValueOnce("other.ams.json");
    mocks.api.loadProject.mockReturnValueOnce(reading.promise);
    await click(container.querySelector<HTMLElement>('[aria-label="Open project (.ams.json)"]')!);
    // Project basics B2: the restored session has tracks and no file, so
    // Open asks first; Don't Save goes ahead with the open.
    await click(findButtonByText(container, "Don't Save"));
    expect(mocks.api.loadProject).toHaveBeenCalled();

    // Back to Standard -> confirm -> name a preset -> Save as preset (slow).
    await click(affordance(container)!);
    await waitFor(() => {
      expect(confirmDialog(container)).not.toBeNull();
    });
    const input = confirmDialog(container)!.querySelector<HTMLInputElement>("input.modal-input")!;
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
    await act(async () => {
      setter.call(input, "Keep these");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    const saving = deferred<unknown>();
    mocks.api.saveUserPreset.mockReturnValueOnce(saving.promise);
    await click(findButtonByText(container, "Save as preset"));
    expect(mocks.api.saveUserPreset).toHaveBeenCalled();

    // The other project lands while the preset is saving, then the save ends.
    await act(async () => {
      reading.resolve(makeSession(DIRTY_SETTINGS));
    });
    await act(async () => {
      saving.resolve({ id: "preset-1", name: "Keep these", kind: "universal", settings: DIRTY_SETTINGS });
    });

    // The newly opened project is not reset and the view is not switched
    // for it: the dialog closes and Advanced stays.
    await waitFor(() => {
      expect(confirmDialog(container)).toBeNull();
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");
    expect(hasSidebar(container)).toBe(true);

    await act(async () => {
      root.unmount();
    });
  });

  it("7b) an Advanced-only style (Spatial) with no other edits is gated too; Reset lands on Universal with a selected tile (owner 2026-08-19)", async () => {
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(
      restoredSession(makeSession({ ...DEFAULT_SETTINGS, preset: { kind: "spatial" }, intensity: 0.75 })),
    );
    const { root, container } = await mountApp();

    // Forced into Advanced: Standard has no Spatial tile.
    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");

    await click(affordance(container)!);
    await waitFor(() => {
      expect(confirmDialog(container)).not.toBeNull();
    });
    // The dialog says what will happen, by name.
    expect(confirmDialog(container)!.textContent).toContain("Spatial");
    expect(confirmDialog(container)!.textContent).toContain("Universal");

    await click(findButtonByText(container, "Reset & continue"));
    await waitFor(() => {
      expect(confirmDialog(container)).toBeNull();
      expect(affordanceText(container)).toBe("Advanced");
    });
    // Standard shows a selected tile (Universal) — never "nothing selected".
    const active = container.querySelector(".std-tile.is-active");
    expect(active).not.toBeNull();
    expect(active!.textContent).toContain("Universal");
    // Intensity survived the return.
    expect(container.textContent).toContain("75%");

    await act(async () => {
      root.unmount();
    });
  });

  it("8) album-mode session forces Advanced even when last-Standard", async () => {
    // Album Master is Advanced-only in v1: even with last-Standard seeded and a
    // clean track, an album-mode session must force Advanced.
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(
      restoredSession(makeSession(CLEAN_SETTINGS, "album")),
    );
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");
    expect(container.querySelector(".std-tiles")).toBeNull();

    await act(async () => {
      root.unmount();
    });
  });

  it("9) back to Standard from Album mode leaves Album and lands in Standard", async () => {
    // Regression: the return door used to only setView("standard") — the
    // Album-only-in-Advanced entry guard re-bounced to Advanced in the same
    // commit and the button visibly did nothing. Returning to Standard must
    // also return the project mode to Track.
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(
      restoredSession(makeSession(CLEAN_SETTINGS, "album")),
    );
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");

    await click(affordance(container)!);

    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    expect(hasSidebar(container)).toBe(false);
    expect(affordanceText(container)).toBe("Advanced");
    // The mode tabs must reflect the implied Album -> Track switch.
    const activeTab = container.querySelector("button.top-tab.is-active");
    expect(activeTab?.textContent).toBe("Track Master");

    await act(async () => {
      root.unmount();
    });
  });
});

describe("welcome hero import funnel", () => {
  it("importing from the hero in an empty Advanced session lands in Standard", async () => {
    // Owner repro 2026-06-12: last session ended in Advanced, app boots
    // empty showing the welcome hero inside the Advanced shell; the hero
    // CTA must funnel into Standard (the default face), not keep Advanced.
    seedViewMode("advanced");
    mocks.api.loadRecentSession.mockResolvedValue(NO_RECENT_SESSION);
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(affordanceText(container)).toBe("‹ Back to Standard");
    });
    expect(hasSidebar(container)).toBe(true);

    // Scoped to the empty-state hero on purpose: since S6.1 (one label for
    // import) the Advanced sidebar footer button carries the same text, and
    // it is the HERO button whose onAdd routes back to Standard.
    const heroImport = container.querySelector<HTMLButtonElement>(
      ".empty-hero-actions button.primary",
    );
    if (!heroImport) throw new Error("empty-state Import audio button not found");
    expect(heroImport.textContent?.trim()).toBe("Import audio");
    await click(heroImport);

    await waitFor(() => {
      expect(affordanceText(container)).toBe("Advanced");
    });
    expect(hasSidebar(container)).toBe(false);
    expect(mocks.open).toHaveBeenCalled();

    await act(async () => {
      root.unmount();
    });
  });
});

describe("App F6 per-track view memory", () => {
  function makeTwoTrackSession(args: {
    aSettings: MasteringSettings;
    bSettings: MasteringSettings;
    viewByTrackId?: Record<string, "standard" | "advanced">;
    selected?: string;
  }): ProjectState {
    const a = makeTrack("track-a", "C:/audio/a.wav");
    const b = makeTrack("track-b", "C:/audio/b.wav");
    return {
      schema_version: 1,
      mode: "track",
      tracks: [a, b],
      track_order: [a.id, b.id],
      track_settings: { [a.id]: args.aSettings, [b.id]: args.bSettings },
      album_intent: null,
      track_override_album: [],
      view_by_track_id: args.viewByTrackId,
      selected_track_id: args.selected ?? a.id,
      last_saved_iso: null,
    };
  }

  function trackPick(container: HTMLElement, name: string): HTMLButtonElement {
    const btn = Array.from(
      container.querySelectorAll<HTMLButtonElement>("button.track-pick"),
    ).find((b) => (b.querySelector(".track-name")?.textContent ?? "").includes(name));
    if (!btn) throw new Error(`track "${name}" not found in the sidebar`);
    return btn;
  }

  it("restores a track's remembered Standard view when switched to in the sidebar", async () => {
    // Both tracks clean; only B remembers Standard. Land in Advanced (returning
    // session), then switch to B — without per-track memory a sidebar switch
    // between clean tracks keeps Advanced, so a flip to Standard proves restore.
    mocks.api.loadRecentSession.mockResolvedValue(
      restoredSession(makeTwoTrackSession({
        aSettings: CLEAN_SETTINGS,
        bSettings: CLEAN_SETTINGS,
        viewByTrackId: { "track-b": "standard" },
        selected: "track-a",
      })),
    );
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });

    await click(trackPick(container, "track-b.wav"));
    await waitFor(() => {
      expect(affordanceText(container)).toBe("Advanced");
    });
    expect(hasSidebar(container)).toBe(false);

    await act(async () => {
      root.unmount();
    });
  });

  it("applies a loaded session's remembered view, overriding the global default", async () => {
    // Global default would be Advanced (seeded last-view + returning session),
    // but the loaded session remembers Standard for the selected track, so the
    // per-track memory must win — proving it round-trips through save/open.
    seedViewMode("advanced");
    mocks.api.loadRecentSession.mockResolvedValue(
      restoredSession(makeTwoTrackSession({
        aSettings: CLEAN_SETTINGS,
        bSettings: CLEAN_SETTINGS,
        viewByTrackId: { "track-a": "standard" },
        selected: "track-a",
      })),
    );
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    expect(affordanceText(container)).toBe("Advanced");
    expect(hasSidebar(container)).toBe(false);

    await act(async () => {
      root.unmount();
    });
  });

  it("a dirty track's forced Advanced does not disturb a sibling's remembered Standard", async () => {
    // B is dirty and selected, so it is force-bounced to Advanced on load. A is
    // clean and remembers Standard. Switching to A restores Standard — proving
    // the dirty bounce never wrote to (clobbered) the remembered-view map.
    mocks.api.loadRecentSession.mockResolvedValue(
      restoredSession(makeTwoTrackSession({
        aSettings: CLEAN_SETTINGS,
        bSettings: DIRTY_SETTINGS,
        viewByTrackId: { "track-a": "standard" },
        selected: "track-b",
      })),
    );
    const { root, container } = await mountApp();

    // Dirty B is force-bounced to Advanced on load (desk visible).
    await waitFor(() => {
      expect(hasSidebar(container)).toBe(true);
    });
    expect(affordanceText(container)).toBe("‹ Back to Standard");

    // A's remembered Standard survived the bounce — switching restores it.
    await click(trackPick(container, "track-a.wav"));
    await waitFor(() => {
      expect(affordanceText(container)).toBe("Advanced");
    });
    expect(hasSidebar(container)).toBe(false);

    await act(async () => {
      root.unmount();
    });
  });
});

describe("App updater toast (Slice 7b)", () => {
  function captureUpdaterFire(): { current: (v: string) => void } {
    const ref: { current: (v: string) => void } = { current: () => {} };
    mocks.onUpdaterAvailable.mockImplementation((handler: (v: string) => void) => {
      ref.current = handler;
      return Promise.resolve(() => {});
    });
    return ref;
  }

  it("shows a one-click install toast on updater:available and installs on click", async () => {
    const fire = captureUpdaterFire();
    const { root, container } = await mountApp();

    // No update toast until the backend emits the event.
    await waitFor(() => {
      expect(affordanceText(container)).toBe("Advanced");
    });
    expect(container.querySelector(".toast-action")).toBeNull();

    await act(async () => {
      fire.current("1.2.3");
    });
    await waitFor(() => {
      expect(container.querySelector(".toast-action")).not.toBeNull();
    });
    const toast = container.querySelector(".toast");
    expect(toast?.textContent).toContain("Update available");
    expect(toast?.textContent).toContain("v1.2.3");
    const action = container.querySelector<HTMLButtonElement>(".toast-action");
    expect(action?.textContent).toBe("Restart to update");
    expect(action?.disabled).toBe(false); // idle -> enabled

    await click(action!);
    expect(mocks.api.installUpdate).toHaveBeenCalledTimes(1);

    await act(async () => {
      root.unmount();
    });
  });

  it("disables install while pending and never double-fires (single-flight)", async () => {
    const fire = captureUpdaterFire();
    const pending = deferred<null>();
    mocks.api.installUpdate.mockReturnValue(pending.promise);
    const { root, container } = await mountApp();
    await act(async () => {
      fire.current("2.0.0");
    });

    const action = container.querySelector<HTMLButtonElement>(".toast-action");
    await click(action!);
    expect(mocks.api.installUpdate).toHaveBeenCalledTimes(1);
    // Installing entered synchronously: the action is disabled before the
    // backend promise settles, so a second click cannot double-install.
    expect(
      container.querySelector<HTMLButtonElement>(".toast-action")?.disabled,
    ).toBe(true);
    await click(container.querySelector<HTMLButtonElement>(".toast-action")!);
    expect(mocks.api.installUpdate).toHaveBeenCalledTimes(1);

    pending.reject(new Error("offline"));
    await waitFor(() => {
      expect(container.textContent).toContain("Update couldn't install");
    });
    await act(async () => {
      root.unmount();
    });
  });

  it("keeps a failed install visible with Retry and Download manually (audit L-03)", async () => {
    const fire = captureUpdaterFire();
    mocks.api.installUpdate.mockRejectedValue(new Error("offline"));
    const { root, container } = await mountApp();
    await act(async () => {
      fire.current("2.0.0");
    });
    await click(container.querySelector<HTMLButtonElement>(".toast-action")!);

    // The failure must NOT clear the notice — it converts to a recovery
    // toast that keeps the version and offers both paths out.
    await waitFor(() => {
      expect(container.textContent).toContain(
        "Update couldn't install. Retry, or download it manually.",
      );
    });
    expect(findButtonByText(container, "Retry")).toBeTruthy();
    expect(findButtonByText(container, "Download manually")).toBeTruthy();

    // Retry fires exactly one new request.
    mocks.api.installUpdate.mockReturnValue(deferred<null>().promise);
    await click(findButtonByText(container, "Retry"));
    expect(mocks.api.installUpdate).toHaveBeenCalledTimes(2);

    await act(async () => {
      root.unmount();
    });
  });

  it("treats an install that returns without restarting as a failure", async () => {
    // install_update resolving means restart() never ran — the backend
    // no-op path. Leaving the toast on 'installing' forever would strand
    // the user; it must land in the same recoverable failed state.
    const fire = captureUpdaterFire();
    mocks.api.installUpdate.mockResolvedValue(null);
    const { root, container } = await mountApp();
    await act(async () => {
      fire.current("2.0.0");
    });
    await click(container.querySelector<HTMLButtonElement>(".toast-action")!);
    await waitFor(() => {
      expect(container.textContent).toContain("Update couldn't install");
    });
    await act(async () => {
      root.unmount();
    });
  });

  it("opens the fixed releases page for manual recovery, and paints the literal URL if the opener fails", async () => {
    const fire = captureUpdaterFire();
    mocks.api.installUpdate.mockRejectedValue(new Error("offline"));
    mocks.api.openReleasePage.mockRejectedValue(new Error("no opener"));
    const { root, container } = await mountApp();
    await act(async () => {
      fire.current("2.0.0");
    });
    await click(container.querySelector<HTMLButtonElement>(".toast-action")!);
    await waitFor(() => {
      expect(container.textContent).toContain("Update couldn't install");
    });

    await click(findButtonByText(container, "Download manually"));
    expect(mocks.api.openReleasePage).toHaveBeenCalledTimes(1);
    // Opener failure keeps the notice AND paints the fixed URL so the user
    // can copy it — the last rung of the recovery ladder.
    await waitFor(() => {
      expect(container.textContent).toContain(
        "https://github.com/DanielKinsner/yes-master/releases",
      );
    });
    await act(async () => {
      root.unmount();
    });
  });

  it("recovers an update latched before the listener attached (audit L-02)", async () => {
    // The backend's startup emit is edge-triggered and can beat React's
    // listener registration — in that case the event never fires at all.
    // The latched version must still surface via the availability query.
    const fire = captureUpdaterFire();
    mocks.api.availableUpdateVersion.mockResolvedValue("2.1.0");
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(container.querySelector(".toast")?.textContent).toContain("2.1.0");
    });

    // Registration must precede the query, or the gap between query and a
    // later emit reopens the missed-event window.
    const registeredAt = mocks.onUpdaterAvailable.mock.invocationCallOrder[0];
    const queriedAt =
      (mocks.api.availableUpdateVersion as Mock).mock.invocationCallOrder[0];
    expect(registeredAt).toBeLessThan(queriedAt);

    // Event + query overlap resolves through the same idempotent setter —
    // never a duplicated notice.
    await act(async () => {
      fire.current("2.1.0");
    });
    expect(container.querySelectorAll(".toast-action").length).toBe(1);

    await act(async () => {
      root.unmount();
    });
  });

  it("dismisses the update toast on close", async () => {
    const fire = captureUpdaterFire();
    const { root, container } = await mountApp();
    await act(async () => {
      fire.current("2.0.0");
    });
    await waitFor(() => {
      expect(container.querySelector(".toast-action")).not.toBeNull();
    });

    const close = container.querySelector<HTMLButtonElement>(".toast .toast-close");
    await click(close!);
    await waitFor(() => {
      expect(container.querySelector(".toast-action")).toBeNull();
    });

    await act(async () => {
      root.unmount();
    });
  });

  it("surfaces a failure even when the installing toast was dismissed mid-flight (review #3)", async () => {
    // The user clicked install, then closed the toast while it ran. The
    // install's OUTCOME is new information — it must not vanish with the
    // dismissal, or a failed install looks like a pending restart forever.
    const fire = captureUpdaterFire();
    const pending = deferred<null>();
    mocks.api.installUpdate.mockReturnValue(pending.promise);
    const { root, container } = await mountApp();
    await act(async () => {
      fire.current("2.0.0");
    });
    await click(container.querySelector<HTMLButtonElement>(".toast-action")!);

    // Dismiss while installing — the toast disappears…
    await click(
      container.querySelector<HTMLButtonElement>(".toast .toast-close")!,
    );
    expect(container.textContent).not.toContain("Update available");

    // …but the rejection still lands in the recoverable failed state.
    await act(async () => {
      pending.reject(new Error("offline"));
    });
    await waitFor(() => {
      expect(container.textContent).toContain("Update couldn't install");
    });
    expect(findButtonByText(container, "Retry")).toBeTruthy();
    expect(findButtonByText(container, "Download manually")).toBeTruthy();

    await act(async () => {
      root.unmount();
    });
  });

  it("surfaces the no-restart no-op path after a mid-flight dismissal too (review #3)", async () => {
    const fire = captureUpdaterFire();
    const pending = deferred<null>();
    mocks.api.installUpdate.mockReturnValue(pending.promise);
    const { root, container } = await mountApp();
    await act(async () => {
      fire.current("2.0.0");
    });
    await click(container.querySelector<HTMLButtonElement>(".toast-action")!);
    await click(
      container.querySelector<HTMLButtonElement>(".toast .toast-close")!,
    );

    // install_update resolving means restart() never ran (backend no-op).
    await act(async () => {
      pending.resolve(null);
    });
    await waitFor(() => {
      expect(container.textContent).toContain("Update couldn't install");
    });

    await act(async () => {
      root.unmount();
    });
  });

  it("never resurrects a dismissed notice when the startup query resolves late (review #8)", async () => {
    // Race: listener registers → event shows the toast → user dismisses →
    // the startup availability query (issued at registration) resolves LAST.
    // The stale reply must not undo the dismissal.
    const fire = captureUpdaterFire();
    const lateQuery = deferred<string | null>();
    mocks.api.availableUpdateVersion.mockReturnValue(lateQuery.promise);
    const { root, container } = await mountApp();

    await act(async () => {
      fire.current("2.0.0");
    });
    await waitFor(() => {
      expect(container.querySelector(".toast-action")).not.toBeNull();
    });
    await click(
      container.querySelector<HTMLButtonElement>(".toast .toast-close")!,
    );
    expect(container.querySelector(".toast-action")).toBeNull();

    await act(async () => {
      lateQuery.resolve("2.0.0");
    });
    expect(container.querySelector(".toast-action")).toBeNull();
    expect(container.textContent).not.toContain("Update available");

    await act(async () => {
      root.unmount();
    });
  });

  it("does not query availability until listener registration has resolved (Task 2 ordering)", async () => {
    // Register FIRST, query second — if the query ever moves ahead of the
    // resolved registration, the missed-event window between them reopens.
    // (The L-02 test above only checks call order; this holds registration
    // unresolved and proves the query genuinely waits on it.)
    const registration = deferred<() => void>();
    mocks.onUpdaterAvailable.mockReturnValue(registration.promise);
    mocks.api.availableUpdateVersion.mockResolvedValue("3.0.0");
    const { root, container } = await mountApp();

    expect(mocks.api.availableUpdateVersion).not.toHaveBeenCalled();

    await act(async () => {
      registration.resolve(() => {});
    });
    await waitFor(() => {
      expect(mocks.api.availableUpdateVersion).toHaveBeenCalledTimes(1);
    });
    await waitFor(() => {
      expect(container.querySelector(".toast")?.textContent).toContain("3.0.0");
    });

    await act(async () => {
      root.unmount();
    });
  });
});

// ---- S6.4 (2026-09-01): "why was my export renamed?" ------------------------
//
// The engine never overwrites: when the chosen file already exists it saves
// to a `__{n}` sibling. That guard is a non-negotiable; what was missing is
// the sentence telling the user it happened, on BOTH receipt surfaces
// (Standard's "Master created" card and the full Advanced receipt).

function makeAnalysis(trackId: string): AnalysisResult {
  return {
    track_id: trackId,
    lufs_integrated: -14,
    lufs_short_term_max: -12,
    true_peak_dbtp: -1.2,
    dynamic_range_lu: 9,
    spectral_balance: { low: 0.33, mid: 0.34, high: 0.33 },
    transient_density: 0.5,
    stereo_width: 0.5,
    recommended_universal: DEFAULT_SETTINGS,
    measured_at_iso: "2026-09-01T00:00:00Z",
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

function makeRenderJob(path: string): RenderJob {
  return {
    id: "render-1",
    job_id: "render-1",
    kind: "master",
    target_tracks: ["restored-1"],
    status: { status: "done" },
    progress: 1,
    started_at_iso: "2026-09-01T00:00:00.000Z",
    output_paths: [path],
    measurements: {
      lufs_integrated: -14,
      true_peak_dbtp: -1,
      dynamic_range_lu: 8,
      sample_rate: 44_100,
      bit_depth: 24,
    },
  };
}

describe("S6.4 — a render saved under a new name says why", () => {
  const CHOSEN = "C:/renders/Song Master.wav";
  const DIVERTED = "C:/renders/Song Master__1.wav";
  const SENTENCE =
    "Saved as Song Master__1.wav — Song Master.wav already existed and was left untouched.";

  async function mountWithAnalyzedTrack(renderedPath: string) {
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(CLEAN_SETTINGS)));
    mocks.api.analyzeTracks.mockResolvedValue([makeAnalysis("restored-1")]);
    mocks.api.runExportChecks.mockResolvedValue([]);
    mocks.save.mockResolvedValue(CHOSEN);
    mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob(renderedPath));
    return mountApp();
  }

  async function createMaster(container: HTMLElement): Promise<void> {
    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    const button = container.querySelector<HTMLButtonElement>(".std-create-master");
    if (!button) throw new Error("Create Master button not found");
    await waitFor(() => {
      expect(button.disabled).toBe(false);
    });
    await click(button);
    await waitFor(() => {
      expect(container.querySelector(".std-export-done")).not.toBeNull();
    });
  }

  it("names the chosen file on both receipt surfaces when never-overwrite diverted", async () => {
    const { root, container } = await mountWithAnalyzedTrack(DIVERTED);

    await createMaster(container);
    expect(mocks.api.renderTrackMaster).toHaveBeenCalledWith(
      "restored-1",
      "C:/audio/restored.wav",
      expect.anything(),
      CHOSEN,
    );
    expect(container.querySelector(".std-export-done")?.textContent).toContain(SENTENCE);

    // Standard hands off to the full receipt in Advanced; the same sentence
    // has to be there too, under "File saved".
    const report = container.querySelector<HTMLButtonElement>(".std-export-done-report");
    if (!report) throw new Error("View full report button not found");
    await click(report);
    await waitFor(() => {
      expect(container.querySelector(".receipt")).not.toBeNull();
    });
    expect(container.querySelector(".receipt")?.textContent).toContain(SENTENCE);

    await act(async () => {
      root.unmount();
    });
  });

  it("says nothing extra when the render landed exactly where the user pointed", async () => {
    const { root, container } = await mountWithAnalyzedTrack(CHOSEN);

    await createMaster(container);
    const card = container.querySelector(".std-export-done")?.textContent ?? "";
    expect(card).toContain("Song Master.wav");
    expect(card).not.toContain("already existed");

    await act(async () => {
      root.unmount();
    });
  });
});

describe("beta-fix S4 — the receipt describes the file that was rendered", () => {
  function twoTrackSession(): ProjectState {
    const a = makeTrack("track-a", "C:/audio/a.wav");
    const b = makeTrack("track-b", "C:/audio/b.wav");
    return {
      schema_version: 1,
      mode: "track",
      tracks: [a, b],
      track_order: [a.id, b.id],
      track_settings: { [a.id]: CLEAN_SETTINGS, [b.id]: CLEAN_SETTINGS },
      album_intent: null,
      track_override_album: [],
      selected_track_id: a.id,
      last_saved_iso: null,
    };
  }

  function buttonWithText(container: HTMLElement, selector: string, text: string) {
    const found = Array.from(container.querySelectorAll<HTMLButtonElement>(selector)).find(
      (b) => (b.textContent ?? "").includes(text),
    );
    if (!found) throw new Error(`${selector} "${text}" not found`);
    return found;
  }

  it("still reports the rendered style and target after the controls and selection change", async () => {
    seedViewMode("standard");
    mocks.api.loadRecentSession.mockResolvedValue(restoredSession(twoTrackSession()));
    mocks.api.analyzeTracks.mockResolvedValue([
      makeAnalysis("track-a"),
      makeAnalysis("track-b"),
    ]);
    mocks.api.runExportChecks.mockResolvedValue([]);
    mocks.save.mockResolvedValue("C:/renders/A Master.wav");
    mocks.api.renderTrackMaster.mockResolvedValue(makeRenderJob("C:/renders/A Master.wav"));
    const { root, container } = await mountApp();

    await waitFor(() => {
      expect(container.querySelector(".std-tiles")).not.toBeNull();
    });
    const create = container.querySelector<HTMLButtonElement>(".std-create-master")!;
    await waitFor(() => {
      expect(create.disabled).toBe(false);
    });
    await click(create);
    await waitFor(() => {
      expect(container.querySelector(".std-export-done")).not.toBeNull();
    });
    const submitted = mocks.api.renderTrackMaster.mock.calls.at(-1)![2] as MasteringSettings;
    expect(submitted.preset).toEqual({ kind: "universal" });

    // After the export: another style, another loudness, another track, back.
    await click(buttonWithText(container, ".std-tile", "Oomph"));
    await click(buttonWithText(container, '[aria-label="Loudness"] button', "High"));
    await click(buttonWithText(container, ".std-track-row", "track-b"));
    await click(buttonWithText(container, ".std-track-row", "track-a"));
    await waitFor(() => {
      expect(container.querySelector(".std-export-done-report")).not.toBeNull();
    });

    await click(container.querySelector<HTMLButtonElement>(".std-export-done-report")!);
    await waitFor(() => {
      expect(container.querySelector(".receipt")).not.toBeNull();
    });
    const receipt = container.querySelector(".receipt")!;
    const style = receipt.querySelector(".receipt-style")?.textContent ?? receipt.textContent ?? "";
    expect(style).toContain("Universal");
    expect(style).not.toContain("Oomph");
    expect(receipt.querySelector(".receipt-target-chip")?.textContent).toBe(
      "Custom · -14.0 LUFS",
    );
    expect(receipt.textContent).toContain("track-a.wav");

    await act(async () => {
      root.unmount();
    });
  });
});
