// src/App.project-basics.test.tsx
//
// Project basics (owner-approved 2026-12-01, after Ctrl+S): the unsaved-changes
// prompt before Open Project / New project (B2), the window title (B3), and
// Ctrl+O, Ctrl+N and the New project button (B4), on the REAL <App/> with the
// native bridge mocked. Harness copied from App.transitions.test.tsx.

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from "vitest";

import App from "./App";
import { NO_RECENT_SESSION, restoredSession } from "./lib/recent-session";
import type {
  ImportedTrack,
  MasteringSettings,
  ProjectMode,
  ProjectState,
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

beforeEach(() => {
  installTestLocalStorage();
  localStorage.clear();
  resetApiMocks();
});

afterEach(() => {
  document.body.innerHTML = "";
});

// ---- Project basics (owner-approved 2026-12-01) ------------------------------

const OPEN_LABEL = "Open project (.ams.json)";
const NEW_LABEL = "New project — Ctrl+N";

function buttonByLabel(container: HTMLElement, label: string): HTMLButtonElement {
  const button = container.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`);
  if (!button) throw new Error(`button "${label}" not found`);
  return button;
}

function unsavedDialog(): HTMLElement | null {
  return document.querySelector<HTMLElement>('[role="dialog"][aria-label="Unsaved changes"]');
}

function dialogButton(text: string): HTMLButtonElement {
  const dialog = unsavedDialog();
  if (!dialog) throw new Error("Unsaved changes dialog is not open");
  return findButtonByText(dialog, text);
}

function key(target: EventTarget, init: KeyboardEventInit): KeyboardEvent {
  const event = new KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...init });
  target.dispatchEvent(event);
  return event;
}

async function press(target: EventTarget, init: KeyboardEventInit): Promise<KeyboardEvent> {
  let event!: KeyboardEvent;
  await act(async () => {
    event = key(target, init);
  });
  return event;
}

async function settle() {
  await act(async () => {
    await new Promise((resolve) => setTimeout(resolve, 20));
  });
}

/** An App whose project has tracks and no file (the restored session). */
async function mountUnsaved() {
  mocks.api.loadRecentSession.mockResolvedValue(restoredSession(makeSession(CLEAN_SETTINGS)));
  const app = await mountApp();
  await waitFor(() => {
    expect(document.title).toBe("• Untitled — YES Master");
  });
  return app;
}

describe("project basics: the unsaved-changes prompt (B2)", () => {
  it("is not shown when nothing is unsaved: Open goes straight to the picker", async () => {
    const { root, container } = await mountApp();
    try {
      await waitFor(() => {
        expect(document.title).toBe("YES Master");
      });
      mocks.open.mockResolvedValueOnce(null);
      await click(buttonByLabel(container, OPEN_LABEL));
      await settle();
      expect(unsavedDialog()).toBeNull();
      expect(mocks.open).toHaveBeenCalledTimes(1);
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("asks before Open when unsaved; Cancel, Escape and the backdrop do nothing and return focus", async () => {
    const { root, container } = await mountUnsaved();
    try {
      const openButton = buttonByLabel(container, OPEN_LABEL);
      for (const close of ["Cancel", "Escape", "backdrop"] as const) {
        openButton.focus();
        await click(openButton);
        const dialog = unsavedDialog();
        expect(dialog).not.toBeNull();
        expect(dialog!.textContent).toContain(
          "\"Untitled\" has unsaved changes. Save them before you open another project? If you don't, they will be lost.",
        );
        expect(dialog!.contains(document.activeElement)).toBe(true);
        expect(mocks.open).not.toHaveBeenCalled();
        if (close === "Cancel") await click(dialogButton("Cancel"));
        if (close === "Escape") await press(window, { key: "Escape" });
        if (close === "backdrop") await click(dialog!);
        await waitFor(() => {
          expect(unsavedDialog()).toBeNull();
        });
        await waitFor(() => {
          expect(document.activeElement).toBe(openButton);
        });
        expect(mocks.open).not.toHaveBeenCalled();
        expect(mocks.api.saveProject).not.toHaveBeenCalled();
      }
      expect(container.textContent).toContain("restored-1");
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("keeps Tab inside the prompt", async () => {
    const { root, container } = await mountUnsaved();
    try {
      await click(buttonByLabel(container, OPEN_LABEL));
      const dialog = unsavedDialog()!;
      for (const shiftKey of [false, false, false, false, true, true, true, true]) {
        await press(window, { key: "Tab", shiftKey });
        expect(dialog.contains(document.activeElement)).toBe(true);
      }
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("Don't Save goes ahead with Open", async () => {
    const { root, container } = await mountUnsaved();
    try {
      mocks.open.mockResolvedValueOnce(null);
      await click(buttonByLabel(container, OPEN_LABEL));
      await click(dialogButton("Don't Save"));
      await waitFor(() => {
        expect(mocks.open).toHaveBeenCalledTimes(1);
      });
      expect(unsavedDialog()).toBeNull();
      expect(mocks.api.saveProject).not.toHaveBeenCalled();
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("Save saves first (asking for a file when there is none), then opens", async () => {
    const { root, container } = await mountUnsaved();
    try {
      mocks.save.mockResolvedValueOnce("C:/projects/kept.ams.json");
      mocks.open.mockResolvedValueOnce(null);
      await click(buttonByLabel(container, OPEN_LABEL));
      await click(dialogButton("Save"));
      await waitFor(() => {
        expect(mocks.open).toHaveBeenCalledTimes(1);
      });
      expect(mocks.api.saveProject).toHaveBeenCalledWith(
        "C:/projects/kept.ams.json",
        expect.objectContaining({ schema_version: 1 }),
      );
      expect(mocks.api.saveProject.mock.invocationCallOrder[0]).toBeLessThan(
        mocks.open.mock.invocationCallOrder[0],
      );
      expect(unsavedDialog()).toBeNull();
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("a cancelled save stays put: nothing opens", async () => {
    const { root, container } = await mountUnsaved();
    try {
      mocks.save.mockResolvedValueOnce(null);
      await click(buttonByLabel(container, OPEN_LABEL));
      await click(dialogButton("Save"));
      await waitFor(() => {
        expect(unsavedDialog()).toBeNull();
      });
      await settle();
      expect(mocks.open).not.toHaveBeenCalled();
      expect(mocks.api.saveProject).not.toHaveBeenCalled();
      expect(container.textContent).toContain("restored-1");
      expect(document.title).toBe("• Untitled — YES Master");
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("a failed save stays put and shows the error: nothing opens", async () => {
    const { root, container } = await mountUnsaved();
    try {
      mocks.save.mockResolvedValueOnce("C:/projects/kept.ams.json");
      mocks.api.saveProject.mockRejectedValueOnce(new Error("disk full"));
      await click(buttonByLabel(container, OPEN_LABEL));
      await click(dialogButton("Save"));
      await waitFor(() => {
        expect(container.textContent).toContain("disk full");
      });
      await settle();
      expect(unsavedDialog()).toBeNull();
      expect(mocks.open).not.toHaveBeenCalled();
    } finally {
      await act(async () => root.unmount());
    }
  });
});

describe("project basics: Ctrl+O, Ctrl+N and New project (B4)", () => {
  it("the New project button sits with Open and Save, and goes through the prompt", async () => {
    const { root, container } = await mountUnsaved();
    try {
      const newButton = buttonByLabel(container, NEW_LABEL);
      expect(newButton.closest(".top-header-right")).not.toBeNull();
      await click(newButton);
      expect(unsavedDialog()!.textContent).toContain(
        "Save them before you start a new project?",
      );
      await click(dialogButton("Don't Save"));
      await waitFor(() => {
        expect(document.title).toBe("YES Master");
      });
      expect(container.textContent).not.toContain("restored-1");
      expect(container.textContent).toContain("Drop audio. Hear it mastered.");
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("Ctrl+O and Ctrl+N go through the prompt, and are prevented", async () => {
    const { root } = await mountUnsaved();
    try {
      const ctrlO = await press(window, { key: "o", ctrlKey: true });
      expect(ctrlO.defaultPrevented).toBe(true);
      await waitFor(() => {
        expect(unsavedDialog()).not.toBeNull();
      });
      expect(unsavedDialog()!.textContent).toContain("open another project");
      await click(dialogButton("Cancel"));
      await waitFor(() => {
        expect(unsavedDialog()).toBeNull();
      });

      const cmdN = await press(window, { key: "n", metaKey: true });
      expect(cmdN.defaultPrevented).toBe(true);
      await waitFor(() => {
        expect(unsavedDialog()).not.toBeNull();
      });
      expect(unsavedDialog()!.textContent).toContain("start a new project");
      await click(dialogButton("Cancel"));
      expect(mocks.open).not.toHaveBeenCalled();
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("Ctrl+O works from a number box, and does nothing while a modal dialog is open", async () => {
    const { root, container } = await mountUnsaved();
    try {
      const box = document.createElement("input");
      box.type = "number";
      document.body.appendChild(box);
      box.focus();
      await press(box, { key: "o", ctrlKey: true });
      await waitFor(() => {
        expect(unsavedDialog()).not.toBeNull();
      });
      await click(dialogButton("Cancel"));
      await waitFor(() => {
        expect(unsavedDialog()).toBeNull();
      });

      await click(buttonByLabel(container, "Help"));
      expect(document.querySelector('[role="dialog"][aria-modal="true"]')).not.toBeNull();
      const behindModal = await press(window, { key: "o", ctrlKey: true });
      const newBehindModal = await press(window, { key: "n", ctrlKey: true });
      await settle();
      expect(behindModal.defaultPrevented).toBe(true);
      expect(newBehindModal.defaultPrevented).toBe(true);
      expect(unsavedDialog()).toBeNull();
      expect(mocks.open).not.toHaveBeenCalled();
    } finally {
      await act(async () => root.unmount());
    }
  });

  it("with nothing unsaved, Ctrl+O goes straight to the picker", async () => {
    const { root } = await mountApp();
    try {
      await waitFor(() => {
        expect(document.title).toBe("YES Master");
      });
      mocks.open.mockResolvedValueOnce(null);
      await press(window, { key: "o", ctrlKey: true });
      await waitFor(() => {
        expect(mocks.open).toHaveBeenCalledTimes(1);
      });
      expect(unsavedDialog()).toBeNull();
    } finally {
      await act(async () => root.unmount());
    }
  });
});

describe("project basics: the window title (B3)", () => {
  it("follows the project: empty, Untitled with tracks, then the saved file's name", async () => {
    const { root } = await mountUnsaved();
    try {
      expect(document.title).toBe("• Untitled — YES Master");
      mocks.save.mockResolvedValueOnce("C:/projects/My Song.ams.json");
      await press(window, { key: "s", ctrlKey: true });
      await waitFor(() => {
        expect(document.title).toBe("My Song — YES Master");
      });
    } finally {
      await act(async () => root.unmount());
    }
  });
});
