// src/lib/standard-export.ts
//
// Standard's export is the iPhone's fixed recipe (44.1k / 24-bit / -1 dBTP
// WAV) plus the Standard-chosen loudness, and its review ceremony is
// stripped: no blocking gate, cosmetic warnings suppressed, one tiny
// non-blocking integrity note, hard-stops still surfaced (design spec §6).

import type { MasteringSettings, QualityCheck } from "../bindings";
import parity from "../standard-mapping-parity.json";
import {
  effectiveBitDepth,
  effectiveLoudnessTarget,
  effectiveSampleRate,
} from "./effective-settings";
import { STANDARD_LOUDNESS } from "./standard-mapping";

export const STANDARD_EXPORT_DELIVERY: {
  sampleRate: number;
  bitDepth: number;
  ceilingDbtp: number;
  lufsClamp: readonly [number, number];
} = {
  sampleRate: parity.delivery.sample_rate,
  bitDepth: parity.delivery.bit_depth,
  ceilingDbtp: parity.delivery.ceiling_dbtp,
  lufsClamp: parity.delivery.lufs_clamp as [number, number],
};

function formatSampleRate(sampleRate: number): string {
  const khz = sampleRate / 1_000;
  return Number.isInteger(khz) ? `${khz} kHz` : `${khz.toFixed(1)} kHz`;
}

function formatDbtp(value: number): string {
  return value < 0 ? `−${Math.abs(value)} dBTP` : `${value} dBTP`;
}

export function standardDeliverySpecLabel(): string {
  return `${formatSampleRate(STANDARD_EXPORT_DELIVERY.sampleRate)} · ${STANDARD_EXPORT_DELIVERY.bitDepth}-bit · ${formatDbtp(STANDARD_EXPORT_DELIVERY.ceilingDbtp)}`;
}

function clampStandardTarget(target: number | null): number | null {
  if (target === null) {
    return null;
  }
  const [minLufs, maxLufs] = STANDARD_EXPORT_DELIVERY.lufsClamp;
  return Math.min(maxLufs, Math.max(minLufs, target));
}

function snapStandardTarget(target: number | null): number | null {
  const clamped = clampStandardTarget(target);
  if (clamped === null) {
    return null;
  }
  return STANDARD_LOUDNESS.reduce((closest, candidate) =>
    Math.abs(candidate.lufs - clamped) < Math.abs(closest.lufs - clamped)
      ? candidate
      : closest,
  ).lufs;
}

/// The loudness target Standard delivers: the stored effective target,
/// clamped and snapped to Low/Medium/High. Beta-fix S3: the highlighted
/// loudness button, audition and export all read this one value.
export function standardLoudnessTarget(s: MasteringSettings): number | null {
  return snapStandardTarget(effectiveLoudnessTarget(s));
}

/// Wrap the live Standard settings into the known-safe delivery format,
/// landing the loudness on Standard's Low/Medium/High grid even when the
/// live settings came back from Advanced with an off-grid profile/target.
/// Mirrors apps/iphone-native/rust/src/lib.rs::export_settings_for_options
/// for the fixed delivery recipe.
export function standardExportSettings(s: MasteringSettings): MasteringSettings {
  return {
    ...s,
    delivery_profile: "custom",
    advanced: {
      ...s.advanced,
      lufs_offset_db: standardLoudnessTarget(s),
      ceiling_dbtp: STANDARD_EXPORT_DELIVERY.ceilingDbtp,
      bit_depth: STANDARD_EXPORT_DELIVERY.bitDepth,
      target_sample_rate: STANDARD_EXPORT_DELIVERY.sampleRate,
    },
  };
}

/// What Standard auditions (beta-fix S3): the export recipe's loudness
/// target, delivery profile and ceiling, so what you hear in Standard is
/// landed and limited exactly as Standard exports it. Before S3 audition
/// sent the raw stored settings, so a Broadcast US profile chosen in
/// Advanced auditioned at -24 LUFS / -2 dBTP while Standard exported
/// -14 LUFS / -1 dBTP.
///
/// The delivery FORMAT (sample rate, bit depth) is deliberately left as the
/// stored settings resolve it. The native audition renders the mastered
/// path at that file rate and precision (output_route::preview_settings and
/// the play path's `effective_sample_rate`), so swapping in the export's
/// 44.1 kHz / 24-bit would change how audition itself behaves, not just
/// which loudness it lands on. Stored settings are never rewritten.
export function standardAuditionSettings(s: MasteringSettings): MasteringSettings {
  const exported = standardExportSettings(s);
  return {
    ...exported,
    advanced: {
      ...exported.advanced,
      bit_depth: effectiveBitDepth(s),
      target_sample_rate: effectiveSampleRate(s),
    },
  };
}

export interface StandardExportNotes {
  /// A technical hard-stop was found in the rendered output. Standard
  /// renders first, then checks — so the file exists but must not be
  /// treated as a usable master. Present prominently as "saved, but this
  /// master has a problem — re-render", never celebrate it. This is NOT a
  /// pre-render block: under Standard's pinned 44.1k/24-bit format the only
  /// critical that can fire is a corrupt/non-finite render, which is
  /// unknowable before rendering (see plan Task 13 canon wording).
  invalid: boolean;
  invalidMessage?: string;
  /// A genuine integrity issue (true-peak slipped over) — a tiny inline
  /// note alongside success, never a modal.
  integrityNote?: string;
}

const INTEGRITY_CODES = new Set(["true_peak_high"]);

export function standardExportNotes(checks: QualityCheck[]): StandardExportNotes {
  const critical = checks.find((c) => c.level === "critical");
  if (critical) {
    return { invalid: true, invalidMessage: critical.message };
  }
  const integrity = checks.find((c) => INTEGRITY_CODES.has(c.code));
  if (integrity) {
    return { invalid: false, integrityNote: integrity.message };
  }
  // Everything else (cosmetic warnings + info) is suppressed in Standard.
  return { invalid: false };
}
