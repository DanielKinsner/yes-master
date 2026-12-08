// src/lib/eq-response.test.ts
//
// Beta-fix S12: the Visual EQ curve is held to the engine's own filters.
// `src/eq-response-parity.json` is written from the Rust coefficients by
// src-tauri/tests/eq_response_parity.rs.
import { describe, expect, it } from "vitest";

import parity from "../eq-response-parity.json";
import { engineEqCascade, type EqBandId } from "./eq-response";

interface ParityCase {
  name: string;
  sample_rate: number;
  gains_db: Record<EqBandId, number>;
  bands_hz: Record<EqBandId, number>;
  response_db: number[];
}

const anchors = parity.anchors_hz as number[];
const cases = parity.cases as unknown as ParityCase[];

describe("Visual EQ curve = engine filter response (beta-fix S12)", () => {
  it("has the committed parity cases", () => {
    expect(cases.length).toBeGreaterThan(20);
  });

  for (const c of cases) {
    it(`${c.name} at ${c.sample_rate} Hz matches within 0.1 dB`, () => {
      const response = engineEqCascade(c.gains_db, c.bands_hz, c.sample_rate);
      anchors.forEach((hz, i) => {
        expect(Math.abs(response(hz) - c.response_db[i])).toBeLessThan(0.1);
      });
    });
  }

  it("draws the audit's example as the engine plays it, not as a narrow bump", () => {
    const flat = { sub: 0, low: 0, "low-mid": 0, mid: 0, "high-mid": 0, high: 0, sparkle: 0 };
    const bands = {
      sub: 80, low: 200, "low-mid": 400, mid: 1500, "high-mid": 3500, high: 6000, sparkle: 12000,
    };
    const response = engineEqCascade({ ...flat, mid: 6 }, bands, 48_000);
    expect(response(1000)).toBeCloseTo(4.11, 1);
    expect(response(3000)).toBeCloseTo(2.43, 1);
    // An untouched EQ is flat.
    const flatResponse = engineEqCascade(flat, bands, 48_000);
    for (const hz of anchors) expect(flatResponse(hz)).toBe(0);
  });
});
