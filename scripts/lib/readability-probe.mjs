// -----------------------------------------------------------------------------
// How readable a text run is AS PAINTED: its colour, with every opacity above it
// applied, against the pixels really behind it. axe skips disabled controls and
// gives up on gradients, which is how "Creating…" shipped at about 1.1:1.
// -----------------------------------------------------------------------------

const HIDE = "readability-probe-hide";

/** Contrast ratio for the text of each visible element matching `selector`. */
export async function paintedContrast(page, selector) {
  const items = await page.evaluate((sel) => {
    return [...document.querySelectorAll(sel)].flatMap((el) => {
      const range = document.createRange();
      range.selectNodeContents(el);
      const r = range.getBoundingClientRect();
      if (r.width < 3 || r.height < 3 || r.top < 0 || r.bottom > innerHeight) return [];
      const color = (getComputedStyle(el).color.match(/[\d.]+/g) ?? []).map(Number);
      let alpha = color[3] ?? 1;
      for (let p = el; p; p = p.parentElement) alpha *= Number(getComputedStyle(p).opacity);
      return [{ text: el.textContent.trim(), color: color.slice(0, 3), alpha, x: r.x, y: r.y, w: r.width, h: r.height }];
    });
  }, selector);
  await page.evaluate((id) => {
    const style = document.createElement("style");
    style.id = id;
    style.textContent = "*{color:transparent!important;text-shadow:none!important;transition:none!important}";
    document.head.appendChild(style);
  }, HIDE);
  const png = (await page.screenshot()).toString("base64");
  await page.evaluate((id) => document.getElementById(id)?.remove(), HIDE);
  return page.evaluate(async ({ png, items }) => {
    const image = new Image();
    image.src = `data:image/png;base64,${png}`;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = image.width;
    canvas.height = image.height;
    const g = canvas.getContext("2d", { willReadFrequently: true });
    g.drawImage(image, 0, 0);
    const luminance = (c) => {
      const [r, gr, b] = c.map((v) => (v / 255 <= 0.03928 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
      return 0.2126 * r + 0.7152 * gr + 0.0722 * b;
    };
    return items.map(({ text, color, alpha, x, y, w, h }) => {
      const d = g.getImageData(Math.round(x), Math.round(y), Math.round(w), Math.round(h)).data;
      const back = [0, 0, 0];
      for (let i = 0; i < d.length; i += 4) for (let k = 0; k < 3; k += 1) back[k] += d[i + k] / (d.length / 4);
      const a = luminance(color.map((v, k) => v * alpha + back[k] * (1 - alpha)));
      const b = luminance(back);
      return { text, ratio: (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05) };
    });
  }, { png, items });
}

/** Reports every matching text run below `min`, and a selector that matched nothing. */
export async function reportUnreadable(page, report, selector, what, min = 4.5) {
  const runs = await paintedContrast(page, selector);
  if (runs.length === 0) report(`${what}: no visible text to measure (${selector})`);
  for (const run of runs) {
    if (run.ratio < min) report(`${what} "${run.text}" is hard to read (${run.ratio.toFixed(2)}:1, needs ${min}:1)`);
  }
}
