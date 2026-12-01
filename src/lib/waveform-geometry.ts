/// The waveform's amplitude-to-height transform, shared by the bars and the
/// dB scale so the two cannot drift apart (beta-fix S11).
///
/// Bars are linear in amplitude and centred on the mid-line: a peak of
/// amplitude `a` (0..1) is a bar `a * fill` of the drawing's height tall, so
/// its top edge sits at `0.5 - 0.5 * fill * a` of the height from the top and
/// its bottom edge mirrors that below the centre. The centre line itself is
/// silence, not 0 dB.

/// Tallest bar as a fraction of the height, main waveform and overview.
export const MAIN_WAVEFORM_FILL = 0.88;
export const OVERVIEW_WAVEFORM_FILL = 0.92;

/// Top edge of a bar of amplitude `a`, as a fraction of the height.
export function barTopFraction(amplitude: number, fill: number): number {
  return 0.5 - 0.5 * fill * amplitude;
}

/// The labelled levels on the main waveform's scale, outermost first.
export const DB_SCALE_LEVELS = [0, -6, -12, -18] as const;

export interface DbTick {
  db: number;
  /// Position of the label's centre, as a fraction of the height from the top.
  top: number;
  half: "upper" | "lower";
}

/// Ticks at the levels' true positions, mirrored about the centre line.
/// With a known drawing height, a level whose label would collide with the
/// next one outward, or with its own mirror across the centre, is left out
/// (plan D14: fewer labels beats wrong or overlapping ones). Unknown height
/// (0) keeps every level.
export function dbScaleTicks(
  heightPx: number,
  labelPx: number,
  fill: number = MAIN_WAVEFORM_FILL,
): DbTick[] {
  const minGapPx = labelPx + 2;
  const kept: number[] = [];
  let previousTop: number | null = null;
  for (const db of DB_SCALE_LEVELS) {
    const top = barTopFraction(10 ** (db / 20), fill);
    if (heightPx > 0) {
      const fromPrevious = previousTop === null ? Infinity : (top - previousTop) * heightPx;
      const toMirror = (1 - 2 * top) * heightPx;
      if (fromPrevious < minGapPx || toMirror < minGapPx) continue;
    }
    kept.push(db);
    previousTop = top;
  }
  return kept.flatMap((db) => {
    const top = barTopFraction(10 ** (db / 20), fill);
    return [
      { db, top, half: "upper" as const },
      { db, top: 1 - top, half: "lower" as const },
    ];
  });
}
