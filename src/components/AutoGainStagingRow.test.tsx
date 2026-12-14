import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AutoGainStagingView } from "../lib/auto-gain-staging";
import { AutoGainStagingRow, agsLineClamp } from "./AutoGainStagingRow";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root | null = null;
let host: HTMLDivElement | null = null;

function render(view: AutoGainStagingView) {
  const onToggle = vi.fn();
  const onPriority = vi.fn();
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
  act(() => {
    root!.render(<AutoGainStagingRow view={view} onToggle={onToggle} onPriority={onPriority} />);
  });
  return { host, onToggle, onPriority };
}

afterEach(() => {
  act(() => root?.unmount());
  host?.remove();
  root = null;
  host = null;
});

const OFF: AutoGainStagingView = {
  state: "off",
  enabled: false,
  priority: "clean",
  line: "Sets the level for this song automatically, so it is limited only as much as your loudness needs.",
  pending: false,
  disabled: false,
  showPriority: false,
  hint: null,
};

const LIMITING = "Level in +2.1 dB · limiter drive +4.5 dB · limiting up to 3.1 dB.";

describe("AutoGainStagingRow", () => {
  it("off: one visible row; the sentence stays for assistive technology and as the tooltip", () => {
    const { host, onToggle } = render(OFF);
    const toggle = host.querySelector<HTMLButtonElement>('[role="switch"]')!;
    expect(toggle.getAttribute("aria-checked")).toBe("false");
    expect(toggle.disabled).toBe(false);
    expect(host.textContent).toContain("Auto gain staging");
    expect(host.textContent).toContain("Beta");
    // The sentence is still the live status, read by assistive technology,
    // and describes the switch; visually it is hidden (L3).
    const status = host.querySelector('[role="status"]')!;
    expect(status.textContent).toBe(OFF.line);
    expect(status.getAttribute("aria-live")).toBe("polite");
    expect(status.classList.contains("sr-only")).toBe(true);
    expect(toggle.getAttribute("aria-describedby")).toBe(status.id);
    // The visible off state is the head row alone.
    expect(host.querySelector('[role="radiogroup"]')).toBeNull();
    expect(host.querySelector(".ags-row")!.classList.contains("is-collapsed")).toBe(true);
    // Hover and keyboard focus show the sentence as the head row's tooltip.
    const tip = host.querySelector(".ags-tip")!;
    expect(tip.textContent).toBe(OFF.line);
    expect(tip.getAttribute("aria-hidden")).toBe("true");
    act(() => toggle.click());
    expect(onToggle).toHaveBeenCalledTimes(1);
  });

  it("on: the line is visible, and the tabs show under their visible heading", () => {
    const { host, onPriority } = render({
      ...OFF,
      state: "limiting",
      enabled: true,
      showPriority: true,
      line: LIMITING,
    });
    expect(host.querySelector('[role="switch"]')!.getAttribute("aria-checked")).toBe("true");
    const status = host.querySelector('[role="status"]')!;
    expect(status.textContent).toBe(LIMITING);
    expect(status.classList.contains("sr-only")).toBe(false);
    expect(host.querySelector(".ags-row")!.classList.contains("is-collapsed")).toBe(false);
    // The full line stays available on hover and focus when it is clamped (L5).
    expect(host.querySelector(".ags-tip")!.textContent).toBe(LIMITING);
    const group = host.querySelector('[role="radiogroup"]')!;
    expect(group.getAttribute("aria-labelledby")).toBe("ags-priority-label");
    // 2026-12-11 (owner, review product-4): the heading is the group's
    // accessible name and visible text, in musician words.
    const name = host.querySelector("#ags-priority-label")!;
    expect(name.textContent).toBe("If it can't get this loud cleanly:");
    expect(name.classList.contains("sr-only")).toBe(false);
    expect(name.classList.contains("ags-priority-label")).toBe(true);
    const options = Array.from(group.querySelectorAll<HTMLButtonElement>('[role="radio"]'));
    expect(options.map((o) => o.textContent)).toEqual(["Stay clean", "Push to target"]);
    expect(options.map((o) => o.getAttribute("aria-checked"))).toEqual(["true", "false"]);
    act(() => options[1].click());
    expect(onPriority).toHaveBeenCalledWith("reach_target");
  });

  // Owner-approved 2026-12-08: under the status line while the switch is on
  // and `Preview LUFS` is off.
  it("shows the compare-by-ear hint under the status line, and describes the switch with it", () => {
    const HINT = "To compare by ear, turn on Preview LUFS.";
    const { host } = render({
      ...OFF,
      state: "limiting",
      enabled: true,
      line: LIMITING,
      showPriority: true,
      hint: HINT,
    });
    const status = host.querySelector('[role="status"]')!;
    const hint = host.querySelector(".ags-hint")!;
    expect(hint.textContent).toBe(HINT);
    // The numbers line is its own element, unchanged.
    expect(status.textContent).toBe(LIMITING);
    // Order in the row: head, status line, hint, tabs.
    const order = Array.from(host.querySelector(".ags-row")!.children).map((el) => el.className.split(" ")[0]);
    expect(order).toEqual(["ags-head", "ags-line", "ags-hint", "ags-priority", "ags-tip"]);
    // The switch is described by both, and the tooltip carries both, so the
    // hint is never lost where no whole line is left for it.
    const toggle = host.querySelector<HTMLButtonElement>('[role="switch"]')!;
    expect(toggle.getAttribute("aria-describedby")).toBe(`${status.id} ${hint.id}`);
    expect(host.querySelector(".ags-tip")!.textContent).toBe(`${LIMITING} ${HINT}`);
  });

  it("draws no hint element without one", () => {
    const { host } = render({ ...OFF, state: "limiting", enabled: true, line: LIMITING, showPriority: true });
    expect(host.querySelector(".ags-hint")).toBeNull();
    expect(host.querySelector(".ags-tip")!.textContent).toBe(LIMITING);
    const toggle = host.querySelector<HTMLButtonElement>('[role="switch"]')!;
    expect(toggle.getAttribute("aria-describedby")).toBe("ags-line");
  });

  it("marks a pending line busy", () => {
    const { host } = render({
      ...OFF,
      state: "measuring",
      enabled: true,
      showPriority: true,
      pending: true,
      line: "Measuring this song…",
    });
    expect(host.querySelector(".ags-row")!.getAttribute("aria-busy")).toBe("true");
    expect(host.querySelector('[role="status"]')!.className).toContain("is-pending");
  });

  it("is disabled in Album mode, with the Album sentence as tooltip and assistive text (L12)", () => {
    const album = "Auto gain staging applies to Track Master, not Album renders.";
    const { host, onToggle } = render({
      ...OFF,
      state: "album_disabled",
      enabled: true,
      disabled: true,
      line: album,
    });
    const toggle = host.querySelector<HTMLButtonElement>('[role="switch"]')!;
    expect(toggle.disabled).toBe(true);
    expect(toggle.getAttribute("aria-checked")).toBe("false");
    act(() => toggle.click());
    expect(onToggle).not.toHaveBeenCalled();
    expect(host.querySelector('[role="radiogroup"]')).toBeNull();
    const status = host.querySelector('[role="status"]')!;
    expect(status.textContent).toBe(album);
    expect(status.classList.contains("sr-only")).toBe(true);
    expect(host.querySelector(".ags-tip")!.textContent).toBe(album);
    // A disabled switch cannot take focus, so the head row does: keyboard
    // users still reach the sentence.
    const head = host.querySelector<HTMLElement>(".ags-head")!;
    expect(head.tabIndex).toBe(0);
    expect(head.getAttribute("aria-describedby")).toBe(status.id);
  });
});

// V5 (since-beta verification): the Loudness priority radios behave as a
// radio group. One Tab stop, the arrows move the choice and focus with it,
// Space chooses the focused radio, and none of those keys reaches the
// transport (the owner's 2026-08-25 carve-out: radios keep Space).
describe("Loudness priority radio group keys (V5)", () => {
  const ON: AutoGainStagingView = {
    state: "limiting",
    enabled: true,
    priority: "clean",
    line: LIMITING,
    pending: false,
    disabled: false,
    showPriority: true,
    hint: null,
  };

  // A row whose view follows its own choices, as the app's does.
  function renderLive(initial: AutoGainStagingView["priority"]) {
    const onPriority = vi.fn();
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
    const draw = (priority: AutoGainStagingView["priority"]) =>
      root!.render(
        <AutoGainStagingRow
          view={{ ...ON, priority }}
          onToggle={() => {}}
          onPriority={(p) => {
            onPriority(p);
            draw(p);
          }}
        />,
      );
    act(() => draw(initial));
    const radios = () => Array.from(host!.querySelectorAll<HTMLButtonElement>('[role="radio"]'));
    return { onPriority, radios };
  }

  function press(target: HTMLElement, key: string, code = key) {
    const event = new KeyboardEvent("keydown", { key, code, bubbles: true, cancelable: true });
    act(() => {
      target.dispatchEvent(event);
    });
    return event;
  }

  it("is one Tab stop: only the checked radio is tabbable", () => {
    const { radios } = renderLive("clean");
    expect(radios().map((r) => r.tabIndex)).toEqual([0, -1]);
    // A click still chooses (and Enter, which a button turns into a click).
    act(() => radios()[1].click());
    expect(radios().map((r) => r.tabIndex)).toEqual([-1, 0]);
  });

  it("Right and Down choose the next radio, wrapping, and focus follows", () => {
    const { radios, onPriority } = renderLive("clean");
    radios()[0].focus();
    press(radios()[0], "ArrowRight");
    expect(onPriority).toHaveBeenLastCalledWith("reach_target");
    expect(radios()[1].getAttribute("aria-checked")).toBe("true");
    expect(document.activeElement).toBe(radios()[1]);
    press(radios()[1], "ArrowDown");
    expect(onPriority).toHaveBeenLastCalledWith("clean");
    expect(document.activeElement).toBe(radios()[0]);
    expect(radios().map((r) => r.tabIndex)).toEqual([0, -1]);
  });

  it("Left and Up choose the previous radio, wrapping, and focus follows", () => {
    const { radios, onPriority } = renderLive("clean");
    radios()[0].focus();
    press(radios()[0], "ArrowLeft");
    expect(onPriority).toHaveBeenLastCalledWith("reach_target");
    expect(document.activeElement).toBe(radios()[1]);
    press(radios()[1], "ArrowUp");
    expect(onPriority).toHaveBeenLastCalledWith("clean");
    expect(document.activeElement).toBe(radios()[0]);
  });

  it("Space chooses the focused radio", () => {
    const { radios, onPriority } = renderLive("clean");
    radios()[1].focus();
    press(radios()[1], " ", "Space");
    expect(onPriority).toHaveBeenLastCalledWith("reach_target");
    expect(radios()[1].getAttribute("aria-checked")).toBe("true");
  });

  it("keeps Space and the arrows from the transport, and lets other keys through", () => {
    const { radios } = renderLive("clean");
    const seen: string[] = [];
    const spy = (e: KeyboardEvent) => seen.push(e.key);
    window.addEventListener("keydown", spy);
    try {
      for (const key of ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"]) {
        const radio = radios().find((r) => r.getAttribute("aria-checked") === "true")!;
        radio.focus();
        expect(press(radio, key).defaultPrevented).toBe(true);
      }
      const radio = radios().find((r) => r.getAttribute("aria-checked") === "true")!;
      expect(press(radio, " ", "Space").defaultPrevented).toBe(true);
      expect(press(radio, "ArrowRight", "ArrowRight").defaultPrevented).toBe(true);
      expect(seen).toEqual([]);
      // A, L and Home are not radio keys: they still reach the transport.
      press(radios()[0], "a");
      press(radios()[0], "Home");
      expect(seen).toEqual(["a", "Home"]);
    } finally {
      window.removeEventListener("keydown", spy);
    }
  });

  it("leaves modified keys alone (Ctrl/Cmd+Z stays undo)", () => {
    const { radios, onPriority } = renderLive("clean");
    const event = new KeyboardEvent("keydown", {
      key: "ArrowRight",
      ctrlKey: true,
      bubbles: true,
      cancelable: true,
    });
    act(() => {
      radios()[0].dispatchEvent(event);
    });
    expect(event.defaultPrevented).toBe(false);
    expect(onPriority).not.toHaveBeenCalled();
  });
});

// Owner, 2026-12-14 ("Yes, hide on click"): clicking the switch puts the
// pop-up away at once, while the pointer is still on it, so the loudness
// number and the profile menu behind it are seen. It comes back on the next
// arrival: the pointer leaving and returning, or focus leaving and
// returning. Hover and focus are tracked apart, so a keyboard user's next
// Tab onto the switch shows it even while the mouse rests on the row. CSS
// reads the two marks (`data-tip-hover-off`, `data-tip-focus-off`); this is
// the logic that sets and clears them.
describe("AutoGainStagingRow: the pop-up goes away on a click", () => {
  const row = (host: HTMLElement) => host.querySelector<HTMLElement>(".ags-row")!;
  const head = (host: HTMLElement) => host.querySelector<HTMLElement>(".ags-head")!;
  const away = (host: HTMLElement) => ({
    hover: row(host).hasAttribute("data-tip-hover-off"),
    focus: row(host).hasAttribute("data-tip-focus-off"),
  });
  // React's enter and leave come from pointerover and pointerout.
  const pointer = (type: "pointerover" | "pointerout", target: Element, other: Element) =>
    act(() => {
      target.dispatchEvent(new MouseEvent(type, { bubbles: true, relatedTarget: other }));
    });

  it("a click on the switch puts it away for hover and focus alike", () => {
    const { host, onToggle } = render(OFF);
    const toggle = host.querySelector<HTMLButtonElement>('[role="switch"]')!;
    expect(away(host)).toEqual({ hover: false, focus: false });
    act(() => toggle.focus());
    act(() => toggle.click());
    expect(onToggle).toHaveBeenCalledTimes(1);
    expect(away(host)).toEqual({ hover: true, focus: true });
  });

  it("comes back for hover once the pointer has left the row and returned", () => {
    const { host } = render(OFF);
    const toggle = host.querySelector<HTMLButtonElement>('[role="switch"]')!;
    pointer("pointerover", toggle, document.body);
    act(() => toggle.click());
    expect(away(host).hover).toBe(true);
    // Moving within the row is not leaving it.
    pointer("pointerover", head(host), toggle);
    expect(away(host).hover).toBe(true);
    pointer("pointerout", toggle, document.body);
    expect(away(host).hover).toBe(false);
  });

  it("a key press that flips the switch while the pointer is elsewhere: the next hover shows it", () => {
    const { host } = render(OFF);
    const toggle = host.querySelector<HTMLButtonElement>('[role="switch"]')!;
    act(() => toggle.focus());
    // Enter on a focused button is a click.
    act(() => toggle.click());
    expect(away(host)).toEqual({ hover: true, focus: true });
    pointer("pointerover", toggle, document.body);
    expect(away(host).hover).toBe(false);
    expect(away(host).focus).toBe(true);
  });

  it("comes back for focus once focus has left the head row and returned", () => {
    const { host } = render(OFF);
    const toggle = host.querySelector<HTMLButtonElement>('[role="switch"]')!;
    act(() => toggle.focus());
    act(() => toggle.click());
    expect(away(host).focus).toBe(true);
    act(() => toggle.blur());
    expect(away(host).focus).toBe(false);
    act(() => toggle.focus());
    expect(away(host).focus).toBe(false);
  });

  it("a click where focus does not follow (the label) clears on the next focus", () => {
    const { host } = render(OFF);
    act(() => host.querySelector<HTMLElement>(".ags-label")!.click());
    expect(away(host)).toEqual({ hover: true, focus: true });
    act(() => host.querySelector<HTMLButtonElement>('[role="switch"]')!.focus());
    expect(away(host).focus).toBe(false);
  });

  it("Album: a click on the head row puts it away; the disabled switch toggles nothing", () => {
    const { host, onToggle } = render({
      ...OFF,
      disabled: true,
      line: "Auto gain staging applies to Track Master, not Album renders.",
    });
    act(() => head(host).focus());
    act(() => head(host).click());
    expect(onToggle).not.toHaveBeenCalled();
    expect(away(host)).toEqual({ hover: true, focus: true });
    act(() => head(host).blur());
    expect(away(host).focus).toBe(false);
  });
});

describe("agsLineClamp (L5: the line never makes the deck taller)", () => {
  it("shows as many whole lines as fit, up to the cap", () => {
    expect(agsLineClamp(50, 14, 3)).toBe(3);
    expect(agsLineClamp(42, 14, 3)).toBe(3);
    expect(agsLineClamp(41, 14, 3)).toBe(2);
    expect(agsLineClamp(14, 14, 3)).toBe(1);
  });

  it("drops the visible line when not one whole line fits", () => {
    expect(agsLineClamp(13, 14, 3)).toBe(0);
    expect(agsLineClamp(-5, 14, 3)).toBe(0);
  });

  it("leaves the cap in place without a measurable layout", () => {
    expect(agsLineClamp(30, 0, 3)).toBe(3);
    expect(agsLineClamp(Number.NaN, 14, 3)).toBe(3);
  });
});
