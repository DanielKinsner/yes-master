// src/tryit/volume-match.test.ts
//
// Beta-fix S16: Volume Match plays both sides at a level both can reach.
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";

import { initSync, master_standard, measure_loudness } from "./engine/yes_master_web.js";
import type { Measurement } from "./processing";
import { volumeMatchGains } from "./volume-match";

const db = (gain: number) => 20 * Math.log10(gain);

describe("the shared level (beta-fix S16)", () => {
  it("is off, or unmeasurable on either side: both play as they are", () => {
    const ok = { lufs: -14, tp: -1 };
    expect(volumeMatchGains(ok, ok, false)).toEqual([1, 1]);
    expect(volumeMatchGains(null, ok, true)).toEqual([1, 1]);
    expect(volumeMatchGains({ lufs: -80, tp: -60 }, ok, true)).toEqual([1, 1]);
    expect(volumeMatchGains(ok, { lufs: Number.NaN, tp: -1 }, true)).toEqual([1, 1]);
  });

  it("ordinary case: the original is lifted to its own headroom and the master meets it (unchanged)", () => {
    // Original -18 LUFS peaking at -3 dBTP can rise 2 dB to -16 LUFS. The
    // master at -11 LUFS is turned down 5 dB to meet it.
    const [original, master] = volumeMatchGains({ lufs: -18, tp: -3 }, { lufs: -11, tp: -1 }, true);
    expect(db(original)).toBeCloseTo(2, 6);
    expect(db(master)).toBeCloseTo(-5, 6);
  });

  it("when the master cannot reach the original's lift, the master sets the level", () => {
    // Original could rise to -1.2 LUFS; the master (-9 LUFS, -3.14 dBTP) can
    // only rise 2.14 dB, to -6.86 LUFS. Both play at -6.86.
    const source = { lufs: -6.2, tp: -6.0 };
    const output = { lufs: -9.0, tp: -3.14 };
    const [original, master] = volumeMatchGains(source, output, true);
    expect(source.lufs + db(original)).toBeCloseTo(-6.86, 6);
    expect(output.lufs + db(master)).toBeCloseTo(-6.86, 6);
  });

  it("never lifts a side past -1 dBTP, and always lands both sides on one level", () => {
    for (let sl = -40; sl <= -4; sl += 3) for (let st = -20; st <= 0; st += 2.5)
      for (let ol = -20; ol <= -6; ol += 2) for (let ot = -12; ot <= -0.5; ot += 1.5) {
        const source = { lufs: sl, tp: st };
        const output = { lufs: ol, tp: ot };
        const [g0, g1] = volumeMatchGains(source, output, true);
        expect(source.lufs + db(g0)).toBeCloseTo(output.lufs + db(g1), 6);
        for (const [m, g] of [[source, g0], [output, g1]] as const) {
          if (db(g) > 0) expect(m.tp + db(g)).toBeLessThanOrEqual(-1 + 1e-9);
        }
      }
  });
});

// ---------------------------------------------------------------------------
// Through the compiled website engine, measuring what each side would play.
// ---------------------------------------------------------------------------

beforeAll(() => {
  initSync({ module: readFileSync("src/tryit/engine/yes_master_web_bg.wasm") });
});

const RATE = 44_100;

/** Stereo 1 kHz sine at `firstDb` then `secondDb` dBFS (the audit's two-level case). */
function twoLevelSine(seconds: number, firstDb: number, secondDb: number) {
  const frames = Math.round(RATE * seconds);
  const out = new Float32Array(frames * 2);
  for (let n = 0; n < frames; n++) {
    const s = 10 ** ((n < frames / 2 ? firstDb : secondDb) / 20) * Math.sin((2 * Math.PI * 1000 * n) / RATE);
    out[2 * n] = s;
    out[2 * n + 1] = s;
  }
  return out;
}

/** Deterministic music-like stereo material: a decaying low "kick" every half
 *  second, a three-note chord, and quiet noise, around -20 LUFS. */
function ordinaryMaterial(seconds: number) {
  const frames = Math.round(RATE * seconds);
  const out = new Float32Array(frames * 2);
  let seed = 12345;
  const noise = () => ((seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32) * 2 - 1;
  for (let n = 0; n < frames; n++) {
    const t = n / RATE;
    const beat = t % 0.5;
    const kick = Math.exp(-beat * 18) * Math.sin(2 * Math.PI * 55 * beat);
    const chord = (Math.sin(2 * Math.PI * 220 * t) + Math.sin(2 * Math.PI * 277.2 * t) + Math.sin(2 * Math.PI * 329.6 * t)) / 3;
    const air = noise();
    out[2 * n] = 0.18 * kick + 0.06 * chord + 0.01 * air;
    out[2 * n + 1] = 0.18 * kick + 0.05 * chord + 0.01 * noise();
  }
  return out;
}

const scaled = (x: Float32Array, gain: number) => x.map((v) => v * gain);

/** Master like the demo's worker, then play both sides through Volume Match. */
function played(source: Float32Array, style: string, target: number) {
  const [lufs, tp] = measure_loudness(source, 2, RATE);
  const sourceMeasure: Measurement = { lufs, tp };
  const render = master_standard(source, 2, RATE, style, 0.5, target, lufs, "");
  const output: Measurement = { lufs: render.lufs, tp: render.tp };
  const mastered = render.samples();
  const [g0, g1] = volumeMatchGains(sourceMeasure, output, true);
  const [originalLufs, originalTp] = measure_loudness(scaled(source, g0), 2, RATE);
  const [masteredLufs, masteredTp] = measure_loudness(scaled(mastered, g1), 2, RATE);
  return { sourceMeasure, originalGainDb: db(g0), originalLufs, originalTp, masteredLufs, masteredTp };
}

describe("Volume Match on rendered audio (beta-fix S16)", () => {
  it.each([-14, -11, -9])(
    "the audit's two-level 1 kHz tone with Oomph at %d LUFS plays both sides within 0.1 LU (was 5.65 LU apart)",
    (target) => {
      const p = played(twoLevelSine(6, -6, -20), "oomph", target);
      expect(Math.abs(p.originalLufs - p.masteredLufs)).toBeLessThan(0.1);
      expect(p.originalTp).toBeLessThanOrEqual(-1 + 0.05);
      expect(p.masteredTp).toBeLessThanOrEqual(-1 + 0.05);
    },
  );

  it.each([
    ["universal", -14],
    ["universal", -9],
    ["oomph", -11],
  ])("ordinary material with %s at %d LUFS stays matched", (style, target) => {
    const p = played(ordinaryMaterial(8), style as string, target as number);
    expect(Math.abs(p.originalLufs - p.masteredLufs)).toBeLessThan(0.1);
    // The original is never lifted past its own -1 dBTP headroom.
    expect(p.originalGainDb).toBeLessThanOrEqual(-1 - p.sourceMeasure.tp + 1e-4);
    expect(p.originalTp).toBeLessThanOrEqual(-1 + 0.05);
    expect(p.masteredTp).toBeLessThanOrEqual(-1 + 0.05);
  });
});
