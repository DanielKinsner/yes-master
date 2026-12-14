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
    referenceLoudness: null,
    atReferenceLoudness: false,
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

// Restyled at the owner's request (planning ruling, 2026-11-30): a flat
// header button that reads as a sibling of the Auto gain staging head row.
// A state dot, the label in the deck's small caps, the Beta tag, and with a
// reference the name and amount in normal case. The id, the accessible
// names, the popover and its behaviour are unchanged.
describe("SmartMatchPill states (L8, restyled)", () => {
  const part = (selector: string) => pill().querySelector(selector);

  it("no reference: a hollow dot, Smart Match and the Beta tag, keeping the jump anchor", async () => {
    await render(<SmartMatchPill {...props(makeView(NO_REFERENCE))} />);
    const button = pill();
    expect(button.id).toBe("jump-smart-match");
    expect(button.dataset.dot).toBe("hollow");
    expect(part(".smart-match-pill-dot")!.getAttribute("aria-hidden")).toBe("true");
    expect(part(".smart-match-pill-label-full")!.textContent).toBe("Smart Match");
    // The narrow-width label (ruling 5); CSS shows one of the two.
    expect(part(".smart-match-pill-label-short")!.textContent).toBe("Match");
    expect(part(".smart-match-beta")!.textContent).toBe("Beta");
    expect(part(".smart-match-pill-name")).toBeNull();
    expect(part(".smart-match-pill-amount")).toBeNull();
    // The old dim prefix is gone (it replaced ruling 5 of Checkpoint L-A).
    expect(part(".smart-match-pill-prefix")).toBeNull();
    // The accessible name is what the old pill's content gave, at any width.
    expect(button.getAttribute("aria-label")).toBe("Smart Match Beta");
    expect(button.disabled).toBe(false);
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(button.dataset.state).toBe("no_reference");
  });

  it("reference on: an accent dot, the label, then the shortened name and the amount", async () => {
    const long = "B".repeat(75);
    await render(<SmartMatchPill {...props(makeView({ name: long, amount: 0.65 }))} />);
    const button = pill();
    expect(button.dataset.dot).toBe("on");
    expect(part(".smart-match-pill-label-full")!.textContent).toBe("Smart Match");
    expect(part(".smart-match-beta")!.textContent).toBe("Beta");
    expect(part(".smart-match-pill-name")!.textContent).toBe(`${"B".repeat(59)}…`);
    expect(part(".smart-match-pill-amount")!.textContent).toBe("65%");
    expect(part(".smart-match-pill-prefix")).toBeNull();
    // The full name stays available to assistive technology.
    expect(button.getAttribute("aria-label")).toBe(`Smart Match, ${long}, 65%`);
  });

  it("switched off: the same name and amount, with a hollow dot", async () => {
    await render(
      <SmartMatchPill
        {...props(makeView({ state: "switched_off", enabled: false, line: 'Match to "Warm Reference" is off.' }))}
      />,
    );
    const button = pill();
    expect(button.dataset.dot).toBe("hollow");
    expect(part(".smart-match-pill-name")!.textContent).toBe("Warm Reference");
    expect(part(".smart-match-pill-amount")!.textContent).toBe("50%");
    expect(button.getAttribute("aria-label")).toBe("Smart Match, Warm Reference, 50%");
  });

  it("measuring: busy, with the busy dot", async () => {
    await render(
      <SmartMatchPill
        {...props(makeView({ ...NO_REFERENCE, state: "measuring", measuring: true, line: "Listening to your reference…" }))}
      />,
    );
    expect(pill().getAttribute("aria-busy")).toBe("true");
    expect(pill().dataset.dot).toBe("busy");
  });

  it("partial: the warm dot", async () => {
    await render(<SmartMatchPill {...props(makeView({ partial: true }))} />);
    expect(pill().dataset.dot).toBe("partial");
  });

  it("Album: disabled, with the Album sentence as tooltip and assistive text (L12)", async () => {
    const album = "Smart Match applies to Track Master, not Album renders.";
    await render(
      <SmartMatchPill {...props(makeView({ state: "album_disabled", bands: null, line: album }))} />,
    );
    const button = pill();
    expect(button.disabled).toBe(true);
    expect(button.dataset.dot).toBe("hollow");
    expect(part(".smart-match-pill-label-full")!.textContent).toBe("Smart Match");
    expect(part(".smart-match-pill-name")).toBeNull();
    expect(button.getAttribute("aria-label")).toBe("Smart Match Beta");
    await click(button);
    expect(popover()).toBeNull();
    const anchor = document.querySelector<HTMLElement>(".smart-match-pill-anchor")!;
    // A disabled button cannot take focus; its anchor does instead, and
    // focusing it shows the sentence.
    expect(anchor.tabIndex).toBe(0);
    await act(async () => anchor.focus());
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
    // The tooltip shows on hover.
    await act(async () => {
      document.querySelector(".smart-match-pill-anchor")!.dispatchEvent(new MouseEvent("mouseover", { bubbles: true }));
    });
    const tip = document.querySelector(".smart-match-pill-tip")!;
    expect(tip.textContent).toBe(view.line);
    expect(tip.getAttribute("aria-hidden")).toBe("true");
  });
});

describe("SmartMatchPill tooltip (ruling 6: above the header, off the plot)", () => {
  const anchor = () => document.querySelector<HTMLElement>(".smart-match-pill-anchor")!;
  const tip = () => document.querySelector<HTMLElement>(".smart-match-pill-tip");

  it("shows on hover and keyboard focus, above the header, outside the deck's clipping", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    expect(tip()).toBeNull();
    await act(async () => {
      anchor().dispatchEvent(new MouseEvent("mouseover", { bubbles: true }));
    });
    expect(tip()!.textContent).toBe(APPLIED_LINE);
    // In <body>, not inside the deck, so the deck cannot clip it.
    expect(anchor().contains(tip())).toBe(false);
    expect(tip()!.parentElement).toBe(document.body);
    expect(tip()!.dataset.placement).toBe("above");
    await act(async () => {
      anchor().dispatchEvent(new MouseEvent("mouseout", { bubbles: true, relatedTarget: document.body }));
    });
    expect(tip()).toBeNull();
    await act(async () => pill().focus());
    expect(tip()!.textContent).toBe(APPLIED_LINE);
    await act(async () => pill().blur());
    expect(tip()).toBeNull();
  });

  it("stays hidden while the popover is open", async () => {
    await render(<SmartMatchPill {...props(makeView())} />);
    await click(pill());
    await act(async () => pill().focus());
    expect(popover()).not.toBeNull();
    expect(tip()).toBeNull();
  });
});

describe("SmartMatchPill narrow headers (ruling 5)", () => {
  // jsdom has no layout: give the button a width and a content width per
  // fit level, as the browser would measure them.
  function stubWidths(available: number, content: Record<string, number>) {
    const proto = HTMLElement.prototype as unknown as Record<string, unknown>;
    const client = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "clientWidth");
    const scroll = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "scrollWidth");
    Object.defineProperty(proto, "clientWidth", {
      configurable: true,
      get(this: HTMLElement) {
        return this.id === "jump-smart-match" ? available : 0;
      },
    });
    Object.defineProperty(proto, "scrollWidth", {
      configurable: true,
      get(this: HTMLElement) {
        return this.id === "jump-smart-match" ? content[this.dataset.fit ?? "0"] : 0;
      },
    });
    return () => {
      if (client) Object.defineProperty(HTMLElement.prototype, "clientWidth", client);
      if (scroll) Object.defineProperty(HTMLElement.prototype, "scrollWidth", scroll);
    };
  }

  it.each([
    [300, "0"],
    [210, "1"],
    [130, "2"],
    [100, "3"],
    [40, "3"],
  ])("with %i px it drops the Beta tag, then the name, then shortens the label (level %s)", async (available, level) => {
    const restore = stubWidths(available, { "0": 250, "1": 200, "2": 120, "3": 90 });
    try {
      await render(<SmartMatchPill {...props(makeView())} />);
      expect(pill().dataset.fit).toBe(level);
      // The amount always stays, and the accessible name never changes.
      expect(pill().querySelector(".smart-match-pill-amount")!.textContent).toBe("50%");
      expect(pill().getAttribute("aria-label")).toBe("Smart Match, Warm Reference, 50%");
    } finally {
      restore();
    }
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

// 2026-12-11, follow-ups step 7a: the popover carries the reference's
// loudness and its two actions through to the card.
describe("the reference's loudness in the popover", () => {
  it("\"Use reference loudness\" reaches the caller", async () => {
    const onUseReferenceLoudness = vi.fn();
    await render(
      <SmartMatchPill
        {...props(makeView({ referenceLoudness: -8.27 }))}
        onUseReferenceLoudness={onUseReferenceLoudness}
        onMeasureAgain={vi.fn()}
      />,
    );
    await click(pill());
    expect(popover()?.querySelector(".smart-match-reference-loudness-value")?.textContent).toBe(
      "Your reference: −8.3 LUFS",
    );
    await click(popover()!.querySelector("button.smart-match-use-loudness"));
    expect(onUseReferenceLoudness).toHaveBeenCalledTimes(1);
    // Pressing it leaves the popover open.
    expect(popover()).not.toBeNull();
  });

  it("\"Measure again\" reaches the caller for a reference with no loudness", async () => {
    const onMeasureAgain = vi.fn();
    await render(
      <SmartMatchPill
        {...props(makeView({ referenceLoudness: "unmeasured" }))}
        onUseReferenceLoudness={vi.fn()}
        onMeasureAgain={onMeasureAgain}
      />,
    );
    await click(pill());
    expect(popover()?.querySelector("button.smart-match-use-loudness")).toBeNull();
    await click(popover()!.querySelector("button.smart-match-measure-again"));
    expect(onMeasureAgain).toHaveBeenCalledTimes(1);
  });
});

// 2026-12-11, follow-ups step 7b: the reference menu and its question are
// drawn on the page body, and still belong to the popover.
describe("the reference menu belongs to the popover", () => {
  it("a click or focus inside the menu does not close the popover; one outside does", async () => {
    await render(
      <SmartMatchPill
        {...props(makeView())}
        recent={{
          references: [{ name: "Night Drive", spectral_6: { sub: 0.2, low: 0.28, low_mid: 0.2, mid: 0.16, presence: 0.1, air: 0.06 } }],
          onUse: vi.fn(),
        }}
      />,
    );
    await click(pill());
    expect(popover()).not.toBeNull();
    await click(popover()!.querySelector("button.smart-match-change"));
    const menu = document.querySelector<HTMLElement>(".smart-match-menu")!;
    expect(menu).not.toBeNull();
    // On the page body, outside the popover's own element.
    expect(popover()!.contains(menu)).toBe(false);
    await act(async () => {
      menu.querySelector("button")!.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    });
    expect(popover()).not.toBeNull();
    // Focus moved into the menu when it opened; the popover took that as staying inside.
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 5));
    });
    expect(popover()).not.toBeNull();
    expect(menu.contains(document.activeElement)).toBe(true);
    await act(async () => {
      document.body.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    });
    expect(popover()).toBeNull();
  });
});
