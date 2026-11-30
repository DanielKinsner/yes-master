import { act, type ReactElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { SmartMatchView } from "../lib/smart-match";
import { SMART_MATCH_GRAPH_CAPTION, SmartMatchPill } from "./SmartMatchPill";

// Advanced layout plan (2026-11-30) L8 to L12 and R6: Smart Match in Advanced
// is a pill in the Equalizer header that opens a popover holding the card.

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean })
  .IS_REACT_ACT_ENVIRONMENT = true;

let root: Root | null = null;

async function render(ui: ReactElement): Promise<HTMLDivElement> {
  const container = document.createElement("div");
  document.body.appendChild(container);
  // Something focusable outside the pill, for the focus-leaving cases.
  const outside = document.createElement("button");
  outside.id = "outside";
  outside.textContent = "Outside";
  document.body.appendChild(outside);
  root = createRoot(container);
  await act(async () => {
    root!.render(ui);
  });
  return container;
}

afterEach(async () => {
  await act(async () => root?.unmount());
  root = null;
  document.body.innerHTML = "";
});

const BANDS = [
  { gap_db: -0.6, correction_db: 0, capped: false },
  { gap_db: -2.4, correction_db: -1.2, capped: false },
  { gap_db: -2.6, correction_db: -1.3, capped: false },
  { gap_db: 0.4, correction_db: 0, capped: false },
  { gap_db: 0.9, correction_db: 0.45, capped: false },
  { gap_db: 1.6, correction_db: 0.8, capped: false },
];

const APPLIED_LINE =
  'Matching "Warm Reference": cleared 1.3 dB of mud, tamed 1.2 dB of boom, added 0.8 dB of air.';

function makeView(overrides: Partial<SmartMatchView> = {}): SmartMatchView {
  return {
    state: "applied",
    name: "Warm Reference",
    enabled: true,
    amount: 0.5,
    line: APPLIED_LINE,
    partial: false,
    measuring: false,
    pending: false,
    bands: BANDS,
    ...overrides,
  };
}

const NO_REFERENCE: Partial<SmartMatchView> = {
  state: "no_reference",
  name: null,
  bands: null,
  line: "Pick a song you want this track to sit next to.",
};

function props(view: SmartMatchView) {
  return {
    view,
    onChoose: vi.fn(),
    onToggle: vi.fn(),
    onRemove: vi.fn(),
    onAmount: vi.fn(),
  };
}

const pill = () => document.querySelector<HTMLButtonElement>("button.smart-match-pill")!;
const popover = () => document.querySelector<HTMLElement>(".smart-match-popover");

async function click(el: Element | null) {
  await act(async () => {
    el?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
  });
}

describe("SmartMatchPill states (L8)", () => {
  it("no reference: Smart Match and the Beta tag, keeping the jump anchor", async () => {
    await render(<SmartMatchPill {...props(makeView(NO_REFERENCE))} />);
    const button = pill();
    expect(button.id).toBe("jump-smart-match");
    expect(button.textContent).toBe("Smart MatchBeta");
    expect(button.querySelector(".smart-match-pill-prefix")).toBeNull();
    expect(button.disabled).toBe(false);
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(button.dataset.state).toBe("no_reference");
  });

  it("reference on: the shortened name and the amount as a percentage, on", async () => {
    const long = "B".repeat(75);
    await render(<SmartMatchPill {...props(makeView({ name: long, amount: 0.65 }))} />);
    const button = pill();
    // Planning ruling at Checkpoint L-A: a dim "Match" says what the pill is.
    expect(button.querySelector(".smart-match-pill-prefix")!.textContent).toBe("Match");
    expect(button.querySelector(".smart-match-pill-name")!.textContent).toBe(`${"B".repeat(59)}…`);
    expect(button.querySelector(".smart-match-pill-amount")!.textContent).toBe("65%");
    expect(button.textContent).toBe(`Match${"B".repeat(59)}…65%`);
    expect(button.classList.contains("is-on")).toBe(true);
    expect(button.classList.contains("is-off")).toBe(false);
    // The full name stays available to assistive technology.
    expect(button.getAttribute("aria-label")).toBe(`Smart Match, ${long}, 65%`);
  });

  it("switched off: the same name and amount, off", async () => {
    await render(
      <SmartMatchPill
        {...props(makeView({ state: "switched_off", enabled: false, line: 'Match to "Warm Reference" is off.' }))}
      />,
    );
    const button = pill();
    expect(button.querySelector(".smart-match-pill-prefix")!.textContent).toBe("Match");
    expect(button.querySelector(".smart-match-pill-name")!.textContent).toBe("Warm Reference");
    expect(button.classList.contains("is-off")).toBe(true);
    // The accessible name is unchanged by the prefix.
    expect(button.getAttribute("aria-label")).toBe("Smart Match, Warm Reference, 50%");
    expect(button.classList.contains("is-on")).toBe(false);
  });

  it("measuring: busy", async () => {
    await render(
      <SmartMatchPill
        {...props(makeView({ ...NO_REFERENCE, state: "measuring", measuring: true, line: "Listening to your reference…" }))}
      />,
    );
    expect(pill().getAttribute("aria-busy")).toBe("true");
  });

  it("partial: the reference-on pill with the partial marking", async () => {
    await render(<SmartMatchPill {...props(makeView({ partial: true }))} />);
    expect(pill().classList.contains("is-on")).toBe(true);
    expect(pill().classList.contains("is-partial")).toBe(true);
  });

  it("Album: disabled, with the Album sentence as tooltip and assistive text (L12)", async () => {
    const album = "Smart Match applies to Track Master, not Album renders.";
    await render(
      <SmartMatchPill {...props(makeView({ state: "album_disabled", bands: null, line: album }))} />,
    );
    const button = pill();
    expect(button.disabled).toBe(true);
    expect(button.textContent).toBe("Smart MatchBeta");
    await click(button);
    expect(popover()).toBeNull();
    const anchor = document.querySelector<HTMLElement>(".smart-match-pill-anchor")!;
    // A disabled button cannot take focus; its anchor does instead.
    expect(anchor.tabIndex).toBe(0);
    expect(document.querySelector(".smart-match-pill-tip")!.textContent).toBe(album);
  });

  it.each([
    ["no reference", NO_REFERENCE],
    ["applied", {}],
    ["switched off", { state: "switched_off" as const, enabled: false, line: 'Match to "Warm Reference" is off.' }],
    ["album", { state: "album_disabled" as const, bands: null, line: "Smart Match applies to Track Master, not Album renders." }],
  ])("%s: the result line is the pill's live status, described-by text and tooltip", async (_n, overrides) => {
    const view = makeView(overrides);
    await render(<SmartMatchPill {...props(view)} />);
    const statuses = document.querySelectorAll('[role="status"]');
    expect(statuses).toHaveLength(1);
    const status = statuses[0];
    expect(status.textContent).toBe(view.line);
    expect(status.getAttribute("aria-live")).toBe("polite");
    expect(pill().getAttribute("aria-describedby")).toBe(status.id);
    const tip = document.querySelector(".smart-match-pill-tip")!;
    expect(tip.textContent).toBe(view.line);
    expect(tip.getAttribute("aria-hidden")).toBe("true");
  });
});

describe("SmartMatchPill popover (L9, L11, R6)", () => {
  it("opens on click and holds the card: the row, the table, the amount and three captions", async () => {
    const p = props(makeView());
    await render(<SmartMatchPill {...p} />);
    expect(popover()).toBeNull();
    await click(pill());
    const panel = popover()!;
    expect(panel).not.toBeNull();
    expect(pill().getAttribute("aria-expanded")).toBe("true");
    expect(pill().getAttribute("aria-controls")).toBe(panel.id);
    expect(panel.getAttribute("role")).toBe("dialog");
    expect(panel.getAttribute("aria-label")).toBe("Smart Match");
    // The row: name, switch, Change and Remove still do their one job.
    expect(panel.querySelector(".smart-match-name")!.textContent).toBe("Warm Reference");
    await click(panel.querySelector('[role="switch"]'));
    expect(p.onToggle).toHaveBeenCalledTimes(1);
    await click(panel.querySelector(".smart-match-change"));
    expect(p.onChoose).toHaveBeenCalledTimes(1);
    await click(panel.querySelector('[aria-label="Remove reference"]'));
    expect(p.onRemove).toHaveBeenCalledTimes(1);
    expect(panel.querySelector('table[aria-label="Smart Match bands"]')).not.toBeNull();
    expect(panel.querySelector('input[type="range"][aria-label="Match amount"]')).not.toBeNull();
    const captions = Array.from(panel.querySelectorAll(".smart-match-caption")).map((c) => c.textContent);
    expect(captions).toEqual([
      "Tone only. Loudness and width are not matched.",
      "Moves are applied before the compressor and limiter, so the final change can be smaller on loud material.",
      "On the graph, the outline is the gap and the solid bar is what was closed.",
    ]);
    expect(SMART_MATCH_GRAPH_CAPTION).toBe(captions[2]);
    // One live status while open, so a change is announced once.
    expect(document.querySelectorAll('[role="status"]')).toHaveLength(1);
    expect(panel.querySelector(".smart-match-line")!.textContent).toBe(APPLIED_LINE);
  });

  it("without a reference, the popover is where Choose reference… lives", async () => {
    const p = props(makeView(NO_REFERENCE));
    await render(<SmartMatchPill {...p} />);
    await click(pill());
    const choose = popover()!.querySelector<HTMLButtonElement>(".smart-match-choose")!;
    expect(choose.textContent).toBe("Choose reference…");
    await click(choose);
    expect(p.onChoose).toHaveBeenCalledTimes(1);
  });

  it("closes on Escape and returns focus to the pill", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    const amount = popover()!.querySelector<HTMLInputElement>('input[aria-label="Match amount"]')!;
    await act(async () => amount.focus());
    await act(async () => {
      amount.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    });
    expect(popover()).toBeNull();
    expect(pill().getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(pill());
  });

  it("closes on Escape even while focus is momentarily nowhere (a field just blurred itself)", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    // The Match amount's number box blurs itself on Enter, leaving focus on
    // <body> until the popover takes it back.
    await act(async () => {
      document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    });
    expect(popover()).toBeNull();
    expect(document.activeElement).toBe(pill());
  });

  it("leaves an Escape aimed at something else alone", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    await act(async () => {
      document.getElementById("outside")!.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    });
    expect(popover()).not.toBeNull();
  });

  it("closes when the pill is clicked again", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    await click(pill());
    expect(popover()).toBeNull();
  });

  it("closes on a click outside", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    await act(async () => {
      document.getElementById("outside")!.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    });
    expect(popover()).toBeNull();
  });

  it("stays open for a click inside it", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    await act(async () => {
      popover()!.querySelector("table")!.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    });
    expect(popover()).not.toBeNull();
  });

  it("closes when focus leaves it for another control", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    const amount = popover()!.querySelector<HTMLInputElement>('input[aria-label="Match amount"]')!;
    await act(async () => amount.focus());
    await act(async () => {
      document.getElementById("outside")!.focus();
      // The pill decides after the focus change has settled.
      await new Promise((resolve) => setTimeout(resolve, 0));
    });
    expect(popover()).toBeNull();
    expect(document.activeElement?.id).toBe("outside");
  });

  it("stays open while focus moves between the pill and the popover", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    const amount = popover()!.querySelector<HTMLInputElement>('input[aria-label="Match amount"]')!;
    await act(async () => {
      amount.focus();
      pill().focus();
      await new Promise((resolve) => setTimeout(resolve, 0));
    });
    expect(popover()).not.toBeNull();
  });

  it("closes if the surface turns to Album while open", async () => {
    const p = props(makeView());
    await render(<SmartMatchPill {...p} />);
    await click(pill());
    await act(async () => {
      root!.render(
        <SmartMatchPill
          {...p}
          view={makeView({ state: "album_disabled", bands: null, line: "Smart Match applies to Track Master, not Album renders." })}
        />,
      );
    });
    expect(popover()).toBeNull();
  });
});
