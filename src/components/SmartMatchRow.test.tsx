import { act, type ReactElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { SmartMatchView } from "../lib/smart-match";
import { SmartMatchCard, SmartMatchRow } from "./SmartMatchRow";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean })
  .IS_REACT_ACT_ENVIRONMENT = true;

async function render(ui: ReactElement): Promise<{ container: HTMLDivElement; root: Root }> {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const root = createRoot(container);
  await act(async () => {
    root.render(ui);
  });
  return { container, root };
}

afterEach(() => {
  document.body.innerHTML = "";
});

const BANDS = [
  { gap_db: -1.2, correction_db: -0.6, capped: false },
  { gap_db: -9.5, correction_db: -4, capped: true },
  { gap_db: 0.1, correction_db: 0, capped: false },
  { gap_db: 0.4, correction_db: 0, capped: false },
  { gap_db: 7.8, correction_db: 3, capped: true },
  { gap_db: 1.6, correction_db: 0.8, capped: false },
];

function makeView(overrides: Partial<SmartMatchView> = {}): SmartMatchView {
  return {
    state: "applied",
    name: "Reference Song",
    enabled: true,
    amount: 0.5,
    line: 'Matching "Reference Song": tamed 4.0 dB of boom, added 3.0 dB of presence.',
    partial: false,
    measuring: false,
    pending: false,
    bands: BANDS,
    referenceLoudness: null,
    atReferenceLoudness: false,
    ...overrides,
  };
}

const actions = () => ({ onChoose: vi.fn(), onToggle: vi.fn(), onRemove: vi.fn() });

function click(el: Element | null | undefined) {
  el?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
}

// Every copy-table state, as the row shows it.
const STATES: Array<[string, Partial<SmartMatchView>]> = [
  ["no_reference", { state: "no_reference", name: null, bands: null, line: "Pick a song you want this track to sit next to." }],
  ["measuring", { state: "measuring", measuring: true, line: "Listening to your reference…" }],
  ["track_not_ready", { state: "track_not_ready", line: "Listening to your track…" }],
  ["no_profile", { state: "no_profile", line: "Not enough audio to analyze this track." }],
  ["applied", {}],
  [
    "applied (partial)",
    {
      partial: true,
      line:
        'Matching "Reference Song": tamed 4.0 dB of boom, added 3.0 dB of presence.' +
        " Some bands moved as far as Smart Match allows. Check it by ear.",
    },
  ],
  ["nothing_to_change", { state: "nothing_to_change", line: 'Already close to "Reference Song". Nothing to change.' }],
  ["switched_off", { state: "switched_off", enabled: false, line: 'Match to "Reference Song" is off.' }],
  ["zero_amount", { state: "zero_amount", amount: 0, line: "Match amount is at 0, so Smart Match is idle." }],
  ["album_disabled", { state: "album_disabled", bands: null, line: "Smart Match applies to Track Master, not Album renders." }],
  ["refused", { state: "no_reference", name: null, bands: null, line: "That file can't be used as a reference: it is silent." }],
];

describe("SmartMatchRow", () => {
  it.each(STATES)("shows the %s line as a live status", async (_name, overrides) => {
    const view = makeView(overrides);
    const { container, root } = await render(<SmartMatchRow view={view} {...actions()} />);
    const status = container.querySelector('[role="status"]');
    expect(status?.textContent).toBe(view.line);
    expect(status?.getAttribute("aria-live")).toBe("polite");
    // The full line is available on hover even when Standard clamps it.
    expect(status?.getAttribute("title")).toBe(view.line);
    expect(container.querySelector(".smart-match-row")?.getAttribute("data-state")).toBe(view.state);
    expect(status?.classList.contains("is-partial")).toBe(view.partial);
    expect(container.textContent).toContain("Smart Match");
    expect(container.textContent).toContain("Beta");
    await act(async () => root.unmount());
  });

  // Owner-approved 2026-12-08 (review `product-2`): Standard passes the note.
  it("adds the note under the invitation only", async () => {
    const NOTE = "Matches tone. Loudness stays at your Loudness choice.";
    const INVITE = "Pick a song you want this track to sit next to.";
    const invitation = makeView({ state: "no_reference", name: null, bands: null, line: INVITE });
    const shown = await render(<SmartMatchRow view={invitation} {...actions()} note={NOTE} />);
    const status = shown.container.querySelector('[role="status"]')!;
    expect(shown.container.querySelector(".smart-match-note")?.textContent).toBe(NOTE);
    // One paragraph, two sentences on two lines: the two-line budget holds.
    expect(status.querySelector("br")).not.toBeNull();
    expect(status.textContent).toBe(`${INVITE}${NOTE}`);
    expect(status.getAttribute("title")).toBe(`${INVITE} ${NOTE}`);
    await act(async () => shown.root.unmount());

    // Without the prop (Advanced, which has its own caption): no note.
    const bare = await render(<SmartMatchRow view={invitation} {...actions()} />);
    expect(bare.container.querySelector(".smart-match-note")).toBeNull();
    await act(async () => bare.root.unmount());

    // Not beside a result, a refusal or any other line.
    for (const view of [
      makeView(),
      makeView({ state: "measuring", measuring: true, line: "Listening to your reference…" }),
      makeView({ state: "no_reference", name: null, bands: null, line: "That file can't be used as a reference: it is silent." }),
    ]) {
      const other = await render(<SmartMatchRow view={view} {...actions()} note={NOTE} />);
      expect(other.container.querySelector(".smart-match-note")).toBeNull();
      expect(other.container.querySelector('[role="status"]')?.textContent).toBe(view.line);
      await act(async () => other.root.unmount());
    }
  });

  it("offers Choose reference without a reference", async () => {
    const a = actions();
    const { container, root } = await render(
      <SmartMatchRow view={makeView({ state: "no_reference", name: null, bands: null })} {...a} />,
    );
    const choose = container.querySelector<HTMLButtonElement>(".smart-match-choose");
    expect(choose?.textContent).toBe("Choose reference…");
    expect(choose?.disabled).toBe(false);
    expect(container.querySelector('[role="switch"]')).toBeNull();
    await act(async () => click(choose));
    expect(a.onChoose).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });

  it("with a reference: name, switch, Change and Remove each do their one job", async () => {
    const a = actions();
    const { container, root } = await render(<SmartMatchRow view={makeView()} {...a} />);
    const name = container.querySelector(".smart-match-name");
    expect(name?.textContent).toBe("Reference Song");
    expect(name?.getAttribute("aria-label")).toBe("Reference: Reference Song");
    expect(name?.getAttribute("tabindex")).toBe("0");

    const toggle = container.querySelector<HTMLButtonElement>('[role="switch"]');
    expect(toggle?.getAttribute("aria-checked")).toBe("true");
    expect(toggle?.getAttribute("aria-label")).toBe("Smart Match");
    await act(async () => click(toggle));
    expect(a.onToggle).toHaveBeenCalledTimes(1);

    const change = container.querySelector(".smart-match-change");
    expect(change?.textContent).toBe("Change…");
    await act(async () => click(change));
    expect(a.onChoose).toHaveBeenCalledTimes(1);

    const remove = container.querySelector('[aria-label="Remove reference"]');
    await act(async () => click(remove));
    expect(a.onRemove).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });

  it("shows the switch off when switched off", async () => {
    const { container, root } = await render(
      <SmartMatchRow view={makeView({ state: "switched_off", enabled: false })} {...actions()} />,
    );
    expect(container.querySelector('[role="switch"]')?.getAttribute("aria-checked")).toBe("false");
    await act(async () => root.unmount());
  });

  it("shortens a long name on screen and keeps the full name on hover and for screen readers", async () => {
    const long = "A".repeat(75);
    const { container, root } = await render(<SmartMatchRow view={makeView({ name: long })} {...actions()} />);
    const name = container.querySelector(".smart-match-name");
    expect(name?.textContent).toBe(`${"A".repeat(59)}…`);
    expect(name?.getAttribute("title")).toBe(long);
    expect(name?.getAttribute("aria-label")).toBe(`Reference: ${long}`);
    await act(async () => root.unmount());
  });

  it("is busy and locks its controls while a pick is measured", async () => {
    const { container, root } = await render(
      <SmartMatchRow view={makeView({ state: "measuring", measuring: true })} {...actions()} />,
    );
    expect(container.querySelector(".smart-match-row")?.getAttribute("aria-busy")).toBe("true");
    for (const b of container.querySelectorAll<HTMLButtonElement>("button")) {
      expect(b.disabled).toBe(true);
    }
    await act(async () => root.unmount());
  });

  it("locks Choose in Album mode even when the song has a reference", async () => {
    const a = actions();
    const { container, root } = await render(
      <SmartMatchRow view={makeView({ state: "album_disabled", bands: null })} {...a} />,
    );
    const choose = container.querySelector<HTMLButtonElement>(".smart-match-choose");
    expect(choose?.disabled).toBe(true);
    expect(container.querySelector('[role="switch"]')).toBeNull();
    await act(async () => click(choose));
    expect(a.onChoose).not.toHaveBeenCalled();
    await act(async () => root.unmount());
  });

  it("can show its line without being a second live status (the Advanced popover)", async () => {
    const view = makeView();
    const { container, root } = await render(<SmartMatchRow view={view} {...actions()} live={false} />);
    const line = container.querySelector(".smart-match-line")!;
    expect(line.textContent).toBe(view.line);
    expect(line.getAttribute("role")).toBeNull();
    expect(line.getAttribute("aria-live")).toBeNull();
    await act(async () => root.unmount());
  });

  it("marks numbers from the previous settings as pending", async () => {
    const { container, root } = await render(<SmartMatchRow view={makeView({ pending: true })} {...actions()} />);
    expect(container.querySelector('[role="status"]')?.classList.contains("is-pending")).toBe(true);
    await act(async () => root.unmount());
  });
});

describe("SmartMatchCard (Advanced)", () => {
  it("shows the six-band strip: the gap and how much the match closes, caps marked", async () => {
    const { container, root } = await render(
      <SmartMatchCard view={makeView()} {...actions()} onAmount={vi.fn()} />,
    );
    const strip = container.querySelector('table[aria-label="Smart Match bands"]');
    expect(strip).not.toBeNull();
    const headers = Array.from(strip!.querySelectorAll("thead th")).map((th) => th.textContent);
    expect(headers).toEqual(["Band", "Sub", "Bass", "Low mids", "Mids", "Presence", "Air"]);
    const [gapRow, closedRow] = Array.from(strip!.querySelectorAll("tbody tr"));
    expect(Array.from(gapRow.querySelectorAll("td")).map((td) => td.textContent)).toEqual([
      "−1.2", "−9.5", "+0.1", "+0.4", "+7.8", "+1.6",
    ]);
    const closed = Array.from(closedRow.querySelectorAll("td"));
    expect(closed.map((td) => td.textContent)).toEqual(["−0.6", "−4.0", "0.0", "0.0", "+3.0", "+0.8"]);
    expect(closed[1].classList.contains("is-capped")).toBe(true);
    expect(closed[1].getAttribute("aria-label")).toBe("Bass correction −4.0 dB, limited by a cap");
    expect(closed[0].classList.contains("is-capped")).toBe(false);
    // Advanced layout plan L8: the jump anchor moved to the Equalizer pill;
    // the card is the popover's content now.
    expect(container.querySelector("#jump-smart-match")).toBeNull();
    await act(async () => root.unmount());
  });

  // Owner-approved 2026-12-11 (review product-5): a band whose boost was
  // withheld says why "Gap +6.0, Closed 0.0" closed nothing.
  it("marks a withheld boost and says why, only when there is one", async () => {
    const withheld = BANDS.map((band, b) =>
      b === 5 ? { gap_db: 6, correction_db: 0, capped: false, withheld: true } : { ...band, withheld: false },
    );
    const { container, root } = await render(
      <SmartMatchCard view={makeView({ bands: withheld })} {...actions()} onAmount={vi.fn()} />,
    );
    const closed = Array.from(
      container.querySelectorAll('table[aria-label="Smart Match bands"] tbody tr')[1].querySelectorAll("td"),
    );
    expect(closed[5].textContent).toBe("0.0*");
    expect(closed[5].classList.contains("is-withheld")).toBe(true);
    expect(closed[5].getAttribute("aria-label")).toBe(
      "Air correction 0.0 dB. Not boosted: this track has almost nothing there.",
    );
    expect(closed[4].textContent).toBe("+3.0");
    expect(closed[4].classList.contains("is-withheld")).toBe(false);
    const note = container.querySelector(".smart-match-withheld");
    expect(note?.textContent).toBe("* Not boosted: this track has almost nothing there.");
    await act(async () => root.unmount());

    // No such band: no mark and no note (readouts from before the flag too).
    const plain = await render(
      <SmartMatchCard view={makeView()} {...actions()} onAmount={vi.fn()} />,
    );
    expect(plain.container.querySelector(".smart-match-withheld")).toBeNull();
    expect(plain.container.querySelector("td.is-withheld")).toBeNull();
    await act(async () => plain.root.unmount());
  });

  it("shows dashes before there are numbers", async () => {
    const { container, root } = await render(
      <SmartMatchCard view={makeView({ state: "no_reference", name: null, bands: null })} {...actions()} onAmount={vi.fn()} />,
    );
    const cells = Array.from(container.querySelectorAll("tbody td")).map((td) => td.textContent);
    expect(cells).toHaveLength(12);
    expect(new Set(cells)).toEqual(new Set(["—"]));
    await act(async () => root.unmount());
  });

  it("carries both locked captions", async () => {
    const { container, root } = await render(
      <SmartMatchCard view={makeView()} {...actions()} onAmount={vi.fn()} />,
    );
    const captions = Array.from(container.querySelectorAll(".smart-match-caption")).map((p) => p.textContent);
    expect(captions).toEqual([
      "Tone only. Loudness and width are not matched.",
      "Moves are applied before the compressor and limiter, so the final change can be smaller on loud material.",
    ]);
    await act(async () => root.unmount());
  });

  it("the Match amount slider reports its value and is locked without a reference", async () => {
    const onAmount = vi.fn();
    const { container, root } = await render(
      <SmartMatchCard view={makeView()} {...actions()} onAmount={onAmount} />,
    );
    const slider = container.querySelector<HTMLInputElement>('input[type="range"][aria-label="Match amount"]');
    expect(slider?.value).toBe("0.5");
    expect(slider?.disabled).toBe(false);
    expect(container.textContent).toContain("50%");
    await act(async () => {
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set;
      setter?.call(slider, "0.75");
      slider?.dispatchEvent(new Event("input", { bubbles: true }));
    });
    expect(onAmount).toHaveBeenLastCalledWith(0.75);
    await act(async () => root.unmount());

    const bare = await render(
      <SmartMatchCard view={makeView({ state: "no_reference", name: null, bands: null })} {...actions()} onAmount={vi.fn()} />,
    );
    expect(
      bare.container.querySelector<HTMLInputElement>('input[type="range"][aria-label="Match amount"]')?.disabled,
    ).toBe(true);
    await act(async () => bare.root.unmount());
  });

  it("shows only the row in Album mode", async () => {
    const album = makeView({
      state: "album_disabled",
      bands: null,
      line: "Smart Match applies to Track Master, not Album renders.",
    });
    const { container, root } = await render(
      <SmartMatchCard view={album} {...actions()} onAmount={vi.fn()} />,
    );
    expect(container.querySelector("table")).toBeNull();
    expect(container.querySelector('input[aria-label="Match amount"]')).toBeNull();
    expect(container.querySelector('[role="status"]')?.textContent).toBe(
      "Smart Match applies to Track Master, not Album renders.",
    );
    await act(async () => root.unmount());
  });
});

// 2026-12-11, follow-ups step 7a: the reference's own loudness.
describe("the reference's loudness", () => {
  const line = (container: HTMLElement) => container.querySelector(".smart-match-reference-loudness");

  it("Advanced shows it with a button that sets the target", async () => {
    const use = vi.fn();
    const { container, root } = await render(
      <SmartMatchCard
        view={makeView({ referenceLoudness: -8.27 })}
        {...actions()}
        onUseReferenceLoudness={use}
        onMeasureAgain={vi.fn()}
        onAmount={vi.fn()}
      />,
    );
    expect(line(container)?.querySelector(".smart-match-reference-loudness-value")?.textContent).toBe(
      "Your reference: −8.3 LUFS",
    );
    const button = line(container)!.querySelector<HTMLButtonElement>("button.smart-match-use-loudness")!;
    expect(button.textContent).toBe("Use reference loudness");
    expect(button.disabled).toBe(false);
    expect(line(container)!.querySelector(".smart-match-measure-again")).toBeNull();
    await act(async () => button.click());
    expect(use).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });

  it("the button has nothing to do once the target is there, and waits while a pick is measured", async () => {
    for (const overrides of [{ atReferenceLoudness: true }, { measuring: true }]) {
      const use = vi.fn();
      const { container, root } = await render(
        <SmartMatchCard
          view={makeView({ referenceLoudness: -8.27, ...overrides })}
          {...actions()}
          onUseReferenceLoudness={use}
          onAmount={vi.fn()}
        />,
      );
      const button = container.querySelector<HTMLButtonElement>("button.smart-match-use-loudness")!;
      expect(button.disabled).toBe(true);
      await act(async () => button.click());
      expect(use).not.toHaveBeenCalled();
      await act(async () => root.unmount());
    }
  });

  it("Standard shows the line without the button", async () => {
    const { container, root } = await render(
      <SmartMatchRow view={makeView({ referenceLoudness: -8.27 })} {...actions()} onMeasureAgain={vi.fn()} />,
    );
    expect(line(container)?.textContent).toBe("Your reference: −8.3 LUFS");
    expect(container.querySelector("button.smart-match-use-loudness")).toBeNull();
    expect(container.querySelector("button.smart-match-measure-again")).toBeNull();
    await act(async () => root.unmount());
  });

  it("a reference from an earlier build offers Measure again", async () => {
    const again = vi.fn();
    const { container, root } = await render(
      <SmartMatchRow
        view={makeView({ referenceLoudness: "unmeasured" })}
        {...actions()}
        onUseReferenceLoudness={vi.fn()}
        onMeasureAgain={again}
      />,
    );
    expect(line(container)?.querySelector(".smart-match-reference-loudness-value")?.textContent).toBe(
      "Your reference: — LUFS",
    );
    expect(container.querySelector("button.smart-match-use-loudness")).toBeNull();
    const button = container.querySelector<HTMLButtonElement>("button.smart-match-measure-again")!;
    expect(button.textContent).toBe("Measure again");
    await act(async () => button.click());
    expect(again).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });

  it("shows no line without a reference, in Album, or with nothing to say", async () => {
    const cases: Partial<SmartMatchView>[] = [
      { state: "no_reference", name: null, bands: null, referenceLoudness: null },
      { state: "album_disabled", bands: null, referenceLoudness: null },
      // A view can never carry a loudness into Album; if it did, Album still shows none.
      { state: "album_disabled", bands: null, referenceLoudness: -8.27 },
    ];
    for (const overrides of cases) {
      const { container, root } = await render(
        <SmartMatchRow
          view={makeView(overrides)}
          {...actions()}
          onUseReferenceLoudness={vi.fn()}
          onMeasureAgain={vi.fn()}
        />,
      );
      expect(line(container)).toBeNull();
      await act(async () => root.unmount());
    }
    // Unmeasured and no way to measure again: nothing to show.
    const { container, root } = await render(
      <SmartMatchRow view={makeView({ referenceLoudness: "unmeasured" })} {...actions()} />,
    );
    expect(line(container)).toBeNull();
    await act(async () => root.unmount());
  });
});

// 2026-12-11, follow-ups step 7b: reusing a reference.
describe("reusing a reference", () => {
  const SHARES = { sub: 0.2, low: 0.28, low_mid: 0.2, mid: 0.16, presence: 0.1, air: 0.06 };
  const RECENT = [
    { name: "Night Drive", spectral_6: SHARES, loudness_lufs: -8.3 },
    { name: "x".repeat(70), spectral_6: SHARES },
  ];
  const menuItems = () =>
    Array.from(document.querySelectorAll<HTMLButtonElement>('.smart-match-menu [role="menuitem"]'));
  const click = async (el: Element | null | undefined) => {
    await act(async () => {
      el?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    });
  };

  it("with nothing to offer, the buttons open the file dialog as before", async () => {
    const a = actions();
    const { container, root } = await render(
      <SmartMatchRow
        view={makeView()}
        {...a}
        recent={{ references: [], onUse: vi.fn() }}
        everySong={{ others: 0, withReference: 0, onApply: vi.fn() }}
      />,
    );
    const change = container.querySelector<HTMLButtonElement>("button.smart-match-change")!;
    expect(change.hasAttribute("aria-haspopup")).toBe(false);
    await click(change);
    expect(a.onChoose).toHaveBeenCalledTimes(1);
    expect(document.querySelector(".smart-match-menu")).toBeNull();
    await act(async () => root.unmount());
  });

  it("offers recent references under Choose reference…, and using one needs no file", async () => {
    const a = actions();
    const onUse = vi.fn();
    const { container, root } = await render(
      <SmartMatchRow
        view={makeView({ state: "no_reference", name: null, bands: null, line: "Pick a song you want this track to sit next to." })}
        {...a}
        recent={{ references: RECENT, onUse }}
        // No reference yet: nothing to use for every song, whatever the project holds.
        everySong={{ others: 3, withReference: 0, onApply: vi.fn() }}
      />,
    );
    const choose = container.querySelector<HTMLButtonElement>("button.smart-match-choose")!;
    expect(choose.getAttribute("aria-haspopup")).toBe("menu");
    await click(choose);
    expect(menuItems().map((i) => i.textContent)).toEqual([
      "Choose a file…",
      "Night Drive",
      `${"x".repeat(59)}…`,
    ]);
    // The full name is on hover.
    expect(menuItems()[2].title).toBe("x".repeat(70));
    await click(menuItems()[1]);
    expect(onUse).toHaveBeenCalledTimes(1);
    expect(onUse).toHaveBeenCalledWith(RECENT[0]);
    expect(a.onChoose).not.toHaveBeenCalled();
    await click(choose);
    await click(menuItems()[0]);
    expect(a.onChoose).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });

  it("\"Use for every song\" just does it when no other song has a reference", async () => {
    const onApply = vi.fn();
    const { container, root } = await render(
      <SmartMatchRow
        view={makeView()}
        {...actions()}
        everySong={{ others: 3, withReference: 0, onApply }}
      />,
    );
    await click(container.querySelector("button.smart-match-change"));
    expect(menuItems().map((i) => i.textContent)).toEqual(["Choose a file…", "Use for every song"]);
    await click(menuItems()[1]);
    expect(onApply).toHaveBeenCalledTimes(1);
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    await act(async () => root.unmount());
  });

  it("\"Use for every song\" asks before replacing other songs' references", async () => {
    const onApply = vi.fn();
    const { container, root } = await render(
      <SmartMatchRow
        view={makeView()}
        {...actions()}
        everySong={{ others: 3, withReference: 2, onApply }}
      />,
    );
    const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]');
    const press = (label: string) =>
      click(Array.from(dialog()!.querySelectorAll("button")).find((b) => b.textContent === label));

    await click(container.querySelector("button.smart-match-change"));
    await click(menuItems()[1]);
    expect(onApply).not.toHaveBeenCalled();
    expect(dialog()!.querySelector(".modal-body")!.textContent).toBe(
      '2 other songs already have a reference. Replace them with "Reference Song"?',
    );
    await press("Cancel");
    expect(dialog()).toBeNull();
    expect(onApply).not.toHaveBeenCalled();

    await click(container.querySelector("button.smart-match-change"));
    await click(menuItems()[1]);
    await press("Replace");
    expect(dialog()).toBeNull();
    expect(onApply).toHaveBeenCalledTimes(1);
    await act(async () => root.unmount());
  });

  it("offers nothing in Album, and the Advanced card carries both through", async () => {
    const album = await render(
      <SmartMatchRow
        view={makeView({ state: "album_disabled", bands: null, line: "Smart Match applies to Track Master, not Album renders." })}
        {...actions()}
        recent={{ references: RECENT, onUse: vi.fn() }}
        everySong={{ others: 3, withReference: 1, onApply: vi.fn() }}
      />,
    );
    const choose = album.container.querySelector<HTMLButtonElement>("button.smart-match-choose")!;
    expect(choose.disabled).toBe(true);
    expect(choose.hasAttribute("aria-haspopup")).toBe(false);
    await act(async () => album.root.unmount());

    const onUse = vi.fn();
    const onApply = vi.fn();
    const card = await render(
      <SmartMatchCard
        view={makeView()}
        {...actions()}
        recent={{ references: RECENT.slice(0, 1), onUse }}
        everySong={{ others: 1, withReference: 0, onApply }}
        onAmount={vi.fn()}
      />,
    );
    await click(card.container.querySelector("button.smart-match-change"));
    expect(menuItems().map((i) => i.textContent)).toEqual([
      "Choose a file…",
      "Night Drive",
      "Use for every song",
    ]);
    await click(menuItems()[2]);
    expect(onApply).toHaveBeenCalledTimes(1);
    await act(async () => card.root.unmount());
  });
});
