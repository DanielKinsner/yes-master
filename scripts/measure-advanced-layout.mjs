#!/usr/bin/env node
//
// Advanced layout extents (advanced-layout relocation plan, Slice 0).
//
//   node scripts/measure-advanced-layout.mjs --url http://127.0.0.1:5292 \
//     --label branch --out docs/reviews/evidence/2026-11-30-advanced-layout/branch.json \
//     [--scenarios clean,album-4,...]
//
// Loads each preview scenario in Advanced at the three gate sizes and records,
// per size: the right rail's and the workspace's vertical scroll extents, the
// deck's (`.knobs-row`) height, how much of any deck cell's content is cut off
// by the deck, and which cards the rail holds. It changes nothing; it only
// reads. The plan's gates R1 to R3 compare a branch run against a main run.
//
// SYNTHETIC EVIDENCE: a headless Chromium against the preview mock. It says
// nothing about native scaling or how anything sounds.

import { mkdir, writeFile } from "node:fs/promises";
import path from "node:path";
import { launchHeadless, runtimeStamp } from "./lib/headless-browser.mjs";

function option(name) {
  const index = process.argv.indexOf(name);
  return index === -1 ? undefined : process.argv[index + 1];
}

// OWNER_DESK: the plan read 1760x990 from the owner's screenshot, but main's
// own rail already scrolls 135 px there in the preview, so (plan rule) the
// gate size is the smallest 1760-wide height where main does not scroll:
// 1125. 1760x990 is still measured, as OWNER_SCREENSHOT, so the owner's
// literal size stays covered by the relative gates.
export const LAYOUT_SIZES = [
  ["MIN_DESKTOP", 1360, 740],
  ["LAPTOP", 1440, 900],
  ["OWNER_DESK", 1760, 1125],
  ["OWNER_SCREENSHOT", 1760, 990],
  // V11 (since-beta verification): the shortest console height at 1700 px
  // wide and up, where the deck sits at its 145 px floor.
  ["CONSOLE_SHORT", 1760, 820],
  ["CONSOLE_SHORT_WIDE", 1920, 820],
];

const baseUrl = (option("--url") ?? "http://127.0.0.1:5292").replace(/\/$/, "");
const label = option("--label") ?? "run";
const out = option("--out");
const scenarios = (option("--scenarios") ?? "clean,album-4").split(",").filter(Boolean);
// `--sizes NAME,NAME` measures only those of LAYOUT_SIZES (to add sizes to an
// existing record without re-measuring the rest).
const sizeNames = option("--sizes")?.split(",").filter(Boolean) ?? null;

const READY = {
  default: (text) => text.includes("READY"),
  album: (text) => /\d+ TRACKS?\b/.test(text) && !/analyzing/i.test(text),
};

async function settle(page, scenario) {
  const marker = scenario.startsWith("album") ? READY.album : READY.default;
  const deadline = Date.now() + 20_000;
  while (Date.now() < deadline) {
    const text = await page.evaluate(() => document.body.innerText);
    if (marker(text)) break;
    await page.waitForTimeout(200);
  }
  await page.waitForSelector('[role="slider"][aria-valuenow]', { timeout: 2_500 }).catch(() => {});
  // Let late layout (ResizeObserver-driven viewBox, fonts) land.
  await page.waitForTimeout(400);
}

/** Every number a layout gate reads, from the current frame. */
export async function readLayoutExtents(page) {
  return page.evaluate(() => {
    const q = (s) => document.querySelector(s);
    const extent = (el) =>
      el
        ? {
            scrollHeight: el.scrollHeight,
            clientHeight: el.clientHeight,
            overflow: el.scrollHeight - el.clientHeight,
          }
        : null;
    const rect = (el) => {
      if (!el) return null;
      const r = el.getBoundingClientRect();
      return { top: r.top, bottom: r.bottom, left: r.left, right: r.right, width: r.width, height: r.height };
    };
    const rail = q(".right-rail");
    const workspace = q("main.workspace");
    const deck = q(".knobs-row");
    // Content a deck cell draws below the deck's inner bottom edge is cut off
    // (the deck clips at the console sizes); report the worst case per cell.
    const deckCut = {};
    if (deck) {
      const deckRect = deck.getBoundingClientRect();
      const padBottom = parseFloat(getComputedStyle(deck).paddingBottom) || 0;
      const innerBottom = deckRect.bottom - padBottom;
      for (const cell of deck.children) {
        let worst = 0;
        for (const el of [cell, ...cell.querySelectorAll("*")]) {
          const s = getComputedStyle(el);
          if (s.display === "none" || s.visibility === "hidden" || s.position === "fixed") continue;
          if (el.closest("[popover], .smart-match-popover")) continue;
          const r = el.getBoundingClientRect();
          if (r.width === 0 && r.height === 0) continue;
          worst = Math.max(worst, r.bottom - innerBottom);
        }
        deckCut[cell.className.split(" ")[0] || cell.tagName] = Math.round(worst * 10) / 10;
      }
    }
    const railCards = rail
      ? [...rail.querySelectorAll(":scope > *")].map((el) => (el.id ? `#${el.id} ` : "") + el.className)
      : [];
    return {
      view: { width: innerWidth, height: innerHeight },
      document: { overflow: document.scrollingElement.scrollHeight - innerHeight },
      rail: extent(rail),
      railCards,
      railFeatureElements: rail ? rail.querySelectorAll('[class*="smart-match"], [class*="ags-"]').length : null,
      workspace: extent(workspace),
      deck: deck ? { ...rect(deck), cut: deckCut } : null,
      eqPlot: rect(q(".equalizer-block .eq-overlay")),
      loudnessBlock: rect(q(".loudness-target-block")),
    };
  });
}

if (process.argv[1] && import.meta.url.endsWith(path.basename(process.argv[1]))) {
  const browser = await launchHeadless();
  const results = [];
  try {
    for (const scenario of scenarios) {
      for (const [sizeName, width, height] of LAYOUT_SIZES.filter(([name]) => !sizeNames || sizeNames.includes(name))) {
        const context = await browser.newContext({ viewport: { width, height } });
        const page = await context.newPage();
        await page.goto(`${baseUrl}/app?scenario=${scenario}`, { waitUntil: "networkidle" });
        await settle(page, scenario);
        const extents = await readLayoutExtents(page);
        results.push({ scenario, size: sizeName, ...extents });
        console.log(
          `${label} ${scenario.padEnd(26)} ${sizeName.padEnd(11)} ` +
            `rail ${extents.rail?.scrollHeight}/${extents.rail?.clientHeight} (+${extents.rail?.overflow}) ` +
            `workspace +${extents.workspace?.overflow} deck ${extents.deck?.height.toFixed(1)} ` +
            `eq ${extents.eqPlot?.width.toFixed(0)}x${extents.eqPlot?.height.toFixed(0)}`,
        );
        await context.close();
      }
    }
  } finally {
    await browser.close().catch(() => {});
  }
  // `platform`: content-driven heights follow the platform's fonts, so the
  // verifier only asks for equal heights where this matches (R1).
  const payload = {
    label,
    baseUrl,
    measuredAt: new Date().toISOString(),
    platform: process.platform,
    runtime: runtimeStamp(browser),
    results,
  };
  if (out) {
    await mkdir(path.dirname(out), { recursive: true });
    await writeFile(out, JSON.stringify(payload, null, 2) + "\n");
    console.log(`wrote ${out}`);
  }
}
