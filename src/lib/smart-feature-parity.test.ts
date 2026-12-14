// src/lib/smart-feature-parity.test.ts
//
// A few constants and phrases of the smart features live in both Rust and
// TypeScript (the 2026-12-08 review's `arch-2`). The backend is
// authoritative. Each side says "keep in sync" in a comment; this test is
// what notices when one side changes without the other. It reads the Rust
// source, as the version-coherence test reads the manifests.

import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { SMART_MATCH_DEFAULT_AMOUNT, SMART_MATCH_REFUSAL_REASONS } from "../bindings";
import { AUTO_GAIN_STAGING_COPY, TARGET_NOT_REACHED_LU } from "./auto-gain-staging";
import { NAMED_MOVE_MIN_DB, namedMoves } from "./smart-match";

function source(path: string): string {
  return readFileSync(new URL(path, import.meta.url), "utf8");
}

/// `pub const NAME: f32 = 0.5;` (or `usize`), as a number.
function rustConstant(text: string, name: string): number {
  const match = text.match(new RegExp(`pub const ${name}: \\w+ = ([-\\d._]+);`));
  if (!match) throw new Error(`pub const ${name} was not found in the Rust source`);
  return Number(match[1].replaceAll("_", ""));
}

const snakeCase = (variant: string) =>
  variant.replace(/[A-Z]/g, (letter, index: number) => (index ? "_" : "") + letter.toLowerCase());

describe("the smart features' shared constants match the backend's", () => {
  const smartMatch = source("../../src-tauri/src/smart_match.rs");
  const reference = source("../../src-tauri/src/smart_match_reference.rs");
  const gainStaging = source("../../src-tauri/src/gain_staging.rs");

  it("the default match amount", () => {
    expect(SMART_MATCH_DEFAULT_AMOUNT).toBe(rustConstant(smartMatch, "DEFAULT_AMOUNT"));
  });

  it("which moves the result line names: the smallest, and how many", () => {
    expect(NAMED_MOVE_MIN_DB).toBe(rustConstant(smartMatch, "NAMED_MOVE_MIN_DB"));
    const most = rustConstant(smartMatch, "NAMED_MOVES_MAX");
    expect(namedMoves([1, 1, 1, 1, 1, 1])).toHaveLength(most);
    // Just under the smallest named move: not named on either side.
    const under = NAMED_MOVE_MIN_DB - 0.01;
    expect(namedMoves([under, 0, 0, 0, 0, 0])).toHaveLength(0);
  });

  it("every refusal reason, word for word", () => {
    const start = reference.indexOf("pub fn reason(self)");
    expect(start).toBeGreaterThan(-1);
    const body = reference.slice(start, reference.indexOf("\n    }\n", start));
    const reasons = Object.fromEntries(
      [...body.matchAll(/Self::(\w+) => "([^"]+)"/g)].map(([, variant, text]) => [
        snakeCase(variant),
        text,
      ]),
    );
    expect(reasons).toEqual(SMART_MATCH_REFUSAL_REASONS);
  });

  it("how far short of the target counts as not reached", () => {
    const exports = source("../../src-tauri/src/exports.rs");
    expect(TARGET_NOT_REACHED_LU).toBe(rustConstant(exports, "TARGET_NOT_REACHED_LU"));
  });

  it("the export's heavy-limiting note names the two tabs as the interface does", () => {
    // Owner, 2026-12-14: the note uses the tab names. It is written by the
    // backend; the tabs are named here. The message's own template is
    // matched (its `{…}` placeholders), not the Rust test's expected text.
    const exports = source("../../src-tauri/src/exports.rs");
    expect(exports).toContain(
      `"${AUTO_GAIN_STAGING_COPY.reachTarget} limited this song by up to {load:.1} dB to get to {target:.1} LUFS. ` +
        `Check it by ear. ${AUTO_GAIN_STAGING_COPY.clean} stops at {:.0} dB."`,
    );
  });

  it("the clean limit the gain staging stop line names", () => {
    const limit = rustConstant(gainStaging, "CLEAN_LIMIT_DB");
    expect(source("./auto-gain-staging.ts")).toContain(`more than ${limit} dB of limiting`);
  });
});
