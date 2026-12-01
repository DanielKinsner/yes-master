// src/components/fields.test.tsx
//
// Beta-fix S5: the shared NumberField's typed value. Escape discards what was
// typed; Enter, Tab and a pointer blur each commit it exactly once.
import { act, useState } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

import { NumberField } from "./fields";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root | null = null;

afterEach(async () => {
  if (root) await act(async () => root!.unmount());
  root = null;
  document.body.innerHTML = "";
});

async function renderField(value: number | null, onChange: (v: number | null) => void) {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const other = document.createElement("button");
  other.textContent = "elsewhere";
  document.body.appendChild(other);
  root = createRoot(container);
  await act(async () => {
    root!.render(
      <NumberField
        label="Width"
        value={value}
        min={0}
        max={2}
        step={0.01}
        format={(v) => v.toFixed(2)}
        onChange={onChange}
      />,
    );
  });
  const input = container.querySelector<HTMLInputElement>('input[type="number"]')!;
  return { input, other };
}

async function typeInto(input: HTMLInputElement, text: string) {
  await act(async () => {
    input.focus();
  });
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
  await act(async () => {
    setter.call(input, text);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

async function press(input: HTMLInputElement, key: string) {
  await act(async () => {
    input.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
  });
}

describe("NumberField typed value (beta-fix S5)", () => {
  it("Escape discards the typed number and shows the stored value again", async () => {
    const onChange = vi.fn();
    const { input } = await renderField(1.1, onChange);
    await typeInto(input, "0.4");
    await press(input, "Escape");
    expect(onChange).not.toHaveBeenCalled();
    expect(input.value).toBe("1.1");
    expect(document.activeElement).not.toBe(input);
  });

  it("Escape on an Auto field leaves it on Auto", async () => {
    const onChange = vi.fn();
    const { input } = await renderField(null, onChange);
    await typeInto(input, "1.5");
    await press(input, "Escape");
    expect(onChange).not.toHaveBeenCalled();
    expect(input.value).toBe("");
  });

  it("Enter commits the typed number exactly once", async () => {
    const onChange = vi.fn();
    const { input } = await renderField(1.1, onChange);
    await typeInto(input, "0.4");
    await press(input, "Enter");
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith(0.4);
  });

  it("Tab (focus moves on) commits exactly once", async () => {
    const onChange = vi.fn();
    const { input, other } = await renderField(1.1, onChange);
    await typeInto(input, "1.7");
    await press(input, "Tab");
    // The browser moves focus after keydown; jsdom does not, so move it.
    await act(async () => {
      other.focus();
    });
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith(1.7);
  });

  it("a pointer blur commits exactly once, clamped to the range", async () => {
    const onChange = vi.fn();
    const { input, other } = await renderField(1.1, onChange);
    await typeInto(input, "5");
    await act(async () => {
      other.focus();
    });
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith(2);
  });

  it("clearing the field publishes nothing until the edit is committed (repair R6)", async () => {
    const onChange = vi.fn();
    const { input } = await renderField(1.35, onChange);
    await typeInto(input, "");
    expect(onChange).not.toHaveBeenCalled();
    expect(input.value).toBe("");
  });

  it("a cleared field commits Auto on Enter, once (repair R6)", async () => {
    const onChange = vi.fn();
    const { input } = await renderField(1.35, onChange);
    await typeInto(input, "");
    await press(input, "Enter");
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith(null);
  });

  it("a cleared field commits Auto when focus moves on, once (repair R6)", async () => {
    const onChange = vi.fn();
    const { input, other } = await renderField(1.35, onChange);
    await typeInto(input, "");
    await act(async () => {
      other.focus();
    });
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith(null);
  });

  it("a later blur after Escape still commits a new edit", async () => {
    const onChange = vi.fn();
    const { input, other } = await renderField(1.1, onChange);
    await typeInto(input, "0.4");
    await press(input, "Escape");
    await typeInto(input, "0.9");
    await act(async () => {
      other.focus();
    });
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith(0.9);
  });
});

/** A parent that keeps the value, the way the app's settings do, so a value
 *  the field publishes comes straight back into it. */
function StatefulWidth({ initial, seen }: { initial: number | null; seen: (number | null)[] }) {
  const [value, setValue] = useState<number | null>(initial);
  return (
    <NumberField
      label="Width"
      value={value}
      min={0}
      max={2}
      step={0.01}
      format={(v) => v.toFixed(2)}
      autoReadout="1.11"
      onChange={(v) => {
        seen.push(v);
        setValue(v);
      }}
    />
  );
}

describe("NumberField: Escape after clearing the field (repair R6)", () => {
  it("Width 1.35, clear, type 0.4, Escape: back to 1.35, never Auto", async () => {
    const container = document.createElement("div");
    document.body.appendChild(container);
    root = createRoot(container);
    const seen: (number | null)[] = [];
    await act(async () => {
      root!.render(<StatefulWidth initial={1.35} seen={seen} />);
    });
    const input = container.querySelector<HTMLInputElement>('input[type="number"]')!;
    await typeInto(input, "");
    await typeInto(input, "0.4");
    await press(input, "Escape");
    expect(seen).toEqual([]);
    expect(input.value).toBe("1.35");
    expect(container.querySelector(".adv-value")?.textContent).toBe("1.35");
  });
});
