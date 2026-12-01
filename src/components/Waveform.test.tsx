// src/components/Waveform.test.tsx
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it } from "vitest";

import type { WaveformPeaks } from "../bindings";
import { loudestChannelEnvelope } from "../lib/waveform-envelope";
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
