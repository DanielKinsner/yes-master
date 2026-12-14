import { describe, expect, it } from "vitest";

import type { SmartMatchReference } from "../bindings";
import {
  RECENT_REFERENCES_KEY,
  RECENT_REFERENCES_MAX,
  readRecentReferences,
  sameReference,
  withRecentReference,
  writeRecentReferences,
  type RecentReferenceStore,
} from "./recent-references";

const SHARES = { sub: 0.2, low: 0.28, low_mid: 0.2, mid: 0.16, presence: 0.1, air: 0.06 };
const ref = (name: string, loudness?: number): SmartMatchReference =>
  loudness === undefined ? { name, spectral_6: SHARES } : { name, spectral_6: SHARES, loudness_lufs: loudness };

function memoryStore(initial?: string): RecentReferenceStore & { value: string | null } {
  return {
    value: initial ?? null,
    getItem(key) {
      return key === RECENT_REFERENCES_KEY ? this.value : null;
    },
    setItem(key, value) {
      if (key === RECENT_REFERENCES_KEY) this.value = value;
    },
  };
}

describe("recent Smart Match references", () => {
  it("puts the newest first and keeps five at most", () => {
    let list: SmartMatchReference[] = [];
    for (const name of ["A", "B", "C", "D", "E", "F"]) list = withRecentReference(list, ref(name));
    expect(list.map((r) => r.name)).toEqual(["F", "E", "D", "C", "B"]);
    expect(list).toHaveLength(RECENT_REFERENCES_MAX);
  });

  it("moves a reference already on the list to the top instead of adding a copy", () => {
    const list = withRecentReference(withRecentReference(withRecentReference([], ref("A")), ref("B")), ref("A"));
    expect(list.map((r) => r.name)).toEqual(["A", "B"]);
  });

  it("the same name with other tone numbers is another reference", () => {
    const other = { name: "A", spectral_6: { ...SHARES, air: 0.07 } };
    expect(sameReference(ref("A"), other)).toBe(false);
    expect(withRecentReference([ref("A")], other)).toHaveLength(2);
    // A loudness does not make it another reference.
    expect(sameReference(ref("A"), ref("A", -8.3))).toBe(true);
  });

  it("never loses a measured loudness to an older copy without one", () => {
    expect(withRecentReference([ref("A", -8.3)], ref("A"))[0].loudness_lufs).toBe(-8.3);
    expect(withRecentReference([ref("A")], ref("A", -8.3))[0].loudness_lufs).toBe(-8.3);
    expect(withRecentReference([ref("A", -8.3)], ref("A", -9.1))[0].loudness_lufs).toBe(-9.1);
  });

  it("round-trips through the store, keeping only what a reference has", () => {
    const store = memoryStore();
    const smuggled = { ...ref("A", -8.3), path: "C:/music/a.wav" } as SmartMatchReference;
    writeRecentReferences(store, [smuggled, ref("B")]);
    expect(store.value).not.toBeNull();
    const read = readRecentReferences(store);
    expect(read).toEqual([ref("A", -8.3), ref("B")]);
    expect(JSON.stringify(read)).not.toContain("path");
  });

  it("reads a damaged, foreign or missing list as empty, and drops bad entries", () => {
    expect(readRecentReferences(null)).toEqual([]);
    expect(readRecentReferences(memoryStore())).toEqual([]);
    expect(readRecentReferences(memoryStore("{not json"))).toEqual([]);
    expect(readRecentReferences(memoryStore('{"name":"A"}'))).toEqual([]);
    const mixed = JSON.stringify([
      ref("A"),
      { name: "", spectral_6: SHARES },
      { name: "No shares" },
      { name: "Bad share", spectral_6: { ...SHARES, air: "x" } },
      { name: "Negative", spectral_6: { ...SHARES, sub: -1 } },
      null,
      ref("A"),
      ref("B", -8.3),
      { ...ref("C"), loudness_lufs: "loud" },
    ]);
    expect(readRecentReferences(memoryStore(mixed))).toEqual([ref("A"), ref("B", -8.3), ref("C")]);
  });

  it("a store that refuses is not an error", () => {
    const refusing: RecentReferenceStore = {
      getItem() {
        throw new Error("denied");
      },
      setItem() {
        throw new Error("full");
      },
    };
    expect(readRecentReferences(refusing)).toEqual([]);
    expect(() => writeRecentReferences(refusing, [ref("A")])).not.toThrow();
    expect(() => writeRecentReferences(null, [ref("A")])).not.toThrow();
  });

  it("reads at most five even from a longer stored list", () => {
    const long = JSON.stringify(["A", "B", "C", "D", "E", "F", "G"].map((n) => ref(n)));
    expect(readRecentReferences(memoryStore(long)).map((r) => r.name)).toEqual(["A", "B", "C", "D", "E"]);
  });
});
