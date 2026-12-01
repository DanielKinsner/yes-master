// src/tryit/engine-wasm.test.ts
//
// Beta-fix S15: runs the COMPILED website engine (src/tryit/engine) and holds
// what it reports to what it returns.
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";

import { initSync, master_standard, measure_loudness } from "./engine/yes_master_web.js";

beforeAll(() => {
  initSync({ module: readFileSync("src/tryit/engine/yes_master_web_bg.wasm") });
});

/// Interleaved 1 kHz sine whose level steps from `firstDb` to `secondDb`
/// dBFS halfway through.
function steppedSine(rate: number, seconds: number, firstDb: number, secondDb: number, channels = 2) {
  const frames = Math.round(rate * seconds);
  const out = new Float32Array(frames * channels);
  for (let n = 0; n < frames; n++) {
    const db = n < frames / 2 ? firstDb : secondDb;
    const s = 10 ** (db / 20) * Math.sin((2 * Math.PI * 1000 * n) / rate);
    for (let c = 0; c < channels; c++) out[channels * n + c] = s;
  }
  return out;
}

/// Master with Universal at 50% to Low (-14 LUFS); return what the engine
/// reports and a fresh measurement of the samples it returned.
function reportedVsMeasured(source: Float32Array, channels: number, rate: number) {
  const [sourceLufs] = measure_loudness(source, channels, rate);
  const render = master_standard(source, channels, rate, "universal", 0.5, -14, sourceLufs, "");
  const reported = { lufs: render.lufs, tp: render.tp };
  const [lufs, tp] = measure_loudness(render.samples(), channels, rate);
  return { reported, measured: { lufs, tp } };
}

describe("the demo reports the loudness of what it returns (beta-fix S15)", () => {
  it("a quiet passage below the meter's floor before the gain: reported equals measured (failed before: -14.00 vs -16.49)", () => {
    // Mono, -62 then -74 dBFS: the quiet half sits under the -70 LUFS
    // absolute gate before the landing gain and is counted after it, so
    // adding the gain to the first reading is wrong.
    const { reported, measured } = reportedVsMeasured(steppedSine(44_100, 5, -62, -74, 1), 1, 44_100);
    expect(Math.abs(reported.lufs - measured.lufs)).toBeLessThan(0.1);
    expect(Math.abs(reported.tp - measured.tp)).toBeLessThan(0.1);
  });

  it("the plan's signal (stereo, -60 then -74 dBFS) also reports what it returns", () => {
    const { reported, measured } = reportedVsMeasured(steppedSine(44_100, 5, -60, -74), 2, 44_100);
    expect(Math.abs(reported.lufs - measured.lufs)).toBeLessThan(0.1);
    expect(Math.abs(reported.tp - measured.tp)).toBeLessThan(0.1);
  });

  it("ordinary material still reports its delivered loudness", () => {
    const { reported, measured } = reportedVsMeasured(steppedSine(48_000, 5, -18, -20), 2, 48_000);
    expect(Math.abs(reported.lufs - measured.lufs)).toBeLessThan(0.1);
  });
});
