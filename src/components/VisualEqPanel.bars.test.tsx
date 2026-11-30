import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

import type { MasteringSettings, SmartMatchBandReadout } from "../bindings";
import { EQ_BAND_DEFAULTS } from "../bindings";
import { SMART_MATCH_BAND_EDGES_HZ, signedDb, smartMatchBandEdges } from "../lib/smart-match";
import { VisualEqPanel, smartMatchBarGeometry } from "./VisualEqPanel";

// Advanced layout plan (2026-11-30) L10, "Graph bars" and R5: the per-band
// gap (outline) and correction (solid) drawn on the compact EQ graph, from
// the same numbers as the popover's table, on the plot's own scales.

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

// A plot with round numbers: 20 Hz..20 kHz over 300 units (100 per decade),
// +12..-12 dB over 240 units (10 per dB), 0 dB at y = 120.
const PLOT = { left: 0, top: 0, width: 300, height: 240 };
const xHz = (hz: number) => (Math.log10(hz) - Math.log10(20)) * 100;
const yDb = (db: number) => 120 - 10 * db;
const EDGES = [20, 80, 250, 800, 2500, 6500, 16000];

const BANDS: SmartMatchBandReadout[] = [
  { gap_db: -0.6, correction_db: 0, capped: false },
  { gap_db: -2.4, correction_db: -1.2, capped: false },
  { gap_db: -15, correction_db: -4, capped: true },
  { gap_db: 0.4, correction_db: 0.04, capped: false },
  { gap_db: 7.8, correction_db: 3, capped: true },
  { gap_db: null, correction_db: 0, capped: false },
];

function geometry(on = true, fontSize = 11, plot = PLOT) {
  return smartMatchBarGeometry(BANDS, { plot, edgesHz: EDGES, on, fontSize });
}

describe("smartMatchBarGeometry (R5)", () => {
  it("spans each band between the meter's edges, on the plot's frequency scale", () => {
    const bars = geometry();
    expect(bars).toHaveLength(6);
    bars.forEach((bar, b) => {
      expect(bar.bandX).toBeCloseTo(xHz(EDGES[b]), 6);
      expect(bar.bandX + bar.bandWidth).toBeCloseTo(xHz(EDGES[b + 1]), 6);
      // A little air between neighbours; the bar stays inside its band.
      expect(bar.x).toBeGreaterThan(bar.bandX);
      expect(bar.x + bar.width).toBeLessThan(bar.bandX + bar.bandWidth);
    });
  });

  it("draws the gap as the outline and the correction as the solid, from 0 dB", () => {
    const bass = geometry()[1];
    expect(bass.gap).toMatchObject({ db: -2.4, y: yDb(0), role: "cut", clamped: false });
    expect(bass.gap!.height).toBeCloseTo(24, 6);
    expect(bass.correction).toMatchObject({ db: -1.2, y: yDb(0), role: "cut", clamped: false });
    expect(bass.correction!.height).toBeCloseTo(12, 6);
    const presence = geometry()[4];
    expect(presence.gap!.role).toBe("boost");
    expect(presence.gap!.y).toBeCloseTo(yDb(7.8), 6);
    expect(presence.gap!.height).toBeCloseTo(78, 6);
    expect(presence.correction!.y).toBeCloseTo(yDb(3), 6);
  });

  it("clamps a bar that would leave the plot at the plot's edge", () => {
    const lowMids = geometry()[2];
    expect(lowMids.gap!.clamped).toBe(true);
    expect(lowMids.gap!.y + lowMids.gap!.height).toBeCloseTo(PLOT.top + PLOT.height, 6);
    expect(lowMids.gap!.db).toBe(-15);
    // The correction inside the plot is not clamped.
    expect(lowMids.correction!.clamped).toBe(false);
  });

  it("marks a capped band at the end of its correction", () => {
    const bars = geometry();
    expect(bars[2].cap).toEqual({ y: yDb(-4) });
    expect(bars[4].cap).toEqual({ y: yDb(3) });
    expect(bars[1].cap).toBeNull();
  });

  it("prints a correction of at least 0.05 dB by its bar, in the table's words", () => {
    const bars = geometry();
    expect(bars[1].label?.text).toBe(signedDb(-1.2));
    expect(bars[1].label?.text).toBe("−1.2");
    // Below its tip for a cut, above it for a boost, centred on the band.
    expect(bars[1].label!.y).toBeGreaterThan(yDb(-1.2));
    expect(bars[4].label!.y).toBeLessThan(yDb(3));
    expect(bars[1].label!.x).toBeCloseTo(bars[1].bandX + bars[1].bandWidth / 2, 6);
    // 0.04 dB and 0 dB are not printed.
    expect(bars[3].label).toBeNull();
    expect(bars[0].label).toBeNull();
  });

  it("prints a value only where it fits in its band without touching a neighbour", () => {
    // A narrow plot (as at the 1360x740 minimum) with a large font: the
    // narrowest bands lose their numbers, every bar still shows.
    const narrow = geometry(true, 16, { ...PLOT, width: 120 });
    for (const bar of narrow) {
      if (bar.label) {
        const half = (bar.label.text.length * 0.6 * 16) / 2;
        expect(bar.label.x - half).toBeGreaterThanOrEqual(bar.bandX);
        expect(bar.label.x + half).toBeLessThanOrEqual(bar.bandX + bar.bandWidth);
      }
    }
    expect(narrow[4].label).toBeNull();
    expect(narrow[4].correction).not.toBeNull();
  });

  it("draws no outline without a gap, and no solid, cap or value while Smart Match is off", () => {
    expect(geometry()[5].gap).toBeNull();
    const off = geometry(false);
    expect(off.map((bar) => bar.correction)).toEqual([null, null, null, null, null, null]);
    expect(off.map((bar) => bar.cap)).toEqual([null, null, null, null, null, null]);
    expect(off.map((bar) => bar.label)).toEqual([null, null, null, null, null, null]);
    expect(off[1].gap!.db).toBe(-2.4);
  });
});

describe("the bars' band edges are the six-band meter's (invariant)", () => {
  const read = (path: string) => readFileSync(resolve(process.cwd(), path), "utf8");

  it("mirrors analysis.rs and smart_match.rs", () => {
    const analysis = read("src-tauri/src/analysis.rs");
    expect(analysis).toContain("let top = (sample_rate as f32 / 2.0).min(16_000.0);");
    expect(analysis).toContain("let edges = [20.0, 80.0, 250.0, 800.0, 2500.0, 6500.0, top];");
    const smartMatch = read("src-tauri/src/smart_match.rs");
    expect(smartMatch).toMatch(
      /BAND_EDGES_HZ: \[f64; BAND_COUNT \+ 1\] =\s*\[20\.0, 80\.0, 250\.0, 800\.0, 2500\.0, 6500\.0, 16_000\.0\];/,
    );
    expect([...SMART_MATCH_BAND_EDGES_HZ]).toEqual([20, 80, 250, 800, 2500, 6500, 16000]);
  });

  it("tops out at min(Nyquist, 16 kHz)", () => {
    expect(smartMatchBandEdges(48_000)).toEqual([20, 80, 250, 800, 2500, 6500, 16000]);
    expect(smartMatchBandEdges(22_050)[6]).toBe(11_025);
    expect(smartMatchBandEdges(undefined)[6]).toBe(16000);
  });
});

// ---------------------------------------------------------------------------
// The rendered layer.
// ---------------------------------------------------------------------------

function settings(): MasteringSettings {
  return {
    preset: { kind: "universal" },
    intensity: 0.5,
    eq_sub_db: 0,
    eq_low_db: 0,
    eq_low_mid_db: 0,
    eq_mid_db: 2,
    eq_high_mid_db: 0,
    eq_high_db: 0,
    eq_sparkle_db: 0,
    eq_bands: { ...EQ_BAND_DEFAULTS },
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
      compression_mode: "preset",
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
      adaptive_strength: null,
    },
  };
}

beforeAll(() => {
  const proto = SVGSVGElement.prototype as unknown as Record<string, unknown>;
  proto.createSVGPoint = () => {
    const pt = { x: 0, y: 0, matrixTransform: () => ({ x: pt.x, y: pt.y }) };
    return pt;
  };
  proto.getScreenCTM = () => ({ inverse: () => ({}) });
  const el = Element.prototype as unknown as Record<string, unknown>;
  el.setPointerCapture = () => {};
  el.hasPointerCapture = () => true;
  el.releasePointerCapture = () => {};
});

let root: Root | null = null;
let host: HTMLDivElement | null = null;

function mount(props: Parameters<typeof VisualEqPanel>[0]) {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  act(() => root!.render(<VisualEqPanel {...props} />));
  return host;
}

afterEach(() => {
  act(() => root?.unmount());
  host?.remove();
  root = null;
  host = null;
});

describe("VisualEqPanel Smart Match bars", () => {
  it("draws the table's numbers under the curve and the nodes, out of the pointer's way", () => {
    const el = mount({
      settings: settings(),
      onEq: vi.fn(),
      onEqPoint: vi.fn(),
      compact: true,
      smartMatchBars: { bands: BANDS, on: true, edgesHz: EDGES },
    });
    const layer = el.querySelector("g.eq-sm-bars")!;
    expect(layer).not.toBeNull();
    expect(layer.getAttribute("aria-hidden")).toBe("true");
    expect(layer.getAttribute("pointer-events")).toBe("none");
    // Under the response curve and the nodes.
    const curve = el.querySelector(".eq-response-fill")!;
    expect(layer.compareDocumentPosition(curve) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    const outlines = Array.from(layer.querySelectorAll("rect.eq-sm-gap"));
    expect(outlines.map((r) => Number(r.getAttribute("data-db")))).toEqual([-0.6, -2.4, -15, 0.4, 7.8]);
    const solids = Array.from(layer.querySelectorAll("rect.eq-sm-closed"));
    expect(solids.map((r) => Number(r.getAttribute("data-db")))).toEqual([-1.2, -4, 0.04, 3]);
    expect(layer.querySelectorAll(".eq-sm-cap")).toHaveLength(2);
    expect(Array.from(layer.querySelectorAll("text.eq-sm-value")).map((t) => t.textContent)).toContain("−1.2");
    // Cuts and boosts take the curve's colours.
    expect(outlines[1].classList.contains("is-cut")).toBe(true);
    expect(outlines[4].classList.contains("is-boost")).toBe(true);
    // Values print at no less than 11 px (jsdom: one unit is one pixel).
    for (const t of layer.querySelectorAll("text.eq-sm-value")) {
      expect(Number(t.getAttribute("font-size"))).toBeGreaterThanOrEqual(11);
    }
  });

  it("switched off: outlines only, dimmed", () => {
    const el = mount({
      settings: settings(),
      onEq: vi.fn(),
      compact: true,
      smartMatchBars: { bands: BANDS, on: false, edgesHz: EDGES },
    });
    const layer = el.querySelector("g.eq-sm-bars")!;
    expect(layer.classList.contains("is-off")).toBe(true);
    expect(layer.querySelectorAll("rect.eq-sm-gap")).toHaveLength(5);
    expect(layer.querySelectorAll("rect.eq-sm-closed, .eq-sm-cap, text.eq-sm-value")).toHaveLength(0);
  });

  it("only the compact deck panel draws them", () => {
    const el = mount({
      settings: settings(),
      onEq: vi.fn(),
      smartMatchBars: { bands: BANDS, on: true, edgesHz: EDGES },
    });
    expect(el.querySelector("g.eq-sm-bars")).toBeNull();
  });

  it("node dragging is unchanged with the bars drawn", () => {
    const onEqPoint = vi.fn();
    const el = mount({
      settings: settings(),
      onEq: vi.fn(),
      onEqPoint,
      compact: true,
      smartMatchBars: { bands: BANDS, on: true, edgesHz: EDGES },
    });
    // The compact panel's own geometry (see VisualEqPanel.test.tsx).
    const x = 28 + ((Math.log10(1500) - Math.log10(20)) / 3) * (420 - 36);
    const y = (db: number) => 8 + ((12 - db) / 24) * (180 - 26);
    const svg = el.querySelector("svg")!;
    const ev = (type: string, cx: number, cy: number) => {
      const e = new MouseEvent(type, { bubbles: true, clientX: cx, clientY: cy });
      Object.defineProperty(e, "pointerId", { value: 1 });
      svg.dispatchEvent(e);
    };
    act(() => ev("pointerdown", x, y(2)));
    act(() => ev("pointermove", x, y(5)));
    expect(onEqPoint).toHaveBeenLastCalledWith("mid", 5, 1500);
    act(() => ev("pointerup", x, y(5)));
  });
});
