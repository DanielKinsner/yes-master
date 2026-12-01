// The user EQ's real magnitude response (beta-fix S12).
//
// The Visual EQ used to draw a Gaussian per peak band and a logistic curve per
// shelf, much narrower than the engine's filters: +6 dB at 1.5 kHz (48 kHz)
// really lifts 1 kHz by 4.11 dB and 3 kHz by 2.43 dB, and the graph showed
// +0.43 and +0.003 dB. This module mirrors the engine instead:
//
// - each band is the same RBJ-cookbook biquad the chain builds in
//   `ChainCoeffs::from_settings` (src-tauri/src/dsp.rs): peaking Q 0.8 / 0.9,
//   shelves slope 0.7, at the band's frequency clamped into its range;
// - the same gain sanitizing (non-finite or |gain| < 1e-4 dB is a no-op,
//   ±48 dB clamp) and the same Nyquist guard (frequency <= 0.45 * rate);
// - the bands are cascaded, so their dB responses add.
//
// `src/eq-response-parity.json` is written from the engine's own
// coefficients by `src-tauri/tests/eq_response_parity.rs`; the frontend test
// holds this module to it within 0.1 dB.

import { EQ_BAND_DEFAULTS, EQ_BAND_RANGES, type EqBandFrequencies } from "../bindings";

export type EqBandId = "sub" | "low" | "low-mid" | "mid" | "high-mid" | "high" | "sparkle";

type EqShape =
  | { kind: "peak"; q: number }
  | { kind: "low-shelf"; slope: number }
  | { kind: "high-shelf"; slope: number };

/// Filter type, Q and slope of each user band, as in `from_settings`.
export const ENGINE_EQ_BANDS: Readonly<Record<EqBandId, EqShape>> = {
  sub: { kind: "peak", q: 0.8 },
  low: { kind: "low-shelf", slope: 0.7 },
  "low-mid": { kind: "peak", q: 0.9 },
  mid: { kind: "peak", q: 0.8 },
  "high-mid": { kind: "peak", q: 0.9 },
  high: { kind: "high-shelf", slope: 0.7 },
  sparkle: { kind: "high-shelf", slope: 0.7 },
};

export const BAND_HZ_KEY: Readonly<Record<EqBandId, keyof EqBandFrequencies>> = {
  sub: "sub_hz",
  low: "low_hz",
  "low-mid": "low_mid_hz",
  mid: "mid_hz",
  "high-mid": "high_mid_hz",
  high: "high_hz",
  sparkle: "sparkle_hz",
};

/// The rate the curve is drawn at when the track's rate is unknown.
export const DEFAULT_EQ_SAMPLE_RATE = 48_000;

interface Biquad {
  b0: number;
  b1: number;
  b2: number;
  a1: number;
  a2: number;
}

const IDENTITY: Biquad = { b0: 1, b1: 0, b2: 0, a1: 0, a2: 0 };

function sanitizeGainDb(gainDb: number): number | null {
  if (!Number.isFinite(gainDb)) return null;
  const clamped = Math.max(-48, Math.min(48, gainDb));
  return Math.abs(clamped) < 1e-4 ? null : clamped;
}

function nyquistSafeHz(sampleRate: number, hz: number): number | null {
  if (!Number.isFinite(sampleRate) || sampleRate <= 0 || !Number.isFinite(hz) || hz <= 0) {
    return null;
  }
  return Math.min(hz, sampleRate * 0.45);
}

function clampBandHz(id: EqBandId, hz: number): number {
  const key = BAND_HZ_KEY[id];
  const [lo, hi] = EQ_BAND_RANGES[key];
  return Number.isFinite(hz) ? Math.max(lo, Math.min(hi, hz)) : EQ_BAND_DEFAULTS[key];
}

function bandBiquad(id: EqBandId, sampleRate: number, bandHz: number, gainDb: number): Biquad {
  const gain = sanitizeGainDb(gainDb);
  const hz = nyquistSafeHz(sampleRate, clampBandHz(id, bandHz));
  if (gain === null || hz === null) return IDENTITY;
  const shape = ENGINE_EQ_BANDS[id];
  const a = 10 ** (gain / 40);
  const omega = (2 * Math.PI * hz) / sampleRate;
  const cos = Math.cos(omega);
  const sin = Math.sin(omega);
  if (shape.kind === "peak") {
    const alpha = sin / (2 * shape.q);
    const a0 = 1 + alpha / a;
    return {
      b0: (1 + alpha * a) / a0,
      b1: (-2 * cos) / a0,
      b2: (1 - alpha * a) / a0,
      a1: (-2 * cos) / a0,
      a2: (1 - alpha / a) / a0,
    };
  }
  const alpha = (sin / 2) * Math.sqrt((a + 1 / a) * (1 / shape.slope - 1) + 2);
  const twoSqrtAAlpha = 2 * Math.sqrt(a) * alpha;
  if (shape.kind === "low-shelf") {
    const a0 = a + 1 + (a - 1) * cos + twoSqrtAAlpha;
    return {
      b0: (a * (a + 1 - (a - 1) * cos + twoSqrtAAlpha)) / a0,
      b1: (2 * a * (a - 1 - (a + 1) * cos)) / a0,
      b2: (a * (a + 1 - (a - 1) * cos - twoSqrtAAlpha)) / a0,
      a1: (-2 * (a - 1 + (a + 1) * cos)) / a0,
      a2: (a + 1 + (a - 1) * cos - twoSqrtAAlpha) / a0,
    };
  }
  const a0 = a + 1 - (a - 1) * cos + twoSqrtAAlpha;
  return {
    b0: (a * (a + 1 + (a - 1) * cos + twoSqrtAAlpha)) / a0,
    b1: (-2 * a * (a - 1 + (a + 1) * cos)) / a0,
    b2: (a * (a + 1 + (a - 1) * cos - twoSqrtAAlpha)) / a0,
    a1: (2 * (a - 1 - (a + 1) * cos)) / a0,
    a2: (a + 1 - (a - 1) * cos - twoSqrtAAlpha) / a0,
  };
}

function magnitudeDb(c: Biquad, hz: number, sampleRate: number): number {
  const w = (2 * Math.PI * hz) / sampleRate;
  const c1 = Math.cos(w);
  const s1 = Math.sin(w);
  const c2 = Math.cos(2 * w);
  const s2 = Math.sin(2 * w);
  const nr = c.b0 + c.b1 * c1 + c.b2 * c2;
  const ni = -(c.b1 * s1 + c.b2 * s2);
  const dr = 1 + c.a1 * c1 + c.a2 * c2;
  const di = -(c.a1 * s1 + c.a2 * s2);
  return 10 * Math.log10((nr * nr + ni * ni) / (dr * dr + di * di));
}

/// The cascade's filters for one set of band gains and frequencies; build it
/// once per render and evaluate it at every plotted point.
export function engineEqCascade(
  gains: Readonly<Record<EqBandId, number>>,
  bandHz: Readonly<Record<EqBandId, number>>,
  sampleRate: number = DEFAULT_EQ_SAMPLE_RATE,
): (hz: number) => number {
  const rate = Number.isFinite(sampleRate) && sampleRate > 0 ? sampleRate : DEFAULT_EQ_SAMPLE_RATE;
  const filters = (Object.keys(ENGINE_EQ_BANDS) as EqBandId[])
    .map((id) => bandBiquad(id, rate, bandHz[id], gains[id]))
    .filter((c) => c !== IDENTITY);
  return (hz: number) => {
    // Above Nyquist nothing exists to draw; hold the response at Nyquist.
    const f = Math.min(hz, rate / 2);
    return filters.reduce((sum, c) => sum + magnitudeDb(c, f, rate), 0);
  };
}
