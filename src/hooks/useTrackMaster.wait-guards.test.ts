// src/hooks/useTrackMaster.wait-guards.test.ts
//
// Repair R9 (the sweep): a structural pin, in the style of the
// beginAnalysis/finishAnalysis source pin. Three independent reviews found the
// same kind of hole: an action waits (a dialog, a native call), the user opens
// another project meanwhile, and the action then writes into the new project.
// The full list of waits and their guards is the table in
// docs/reviews/2026-12-01-beta-fixes.md ("Repair R9: the sweep"). This test
// keeps that table honest:
//
// 1. Every async action in useTrackMaster.ts takes the project identity
//    (`captureProject()`) before its first wait, unless it is listed below
//    with the reason it needs none.
// 2. The number of waits is pinned. Adding one fails this test on purpose:
//    add it to the sweep table with its guard, then update the number.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const HOOK = readFileSync("src/hooks/useTrackMaster.ts", "utf8");
const APP = readFileSync("src/App.tsx", "utf8");

/** Async actions that need no `captureProject()` of their own, and why. */
const EXEMPT: Record<string, string> = {
  adoptProject: "it IS the replacement; its own generation check guards every step",
  analyzeKnownTracks: "takes the caller's captured check (both callers pass it) plus the per-track batch guard",
  reanalyzeTrack: "delegates to reanalyzeTracks, which captures; writes nothing after its wait",
  reanalyzeAll: "delegates to reanalyzeTracks, which captures; writes nothing after its wait",
  setPlaybackKind: "guarded by its own request counter, which adoptProject advances",
  saveUserPreset: "user presets are app-wide, not project state",
  deleteUserPreset: "user presets are app-wide, not project state",
  openProjectFromDisk: "ordered by open-request numbers against the last adopted request (R3, R8)",
};

function asyncActions(source: string): Array<{ name: string; body: string }> {
  const starts = [...source.matchAll(/\n {2}(?:const|useEffect|function) /g)].map((m) => m.index!);
  return [...source.matchAll(/const (\w+) = useCallback\(\s*async/g)].map((m) => {
    const end = starts.find((p) => p > m.index!) ?? source.length;
    return { name: m[1], body: source.slice(m.index!, end) };
  });
}

function countWaits(source: string): number {
  return source
    .split("\n")
    .filter((line) => !line.trim().startsWith("//") && !line.trim().startsWith("*"))
    .join("\n")
    .match(/\bawait\b/g)!.length;
}

describe("every wait in the hook is followed by a guarded write (repair R9 sweep)", () => {
  it("every async action captures the project before waiting, or is a listed exemption", () => {
    const unguarded = asyncActions(HOOK)
      .filter(({ name, body }) => !body.includes("captureProject()") && !(name in EXEMPT))
      .map(({ name }) => name);
    expect(unguarded).toEqual([]);
  });

  it("every exemption still names a real async action", () => {
    const names = new Set(asyncActions(HOOK).map(({ name }) => name));
    expect(Object.keys(EXEMPT).filter((name) => !names.has(name))).toEqual([]);
  });

  // Project basics (2026-12-01): App 13 is the unsaved-changes prompt's Save,
  // guarded by the project captured at the click (sweep table, row App 13).
  // Feature stack merge (2026-12-08): hook rows 56 and 57 are the Smart Match
  // reference pick's file dialog and measurement, guarded by the project
  // captured when the pick starts.
  // Re-bounce fix (2026-12-08): hook rows 58 to 65 are the "which files
  // changed on disk" check and the re-analysis behind it, and one wait on
  // that check before each play, preview render and export.
  // Codex review (2026-12-11): hook row 66 is that check's probe of a changed
  // file's length and format, guarded by the project the check was asked in.
  it("the number of waits matches the sweep table (66 in the hook, 13 in App)", () => {
    expect(countWaits(HOOK)).toBe(66);
    expect(countWaits(APP)).toBe(13);
  });
});
