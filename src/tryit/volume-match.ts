// src/tryit/volume-match.ts
//
// The website demo's Volume Match (audition only; never touches the render).
import type { Measurement } from "./processing";

/** The true-peak ceiling a lifted side may reach. */
const CEILING_DBTP = -1;

/** How far a side may be turned UP: until its true peak reaches the ceiling.
 *  A side may always play at its own level, so this is never negative. */
const headroomDb = (m: Measurement) => Math.max(0, CEILING_DBTP - m.tp);

/** The loudest a side can play without a lift pushing it past the ceiling. */
const reachLufs = (m: Measurement) => m.lufs + headroomDb(m);

/** Measurements the meter could not place (silence, or no number at all). */
const unmeasurable = (m: Measurement) => !Number.isFinite(m.lufs) || !Number.isFinite(m.tp) || m.lufs <= -70;

/** Volume match: both sides play at ONE shared level, chosen once both
 *  headrooms are known: the loudest level both can reach, which is the lower
 *  of the two reaches. The side with less headroom sets it; the other is
 *  turned down to meet it, and no side is lifted past −1 dBTP.
 *
 *  For ordinary material the master can reach the original's lifted level,
 *  so the shared level is the original's own reach and does not move with
 *  the loudness target. When the master cannot reach it (beta-fix S16), the
 *  old rule still lifted the original all the way and left the master
 *  quieter, up to 5.65 LU apart.
 *
 *  Returns linear [originalGain, masteredGain]; [1, 1] when off or when
 *  either side cannot be measured. */
export function volumeMatchGains(source: Measurement | null, output: Measurement | null, match: boolean): [number, number] {
  if (!match || !source || !output || unmeasurable(source) || unmeasurable(output)) return [1, 1];
  const shared = Math.min(reachLufs(source), reachLufs(output));
  return [Math.pow(10, (shared - source.lufs) / 20), Math.pow(10, (shared - output.lufs) / 20)];
}
