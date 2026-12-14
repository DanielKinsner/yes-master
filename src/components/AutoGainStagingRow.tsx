import { useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import type { LoudnessPriority } from "../bindings";
import {
  AUTO_GAIN_STAGING_COPY,
  LOUDNESS_PRIORITIES,
  type AutoGainStagingView,
} from "../lib/auto-gain-staging";

// Auto gain staging (plan Slice 6), placed in the deck's Loudness Target block
// by the advanced layout plan (2026-11-30, L2 to L5, L12): a head row with the
// label, the Beta tag and the switch; the status line while the switch is on;
// the Clean / Reach target tabs while it is on. Since 2026-12-08 a hint may
// follow the status line (how to compare by ear, while `Preview LUFS` is off).
//
// The deck never grows for this row. Off and in Album the line is not shown
// (it stays the live status for assistive technology and is the head row's
// hover and focus tooltip); on, the line shows as many whole lines as the
// block has room for and ends in an ellipsis, with the full text in the same
// tooltip. The hint comes second: it is drawn only when a whole line is left
// over once the status line has what it needs, and is otherwise in the
// tooltip and read by assistive technology, like any text that does not fit.

export interface AutoGainStagingActions {
  onToggle: () => void;
  onPriority: (priority: LoudnessPriority) => void;
}

/// The most lines the status line shows when there is room.
export const AGS_LINE_MAX = 3;

/// How many whole lines of the status line fit in `availablePx` (L5). Zero
/// means not one line fits: the line is then not drawn, and its text stays
/// in the tooltip and for assistive technology. Without a measurable layout
/// (no line height, as under jsdom) the cap applies.
export function agsLineClamp(availablePx: number, lineHeightPx: number, max = AGS_LINE_MAX): number {
  if (!(lineHeightPx > 0) || !Number.isFinite(availablePx)) return max;
  // Half a pixel of slack absorbs sub-pixel rounding of the measured boxes.
  return Math.max(0, Math.min(max, Math.floor((availablePx + 0.5) / lineHeightPx)));
}

export function AutoGainStagingRow({
  view,
  onToggle,
  onPriority,
}: AutoGainStagingActions & { view: AutoGainStagingView }) {
  const rowRef = useRef<HTMLDivElement | null>(null);
  const lineRef = useRef<HTMLParagraphElement | null>(null);
  const hintRef = useRef<HTMLParagraphElement | null>(null);

  // Owner, 2026-12-14 ("Yes, hide on click"): a click in the head row (the
  // switch, or in Album the row itself, under the disabled switch) puts the
  // tooltip away at once, with the pointer still there, so the loudness
  // number and the profile menu behind it are seen. So does Enter on the
  // switch, which is a click (Space is the transport). It comes back on the
  // next arrival, tracked apart for the two ways in: for hover once the
  // pointer has left the row or entered it, for focus once focus has left
  // the head row or entered it. CSS reads the two marks.
  const [tipAway, setTipAway] = useState({ hover: false, focus: false });
  const putTipAway = () => setTipAway({ hover: true, focus: true });
  const tipBackOnHover = () => setTipAway((away) => (away.hover ? { ...away, hover: false } : away));
  const tipBackOnFocus = () => setTipAway((away) => (away.focus ? { ...away, focus: false } : away));

  // V5 (since-beta verification): the Loudness priority radios are a radio
  // group. Left/Up and Right/Down choose the previous or next radio, wrapping,
  // and focus follows; Space chooses the focused one (the owner's 2026-08-25
  // carve-out: radios keep Space). Those keys stop here, so the app's
  // transport handlers (on window) never see them: no play/pause, no seek.
  // Enter stays the button's own click. Modified keys pass through, so
  // Ctrl/Cmd+Z is still undo.
  const onPriorityKey = (e: KeyboardEvent<HTMLButtonElement>, index: number) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const count = LOUDNESS_PRIORITIES.length;
    let next: number;
    if (e.key === "ArrowLeft" || e.key === "ArrowUp") next = (index - 1 + count) % count;
    else if (e.key === "ArrowRight" || e.key === "ArrowDown") next = (index + 1) % count;
    else if (e.key === " " || e.code === "Space") next = index;
    else return;
    e.preventDefault();
    e.stopPropagation();
    const choice = LOUDNESS_PRIORITIES[next].value;
    if (choice !== view.priority) onPriority(choice);
    if (next !== index) {
      const radios = e.currentTarget.parentElement?.querySelectorAll<HTMLButtonElement>('[role="radio"]');
      radios?.[next]?.focus();
    }
  };
  // L3 and L12: off, and in Album, the visible state is the head row alone.
  const lineShown = view.enabled && !view.disabled;

  // L5: fit the line to the room the row is given. The row fills a slot whose
  // height does not depend on this content, so measuring it cannot feed back.
  useLayoutEffect(() => {
    const row = rowRef.current;
    const line = lineRef.current;
    if (!row || !line) return;
    // Presentation state lives in data attributes React never writes, so a
    // re-render cannot wipe it between two fits.
    const fit = () => {
      const hint = hintRef.current;
      if (!lineShown || row.clientHeight === 0) {
        line.style.removeProperty("--ags-line-clamp");
        delete line.dataset.clampedAway;
        delete row.dataset.truncated;
        if (hint) delete hint.dataset.clampedAway;
        return;
      }
      const style = getComputedStyle(row);
      const gap = parseFloat(style.rowGap) || 0;
      const lineHeight = parseFloat(getComputedStyle(line).lineHeight);
      // The room left for the line: the row less everything else in it.
      const room = () => {
        let others = 0;
        let count = 0;
        for (const child of Array.from(row.children) as HTMLElement[]) {
          if (child === line || child === hint) continue;
          const position = getComputedStyle(child).position;
          if (position === "absolute" || position === "fixed") continue;
          others += child.offsetHeight;
          count += 1;
        }
        // The line sits between the others: one gap per neighbour.
        return row.clientHeight - others - gap * count;
      };
      // The tabs' heading (2026-12-11) is drawn only where the status line
      // still has a whole line beside it: in the deck's shortest wide sizes
      // it would take the status line's only one. There it stays the tabs'
      // accessible name, not drawn. The test is on the room, not on the
      // text, so at one window size the heading is always drawn or never.
      const heading = row.querySelector<HTMLElement>(".ags-priority-label");
      if (heading) delete heading.dataset.clampedAway;
      let available = room();
      if (heading && agsLineClamp(available, lineHeight) === 0) {
        heading.dataset.clampedAway = "";
        available = room();
      }
      const lines = agsLineClamp(available, lineHeight);
      line.style.setProperty("--ags-line-clamp", String(Math.max(1, lines)));
      if (lines === 0) line.dataset.clampedAway = "";
      else delete line.dataset.clampedAway;
      // The hint takes a whole line only when one is left over beside the
      // status line. The status line is counted at two lines even while it
      // is shorter (`Measuring this song…` is one line, the numbers two), so
      // the hint does not appear for the measuring seconds and then vanish:
      // at one window size it is either always drawn or never.
      let hintHidden = false;
      if (hint) {
        delete hint.dataset.clampedAway;
        const status = Math.max(line.offsetHeight, Math.min(lines, 2) * lineHeight);
        hintHidden = lines === 0 || status + gap + hint.offsetHeight > available + 0.5;
        if (hintHidden) hint.dataset.clampedAway = "";
      }
      // The tooltip shows the full text only when some of it is hidden.
      const truncated =
        lines === 0 || line.scrollHeight > line.clientHeight + 1 || hintHidden;
      if (truncated) row.dataset.truncated = "";
      else delete row.dataset.truncated;
    };
    fit();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(fit);
    observer.observe(row);
    return () => observer.disconnect();
  }, [lineShown, view.line, view.hint, view.showPriority, view.pending]);

  return (
    <div
      ref={rowRef}
      className={"ags-row" + (lineShown ? "" : " is-collapsed")}
      data-state={view.state}
      aria-busy={view.pending || undefined}
      data-tip-hover-off={tipAway.hover ? "" : undefined}
      data-tip-focus-off={tipAway.focus ? "" : undefined}
      onPointerEnter={tipBackOnHover}
      onPointerLeave={tipBackOnHover}
    >
      <div
        className="ags-head"
        onClick={putTipAway}
        onFocus={tipBackOnFocus}
        onBlur={tipBackOnFocus}
        // A disabled switch cannot take focus; the head row does instead, so
        // keyboard users still reach the Album sentence (the Width slider's
        // tooltip anchor does the same).
        tabIndex={view.disabled ? 0 : undefined}
        aria-describedby={view.disabled ? "ags-line" : undefined}
      >
        <span className="ags-label" id="ags-label">
          {AUTO_GAIN_STAGING_COPY.label}
          <span className="ags-beta">{AUTO_GAIN_STAGING_COPY.tag}</span>
        </span>
        <button
          type="button"
          role="switch"
          className="ags-switch"
          aria-checked={view.enabled && !view.disabled}
          aria-labelledby="ags-label"
          aria-describedby={view.hint ? "ags-line ags-hint" : "ags-line"}
          disabled={view.disabled}
          onClick={onToggle}
        >
          <span className="ags-switch-knob" aria-hidden="true" />
        </button>
      </div>
      <p
        ref={lineRef}
        id="ags-line"
        className={
          "ags-line" +
          (view.pending ? " is-pending" : "") +
          (lineShown ? "" : " sr-only")
        }
        role="status"
        aria-live="polite"
      >
        {view.line}
      </p>
      {view.hint && (
        <p ref={hintRef} id="ags-hint" className="ags-hint">
          {view.hint}
        </p>
      )}
      {view.showPriority && (
        <div className="ags-priority">
          {/* The radiogroup's name, as visible text since 2026-12-11. */}
          <span className="ags-priority-label" id="ags-priority-label">
            {AUTO_GAIN_STAGING_COPY.priority}
          </span>
          <div
            className="compressor-mode-tabs ags-priority-options"
            role="radiogroup"
            aria-labelledby="ags-priority-label"
          >
            {LOUDNESS_PRIORITIES.map((option, index) => (
              <button
                key={option.value}
                type="button"
                role="radio"
                aria-checked={view.priority === option.value}
                // V5: one Tab stop for the group, on the checked radio.
                tabIndex={view.priority === option.value ? 0 : -1}
                className={
                  "compressor-mode-tab" +
                  (view.priority === option.value ? " is-active" : "")
                }
                onClick={() => onPriority(option.value)}
                onKeyDown={(e) => onPriorityKey(e, index)}
              >
                {option.label}
              </button>
            ))}
          </div>
        </div>
      )}
      {/* The full line on hover and keyboard focus (L3, L5). The status above
          already carries it for assistive technology, so this copy is hidden
          from it. */}
      <span className="ags-tip" aria-hidden="true">
        {view.hint ? `${view.line} ${view.hint}` : view.line}
      </span>
    </div>
  );
}
