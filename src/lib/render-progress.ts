/// What a render progress line says after its label (beta-fix S7).
///
/// The engine reports 100% when its DSP pass ends, but the export is still
/// converting, verifying and writing (and can still be cancelled). Showing
/// "100%" there read as done; the line says "Finishing…" until the render
/// command actually settles.
export function renderProgressText(label: string, fraction: number): string {
  if (fraction >= 1) return `${label} · Finishing…`;
  const percent = Math.round(Math.max(0, Math.min(1, fraction)) * 100);
  return `${label} ${percent}%`;
}
