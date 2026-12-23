// src/lib/auto-gain-staging.ts
//
// Auto gain staging (Beta), plan Slice 6. Advanced only. The locked copy
// table and the view the row renders. Every number comes from the backend's
// readout, which is the computation the audio uses (decision A9): this file
// formats numbers, it never computes a gain.

import type {
  AutoGainStagingGains,
  AutoGainStagingReadout,
  AutoGainStagingSettings,
  LoudnessPriority,
  MasteringSettings,
} from "../bindings";

export const AUTO_GAIN_STAGING_COPY = {
  label: "Auto gain staging",
  tag: "Beta",
  off: "Sets the level for this song automatically, so it is limited only as much as your loudness needs.",
  measuring: "Measuring this song…",
  noTarget: "Choose a loudness target to use auto gain staging.",
  unusable: "Not enough audio to measure this track.",
  album: "Auto gain staging applies to Track Master, not Album renders.",
  /// The priority tabs' visible heading and names (owner-approved
  /// 2026-12-11, review `product-4`). The engine, the receipt's stop phrases
  /// and the docs keep the names Clean and Reach target. The export's
  /// heavy-limiting note uses the tab names (owner, 2026-12-14): keep
  /// `exports.rs` in sync, as `smart-feature-parity.test.ts` checks.
  priority: "If it can't get this loud cleanly:",
  refining: " · refining…",
  /// Owner-approved 2026-12-08 (review `product-3`): with `Preview LUFS` off
  /// the switch-off version plays louder, so a flip by ear is not level-fair.
  compareHint: "To compare by ear, turn on Preview LUFS.",
  clean: "Stay clean",
  reachTarget: "Push to target",
  /// Owner-approved 2026-12-11 (verification item V7): the reason sentence
  /// when the search stopped short of the target without reaching the clean
  /// limit or the peak check (it ran out of tries, or of range).
  stoppedShort: "This is as close as auto gain staging gets on this song.",
} as const;

/// How far below the target, in LU, the delivered loudness must fall before
/// the line and the receipt say the target was not reached. Keep in sync
/// with `exports::TARGET_NOT_REACHED_LU`; the backend is authoritative (the
/// receipt carries the target only past it).
export const TARGET_NOT_REACHED_LU = 0.25;

export const LOUDNESS_PRIORITIES: ReadonlyArray<{ value: LoudnessPriority; label: string }> = [
  { value: "clean", label: AUTO_GAIN_STAGING_COPY.clean },
  { value: "reach_target", label: AUTO_GAIN_STAGING_COPY.reachTarget },
];

const MINUS = "−";

/// One decimal place and a real minus sign; a value that rounds to zero is
/// `0.0`. `signed` adds a `+` to positive values. Matches the export
/// receipt's `gain_staging::db_text`.
export function dbText(value: number, signed: boolean): string {
  const rounded = Math.round(value * 10) / 10;
  if (rounded === 0) return "0.0 dB";
  if (rounded < 0) return `${MINUS}${(-rounded).toFixed(1)} dB`;
  return `${signed ? "+" : ""}${rounded.toFixed(1)} dB`;
}

function lufsText(value: number): string {
  const rounded = Math.round(value * 10) / 10;
  if (rounded === 0) return "0.0";
  return rounded < 0 ? `${MINUS}${(-rounded).toFixed(1)}` : rounded.toFixed(1);
}

/// The first sentence of the stop lines: the delivered loudness against the
/// target. The export receipt shows it under its line when the drive stopped
/// short of the target (V3), so the two always format the numbers alike.
export function reachedSentence(deliveredLufs: number, targetLufs: number): string {
  return `Reached ${lufsText(deliveredLufs)} LUFS of ${lufsText(targetLufs)}.`;
}

/// The receipt's line under the gain staging line, when the render fell
/// short of the target. The gain staging line itself names the clean limit
/// or the peak check when one of them stopped the drive; when neither did,
/// this line gives the reason (V7).
export function receiptReachedLine(
  digest: string,
  deliveredLufs: number,
  targetLufs: number,
): string {
  const reached = reachedSentence(deliveredLufs, targetLufs);
  return digest.includes("stopped") ? reached : `${reached} ${AUTO_GAIN_STAGING_COPY.stoppedShort}`;
}

export type AutoGainStagingState =
  | "off"
  | "album_disabled"
  | "measuring"
  | "refining"
  | "no_target"
  | "unusable"
  | "no_limiting"
  | "limiting"
  | "stopped_at_clean_limit"
  | "stopped_by_peak_check"
  | "stopped_short";

export interface AutoGainStagingView {
  state: AutoGainStagingState;
  enabled: boolean;
  priority: LoudnessPriority;
  line: string;
  /// The line is not settled (rule 8): the switch's result is still coming.
  pending: boolean;
  /// Album renders: the switch cannot be used.
  disabled: boolean;
  /// The priority control shows only while the switch is on.
  showPriority: boolean;
  /// A second line under the status line: how to compare by ear, while the
  /// switch is working and `Preview LUFS` is off. `null` otherwise.
  hint: string | null;
}

export function autoGainStagingSettings(s: MasteringSettings): AutoGainStagingSettings {
  return s.advanced.auto_gain_staging ?? { enabled: false, priority: "clean" };
}

/// The line for a settled readout (the copy table's last four rows).
export function settledLine(
  readout: AutoGainStagingGains,
): { state: AutoGainStagingState; line: string } {
  if (readout.stopped_at_clean_limit) {
    return {
      state: "stopped_at_clean_limit",
      line: `${reachedSentence(readout.delivered_lufs, readout.target_lufs)} Going louder needs more than 6 dB of limiting.`,
    };
  }
  if (readout.stopped_by_peak_check) {
    return {
      state: "stopped_by_peak_check",
      line: `${reachedSentence(readout.delivered_lufs, readout.target_lufs)} This song's peaks stop it going louder under your ceiling.`,
    };
  }
  if (readout.target_lufs - readout.delivered_lufs > TARGET_NOT_REACHED_LU) {
    return {
      state: "stopped_short",
      line: `${reachedSentence(readout.delivered_lufs, readout.target_lufs)} ${AUTO_GAIN_STAGING_COPY.stoppedShort}`,
    };
  }
  // The plain result comes first (0.9.6), then the two gains behind it.
  const gains = `Level in ${dbText(readout.level_in_db, true)} · limiter drive ${dbText(readout.limiter_drive_db, true)}`;
  if (Math.round(Math.max(0, readout.limiter_load_db) * 10) === 0) {
    return { state: "no_limiting", line: `No limiting needed. ${gains}.` };
  }
  return {
    state: "limiting",
    line: `Limiting up to ${dbText(readout.limiter_load_db, false)}. ${gains}.`,
  };
}

export interface AutoGainStagingViewInput {
  settings: MasteringSettings;
  /// The backend's line for these settings, when one has arrived.
  readout: AutoGainStagingReadout | null;
  album: boolean;
  /// A resolution for the current settings is in flight.
  measuring: boolean;
  /// `Preview LUFS` lands audition on the export loudness (the track
  /// header's checkbox, or Standard's forced preview).
  previewLufs: boolean;
}

export function autoGainStagingView(input: AutoGainStagingViewInput): AutoGainStagingView {
  const { enabled, priority } = autoGainStagingSettings(input.settings);
  const base = {
    enabled,
    priority,
    pending: false,
    disabled: false,
    showPriority: enabled,
    hint: null as string | null,
  };
  // Shown only where there is something to compare: measuring, refining and
  // the settled lines, never an idle or inert state.
  const hint = input.previewLufs ? null : AUTO_GAIN_STAGING_COPY.compareHint;
  if (input.album) {
    return {
      ...base,
      state: "album_disabled",
      line: AUTO_GAIN_STAGING_COPY.album,
      disabled: true,
      showPriority: false,
    };
  }
  if (!enabled) {
    return { ...base, state: "off", line: AUTO_GAIN_STAGING_COPY.off };
  }
  const readout = input.readout;
  if (readout?.state === "no_target") {
    return { ...base, state: "no_target", line: AUTO_GAIN_STAGING_COPY.noTarget };
  }
  if (readout?.state === "album") {
    return {
      ...base,
      state: "album_disabled",
      line: AUTO_GAIN_STAGING_COPY.album,
      disabled: true,
      showPriority: false,
    };
  }
  if (input.measuring || !readout || readout.state === "measuring") {
    return {
      ...base,
      state: "measuring",
      line: AUTO_GAIN_STAGING_COPY.measuring,
      pending: true,
      hint,
    };
  }
  if (readout.state === "estimated") {
    // Slice 8: audition plays the fast estimate while the exact result is
    // pending. Its line, without the closing period, plus "refining…".
    const line = settledLine(readout).line.replace(/\.$/, "");
    return {
      ...base,
      state: "refining",
      line: `${line}${AUTO_GAIN_STAGING_COPY.refining}`,
      pending: true,
      hint,
    };
  }
  if (readout.state === "unusable") {
    return { ...base, state: "unusable", line: AUTO_GAIN_STAGING_COPY.unusable };
  }
  return { ...base, ...settledLine(readout), hint };
}

/// The settings after the switch is flipped. The priority is kept, so turning
/// the switch back on restores it; switched off, the chain is exactly today's
/// and the receipt says `Auto gain staging: off`.
export function withAutoGainStaging(
  s: MasteringSettings,
  enabled: boolean,
): MasteringSettings["advanced"] {
  const { priority } = autoGainStagingSettings(s);
  return { ...s.advanced, auto_gain_staging: { enabled, priority } };
}

export function withLoudnessPriority(
  s: MasteringSettings,
  priority: LoudnessPriority,
): MasteringSettings["advanced"] {
  const { enabled } = autoGainStagingSettings(s);
  return { ...s.advanced, auto_gain_staging: { enabled, priority } };
}
