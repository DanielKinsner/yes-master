import { useEffect, useId, useLayoutEffect, useRef, useState, type FocusEvent, type KeyboardEvent } from "react";
import { createPortal } from "react-dom";
import type { SmartMatchView } from "../lib/smart-match";
import { SMART_MATCH_COPY, displayReferenceName } from "../lib/smart-match";
import { SmartMatchCard, type SmartMatchActions } from "./SmartMatchRow";
import { SMART_MATCH_OVERLAY_ATTRIBUTE } from "./ReferenceMenu";

// Smart Match in Advanced (advanced layout plan, 2026-11-30, L8 to L12): a
// header control in the Equalizer header. After the owner's look it was
// restyled as a sibling of the Auto gain staging head row: a flat button with
// a state dot, the label in the deck's small caps and the Beta tag, then the
// reference and the amount in normal case. When the header is narrow it drops
// the Beta tag, then the name, then shortens the label to "Match"; the amount
// always stays and the accessible name never changes. Clicking it opens a
// popover holding today's Advanced card (the row,
// the six-band table, the Match amount and the captions) plus one caption for
// the bars on the graph. The popover is `position: fixed` in a portal at the
// end of <body>, so it costs the deck no height and nothing clips or offsets
// it (the console's finished entrance animation leaves an identity transform
// on `.console-controls`, which would otherwise become its containing block
// and clip it). Tab still runs in reading order: pill, the popover's controls,
// then the control after the pill.
//
// The anchored-disclosure behaviour follows SourceInsight: outside click and
// Escape close it. Focus leaving it closes it too; Escape returns focus to the
// pill. The result line is always mounted as the pill's live status and
// described-by text, so a screen reader hears what it heard in the rail card.
// Its visible tooltip (hover and keyboard focus) is portalled too and sits
// above the header, so it never covers the Equalizer plot and the deck's
// clipping cannot cut it.

/// The one new visible string the plan approves (L11).
export const SMART_MATCH_GRAPH_CAPTION = SMART_MATCH_COPY.graphCaption;

const VIEWPORT_MARGIN = 8;
const PILL_GAP = 6;

const TABBABLE =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

function tabbables(root: ParentNode): HTMLElement[] {
  return Array.from(root.querySelectorAll<HTMLElement>(TABBABLE)).filter(
    (el) => el.tabIndex >= 0 && el.getClientRects().length > 0,
  );
}

function percent(amount: number): string {
  return `${Math.round(amount * 100)}%`;
}

/// The state dot (ruling 3): hollow without a reference, switched off or in
/// Album; the accent when on; the warm accent when the match is partial; the
/// app's busy throb while a pick is measured.
export function smartMatchDot(view: SmartMatchView): "hollow" | "on" | "partial" | "busy" {
  if (view.measuring) return "busy";
  if (view.state === "album_disabled" || view.name === null || !view.enabled) return "hollow";
  return view.partial ? "partial" : "on";
}

/// How much a narrow header drops (ruling 5): 0 nothing, 1 the Beta tag,
/// 2 also the name, 3 also "Smart Match" shortened to "Match".
const FIT_LEVELS = 3;

export function SmartMatchPill({
  view,
  onChoose,
  onToggle,
  onRemove,
  onUseReferenceLoudness,
  onMeasureAgain,
  recent,
  everySong,
  onAmount,
}: SmartMatchActions & { view: SmartMatchView; onAmount: (amount: number) => void }) {
  const [open, setOpen] = useState(false);
  const anchorRef = useRef<HTMLDivElement | null>(null);
  const pillRef = useRef<HTMLButtonElement | null>(null);
  const panelRef = useRef<HTMLDivElement | null>(null);
  const panelId = useId();
  const lineId = useId();
  const tipRef = useRef<HTMLSpanElement | null>(null);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const album = view.state === "album_disabled";
  // L12: Album disables the pill, and closes the popover if it was open.
  const shown = open && !album;
  const hasReference = view.name !== null && !album;
  const tipShown = (hovered || focused) && !shown;

  // Ruling 5: drop parts in order until the control fits its header. The
  // header's width comes from the deck's grid, not from this content, so
  // measuring it cannot feed back. `data-fit` is written straight to the DOM:
  // React never sets it, so a re-render cannot wipe it.
  useLayoutEffect(() => {
    const button = pillRef.current;
    const anchor = anchorRef.current;
    if (!button || !anchor) return;
    const fit = () => {
      for (let level = 0; level <= FIT_LEVELS; level += 1) {
        button.dataset.fit = String(level);
        if (button.scrollWidth <= button.clientWidth + 1) return;
      }
    };
    fit();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(fit);
    observer.observe(anchor.parentElement ?? anchor);
    return () => observer.disconnect();
  }, [hasReference, view.name, view.amount]);

  // Ruling 6: the tooltip sits above the header, inside the window.
  useLayoutEffect(() => {
    if (!tipShown) return;
    const tip = tipRef.current;
    const anchor = anchorRef.current;
    if (!tip || !anchor) return;
    const r = anchor.getBoundingClientRect();
    if (r.width === 0 && r.height === 0) return; // no layout (tests)
    const viewWidth = document.documentElement.clientWidth || window.innerWidth;
    const viewHeight = document.documentElement.clientHeight || window.innerHeight;
    const width = tip.offsetWidth;
    const height = tip.offsetHeight;
    const above = r.top - PILL_GAP - height;
    const placeAbove = above >= VIEWPORT_MARGIN || r.bottom + PILL_GAP + height > viewHeight - VIEWPORT_MARGIN;
    const left = Math.max(VIEWPORT_MARGIN, Math.min(r.right - width, viewWidth - VIEWPORT_MARGIN - width));
    tip.style.left = `${Math.round(left)}px`;
    tip.style.top = `${Math.round(placeAbove ? Math.max(VIEWPORT_MARGIN, above) : r.bottom + PILL_GAP)}px`;
    tip.dataset.placement = placeAbove ? "above" : "below";
  }, [tipShown, view.line]);

  useEffect(() => {
    if (album) setOpen(false);
  }, [album]);

  // The pill and its popover are one widget for focus and clicks. So are the
  // reference menu and its question, which are drawn on the page body.
  const inside = (node: Node | null): boolean => {
    if (!node) return false;
    if (anchorRef.current?.contains(node) || panelRef.current?.contains(node)) return true;
    const element = node instanceof Element ? node : node.parentElement;
    return !!element?.closest(`[${SMART_MATCH_OVERLAY_ATTRIBUTE}]`);
  };

  // Outside click closes it (SourceInsight's rule).
  useEffect(() => {
    if (!shown) return;
    const onDown = (event: Event) => {
      if (inside(event.target as Node)) return;
      setOpen(false);
    };
    window.addEventListener("pointerdown", onDown);
    return () => window.removeEventListener("pointerdown", onDown);
    // `inside` reads refs only.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [shown]);

  // Escape while focus is momentarily on <body> (the Match amount's number
  // box blurs itself on Enter) still closes it, as SourceInsight's window
  // listener does. An Escape aimed at another control is left alone; one
  // from inside the widget was already handled by onKeyDown below.
  useEffect(() => {
    if (!shown) return;
    const onKey = (event: globalThis.KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      const target = event.target as Node | null;
      if (target && target !== document.body && target !== document.documentElement) return;
      setOpen(false);
      pillRef.current?.focus();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [shown]);

  // R6: fully inside the window. Above the pill when it fits there (the deck
  // sits low in the window), else on whichever side has more room, scrolling
  // inside itself only if even that is too short.
  useLayoutEffect(() => {
    if (!shown) return;
    const place = () => {
      const panel = panelRef.current;
      const pill = pillRef.current;
      if (!panel || !pill) return;
      const viewWidth = document.documentElement.clientWidth || window.innerWidth;
      const viewHeight = document.documentElement.clientHeight || window.innerHeight;
      const r = pill.getBoundingClientRect();
      const above = r.top - PILL_GAP - VIEWPORT_MARGIN;
      const below = viewHeight - r.bottom - PILL_GAP - VIEWPORT_MARGIN;
      panel.style.maxHeight = "";
      const natural = panel.offsetHeight;
      const placeAbove = natural <= above || above >= below;
      const room = Math.max(0, placeAbove ? above : below);
      if (natural > room) panel.style.maxHeight = `${Math.floor(room)}px`;
      const height = Math.min(natural, room);
      const width = panel.offsetWidth;
      const left = Math.max(
        VIEWPORT_MARGIN,
        Math.min(r.right - width, viewWidth - VIEWPORT_MARGIN - width),
      );
      const top = placeAbove ? r.top - PILL_GAP - height : r.bottom + PILL_GAP;
      panel.style.left = `${Math.round(left)}px`;
      panel.style.top = `${Math.round(top)}px`;
      panel.dataset.placement = placeAbove ? "above" : "below";
    };
    place();
    window.addEventListener("resize", place);
    // The workspace scrolls at the smallest window; follow the pill.
    window.addEventListener("scroll", place, true);
    return () => {
      window.removeEventListener("resize", place);
      window.removeEventListener("scroll", place, true);
    };
  }, [shown, view]);

  // Keys from the portal reach here through React's tree.
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (!shown) return;
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      setOpen(false);
      pillRef.current?.focus();
      return;
    }
    if (event.key !== "Tab") return;
    const panel = panelRef.current;
    const pill = pillRef.current;
    if (!panel || !pill) return;
    const inPanel = tabbables(panel);
    const target = event.target as HTMLElement;
    if (target === pill && !event.shiftKey) {
      // Into the popover, as if it followed the pill in the page.
      event.preventDefault();
      (inPanel[0] ?? panel).focus();
    } else if (panel.contains(target) && event.shiftKey && (target === panel || target === inPanel[0])) {
      event.preventDefault();
      pill.focus();
    } else if (panel.contains(target) && !event.shiftKey && (inPanel.length === 0 || target === inPanel[inPanel.length - 1])) {
      // Out of the popover to whatever follows the pill; leaving closes it.
      event.preventDefault();
      const page = tabbables(document).filter((el) => !panel.contains(el));
      const next = page[page.indexOf(pill) + 1];
      setOpen(false);
      (next ?? pill).focus();
    }
  };

  // Focus leaving the pill and its popover closes it. Decided once the focus
  // change has settled: a focused control that a re-render removed, or the
  // window handing focus to a native file dialog, is not focus leaving.
  const onBlur = (event: FocusEvent<HTMLDivElement>) => {
    if (!shown) return;
    const next = event.relatedTarget as Node | null;
    if (next && inside(next)) return;
    window.setTimeout(() => {
      if (!anchorRef.current) return;
      const active = document.activeElement;
      if (active && inside(active)) return;
      if (!active || active === document.body) {
        // Lost, not moved: keep the popover and keep keyboard users in it.
        panelRef.current?.focus();
        return;
      }
      setOpen(false);
    }, 0);
  };

  return (
    <div
      ref={anchorRef}
      className={"smart-match-pill-anchor" + (shown ? " is-open" : "")}
      onKeyDown={onKeyDown}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      onFocus={() => setFocused(true)}
      onBlur={(event) => {
        // The tooltip follows focus on the pill or its anchor only; focus in
        // the portalled popover reaches here through React's tree too.
        const next = event.relatedTarget as Node | null;
        if (!next || !anchorRef.current?.contains(next)) setFocused(false);
        onBlur(event);
      }}
      // A disabled pill cannot take focus; its anchor does, so keyboard users
      // still reach the Album sentence (the Width slider's anchor pattern).
      tabIndex={album ? 0 : undefined}
      aria-describedby={album ? lineId : undefined}
    >
      <button
        ref={pillRef}
        id="jump-smart-match"
        type="button"
        className="smart-match-pill"
        data-state={view.state}
        data-dot={smartMatchDot(view)}
        aria-haspopup="dialog"
        aria-expanded={shown}
        aria-controls={shown ? panelId : undefined}
        aria-describedby={lineId}
        aria-busy={view.measuring || undefined}
        // Fixed whatever the width drops, and the same names as before the
        // restyle ("Smart Match Beta" was the old content's name).
        aria-label={
          hasReference
            ? `${SMART_MATCH_COPY.label}, ${view.name}, ${percent(view.amount)}`
            : `${SMART_MATCH_COPY.label} ${SMART_MATCH_COPY.tag}`
        }
        disabled={album}
        onClick={() => setOpen((value) => !value)}
      >
        <span className="smart-match-pill-dot" aria-hidden="true" />
        {/* The gain staging head row's structure: the Beta tag inside the label. */}
        <span className="smart-match-pill-label">
          <span className="smart-match-pill-label-full">{SMART_MATCH_COPY.label}</span>
          <span className="smart-match-pill-label-short">{SMART_MATCH_COPY.shortLabel}</span>
          <span className="smart-match-beta">{SMART_MATCH_COPY.tag}</span>
        </span>
        {hasReference && (
          <>
            <span className="smart-match-pill-name">{displayReferenceName(view.name ?? "")}</span>
            <span className="smart-match-pill-amount">{percent(view.amount)}</span>
          </>
        )}
      </button>
      <p id={lineId} className="sr-only" role="status" aria-live="polite">
        {view.line}
      </p>
      {/* The result line on hover and keyboard focus; the status above
          already carries it for assistive technology. */}
      {tipShown &&
        createPortal(
          <span ref={tipRef} className="smart-match-pill-tip" aria-hidden="true" data-placement="above">
            {view.line}
          </span>,
          document.body,
        )}
      {shown &&
        createPortal(
          <div
            ref={panelRef}
            id={panelId}
            className="smart-match-popover"
            role="dialog"
            aria-label={SMART_MATCH_COPY.label}
            // Clicking a non-focusable part of the popover focuses the
            // popover itself, so it does not read as focus leaving.
            tabIndex={-1}
          >
            <SmartMatchCard
              view={view}
              onChoose={onChoose}
              onToggle={onToggle}
              onRemove={onRemove}
              onUseReferenceLoudness={onUseReferenceLoudness}
              onMeasureAgain={onMeasureAgain}
              recent={recent}
              everySong={everySong}
              onAmount={onAmount}
              live={false}
            >
              <p className="smart-match-caption">{SMART_MATCH_GRAPH_CAPTION}</p>
            </SmartMatchCard>
          </div>,
          document.body,
        )}
    </div>
  );
}
