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

  it("on: the line is visible, the tabs show and Loudness priority names them without visible text", () => {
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
    // L4: the words stay the group's accessible name, but are not visible.
    const name = host.querySelector("#ags-priority-label")!;
    expect(name.textContent).toBe("Loudness priority");
    expect(name.classList.contains("sr-only")).toBe(true);
    const options = Array.from(group.querySelectorAll<HTMLButtonElement>('[role="radio"]'));
    expect(options.map((o) => o.textContent)).toEqual(["Clean", "Reach target"]);
    expect(options.map((o) => o.getAttribute("aria-checked"))).toEqual(["true", "false"]);
    act(() => options[1].click());
    expect(onPriority).toHaveBeenCalledWith("reach_target");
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
