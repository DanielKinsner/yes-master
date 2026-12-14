import { act, type ReactElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  ReferenceMenuButton,
  ReplaceReferencesDialog,
  SMART_MATCH_OVERLAY_ATTRIBUTE,
  type ReferenceMenuGroup,
} from "./ReferenceMenu";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let mounted: Root | null = null;

async function render(ui: ReactElement) {
  const container = document.createElement("div");
  document.body.appendChild(container);
  mounted = createRoot(container);
  await act(async () => {
    mounted!.render(ui);
  });
  return container;
}

afterEach(async () => {
  await act(async () => mounted?.unmount());
  mounted = null;
  document.body.innerHTML = "";
});

const button = () => document.querySelector<HTMLButtonElement>("button.the-button")!;
const menu = () => document.querySelector<HTMLElement>(".smart-match-menu");
const items = () => Array.from(menu()?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]') ?? []);

async function click(el: Element | null | undefined) {
  await act(async () => {
    el?.dispatchEvent(new MouseEvent("click", { bubbles: true }));
  });
}

async function key(el: Element | null | undefined, name: string, type: "keydown" | "keyup" = "keydown") {
  await act(async () => {
    el?.dispatchEvent(new KeyboardEvent(type, { key: name, bubbles: true, cancelable: true }));
  });
}

function groups(recentUse = vi.fn(), everySong = vi.fn()): ReferenceMenuGroup[] {
  return [
    {
      label: "Recent",
      items: [
        { key: "a", label: "Reference A", title: "Reference A", onSelect: () => recentUse("A") },
        { key: "b", label: "Reference B", onSelect: () => recentUse("B") },
      ],
    },
    { items: [{ key: "every", label: "Use for every song", onSelect: everySong }] },
  ];
}

describe("ReferenceMenuButton", () => {
  it("with nothing to offer it is the plain button and opens the file dialog", async () => {
    const onChooseFile = vi.fn();
    await render(
      <ReferenceMenuButton className="the-button" onChooseFile={onChooseFile} groups={[{ label: "Recent", items: [] }, { items: [] }]}>
        Choose reference…
      </ReferenceMenuButton>,
    );
    expect(button().textContent).toBe("Choose reference…");
    expect(button().hasAttribute("aria-haspopup")).toBe(false);
    expect(button().hasAttribute("aria-expanded")).toBe(false);
    await click(button());
    expect(onChooseFile).toHaveBeenCalledTimes(1);
    expect(menu()).toBeNull();
  });

  it("with something to offer it opens a menu: the file dialog first, then the groups", async () => {
    const onChooseFile = vi.fn();
    await render(
      <ReferenceMenuButton className="the-button" onChooseFile={onChooseFile} groups={groups()}>
        Change…
      </ReferenceMenuButton>,
    );
    expect(button().getAttribute("aria-haspopup")).toBe("menu");
    expect(button().getAttribute("aria-expanded")).toBe("false");
    await click(button());
    expect(onChooseFile).not.toHaveBeenCalled();
    expect(button().getAttribute("aria-expanded")).toBe("true");
    expect(menu()!.getAttribute("role")).toBe("menu");
    // Drawn on the page body, and marked as part of the Smart Match widget.
    expect(menu()!.parentElement).toBe(document.body);
    expect(menu()!.hasAttribute(SMART_MATCH_OVERLAY_ATTRIBUTE)).toBe(true);
    expect(items().map((i) => i.textContent)).toEqual([
      "Choose a file…",
      "Reference A",
      "Reference B",
      "Use for every song",
    ]);
    const label = menu()!.querySelector(".smart-match-menu-label")!;
    expect(label.textContent).toBe("Recent");
    expect(label.getAttribute("aria-hidden")).toBe("true");
    expect(label.parentElement!.getAttribute("aria-label")).toBe("Recent");
    expect(items()[1].title).toBe("Reference A");
    // Opening puts focus on the first choice.
    expect(document.activeElement).toBe(items()[0]);
    // The button closes it again.
    await click(button());
    expect(menu()).toBeNull();
  });

  it("a choice runs once, closes the menu and puts focus back on the button", async () => {
    const onChooseFile = vi.fn();
    const recentUse = vi.fn();
    const everySong = vi.fn();
    await render(
      <ReferenceMenuButton className="the-button" onChooseFile={onChooseFile} groups={groups(recentUse, everySong)}>
        Change…
      </ReferenceMenuButton>,
    );
    await click(button());
    await click(items()[2]);
    expect(recentUse).toHaveBeenCalledTimes(1);
    expect(recentUse).toHaveBeenCalledWith("B");
    expect(menu()).toBeNull();
    expect(document.activeElement).toBe(button());

    await click(button());
    await click(items()[3]);
    expect(everySong).toHaveBeenCalledTimes(1);

    await click(button());
    await click(items()[0]);
    expect(onChooseFile).toHaveBeenCalledTimes(1);
    expect(recentUse).toHaveBeenCalledTimes(1);
  });

  it("arrow keys move and wrap, Home and End jump, Escape and Tab close to the button", async () => {
    await render(
      <ReferenceMenuButton className="the-button" onChooseFile={vi.fn()} groups={groups()}>
        Change…
      </ReferenceMenuButton>,
    );
    await click(button());
    const focused = () => items().indexOf(document.activeElement as HTMLButtonElement);
    expect(focused()).toBe(0);
    await key(document.activeElement, "ArrowDown");
    expect(focused()).toBe(1);
    await key(document.activeElement, "ArrowUp");
    await key(document.activeElement, "ArrowUp");
    expect(focused()).toBe(3);
    await key(document.activeElement, "ArrowDown");
    expect(focused()).toBe(0);
    await key(document.activeElement, "End");
    expect(focused()).toBe(3);
    await key(document.activeElement, "Home");
    expect(focused()).toBe(0);
    await key(document.activeElement, "Escape");
    expect(menu()).toBeNull();
    expect(document.activeElement).toBe(button());

    await click(button());
    await key(document.activeElement, "Tab");
    expect(menu()).toBeNull();
    expect(document.activeElement).toBe(button());
  });

  it("no key meant for the menu reaches the app's shortcuts on the window", async () => {
    const seen: string[] = [];
    const onWindowKey = (event: KeyboardEvent) => seen.push(`${event.type}:${event.key}`);
    window.addEventListener("keydown", onWindowKey);
    window.addEventListener("keyup", onWindowKey);
    try {
      await render(
        <ReferenceMenuButton className="the-button" onChooseFile={vi.fn()} groups={groups()}>
          Change…
        </ReferenceMenuButton>,
      );
      // Down on the closed button opens the menu instead of seeking.
      button().focus();
      await key(button(), "ArrowDown");
      expect(menu()).not.toBeNull();
      for (const name of ["ArrowDown", "ArrowUp", "ArrowLeft", "ArrowRight", "Home", "End", " ", "Enter"]) {
        await key(document.activeElement, name);
      }
      await key(document.activeElement, " ", "keyup");
      await key(document.activeElement, "Enter", "keyup");
      await key(document.activeElement, "Escape");
      expect(seen).toEqual([]);
      // With the menu closed, the button's other keys are the app's again.
      await key(button(), "ArrowLeft");
      expect(seen).toEqual(["keydown:ArrowLeft"]);
      // A shortcut with a modifier (undo) passes through an open menu.
      await click(button());
      await act(async () => {
        document.activeElement?.dispatchEvent(
          new KeyboardEvent("keydown", { key: "z", ctrlKey: true, bubbles: true }),
        );
      });
      expect(seen).toEqual(["keydown:ArrowLeft", "keydown:z"]);
    } finally {
      window.removeEventListener("keydown", onWindowKey);
      window.removeEventListener("keyup", onWindowKey);
    }
  });

  it("a click anywhere else closes it, and a disabled button offers nothing", async () => {
    const container = await render(
      <ReferenceMenuButton className="the-button" onChooseFile={vi.fn()} groups={groups()}>
        Change…
      </ReferenceMenuButton>,
    );
    await click(button());
    // Inside the menu: stays.
    await act(async () => {
      items()[1].dispatchEvent(new Event("pointerdown", { bubbles: true }));
    });
    expect(menu()).not.toBeNull();
    await act(async () => {
      container.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    });
    expect(menu()).toBeNull();
    await act(async () => mounted?.unmount());
    mounted = null;

    await render(
      <ReferenceMenuButton className="the-button" disabled onChooseFile={vi.fn()} groups={groups()}>
        Change…
      </ReferenceMenuButton>,
    );
    expect(button().disabled).toBe(true);
    await click(button());
    expect(menu()).toBeNull();
  });
});

describe("ReplaceReferencesDialog", () => {
  const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]')!;
  const press = (label: string) =>
    click(Array.from(dialog().querySelectorAll("button")).find((b) => b.textContent === label));

  it("names how many songs and the reference, and offers Cancel and Replace", async () => {
    const onReplace = vi.fn();
    const onCancel = vi.fn();
    await render(<ReplaceReferencesDialog name="Night Drive" count={3} onReplace={onReplace} onCancel={onCancel} />);
    expect(dialog().getAttribute("aria-modal")).toBe("true");
    expect(dialog().getAttribute("aria-label")).toBe("Use for every song");
    expect(dialog().hasAttribute(SMART_MATCH_OVERLAY_ATTRIBUTE)).toBe(true);
    expect(dialog().querySelector(".modal-body")!.textContent).toBe(
      '3 other songs already have a reference. Replace them with "Night Drive"?',
    );
    expect(Array.from(dialog().querySelectorAll("button")).map((b) => b.textContent)).toEqual([
      "Cancel",
      "Replace",
    ]);
    await press("Replace");
    expect(onReplace).toHaveBeenCalledTimes(1);
    expect(onCancel).not.toHaveBeenCalled();
  });

  it("says it in the singular for one song", async () => {
    await render(<ReplaceReferencesDialog name="Night Drive" count={1} onReplace={vi.fn()} onCancel={vi.fn()} />);
    expect(dialog().querySelector(".modal-body")!.textContent).toBe(
      '1 other song already has a reference. Replace it with "Night Drive"?',
    );
  });

  it("Cancel, Escape and the backdrop change nothing", async () => {
    for (const cancel of [
      () => press("Cancel"),
      () => key(dialog().querySelector("button"), "Escape"),
      () => click(dialog()),
    ]) {
      const onReplace = vi.fn();
      const onCancel = vi.fn();
      await render(<ReplaceReferencesDialog name="Night Drive" count={2} onReplace={onReplace} onCancel={onCancel} />);
      await cancel();
      expect(onCancel).toHaveBeenCalledTimes(1);
      expect(onReplace).not.toHaveBeenCalled();
      await act(async () => mounted?.unmount());
      mounted = null;
      document.body.innerHTML = "";
    }
  });

  it("its Escape, Space and arrows do not reach the window", async () => {
    const seen: string[] = [];
    const onWindowKey = (event: KeyboardEvent) => seen.push(event.key);
    window.addEventListener("keydown", onWindowKey);
    try {
      const onCancel = vi.fn();
      await render(<ReplaceReferencesDialog name="Night Drive" count={2} onReplace={vi.fn()} onCancel={onCancel} />);
      const target = dialog().querySelector("button");
      await key(target, " ");
      await key(target, "ArrowLeft");
      await key(target, "Escape");
      // Tab is the shared focus trap's (useModalDialogFocus), on the window.
      expect(seen).toEqual([]);
      // Escape cancelled exactly once: not once here and once on the window.
      expect(onCancel).toHaveBeenCalledTimes(1);
    } finally {
      window.removeEventListener("keydown", onWindowKey);
    }
  });
});
