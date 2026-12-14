// src/components/StandardView.test.tsx
import { readFileSync } from "node:fs";
import { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  LoudnessSegmented,
  StandardView,
  StyleTiles,
  sourceLufsCopy,
} from "./StandardView";
import type { useTrackMaster } from "../hooks/useTrackMaster";
import type { FirstRunGuide } from "../hooks/useFirstRunGuide";
import type { GuideStep } from "../lib/first-run-guide";
import { standardDeliverySpecLabel } from "../lib/standard-export";

type TM = ReturnType<typeof useTrackMaster>;

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

// StandardView no longer owns the first-run hook (the hint floats at the App
// root now — see useFirstRunGuide.test.tsx). It just consumes a guide prop, so
// mounting it never touches localStorage and needs no per-test storage reset.
afterEach(() => {
  document.body.innerHTML = "";
});

function guideStub(step: GuideStep | null, overrides: Partial<FirstRunGuide> = {}): FirstRunGuide {
  return { step, dismiss: () => {}, noteEnteredAdvanced: () => {}, ...overrides };
}

async function render(node: React.ReactElement) {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const root = createRoot(container);
  await act(async () => { root.render(node); });
  return { container, root };
}

function standardViewSource(): string {
  return readFileSync("src/components/StandardView.tsx", "utf8");
}

describe("StyleTiles", () => {
  it("renders the four reference-4 tiles with labels", async () => {
    const { container, root } = await render(
      <StyleTiles preset={{ kind: "universal" }} onSelect={() => {}} />,
    );
    const text = container.textContent ?? "";
    for (const label of ["Universal", "Clarity", "Tape", "Oomph"]) {
      expect(text).toContain(label);
    }
    await act(async () => root.unmount());
  });

  it("marks the active tile from the current preset", async () => {
    const { container, root } = await render(
      <StyleTiles preset={{ kind: "tape" }} onSelect={() => {}} />,
    );
    const active = container.querySelector(".std-tile.is-active");
    expect(active?.textContent).toContain("Tape");
    await act(async () => root.unmount());
  });

  it("calls onSelect with the mapped preset when a tile is clicked", async () => {
    const onSelect = vi.fn();
    const { container, root } = await render(
      <StyleTiles preset={{ kind: "universal" }} onSelect={onSelect} />,
    );
    const tiles = Array.from(container.querySelectorAll<HTMLButtonElement>(".std-tile"));
    const oomph = tiles.find((t) => t.textContent?.includes("Oomph"))!;
    await act(async () => { oomph.click(); });
    expect(onSelect).toHaveBeenCalledWith({ kind: "oomph" });
    await act(async () => root.unmount());
  });
});

describe("LoudnessSegmented", () => {
  it("renders Low/Medium/High and marks the active step from the LUFS target", async () => {
    const { container, root } = await render(
      <LoudnessSegmented targetLufs={-11} onSelect={() => {}} />,
    );
    const text = container.textContent ?? "";
    for (const label of ["Low", "Medium", "High"]) expect(text).toContain(label);
    const active = container.querySelector(".std-seg-option.is-active");
    expect(active?.textContent).toContain("Medium");
    await act(async () => root.unmount());
  });

  it("calls onSelect with the mapped LUFS target", async () => {
    const onSelect = vi.fn();
    const { container, root } = await render(
      <LoudnessSegmented targetLufs={-14} onSelect={onSelect} />,
    );
    const opts = Array.from(container.querySelectorAll<HTMLButtonElement>(".std-seg-option"));
    const high = opts.find((o) => o.textContent?.includes("High"))!;
    await act(async () => { high.click(); });
    expect(onSelect).toHaveBeenCalledWith(-9);
    await act(async () => root.unmount());
  });
});

function fakeSettings() {
  return {
    preset: { kind: "tape" }, intensity: 0.5,
    eq_sub_db: 0, eq_low_db: 0, eq_low_mid_db: 0, eq_mid_db: 0,
    eq_high_mid_db: 0, eq_high_db: 0, eq_sparkle_db: 0,
    volume_match: false, source_lufs_integrated: null,
    input_gain_db: 0, output_gain_db: 0, delivery_profile: "custom",
    album: null,
    advanced: {
      lufs_offset_db: -11, ceiling_dbtp: -1, width: null, warmth: null,
      presence_air: null, compression_mode: "preset", compression_density: null,
      compression_low_threshold_db: null, compression_low_ratio: null,
      compression_low_attack_ms: null, compression_low_release_ms: null,
      compression_mid_threshold_db: null, compression_mid_ratio: null,
      compression_mid_attack_ms: null, compression_mid_release_ms: null,
      compression_high_threshold_db: null, compression_high_ratio: null,
      compression_high_attack_ms: null, compression_high_release_ms: null,
      compression_link_stereo: null, bit_depth: 24, target_sample_rate: 44_100,
      adaptive_strength: 0.5,
    },
  };
}

function fakeTm(overrides: Partial<TM> = {}): TM {
  const noop = () => {};
  return {
    tracks: [{ id: "t1", path: "C:/a.wav", display_name: "Song.wav", source_format: "wav", duration_seconds: 100 }],
    selectedTrackId: "t1",
    selectedTrack: { id: "t1", path: "C:/a.wav", display_name: "Song.wav", source_format: "wav", duration_seconds: 100 },
    selectedAnalysis: { track_id: "t1", lufs_integrated: -16, true_peak_dbtp: -1.2, dynamic_range_lu: 9 },
    selectedWaveform: undefined,
    selectedSettings: fakeSettings(),
    isAnalyzing: false, isLoadingWaveform: false, analysisProgress: null,
    isExporting: false, isRendering: false, lastExportReceipt: null,
    renderProgress: null,
    transport: { isPlaying: false, currentTimeSec: 0, playbackKind: "master", volumeMatch: false },
    selectedRegion: null,
    setPreset: noop, setIntensity: noop, setLoudnessTarget: noop,
    setPlaybackKind: noop, setVolumeMatch: noop, togglePlay: noop, seek: noop,
    setRegion: noop, clearRegion: noop, openImportDialog: noop, selectTrack: noop,
    reanalyzeTrack: noop, reanalyzeAll: noop,
    exportStandardMaster: noop, clearExportReceipt: noop,
    smartMatch: {
      state: "no_reference", name: null, enabled: true, amount: 0.5,
      line: "Pick a song you want this track to sit next to.",
      partial: false, measuring: false, pending: false, bands: null,
      referenceLoudness: null, atReferenceLoudness: false,
    },
    chooseSmartMatchReference: noop, measureSmartMatchReferenceAgain: noop, applyReferenceLoudness: noop,
    recentSmartMatchReferences: [], applyRecentSmartMatchReference: noop,
    smartMatchEverySong: { others: 0, withReference: 0 }, applySmartMatchReferenceToEverySong: noop, toggleSmartMatch: noop, removeSmartMatchReference: noop,
    ...overrides,
  } as unknown as TM;
}

describe("StandardView", () => {
  it("renders style tiles, an intensity control, loudness steps, and the Create Master CTA", async () => {
    const { container, root } = await render(<StandardView tm={fakeTm()} onEnterAdvanced={() => {}} />);
    const text = container.textContent ?? "";
    expect(text).toContain("Universal");
    expect(text).toContain("Low");
    expect(text).toContain("Create Master");
    await act(async () => root.unmount());
  });

  // 2026-12-11 (owner): Standard always matches at the default amount, so
  // its applied sentence says so. The view the hook hands over is the
  // Advanced one; Standard words its own.
  it("says the Smart Match is at half strength", async () => {
    const line = 'Matching "Ref": cleared 1.2 dB of mud.';
    const band = (correction_db: number) => ({ gap_db: correction_db * 2, correction_db, capped: false });
    const smartMatch = {
      state: "applied", name: "Ref", enabled: true, amount: 0.5, line,
      partial: false, measuring: false, pending: false,
      bands: [0, 0, -1.2, 0, 0, 0].map(band),
      referenceLoudness: null, atReferenceLoudness: false,
    };
    const { container, root } = await render(
      <StandardView tm={fakeTm({ smartMatch } as unknown as Partial<TM>)} onEnterAdvanced={() => {}} />,
    );
    const text = container.textContent ?? "";
    expect(text).toContain('Matching "Ref" at half strength: cleared 1.2 dB of mud.');
    expect(text).not.toContain(line);
    await act(async () => root.unmount());
  });

  it("routes a style click to setPreset", async () => {
    const setPreset = vi.fn();
    const { container, root } = await render(<StandardView tm={fakeTm({ setPreset })} onEnterAdvanced={() => {}} />);
    const tiles = Array.from(container.querySelectorAll<HTMLButtonElement>(".std-tile"));
    await act(async () => { tiles.find((t) => t.textContent?.includes("Clarity"))!.click(); });
    expect(setPreset).toHaveBeenCalledWith({ kind: "clarity" });
    await act(async () => root.unmount());
  });

  it("Create Master triggers exportStandardMaster", async () => {
    const exportStandardMaster = vi.fn();
    const { container, root } = await render(<StandardView tm={fakeTm({ exportStandardMaster })} onEnterAdvanced={() => {}} />);
    const cta = Array.from(container.querySelectorAll<HTMLButtonElement>("button")).find((b) => b.textContent?.includes("Create Master"))!;
    await act(async () => { cta.click(); });
    expect(exportStandardMaster).toHaveBeenCalled();
    await act(async () => root.unmount());
  });
});

describe("intensity zone chips", () => {
  it("renders the five intensityLabel zones with the current zone active", async () => {
    // fakeTm intensity 0.5 -> intensityLabel "Moderate"
    const { container, root } = await render(
      <StandardView tm={fakeTm()} onEnterAdvanced={() => {}} />,
    );
    const chips = Array.from(container.querySelectorAll<HTMLButtonElement>(".std-zone-chip"));
    expect(chips.map((c) => c.textContent)).toEqual([
      "Subtle",
      "Restrained",
      "Moderate",
      "Driving",
      "Aggressive",
    ]);
    const active = chips.filter((c) => c.classList.contains("is-active"));
    expect(active).toHaveLength(1);
    expect(active[0].textContent).toBe("Moderate");
    await act(async () => root.unmount());
  });

  it("routes a zone click to setIntensity with a value inside that zone", async () => {
    const setIntensity = vi.fn();
    const { container, root } = await render(
      <StandardView tm={fakeTm({ setIntensity })} onEnterAdvanced={() => {}} />,
    );
    const chips = Array.from(container.querySelectorAll<HTMLButtonElement>(".std-zone-chip"));
    await act(async () => { chips.find((c) => c.textContent === "Driving")!.click(); });
    expect(setIntensity).toHaveBeenCalledWith(0.8);
    await act(async () => root.unmount());
  });
});

// Pass 4 (2026-08-19): each Standard card carries its own quiet ↺ — Style →
// Universal, Intensity → 50%, Loudness → Low (−14) — disabled when already
// there. Advanced has had per-panel resets all along; Standard only had the
// Change→Advanced hand-off.
describe("Standard per-card reset", () => {
  it("renders a reset on each card, disabled at the card's default", async () => {
    const setPreset = vi.fn();
    const setIntensity = vi.fn();
    const setLoudnessTarget = vi.fn();
    // tape / 0.5 / -11: Style and Loudness are off-default, Intensity is at it.
    const { container, root } = await render(
      <StandardView tm={fakeTm({ setPreset, setIntensity, setLoudnessTarget })} onEnterAdvanced={() => {}} />,
    );
    const byLabel = (l: string) =>
      container.querySelector<HTMLButtonElement>(`button[aria-label="${l}"]`)!;
    expect(byLabel("Reset style to Universal").disabled).toBe(false);
    expect(byLabel("Reset intensity to 50%").disabled).toBe(true);
    expect(byLabel("Reset loudness to Low").disabled).toBe(false);

    await act(async () => { byLabel("Reset style to Universal").click(); });
    expect(setPreset).toHaveBeenCalledWith({ kind: "universal" });
    await act(async () => { byLabel("Reset loudness to Low").click(); });
    expect(setLoudnessTarget).toHaveBeenCalledWith(-14);
    await act(async () => { byLabel("Reset intensity to 50%").click(); });
    expect(setIntensity).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });
});

describe("Standard loudness follows the export recipe (beta-fix S3)", () => {
  function loudnessButtons(container: HTMLElement) {
    return Array.from(
      container.querySelectorAll<HTMLButtonElement>('[aria-label="Loudness"] button'),
    );
  }

  for (const [profile, label] of [
    ["broadcast-us", "Low"],
    ["apple-music", "Low"],
    ["broadcast-eu", "Low"],
  ] as const) {
    it(`lights exactly one button, the target Standard exports, for ${profile}`, async () => {
      const base = fakeSettings();
      const settings = {
        ...base,
        delivery_profile: profile,
        advanced: { ...base.advanced, lufs_offset_db: null as number | null },
      };
      const { container, root } = await render(
        <StandardView
          tm={fakeTm({ selectedSettings: settings } as unknown as Partial<TM>)}
          onEnterAdvanced={() => {}}
        />,
      );
      const pressed = loudnessButtons(container).filter(
        (b) => b.getAttribute("aria-pressed") === "true",
      );
      expect(pressed).toHaveLength(1);
      expect(pressed[0].textContent).toContain(label);
      // At the default, so its reset is disabled, as for a stored Low.
      expect(
        container.querySelector<HTMLButtonElement>('button[aria-label="Reset loudness to Low"]')!
          .disabled,
      ).toBe(true);
      await act(async () => root.unmount());
    });
  }

  it("snaps an off-grid Custom target to the nearest step", async () => {
    const settings = fakeSettings();
    settings.advanced = { ...settings.advanced, lufs_offset_db: -10 };
    const { container, root } = await render(
      <StandardView
        tm={fakeTm({ selectedSettings: settings } as unknown as Partial<TM>)}
        onEnterAdvanced={() => {}}
      />,
    );
    const pressed = loudnessButtons(container).filter(
      (b) => b.getAttribute("aria-pressed") === "true",
    );
    expect(pressed.map((b) => b.textContent)).toEqual([expect.stringContaining("Medium")]);
    await act(async () => root.unmount());
  });
});

describe("sourceLufsCopy", () => {
  it("reads 'close to' within ±1.5 LU of the target (band edges inclusive)", () => {
    expect(sourceLufsCopy(-12.5, -14)).toBe("Source -12.5 LUFS · close to your -14 LUFS target");
    expect(sourceLufsCopy(-14, -14)).toBe("Source -14.0 LUFS · close to your -14 LUFS target");
  });

  it("reads 'quieter than' below the band and 'louder than' above it", () => {
    expect(sourceLufsCopy(-22, -14)).toBe("Source -22.0 LUFS · quieter than your -14 LUFS target");
    expect(sourceLufsCopy(-8, -11)).toBe("Source -8.0 LUFS · louder than your -11 LUFS target");
  });

  it("shows the bare measurement when there is no target", () => {
    expect(sourceLufsCopy(-16.3, null)).toBe("Source -16.3 LUFS");
  });
});

const SECOND_TRACK = {
  id: "t2",
  path: "C:/b.wav",
  display_name: "B-side.wav",
  source_format: "wav",
  duration_seconds: 61,
};

function twoTrackTm(overrides: Partial<TM> = {}): TM {
  const base = fakeTm(overrides);
  return { ...base, tracks: [...base.tracks, SECOND_TRACK] } as TM;
}

describe("TracksRail", () => {
  it("lists every track with index and m:ss duration, marking the selected row", async () => {
    const { container, root } = await render(<StandardView tm={twoTrackTm()} onEnterAdvanced={() => {}} />);
    const rows = Array.from(container.querySelectorAll<HTMLButtonElement>(".std-track-row"));
    expect(rows).toHaveLength(2);
    expect(rows[0].textContent).toContain("01");
    expect(rows[0].textContent).toContain("Song.wav");
    expect(rows[0].textContent).toContain("1:40");
    expect(rows[1].textContent).toContain("02");
    expect(rows[1].textContent).toContain("B-side.wav");
    expect(rows[1].textContent).toContain("1:01");
    expect(rows[0].classList.contains("is-active")).toBe(true);
    expect(rows[1].classList.contains("is-active")).toBe(false);
    await act(async () => root.unmount());
  });

  it("routes a row click to selectTrack with that track's id", async () => {
    const selectTrack = vi.fn();
    const { container, root } = await render(<StandardView tm={twoTrackTm({ selectTrack })} onEnterAdvanced={() => {}} />);
    const rows = Array.from(container.querySelectorAll<HTMLButtonElement>(".std-track-row"));
    await act(async () => { rows[1].click(); });
    expect(selectTrack).toHaveBeenCalledWith("t2");
    await act(async () => root.unmount());
  });

  it("the tracks-rail 'Import audio' button opens the import dialog", async () => {
    const openImportDialog = vi.fn();
    const { container, root } = await render(<StandardView tm={fakeTm({ openImportDialog })} onEnterAdvanced={() => {}} />);
    const add = container.querySelector<HTMLButtonElement>(".std-add-track")!;
    // One name for import everywhere (ship review S6.1): the rail button
    // says the same thing as the empty state and the Advanced sidebar.
    expect(add.textContent?.trim()).toBe("Import audio");
    await act(async () => { add.click(); });
    expect(openImportDialog).toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("status chip is truthful: Analyzing… / Analyzed / Not analyzed (idle dot)", async () => {
    const analyzing = await render(<StandardView tm={fakeTm({ isAnalyzing: true })} onEnterAdvanced={() => {}} />);
    expect(analyzing.container.querySelector(".std-tracks-status")?.textContent).toContain("Analyzing…");
    await act(async () => analyzing.root.unmount());

    const analyzed = await render(<StandardView tm={fakeTm()} onEnterAdvanced={() => {}} />);
    const okChip = analyzed.container.querySelector(".std-tracks-status")!;
    expect(okChip.textContent).toContain("Analyzed");
    expect(okChip.classList.contains("is-idle")).toBe(false);
    await act(async () => analyzed.root.unmount());

    const idle = await render(<StandardView tm={fakeTm({ selectedAnalysis: undefined })} onEnterAdvanced={() => {}} />);
    const idleChip = idle.container.querySelector(".std-tracks-status")!;
    expect(idleChip.textContent).toContain("Not analyzed");
    expect(idleChip.classList.contains("is-idle")).toBe(true);
    await act(async () => idle.root.unmount());
  });

  it("offers re-analysis for an unanalyzed track and keeps Create Master disabled until analysis returns", async () => {
    const reanalyzeTrack = vi.fn();
    const idle = await render(
      <StandardView
        tm={fakeTm({ selectedAnalysis: undefined, reanalyzeTrack })}
        onEnterAdvanced={() => {}}
      />,
    );
    const reanalyze = idle.container.querySelector<HTMLButtonElement>(".std-reanalyze-track")!;
    expect(reanalyze.textContent).toContain("Re-analyze");
    const idleCreate = idle.container.querySelector<HTMLButtonElement>(".std-create-master")!;
    expect(idleCreate.disabled).toBe(true);

    await act(async () => { reanalyze.click(); });
    expect(reanalyzeTrack).toHaveBeenCalledWith("t1");
    await act(async () => idle.root.unmount());

    const analyzed = await render(
      <StandardView tm={fakeTm()} onEnterAdvanced={() => {}} />,
    );
    expect(analyzed.container.querySelector(".std-reanalyze-track")).toBeNull();
    expect(analyzed.container.querySelector<HTMLButtonElement>(".std-create-master")?.disabled).toBe(false);
    await act(async () => analyzed.root.unmount());
  });
});

describe("StandardRightRail", () => {
  it("A/B reflects playbackKind via aria-pressed and routes clicks to setPlaybackKind", async () => {
    const setPlaybackKind = vi.fn();
    const { container, root } = await render(<StandardView tm={fakeTm({ setPlaybackKind })} onEnterAdvanced={() => {}} />);
    const group = container.querySelector(".std-rail-ab")!;
    const buttons = Array.from(group.querySelectorAll<HTMLButtonElement>("button"));
    const original = buttons.find((b) => b.textContent === "Original")!;
    const mastered = buttons.find((b) => b.textContent === "Mastered")!;
    expect(mastered.getAttribute("aria-pressed")).toBe("true");
    expect(original.getAttribute("aria-pressed")).toBe("false");
    await act(async () => { original.click(); });
    expect(setPlaybackKind).toHaveBeenCalledWith("source");
    await act(async () => root.unmount());
  });

  it("disables Mastered until the selected track has analysis", async () => {
    const setPlaybackKind = vi.fn();
    const base = fakeTm();
    const { container, root } = await render(
      <StandardView
        tm={fakeTm({
          selectedAnalysis: undefined,
          transport: {
            ...base.transport,
            playbackKind: "source",
          },
          setPlaybackKind,
        })}
        onEnterAdvanced={() => {}}
      />,
    );
    const mastered = Array.from(
      container.querySelectorAll<HTMLButtonElement>(".std-rail-ab button"),
    ).find((b) => b.textContent === "Mastered")!;

    expect(mastered.disabled).toBe(true);
    expect(mastered.title).toBe("Analyze this track before using Mastered playback.");
    await act(async () => { mastered.click(); });
    expect(setPlaybackKind).not.toHaveBeenCalledWith("master");
    await act(async () => root.unmount());
  });

  it("Volume Match toggle routes to setVolumeMatch with the flipped value", async () => {
    const setVolumeMatch = vi.fn();
    const { container, root } = await render(<StandardView tm={fakeTm({ setVolumeMatch })} onEnterAdvanced={() => {}} />);
    const toggle = container.querySelector<HTMLButtonElement>(".std-volume-match")!;
    expect(toggle.getAttribute("aria-pressed")).toBe("false");
    expect(toggle.title).toBe(
      "Aligns playback loudness for fair tone comparison. Export level is unchanged.",
    );
    await act(async () => { toggle.click(); });
    expect(setVolumeMatch).toHaveBeenCalledWith(true);
    await act(async () => root.unmount());
  });

  it("Delivery 'Change' routes to onEnterAdvanced", async () => {
    const onEnterAdvanced = vi.fn();
    const { container, root } = await render(
      <StandardView tm={fakeTm()} onEnterAdvanced={onEnterAdvanced} />,
    );
    expect(container.textContent).toContain("Create Master writes a WAV file.");
    const change = container.querySelector<HTMLButtonElement>(".std-delivery-change")!;
    await act(async () => { change.click(); });
    expect(onEnterAdvanced).toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("renders the delivery spec from the canonical Standard export recipe", async () => {
    expect(standardViewSource()).not.toContain("44.1 kHz · 24-bit · −1 dBTP");
    const { container, root } = await render(
      <StandardView tm={fakeTm()} onEnterAdvanced={() => {}} />,
    );
    expect(container.querySelector(".std-delivery-spec")?.textContent).toBe(
      standardDeliverySpecLabel(),
    );
    await act(async () => root.unmount());
  });

  it("does not show Advanced-only loop-region hint copy in Standard", async () => {
    const waveform = {
      track_id: "t1",
      channels: [[0.2, 0.4, 0.3]],
      samples_per_pixel: 512,
      total_samples: 1536,
      sample_rate: 44_100,
    };
    const { container, root } = await render(
      <StandardView
        tm={fakeTm({ selectedWaveform: waveform, selectedRegion: { start_sec: 0.005, end_sec: 0.02 } } as Partial<TM>)}
        onEnterAdvanced={() => {}}
      />,
    );
    expect(container.textContent).not.toContain("Shift+drag");
    expect(container.querySelector(".wf-region-group")).toBeNull();
    await act(async () => root.unmount());
  });

  it("hero subtitle derives the LUFS qualifier from measurement vs target", async () => {
    // fakeTm: source -16 LUFS, delivery_profile "custom" -> target -11 => quieter.
    const { container, root } = await render(<StandardView tm={fakeTm()} onEnterAdvanced={() => {}} />);
    expect(container.querySelector(".std-source")?.textContent).toBe(
      "Source -16.0 LUFS · quieter than your -11 LUFS target",
    );
    await act(async () => root.unmount());
  });

  it("hero subtitle says 'not analyzed yet' instead of claiming analysis is running", async () => {
    const { container, root } = await render(
      <StandardView tm={fakeTm({ selectedAnalysis: undefined })} onEnterAdvanced={() => {}} />,
    );
    expect(container.querySelector(".std-source")?.textContent).toBe(
      "Source not analyzed yet",
    );
    await act(async () => root.unmount());
  });

  it("shows real render progress while creating a master and hides it when progress is null", async () => {
    const busy = await render(
      <StandardView
        tm={fakeTm({
          isRendering: true,
          renderProgress: { job_id: "render-job-1", kind: "master", fraction: 0.4 },
        })}
        onEnterAdvanced={() => {}}
      />,
    );
    const label = busy.container.querySelector(".std-render-progress-label");
    expect(label?.textContent).toContain("Master render 40%");
    const bar = busy.container.querySelector<HTMLElement>(".std-render-progress [role='progressbar']");
    expect(bar?.getAttribute("aria-valuenow")).toBe("40");
    expect(bar?.querySelector<HTMLElement>(".std-render-progress-fill")?.style.width).toBe("40%");
    await act(async () => busy.root.unmount());

    const idle = await render(
      <StandardView
        tm={fakeTm({ isRendering: true, renderProgress: null })}
        onEnterAdvanced={() => {}}
      />,
    );
    expect(idle.container.querySelector(".std-render-progress")).toBeNull();
    await act(async () => idle.root.unmount());
  });

  it("shows render progress during EXPORT (isExporting), not just preview render", async () => {
    const exporting = await render(
      <StandardView
        tm={fakeTm({
          isExporting: true,
          renderProgress: { job_id: "render-job-1", kind: "master", fraction: 0.6 },
        })}
        onEnterAdvanced={() => {}}
      />,
    );
    const label = exporting.container.querySelector(".std-render-progress-label");
    expect(label?.textContent).toContain("Master render 60%");
    const bar = exporting.container.querySelector<HTMLElement>(
      ".std-render-progress [role='progressbar']",
    );
    expect(bar?.getAttribute("aria-valuenow")).toBe("60");
    expect(bar?.querySelector<HTMLElement>(".std-render-progress-fill")?.style.width).toBe("60%");
    await act(async () => exporting.root.unmount());
  });
});

describe("first-run guide pulse", () => {
  // StandardView no longer renders the hint copy — it floats at the App root
  // (FirstRunOverlay). What StandardView still owns is the Mastered-button
  // pulse, driven straight off the guide.step prop. The hook's behaviour
  // (when a step is null, storage, dismissal) is covered in
  // hooks/useFirstRunGuide.test.tsx.
  function freshTm(overrides: Partial<TM> = {}): TM {
    return fakeTm({
      transport: { isPlaying: false, currentTimeSec: 0, playbackKind: "source", volumeMatch: false },
      ...overrides,
    } as Partial<TM>);
  }

  function masteredBtn(container: HTMLElement): HTMLButtonElement {
    return Array.from(
      container.querySelectorAll<HTMLButtonElement>(".std-rail-ab button"),
    ).find((b) => b.textContent === "Mastered")!;
  }

  it("pulses the Mastered A/B on the flip step and renders no inline chip", async () => {
    const { container, root } = await render(
      <StandardView tm={freshTm()} guide={guideStub("flip")} onEnterAdvanced={() => {}} />,
    );
    expect(masteredBtn(container).classList.contains("guide-pulse")).toBe(true);
    // The hint copy moved out of the rails into the App-root overlay.
    expect(container.querySelector(".hint-chip")).toBeNull();
    await act(async () => root.unmount());
  });

  it("does not pulse once the guide has no active step", async () => {
    const { container, root } = await render(
      <StandardView tm={freshTm()} guide={guideStub(null)} onEnterAdvanced={() => {}} />,
    );
    expect(masteredBtn(container).classList.contains("guide-pulse")).toBe(false);
    await act(async () => root.unmount());
  });
});

describe("first-run guide wiring", () => {
  function freshTm(overrides: Partial<TM> = {}): TM {
    return fakeTm({
      transport: { isPlaying: false, currentTimeSec: 0, playbackKind: "source", volumeMatch: false },
      ...overrides,
    } as Partial<TM>);
  }

  // Step progression (flip → send-off → advanced) is the hook's job, now
  // covered in hooks/useFirstRunGuide.test.tsx. StandardView's contribution is
  // the wiring: entering Advanced from the rail must both switch views and
  // finish the guide via the prop's noteEnteredAdvanced (the hook persists
  // "done" inside it).
  it("the rail Change button enters Advanced AND finishes the guide", async () => {
    const onEnterAdvanced = vi.fn();
    const noteEnteredAdvanced = vi.fn();
    const { container, root } = await render(
      <StandardView
        tm={freshTm()}
        guide={guideStub("advanced", { noteEnteredAdvanced })}
        onEnterAdvanced={onEnterAdvanced}
      />,
    );
    const change = container.querySelector<HTMLButtonElement>(".std-delivery-change")!;
    await act(async () => { change.click(); });
    expect(noteEnteredAdvanced).toHaveBeenCalledOnce();
    expect(onEnterAdvanced).toHaveBeenCalledOnce();
    await act(async () => root.unmount());
  });
});

describe("Standard tracks rail remove", () => {
  it("each row has a remove control routed to removeTrack", async () => {
    const removeTrack = vi.fn();
    const { container, root } = await render(
      <StandardView tm={fakeTm({ removeTrack } as Partial<TM>)} onEnterAdvanced={() => {}} />,
    );
    const btn = container.querySelector<HTMLButtonElement>(".std-track-remove");
    expect(btn).not.toBeNull();
    await act(async () => { btn!.click(); });
    expect(removeTrack).toHaveBeenCalledWith("t1");
    await act(async () => root.unmount());
  });
});

describe("Standard export receipt", () => {
  function exportedTm(overrides: Partial<TM> = {}): TM {
    return fakeTm({
      lastExportReceipt: {
        trackId: "t1",
        outputPath: "C:/renders/Song Master.wav",
        checks: [],
        kind: "track",
        job: { measurements: { lufs_integrated: -14.1 } },
      },
      ...overrides,
    } as unknown as Partial<TM>);
  }

  it("shows a success card with file name and landed LUFS after a clean export", async () => {
    const { container, root } = await render(
      <StandardView tm={exportedTm()} onEnterAdvanced={() => {}} />,
    );
    const card = container.querySelector(".std-export-done");
    expect(card?.textContent).toContain("Master created");
    expect(card?.textContent).toContain("Song Master.wav");
    expect(card?.textContent).toContain("-14.1 LUFS");
    await act(async () => root.unmount());
  });

  it("says why the master was saved under a new name, and stays silent otherwise", async () => {
    // S6.4 (2026-09-01): never-overwrite diverted the write to a __n sibling.
    const renamed = await render(
      <StandardView
        tm={exportedTm({
          lastExportReceipt: {
            trackId: "t1",
            outputPath: "C:/renders/Song Master__1.wav",
            checks: [],
            kind: "track",
            job: { measurements: { lufs_integrated: -14.1 } },
            divertedFrom: "C:/renders/Song Master.wav",
          },
        } as unknown as Partial<TM>)}
        onEnterAdvanced={() => {}}
      />,
    );
    expect(renamed.container.querySelector(".std-export-done")?.textContent).toContain(
      "Saved as Song Master__1.wav — Song Master.wav already existed and was left untouched.",
    );
    await act(async () => renamed.root.unmount());

    const plain = await render(
      <StandardView tm={exportedTm()} onEnterAdvanced={() => {}} />,
    );
    expect(plain.container.querySelector(".std-export-done")?.textContent).not.toContain(
      "already existed",
    );
    await act(async () => plain.root.unmount());
  });

  // U10(b) — "receipt actions resolve to the actual output". Standard's done
  // card is the only receipt most Standard users ever see, and its Show file
  // button was untested: nothing proved it opened the file just written rather
  // than a stale or reconstructed path.
  it("'Show file' opens the exact path this receipt recorded", async () => {
    const { api } = await import("../lib/api");
    const openOutput = vi
      .spyOn(api, "openOutput")
      .mockResolvedValue(undefined as never);
    const { container, root } = await render(
      <StandardView tm={exportedTm()} onEnterAdvanced={() => {}} />,
    );
    const showFile = container.querySelector<HTMLButtonElement>(
      ".std-export-done-open",
    )!;
    expect(showFile.textContent).toContain("Show file");
    await act(async () => {
      showFile.click();
    });
    expect(openOutput).toHaveBeenCalledTimes(1);
    expect(openOutput).toHaveBeenCalledWith("C:/renders/Song Master.wav");
    openOutput.mockRestore();
    await act(async () => root.unmount());
  });

  it("'View full report' affordance hands off to Advanced (where the full receipt renders)", async () => {
    const onEnterAdvanced = vi.fn();
    const { container, root } = await render(
      <StandardView tm={exportedTm()} onEnterAdvanced={onEnterAdvanced} />,
    );
    const report = container.querySelector<HTMLButtonElement>(".std-export-done-report")!;
    expect(report.textContent).toContain("View full report");
    await act(async () => { report.click(); });
    expect(onEnterAdvanced).toHaveBeenCalledOnce();
    await act(async () => root.unmount());
  });

  it("shows no success card for an invalid render (hard-stop alert owns the slot)", async () => {
    const tm = exportedTm({
      lastExportReceipt: {
        trackId: "t1",
        outputPath: "C:/renders/Song Master.wav",
        checks: [{ code: "non_finite", level: "critical", message: "Render produced non-finite samples" }],
        kind: "track",
        job: { measurements: null },
      },
    } as unknown as Partial<TM>);
    const { container, root } = await render(
      <StandardView tm={tm} onEnterAdvanced={() => {}} />,
    );
    expect(container.querySelector(".std-export-done")).toBeNull();
    expect(container.textContent).toContain("re-render");
    await act(async () => root.unmount());
  });

  it("ignores receipts that belong to a different selected track", async () => {
    const tm = exportedTm({
      lastExportReceipt: {
        trackId: "other-track",
        outputPath: "C:/renders/Other Song.wav",
        checks: [{ code: "non_finite", level: "critical", message: "Other render failed" }],
        kind: "track",
        job: { measurements: null },
      },
    } as unknown as Partial<TM>);
    const { container, root } = await render(
      <StandardView tm={tm} onEnterAdvanced={() => {}} />,
    );
    expect(container.querySelector(".std-export-done")).toBeNull();
    expect(container.textContent).not.toContain("Other Song.wav");
    expect(container.textContent).not.toContain("Other render failed");
    await act(async () => root.unmount());
  });
});

describe("Smart Match row in Standard (plan Slice 7)", () => {
  it("sits under Loudness in the right column and routes its controls", async () => {
    const chooseSmartMatchReference = vi.fn();
    const { container, root } = await render(
      <StandardView tm={fakeTm({ chooseSmartMatchReference })} onEnterAdvanced={() => {}} />,
    );
    const side = container.querySelector(".std-pair-side");
    expect(side?.querySelector(".std-step-loudness")).not.toBeNull();
    const row = side?.querySelector(".std-smart-match .smart-match-row");
    expect(row).not.toBeNull();
    // Loudness first, then Smart Match.
    expect(side?.lastElementChild?.classList.contains("std-smart-match")).toBe(true);
    // The invitation, then Standard's note on its own line (owner-approved
    // 2026-12-08): the row sits in the Loudness step, and it matches tone.
    expect(row?.querySelector('[role="status"]')?.textContent).toBe(
      "Pick a song you want this track to sit next to." +
        "Matches tone. Loudness stays at your Loudness choice.",
    );
    expect(row?.querySelector(".smart-match-note")?.textContent).toBe(
      "Matches tone. Loudness stays at your Loudness choice.",
    );
    await act(async () => {
      row?.querySelector<HTMLButtonElement>(".smart-match-choose")?.click();
    });
    expect(chooseSmartMatchReference).toHaveBeenCalledTimes(1);
    // Standard shows no strip and no amount slider: those are Advanced.
    expect(container.querySelector(".smart-match-strip")).toBeNull();
    expect(container.querySelector('input[aria-label="Match amount"]')).toBeNull();
    await act(async () => root.unmount());
  });

  it("routes the switch and remove with a reference chosen", async () => {
    const toggleSmartMatch = vi.fn();
    const removeSmartMatchReference = vi.fn();
    const smartMatch = {
      state: "applied", name: "Reference", enabled: true, amount: 0.5,
      line: 'Matching "Reference": cleared 1.2 dB of mud.',
      partial: false, measuring: false, pending: false, bands: null,
      referenceLoudness: null, atReferenceLoudness: false,
    };
    const { container, root } = await render(
      <StandardView
        tm={fakeTm({ smartMatch, toggleSmartMatch, removeSmartMatchReference } as Partial<TM>)}
        onEnterAdvanced={() => {}}
      />,
    );
    await act(async () => {
      container.querySelector<HTMLButtonElement>('.std-smart-match [role="switch"]')?.click();
    });
    await act(async () => {
      container.querySelector<HTMLButtonElement>('.std-smart-match [aria-label="Remove reference"]')?.click();
    });
    expect(toggleSmartMatch).toHaveBeenCalledTimes(1);
    expect(removeSmartMatchReference).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });
});

// 2026-12-11, follow-ups step 7a: the reference's loudness in Standard.
describe("Standard and the reference's loudness", () => {
  const applied = (referenceLoudness: number | "unmeasured" | null) => ({
    state: "applied", name: "Ref", enabled: true, amount: 0.5,
    line: 'Matching "Ref": cleared 1.2 dB of mud.',
    partial: false, measuring: false, pending: false, bands: null,
    referenceLoudness, atReferenceLoudness: false,
  });

  it("marks the Loudness choice closest to the reference, and shows the line without a button", async () => {
    const { container, root } = await render(
      <StandardView
        tm={fakeTm({ smartMatch: applied(-8.27) } as unknown as Partial<TM>)}
        onEnterAdvanced={() => {}}
      />,
    );
    const marks = Array.from(container.querySelectorAll(".std-seg-closest"));
    expect(marks).toHaveLength(1);
    expect(marks[0].textContent).toBe("closest to your reference");
    expect(marks[0].closest(".std-seg-option")?.querySelector(".std-seg-label")?.textContent).toBe("High");
    // A mark, not a choice: the song's own Loudness (the fixture's Medium)
    // stays where it is.
    expect(container.querySelector(".std-seg-option.is-active .std-seg-label")?.textContent).toBe("Medium");
    expect(container.querySelector(".std-smart-match .smart-match-reference-loudness")?.textContent).toBe(
      "Your reference: −8.3 LUFS",
    );
    expect(container.querySelector(".smart-match-use-loudness")).toBeNull();
    await act(async () => root.unmount());
  });

  it("marks nothing for a reference with no loudness, and Measure again goes to the hook", async () => {
    const measureSmartMatchReferenceAgain = vi.fn();
    const { container, root } = await render(
      <StandardView
        tm={fakeTm({ smartMatch: applied("unmeasured"), measureSmartMatchReferenceAgain } as unknown as Partial<TM>)}
        onEnterAdvanced={() => {}}
      />,
    );
    expect(container.querySelector(".std-seg-closest")).toBeNull();
    const button = container.querySelector<HTMLButtonElement>(".std-smart-match button.smart-match-measure-again")!;
    expect(button.textContent).toBe("Measure again");
    await act(async () => button.click());
    expect(measureSmartMatchReferenceAgain).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });

  it("marks nothing without a reference", async () => {
    const { container, root } = await render(<StandardView tm={fakeTm()} onEnterAdvanced={() => {}} />);
    expect(container.querySelector(".std-seg-closest")).toBeNull();
    expect(container.querySelector(".smart-match-reference-loudness")).toBeNull();
    await act(async () => root.unmount());
  });
});
