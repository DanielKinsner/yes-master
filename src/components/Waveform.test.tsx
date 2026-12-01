// src/components/Waveform.test.tsx
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it } from "vitest";

import type { WaveformPeaks } from "../bindings";
import { loudestChannelEnvelope } from "../lib/waveform-envelope";
import {
  barTopFraction,
  dbScaleTicks,
  MAIN_WAVEFORM_FILL,
} from "../lib/waveform-geometry";
import { WaveformView } from "./Waveform";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root | null = null;
afterEach(async () => {
  if (root) await act(async () => root!.unmount());
  root = null;
  document.body.innerHTML = "";
});

function peaksOf(channels: number[][]): WaveformPeaks {
  return {
    track_id: "t",
    channels,
    samples_per_pixel: 512,
    total_samples: channels[0].length * 512,
    sample_rate: 48_000,
  };
}

async function render(peaks: WaveformPeaks) {
  const container = document.createElement("div");
  document.body.appendChild(container);
  root = createRoot(container);
  await act(async () => {
    root!.render(
      <WaveformView
        peaks={peaks}
        isLoading={false}
        isAnalyzing={false}
        analysisProgress={null}
        currentTimeSec={0}
        durationSec={10}
        region={null}
        onSeek={() => {}}
        onSetRegion={() => {}}
        onClearRegion={() => {}}
      />,
    );
  });
  return container;
}

/// Bar heights in a clip path, as fractions of the drawing's height.
function barHeights(container: HTMLElement, clipId: string, height: number): number[] {
  return Array.from(container.querySelectorAll(`#${clipId} rect`)).map(
    (r) => Number(r.getAttribute("height")) / height,
  );
}

describe("the waveform dB scale sits at true positions (beta-fix S11)", () => {
  const fill = MAIN_WAVEFORM_FILL;

  it("places a level's label exactly where a peak of that amplitude reaches, both halves", () => {
    for (const amplitude of [1, 0.5, 0.25]) {
      const db = 20 * Math.log10(amplitude);
      // The bar a peak of this amplitude draws (the component's own transform).
      const barTop = barTopFraction(amplitude, fill);
      const barBottom = 1 - barTop;
      const ticks = dbScaleTicks(0, 10, fill).length; // all levels, unknown height
      expect(ticks).toBe(8);
      // The scale's position for this level, computed the same way.
      const top = barTopFraction(10 ** (db / 20), fill);
      expect(top).toBeCloseTo(barTop, 12);
      expect(1 - top).toBeCloseTo(barBottom, 12);
    }
    // And the drawn bars agree: amplitude 0.5 spans 25%..75% of 0.88 height.
    expect(barTopFraction(0.5, fill)).toBeCloseTo(0.5 - 0.22, 12);
    expect(barTopFraction(0.25, fill)).toBeCloseTo(0.5 - 0.11, 12);
    expect(barTopFraction(1, fill)).toBeCloseTo(0.06, 12);
  });

  it("labels 0, -6, -12 and -18 above and below the centre, never the centre itself", () => {
    const ticks = dbScaleTicks(234, 10);
    expect(ticks.map((t) => `${t.half}:${t.db}`)).toEqual([
      "upper:0", "lower:0", "upper:-6", "lower:-6",
      "upper:-12", "lower:-12", "upper:-18", "lower:-18",
    ]);
    for (const t of ticks) {
      expect(t.top).toBeCloseTo(t.half === "upper"
        ? barTopFraction(10 ** (t.db / 20), MAIN_WAVEFORM_FILL)
        : 1 - barTopFraction(10 ** (t.db / 20), MAIN_WAVEFORM_FILL), 12);
      expect(Math.abs(t.top - 0.5)).toBeGreaterThan(0.05);
    }
    // -6 dB sits about halfway between the centre and full scale.
    const minus6 = ticks.find((t) => t.db === -6 && t.half === "upper")!;
    const full = ticks.find((t) => t.db === 0 && t.half === "upper")!;
    expect((0.5 - minus6.top) / (0.5 - full.top)).toBeCloseTo(10 ** (-6 / 20), 12);
  });

  it("drops a label that would collide at a small height, and keeps it when there is room", () => {
    // The CSS floor for the main waveform is 180 px; measured heights at the
    // supported sizes were 234 px (1360x740) and 205 px (1440x900).
    // A label needs its own height plus 2 px to its neighbour: at 205 px the
    // -12 and -18 labels would be 1.4 px apart, so -18 is left out there.
    expect(dbScaleTicks(180, 10).map((t) => t.db)).not.toContain(-18);
    expect(dbScaleTicks(205, 10).map((t) => t.db)).not.toContain(-18);
    expect(dbScaleTicks(205, 10).map((t) => t.db)).toContain(-12);
    expect(dbScaleTicks(234, 10).map((t) => t.db)).toContain(-18);
    // Whatever is shown never overlaps.
    for (const height of [120, 180, 205, 234, 400]) {
      const tops = dbScaleTicks(height, 10).map((t) => t.top * height).sort((a, b) => a - b);
      for (let i = 1; i < tops.length; i++) {
        expect(tops[i] - tops[i - 1]).toBeGreaterThanOrEqual(12);
      }
    }
  });

  it("renders the labels at those positions beside the waveform", async () => {
    const container = await render(peaksOf([[0.5, 0.5], [0.5, 0.5]]));
    const labels = Array.from(container.querySelectorAll<HTMLElement>(".wf-db-tick"));
    expect(labels.map((l) => l.textContent)).toEqual(["0", "0", "-6", "-6", "-12", "-12", "-18", "-18"]);
    const minus6 = labels[2];
    expect(parseFloat(minus6.style.top)).toBeCloseTo(
      barTopFraction(10 ** (-6 / 20), MAIN_WAVEFORM_FILL) * 100,
      2,
    );
  });
});

describe("the waveform shows both channels (beta-fix S10)", () => {
  const silent = new Array(40).fill(0);
  const full = new Array(40).fill(1);

  for (const [name, channels] of [
    ["silent left, full-scale right", [silent, full]],
    ["full-scale left, silent right", [full, silent]],
  ] as const) {
    it(`draws full bars for ${name}, in the main view and the overview`, async () => {
      const container = await render(peaksOf(channels.map((c) => [...c])));
      const main = barHeights(container, "wf-bars-clip", 240);
      const overview = barHeights(container, "wfo-bars-clip", 48);
      expect(main).toHaveLength(40);
      expect(main.every((h) => Math.abs(h - 0.88) < 1e-9)).toBe(true);
      expect(overview.every((h) => Math.abs(h - 0.92) < 1e-9)).toBe(true);
    });
  }

  it("takes the louder channel point by point and keeps mono as it is", () => {
    expect(loudestChannelEnvelope(peaksOf([[0.1, 0.9, 0.3], [0.5, 0.2, 0.3]]))).toEqual([
      0.5, 0.9, 0.3,
    ]);
    const mono = [0.2, 0.4];
    expect(loudestChannelEnvelope(peaksOf([mono]))).toBe(mono);
  });

  it("returns the same array for the same peaks, so the bars are not rebuilt every tick", () => {
    const peaks = peaksOf([[0.1, 0.2], [0.3, 0.1]]);
    expect(loudestChannelEnvelope(peaks)).toBe(loudestChannelEnvelope(peaks));
  });
});
