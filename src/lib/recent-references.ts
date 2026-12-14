import type { SmartMatchReference, SpectralBalance6 } from "../bindings";

// Smart Match: the last references picked on this computer (2026-12-11,
// owner: decision brief 7b). A reference is a name and a few numbers, so one
// that was measured once can be used again without its file. The list lives
// in the app window's own storage, outside any project: no path and no audio,
// newest first, five at most. A damaged list reads as empty; it is never an
// error.

export const RECENT_REFERENCES_MAX = 5;
export const RECENT_REFERENCES_KEY = "yes-master:smart-match-recent-references";

export interface RecentReferenceStore {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

const BANDS: readonly (keyof SpectralBalance6)[] = ["sub", "low", "low_mid", "mid", "presence", "air"];

/// The app window's storage, or null where there is none (a locked-down
/// webview): the list is then empty and nothing is remembered.
export function browserReferenceStore(): RecentReferenceStore | null {
  try {
    return typeof globalThis.localStorage === "undefined" ? null : globalThis.localStorage;
  } catch {
    return null;
  }
}

/// A stored entry as a reference, or null when it is not one. Only the
/// fields a reference has are kept.
function asReference(value: unknown): SmartMatchReference | null {
  if (typeof value !== "object" || value === null) return null;
  const entry = value as Record<string, unknown>;
  if (typeof entry.name !== "string" || entry.name.trim() === "") return null;
  const shares = entry.spectral_6;
  if (typeof shares !== "object" || shares === null) return null;
  const spectral = {} as Record<keyof SpectralBalance6, number>;
  for (const band of BANDS) {
    const share = (shares as Record<string, unknown>)[band];
    if (typeof share !== "number" || !Number.isFinite(share) || share < 0) return null;
    spectral[band] = share;
  }
  const reference: SmartMatchReference = { name: entry.name, spectral_6: spectral };
  if (typeof entry.loudness_lufs === "number" && Number.isFinite(entry.loudness_lufs)) {
    reference.loudness_lufs = entry.loudness_lufs;
  }
  return reference;
}

/// Two references with the same name and the same tone numbers are the same
/// reference, whether or not one of them carries a loudness.
export function sameReference(a: SmartMatchReference, b: SmartMatchReference): boolean {
  return a.name === b.name && BANDS.every((band) => a.spectral_6[band] === b.spectral_6[band]);
}

export function readRecentReferences(store: RecentReferenceStore | null): SmartMatchReference[] {
  if (!store) return [];
  try {
    const parsed: unknown = JSON.parse(store.getItem(RECENT_REFERENCES_KEY) ?? "[]");
    if (!Array.isArray(parsed)) return [];
    const list: SmartMatchReference[] = [];
    for (const value of parsed) {
      const reference = asReference(value);
      if (reference && !list.some((kept) => sameReference(kept, reference))) list.push(reference);
      if (list.length === RECENT_REFERENCES_MAX) break;
    }
    return list;
  } catch {
    return [];
  }
}

/// The list with `reference` at the top. One already on the list moves up
/// instead of appearing twice, and a measured loudness is never lost to an
/// older copy without one.
export function withRecentReference(
  list: readonly SmartMatchReference[],
  reference: SmartMatchReference,
): SmartMatchReference[] {
  const clean = asReference(reference);
  if (!clean) return [...list];
  const earlier = list.find((kept) => sameReference(kept, clean));
  if (clean.loudness_lufs == null && earlier?.loudness_lufs != null) {
    clean.loudness_lufs = earlier.loudness_lufs;
  }
  return [clean, ...list.filter((kept) => !sameReference(kept, clean))].slice(0, RECENT_REFERENCES_MAX);
}

export function writeRecentReferences(
  store: RecentReferenceStore | null,
  list: readonly SmartMatchReference[],
): void {
  if (!store) return;
  try {
    store.setItem(RECENT_REFERENCES_KEY, JSON.stringify(list.slice(0, RECENT_REFERENCES_MAX)));
  } catch {
    // Storage full or refused: the list is a convenience, never an error.
  }
}
