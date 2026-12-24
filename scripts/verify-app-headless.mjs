#!/usr/bin/env node
//
// Deterministic /app preview journeys (U3).
//
// SYNTHETIC EVIDENCE. A pass here proves that the desktop UI renders, lays out,
// and transitions correctly in a headless browser against the preview mock. It
// proves NOTHING about native file dialogs, real audio, installer signing,
// updater installation, or how any of it sounds. Those need the installed
// machine and owner listening layers (U15/U16).
//
// Each scenario below is a NAMED test: a fixed preview state (`?scenario=`),
// the viewports it must survive, the visible state expected, and the console
// behavior permitted. An unrecognized preview command or listen channel emits a
// `[preview-mock] unhandled ...` warning, and this lane fails on any warning —
// so the mock contract cannot silently rot.

import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import path from "node:path";
import { launchHeadless, runtimeStamp } from "./lib/headless-browser.mjs";
import { advancedLabelProbe } from "./lib/advanced-label-probe.mjs";
import { reportUnreadable } from "./lib/readability-probe.mjs";
import { readLayoutExtents } from "./measure-advanced-layout.mjs";

// Audit A-02: the committed axe-core build (pinned by the lockfile) is the
// scanner — never a CDN copy, so the gate is reproducible offline.
const axeSource = await readFile(
  createRequire(import.meta.url).resolve("axe-core/axe.min.js"),
  "utf8",
);

function option(name) {
  const index = process.argv.indexOf(name);
  return index === -1 ? undefined : process.argv[index + 1];
}

function stamp() {
  return new Date().toISOString().replace(/[:.]/g, "-");
}

const baseUrl = (
  option("--url") ??
  process.env.PREVIEW_URL ??
  "http://127.0.0.1:5177"
).replace(/\/$/, "");
const outDir =
  option("--out") ?? path.join("test-output", "app-headless", stamp());

// A forced-failure switch, used to prove the lane actually fails (and reports
// viewport/route/scenario/screenshot) rather than only ever passing.
const forceFailScenario = option("--force-fail");

// Axe self-test switch (phase-A review #1): injects a deliberately
// under-contrast element into the named scenario just before its axe scan,
// AFTER animation settle — proving the settled-state scan can still fail.
// A scan that only ever passes proves nothing about the gate.
const forceAxeFailScenario = option("--force-axe-fail");

// Blank-page self-test (2026-12-14): every script request of the named
// scenario is aborted, so the page stays blank through the settle and the
// scenario throws before any assertion, as one did once on the release
// session's run. It proves a thrown scenario reports what the page did.
const forceBlankScenario = option("--force-blank");

// Development convenience: `--only label[,label]` runs just those scenarios
// (matched by label). The coverage matrices below are then skipped, so a
// filtered run can never stand in for the lane; verify:headless never passes it.
const onlyLabels = option("--only")?.split(",").filter(Boolean) ?? null;

// The supported minimum desktop size is 1360x740 (APP_BEHAVIOR.md, resolved
// 2026-07-08). Every scenario is checked there as well as at a common laptop
// size, because "fits at 1440x900" has never been the interesting question.
const MIN_DESKTOP = [1360, 740];
const LAPTOP = [1440, 900];
// The owner's working size (advanced-layout relocation plan, 2026-11-30).
// His screenshot reads 1760x990, but main's own right rail already scrolls
// 135 px there in the preview, so (plan rule) the gate size is the smallest
// 1760-wide height where main does not scroll. 1760x990 stays covered as
// OWNER_SCREENSHOT, where the layout gates compare against main's scroll.
const OWNER_DESK = [1760, 1125];
const OWNER_SCREENSHOT = [1760, 990];
// V11 (since-beta verification): the shortest console height at 1700 px wide
// and up, where the deck sits at its 145 px floor and the gain staging line
// once had no room. Gated like the others against main's numbers.
const CONSOLE_SHORT = [1760, 820];
const CONSOLE_SHORT_WIDE = [1920, 820];

// U10(c) reachability targets. The two the unit names explicitly, because both
// live at the far end of a scroll container in a short viewport: Delivery
// Format is the last rail card above the sticky export group, and Export Album
// is the album mode's terminal action.
const DELIVERY_FORMAT = {
  label: "Delivery Format card",
  selector: ".rail-card-format",
};
const EXPORT_ALBUM = {
  label: "Export Album button",
  selector: "button",
  text: "Export Album",
};
const EXPORT_MASTER = {
  label: "Export action",
  selector: "button.right-rail-export",
};
const CREATE_MASTER = {
  label: "Create Master button",
  selector: "button.std-create-master",
};

// Smart Match (plan Slice 7). The preview mock answers with fixed gaps and the
// same visible rules as the backend (50% amount, 4 dB cut / 3 dB boost caps,
// 0.3 dB dead zone), so these sentences are the locked copy applied to them.
const SMART_MATCH_REFERENCE = "Warm Reference (browser preview)";
const SMART_MATCH_APPLIED =
  `Matching "${SMART_MATCH_REFERENCE}": cleared 1.3 dB of mud, tamed 1.2 dB of boom, added 0.8 dB of air.`;
// Standard matches at the default amount and says so (owner, 2026-12-11).
const SMART_MATCH_APPLIED_STANDARD =
  `Matching "${SMART_MATCH_REFERENCE}" at half strength: cleared 1.3 dB of mud, tamed 1.2 dB of boom, added 0.8 dB of air.`;
const SMART_MATCH_OFF = `Match to "${SMART_MATCH_REFERENCE}" is off.`;
const SMART_MATCH_PARTIAL =
  'Matching "Far Reference (browser preview)": tamed 4.0 dB of boom, cleared 3.0 dB of mud, ' +
  "added 3.0 dB of presence. Some bands moved as far as Smart Match allows. Check it by ear.";
// The strip's note for a band whose boost was withheld (owner, 2026-12-11).
// The preview's far reference has one: its sub band.
const SMART_MATCH_WITHHELD = "Not boosted: this track has almost nothing there.";
// The reference's own loudness (2026-12-11, owner: decision brief 7a). The
// preview's picked and "active" references read −8.3 LUFS (nearest Standard
// step: High); the switched-off scenario's reference is one from an earlier
// build, with no loudness.
const SMART_MATCH_REFERENCE_LOUDNESS = "Your reference: −8.3 LUFS";
const SMART_MATCH_REFERENCE_UNMEASURED = "Your reference: — LUFS";
const SMART_MATCH_USE_LOUDNESS = "Use reference loudness";
const SMART_MATCH_MEASURE_AGAIN = "Measure again";
const SMART_MATCH_CLOSEST = "closest to your reference";
// Reusing a reference (2026-12-11, owner: decision brief 7b). The recent
// list lives in the app window's own storage; the lane seeds it and reloads.
const RECENT_REFERENCES_KEY = "yes-master:smart-match-recent-references";
const RECENT_REFERENCE_NAME = "Night Drive (seeded by the headless lane)";
const RECENT_REFERENCES_SEED = JSON.stringify([
  {
    name: RECENT_REFERENCE_NAME,
    spectral_6: { sub: 0.2, low: 0.28, low_mid: 0.2, mid: 0.16, presence: 0.1, air: 0.06 },
    loudness_lufs: -8.3,
  },
]);
const SMART_MATCH_MENU_ITEMS = ["Choose a file…", RECENT_REFERENCE_NAME];
const SMART_MATCH_EVERY_SONG = "Use for every song";
const SMART_MATCH_CAPTIONS = [
  "Tone only, not loudness or width. The compressor and limiter come after, so a loud song can change less than shown.",
];
const SMART_MATCH_SWITCH = {
  label: "Smart Match switch",
  selector: 'button.smart-match-switch[role="switch"]',
};
// Advanced layout plan (2026-11-30): in Advanced, Smart Match is a pill in the
// Equalizer header (it keeps the jump anchor) whose popover holds the card.
const SMART_MATCH_PILL = {
  label: "Smart Match pill (Advanced, Equalizer header)",
  selector: ".equalizer-block-head #jump-smart-match",
};
const SMART_MATCH_AMOUNT = {
  label: "Match amount slider (popover)",
  selector: '.smart-match-popover input[type="range"][aria-label="Match amount"]',
};
const SMART_MATCH_POPOVER_SWITCH = {
  label: "Smart Match switch (popover)",
  selector: '.smart-match-popover button.smart-match-switch[role="switch"]',
};
const SMART_MATCH_GRAPH_CAPTION =
  "Graph: outline is the gap, solid bar is what was closed.";
const SMART_MATCH_MEASURING = "Listening to your reference…";

// Auto gain staging (Beta, plan Slice 6). The preview mock answers with fixed,
// plausible gains; these sentences are the locked copy applied to them.
const AGS_LIMITING_LINE =
  "Limiting up to 1.8 dB. Level in −2.4 dB · limiter drive +2.6 dB.";
const AGS_STOPPED_LINE =
  "Reached −10.4 LUFS of −9.0. Going louder needs more than 6 dB of limiting.";
const AGS_REACH_LINE =
  "Limiting up to 8.6 dB. Level in −2.4 dB · limiter drive +7.8 dB.";
const AGS_OFF_LINE =
  "Sets the level for this song automatically, so it is limited only as much as your loudness needs.";
const AGS_SWITCH = {
  label: "Auto gain staging switch",
  selector: 'button.ags-switch[role="switch"]',
};
// The priority tabs' visible heading and names (owner, 2026-12-11).
const AGS_PRIORITY_HEADING = "If it can't get this loud cleanly:";
const AGS_STAY_CLEAN = "Stay clean";
const AGS_PUSH_TO_TARGET = "Push to target";
const AGS_PRIORITY = {
  label: "Loudness priority tabs",
  selector: '.ags-priority-options[role="radiogroup"]',
};
const AGS_LINE = {
  label: "Auto gain staging line (Loudness Target)",
  selector: ".loudness-target-block .ags-line",
};
const AGS_MEASURING_LINE = "Measuring this song…";
const AGS_ALBUM_LINE = "Auto gain staging applies to Track Master, not Album renders.";
const SMART_MATCH_ALBUM_LINE = "Smart Match applies to Track Master, not Album renders.";
const SMART_MATCH_NONE_LINE = "Pick a song you want this track to sit next to.";
// Owner-approved copy, 2026-12-08. Standard adds the note on its own line
// under the invitation (a <br> inside the same paragraph, so its text
// content follows the invitation with nothing between).
const SMART_MATCH_STANDARD_NOTE = "Matches tone. Loudness stays at your Loudness choice.";
// Under the gain staging status line while the switch works and
// `Preview LUFS` is off.
const AGS_COMPARE_HINT = "To compare by ear, turn on Preview LUFS.";

// Advanced layout plan gates R1 to R3: main's numbers, measured by
// scripts/measure-advanced-layout.mjs from main 5a18eaf at the same sizes.
const MAIN_LAYOUT_BASELINE = JSON.parse(
  await readFile("docs/reviews/evidence/2026-11-30-advanced-layout/main-5a18eaf.json", "utf8"),
);
// Where the rail scrolls, its scroll height is its content's height, and that
// follows the platform's fonts: the same sentence wraps at a different word.
// So "equals main's within 1 px" (R1) can only be asked on the platform the
// baseline was measured on. The 2026-11-30 record was measured on Windows
// and predates the `platform` field measure-advanced-layout.mjs now writes.
// Seen 2026-12-08, the first time this suite ran on Linux CI: ten state/size
// pairs were 15 to 32 px (one or two text lines) shorter than Windows main,
// none taller, while the same commit passed on Windows.
const MAIN_LAYOUT_BASELINE_PLATFORM = MAIN_LAYOUT_BASELINE.platform ?? "win32";
const LAYOUT_BASELINE_IS_THIS_PLATFORM = process.platform === MAIN_LAYOUT_BASELINE_PLATFORM;
if (!LAYOUT_BASELINE_IS_THIS_PLATFORM) {
  console.log(
    `[advanced-layout] main's layout numbers were measured on ${MAIN_LAYOUT_BASELINE_PLATFORM}; ` +
      `on ${process.platform} R1 checks that the rail is not taller than main's, not that it is equal.`,
  );
}
const LAYOUT_VIEWPORTS = [MIN_DESKTOP, LAPTOP, OWNER_DESK, OWNER_SCREENSHOT, CONSOLE_SHORT, CONSOLE_SHORT_WIDE];
// Every state the plan names, each measured at every layout viewport.
const EXPECTED_LAYOUT_STATES = [
  "idle",
  "sm-measuring",
  "ags-measuring",
  "both-in-use",
  "popover-open",
  "popover-closed",
  "sm-amount-0",
  "sm-switched-off",
  "sm-partial",
  "ags-on-settled",
  "ags-stopped",
  "ags-reach-target",
  "album",
];
// viewport -> [{ state, height }]: R3 says one deck height across states.
const layoutDeckHeights = new Map();

// The preview's staged analysis runs 5 x 800ms. Settling is detected by
// polling for a terminal state rather than sleeping a fixed amount, but this
// bounds how long we are willing to wait for one.
const SETTLE_TIMEOUT_MS = 20_000;

/**
 * Scenario table. `mustContain` / `mustNotContain` are matched against the
 * whitespace-collapsed innerText of <body>.
 */
const SCENARIOS = [
  {
    name: "clean", label: "chrome-dialog-keyboard", scenarioId: "S-F1",
    purpose: "Help and Settings contain keyboard focus and restore their opener.",
    viewports: [MIN_DESKTOP, LAPTOP], settle: "ready",
    assert: async (page, report) => {
      for (const title of ["Help", "Settings"]) {
        const opener = page.getByRole("button", { name: title, exact: true });
        await opener.click();
        const dialog = page.getByRole("dialog", { name: title, exact: true });
        await dialog.waitFor({ state: "visible" });
        for (const key of ["Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Shift+Tab", "Shift+Tab"]) {
          await page.keyboard.press(key);
          if (!await dialog.evaluate(el => el.contains(document.activeElement))) {
            report(`${title}: ${key} escaped the dialog`);
          }
        }
        await page.keyboard.press("Escape");
        await dialog.waitFor({ state: "detached" });
        await page.waitForFunction(label => document.activeElement?.getAttribute("aria-label") === label, title);
      }
    },
  },
  {
    name: "clean", label: "back-to-standard-dialog", scenarioId: "S-F1",
    purpose: "Beta-fix S6: the Back to Standard confirmation contains focus; Escape stays in Advanced and restores its opener.",
    viewports: [MIN_DESKTOP, LAPTOP], settle: "ready",
    assert: async (page, report) => {
      const toAdvanced = page.locator("button.top-advanced", { hasText: /^Advanced$/ });
      if (await toAdvanced.count()) await toAdvanced.click();
      // An Advanced-only style makes the return need confirmation.
      await page.locator(".tile-row button.tile", { hasText: "Spatial" }).click();
      const back = page.getByRole("button", { name: "‹ Back to Standard", exact: true });
      await back.focus();
      await page.keyboard.press("Enter");
      const dialog = page.getByRole("dialog", { name: "Back to Standard", exact: true });
      await dialog.waitFor({ state: "visible" });
      if (!await dialog.evaluate(el => el.contains(document.activeElement))) {
        report("S6: focus did not move into the Back to Standard dialog");
      }
      for (const key of ["Tab", "Tab", "Tab", "Tab", "Tab", "Tab", "Shift+Tab", "Shift+Tab", "Shift+Tab"]) {
        await page.keyboard.press(key);
        if (!await dialog.evaluate(el => el.contains(document.activeElement))) {
          report(`S6: ${key} escaped the Back to Standard dialog`);
        }
      }
      await page.keyboard.press("Escape");
      await dialog.waitFor({ state: "detached" });
      await page.waitForFunction(() => document.activeElement?.textContent?.trim() === "‹ Back to Standard");
      if (await back.count() !== 1) report("S6: Escape left Advanced");
    },
  },
  {
    name: "warning", label: "export-review-dialog", scenarioId: "S-F1",
    purpose: "Repair R7: Export With Review contains focus; Escape is Adjust Settings and restores its opener.",
    viewports: [MIN_DESKTOP, LAPTOP], settle: "ready",
    assert: async (page, report) => {
      const opener = page.locator("button", { hasText: /^Export With Review$/ }).first();
      await opener.focus();
      await page.keyboard.press("Enter");
      const dialog = page.getByRole("dialog", { name: "Review before export", exact: true });
      await dialog.waitFor({ state: "visible" });
      if (!await dialog.evaluate(el => el.contains(document.activeElement))) {
        report("R7: focus did not move into the review dialog");
      }
      for (const key of ["Tab", "Tab", "Tab", "Tab", "Tab", "Shift+Tab", "Shift+Tab", "Shift+Tab"]) {
        await page.keyboard.press(key);
        if (!await dialog.evaluate(el => el.contains(document.activeElement))) {
          report(`R7: ${key} escaped the review dialog`);
        }
      }
      await page.keyboard.press("Escape");
      await dialog.waitFor({ state: "detached" });
      await page.waitForFunction(() => document.activeElement?.textContent?.trim() === "Export With Review");
    },
  },
  {
    name: "clean", label: "unsaved-changes-dialog", scenarioId: "S-F1",
    purpose: "Project basics B2: Open project on an unsaved project asks first; the prompt contains focus; Escape cancels and restores its opener.",
    viewports: [MIN_DESKTOP, LAPTOP], settle: "ready",
    assert: async (page, report) => {
      // The preview restores a session with tracks and no project file, so
      // the project is unsaved and Open asks before any file picker.
      const opener = page.getByRole("button", { name: "Open project (.ams.json)", exact: true });
      await opener.focus();
      await page.keyboard.press("Enter");
      const dialog = page.getByRole("dialog", { name: "Unsaved changes", exact: true });
      await dialog.waitFor({ state: "visible" });
      if (!await dialog.evaluate(el => el.contains(document.activeElement))) {
        report("B2: focus did not move into the unsaved-changes dialog");
      }
      for (const name of ["Cancel", "Don't Save", "Save"]) {
        if (await dialog.getByRole("button", { name, exact: true }).count() !== 1) {
          report(`B2: the unsaved-changes dialog has no "${name}" button`);
        }
      }
      for (const key of ["Tab", "Tab", "Tab", "Tab", "Tab", "Shift+Tab", "Shift+Tab", "Shift+Tab"]) {
        await page.keyboard.press(key);
        if (!await dialog.evaluate(el => el.contains(document.activeElement))) {
          report(`B2: ${key} escaped the unsaved-changes dialog`);
        }
      }
      const title = await page.title();
      if (!title.startsWith("\u2022 Untitled")) {
        report(`B3: expected the title to start with "\u2022 Untitled", got "${title}"`);
      }
      await page.keyboard.press("Escape");
      await dialog.waitFor({ state: "detached" });
      await page.waitForFunction(() => document.activeElement?.getAttribute("aria-label") === "Open project (.ams.json)");
    },
  },
  { name:"album-warning", label:"album-new-formats", scenarioId:"S-F2", purpose:"New-format Album controls, delivered identity and per-track paths.", viewports:[MIN_DESKTOP], settle:"album-ready", drive:async page => {
    for (const [format,label] of [['flac','FLAC'],['m4a','AAC / M4A'],['aac','AAC (ADTS)'],['ogg','Ogg Vorbis'],['aiff','AIFF']]) {
      const close = page.getByRole('button',{name:'Close Album receipt',exact:true});
      if (await close.count()) await close.click();
      await page.getByLabel('Export file format',{exact:true}).selectOption(format);
      await driveAlbumExport(page);
      const receipt = page.getByRole('region',{name:'Album export receipt',exact:true});
      await waitForText(page, text=>text.includes(label),`${format} Album receipt`,()=>receipt.innerText());
      const paths = await receipt.locator('.album-track-result strong').evaluateAll(nodes=>nodes.map(node=>node.title));
      if (!paths.every(path=>path.endsWith(`.${format}`))) throw new Error(`${format} Album receipt has wrong file extensions`);
    }
  } },
  { name:"clean", label:"transport-and-order", scenarioId:"S-F1", purpose:"Pointer and keyboard track order, selected identity and Return to start in both modes.", viewports:[MIN_DESKTOP,LAPTOP], settle:"ready", beforeScreenshot:transportAndOrderProbe },
  { name:"export-success", label:"mp3-export", scenarioId:"S-E1", purpose:"MP3 format/bitrate selection and truthful delivered receipt.", viewports:[MIN_DESKTOP], settle:"ready", beforeScreenshot:mp3ExportProbe },

  {
    name: "clean",
    label: "advanced-rail-readable",
    scenarioId: "S-F1",
    purpose: "Advanced rail: the idle compressor rows are readable and neighbouring control labels stay apart.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    assert: advancedRailReadableCheck,
  },
  {
    name: "clean",
    label: "rail-mode-consistency",
    scenarioId: "S-F1",
    purpose: "Track/Album rail geometry, tooltip bounds and repeated Width transitions.",
    viewports: [LAPTOP, MIN_DESKTOP, [1920, 1080]],
    settle: "ready",
    beforeScreenshot: railModeConsistencyProbe,
  },
  {
    name: "empty",
    scenarioId: "S-D1",
    purpose:
      "S-D1 (no track): first-run state offers import and no impossible export.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "empty",
    mustContain: ["Drop audio. Hear it mastered.", "Import audio"],
    mustNotContain: ["READY"],
    mustNotHaveControls: ["Export With Review"],
  },
  {
    name: "clean",
    scenarioId: "S-F1",
    purpose:
      "S-F1 (Advanced, clean): seeded single-track project reaches a ready, warning-free state.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    mustContain: ["READY", "Original", "Mastered"],
    mustNotContain: ["Drop audio. Hear it mastered."],
    mustHaveControls: ["Export Master", "Original", "Mastered"],
    mustReach: [DELIVERY_FORMAT, EXPORT_MASTER],
    // U11: carries the quality-verdict badge; the reduced-motion pass proves
    // the verdict still reads with the attention cue switched off.
    reducedMotionVariant: true,
    // Audit A-02: loaded Advanced is a permanently axe-gated state.
    axe: true,
  },
  {
    // Retain the U-01 overlap guarantee on the export footer after removing
    // Tools. Expanded Manual controls ensure there is real scrolling to test.
    name: "clean",
    label: "clean-export-overlap",
    scenarioId: "S-F1",
    purpose:
      "S-F1 (sticky EXPORT, audit U-01): with the rail scrolled so a section " +
      "genuinely intersects the sticky EXPORT surface, its computed background " +
      "must be fully opaque and own the overlapped pixels.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    beforeScreenshot: exportOverlapProbe,
  },
  {
    // Audit T-01. Every seeded scenario resolves to Advanced (a prior session
    // exists, so view-mode restores it), which left LOADED Standard — the
    // view a returning Standard user actually works in — with zero permanent
    // browser coverage. This drives the supported "Back to Standard"
    // affordance from the clean seed instead of inventing a new mock state.
    name: "clean",
    label: "standard-clean",
    scenarioId: "S-F1",
    purpose:
      "S-F1 (loaded Standard): the simplified three-step view with a real track — " +
      "steps, delivery line, transport, and Create Master all present and reachable.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    drive: driveToLoadedStandard,
    beforeScreenshot: standardControlsGeometryProbe,
    mustContainAfterDrive: [
      "Choose the character you want.",
      "Set how strong the effect is.",
      "Choose your target loudness.",
      "File format",
    ],
    mustHaveControls: ["Advanced", "Create Master", "Original", "Mastered"],
    mustReach: [CREATE_MASTER],
    // Audit A-02 via Task 8: loaded Standard joins the axe matrix.
    axe: true,
    assert: createMasterReadableCheck,
  },
  // Smart Match (plan Slice 7). In Standard the row sits under Loudness and
  // must fit at both supported sizes without moving or covering any existing
  // control (the geometry probe checks every Standard control and the row).
  {
    name: "smart-match-none",
    label: "smart-match-standard-pick",
    scenarioId: "S-F1",
    purpose:
      "Smart Match in Standard: Choose reference measures the pick and shows the applied " +
      "sentence; the switch turns it off and back on; Remove returns to the prompt.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    drive: async (page) => {
      await driveToLoadedStandard(page);
      await page.locator("button.smart-match-choose").click();
      await waitForText(
        page,
        (text) => text.includes(SMART_MATCH_APPLIED_STANDARD),
        "the applied Smart Match sentence after a pick",
        documentText,
      );
    },
    beforeScreenshot: standardControlsGeometryProbe,
    mustContainAfterDrive: [SMART_MATCH_APPLIED_STANDARD, SMART_MATCH_REFERENCE_LOUDNESS, SMART_MATCH_CLOSEST],
    mustReach: [SMART_MATCH_SWITCH, CREATE_MASTER],
    assert: async (page, report) => {
      await standardReferenceLoudnessCheck({ closest: "High" })(page, report);
      await smartMatchStandardInteractions(page, report);
    },
  },
  {
    name: "smart-match-active",
    label: "smart-match-standard-active",
    scenarioId: "S-F1",
    purpose: "Smart Match on in Standard: the reference, the switch and the applied sentence.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    drive: driveToLoadedStandard,
    beforeScreenshot: standardControlsGeometryProbe,
    mustContainAfterDrive: [SMART_MATCH_APPLIED_STANDARD, SMART_MATCH_REFERENCE_LOUDNESS, SMART_MATCH_CLOSEST],
    mustHaveControls: ["Smart Match", "Change…", "Remove reference", "Create Master"],
    mustReach: [SMART_MATCH_SWITCH, CREATE_MASTER],
    axe: true,
    assert: standardReferenceLoudnessCheck({ closest: "High" }),
  },
  {
    name: "smart-match-off",
    label: "smart-match-standard-off",
    scenarioId: "S-F1",
    purpose: "Smart Match switched off in Standard: the reference is kept and the line says it is off.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    drive: driveToLoadedStandard,
    beforeScreenshot: standardControlsGeometryProbe,
    mustContainAfterDrive: [SMART_MATCH_OFF, SMART_MATCH_REFERENCE_UNMEASURED, SMART_MATCH_MEASURE_AGAIN],
    mustReach: [SMART_MATCH_SWITCH, CREATE_MASTER],
    assert: async (page, report) => {
      const checked = await page
        .locator(SMART_MATCH_SWITCH.selector)
        .first()
        .getAttribute("aria-checked");
      if (checked !== "false") report(`Smart Match switch is aria-checked=${checked}, expected false`);
      // This reference is from an earlier build: no loudness, so no step is
      // marked, and "Measure again" is offered and can be reached.
      await standardReferenceLoudnessCheck({ closest: null })(page, report);
      // Switched on, its two-line result and the button's line still end
      // inside the window (the tightest case at 1360x740).
      await page.locator(SMART_MATCH_SWITCH.selector).first().click();
      await page.waitForTimeout(200);
      await standardReferenceLoudnessCheck({ closest: null })(page, report);
    },
  },
  // Reusing a reference (2026-12-11). With a recent reference on this
  // computer, "Choose reference…" opens a menu instead of the file dialog.
  {
    name: "smart-match-none",
    label: "smart-match-standard-recent",
    scenarioId: "S-F1",
    purpose:
      "Reusing a reference in Standard: Choose reference… offers the recent references in a menu " +
      "that stays inside the window; the keyboard chooses one without a file and without the transport.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    drive: async (page) => {
      await seedRecentReferences(page, "ready");
      await driveToLoadedStandard(page);
      await page.locator(".std-smart-match button.smart-match-choose").click();
      await page.waitForSelector(".smart-match-menu");
    },
    mustContainAfterDrive: SMART_MATCH_MENU_ITEMS,
    assert: referenceMenuCheck,
  },
  {
    name: "album-4",
    label: "smart-match-every-song",
    scenarioId: "S-F1",
    purpose:
      "Use for every song, in Track Master with four songs: from the Advanced popover's menu it " +
      "copies the reference to the other songs, and asks before replacing references they have.",
    viewports: [MIN_DESKTOP],
    settle: "album",
    drive: async (page) => {
      await seedRecentReferences(page, "album");
      await page.locator("button", { hasText: /^Track Master$/ }).first().click();
      await page.waitForSelector(SMART_MATCH_PILL.selector);
      await page.waitForTimeout(300);
    },
    assert: useForEverySongCheck,
  },
  // Smart Match in Advanced (advanced layout plan, 2026-11-30, L8 to L11):
  // the Equalizer pill opens a popover with today's card and the graph
  // caption; the graph draws the bars. Nothing of it is in the rail.
  {
    name: "smart-match-active",
    label: "smart-match-advanced",
    scenarioId: "S-F1",
    purpose:
      "Smart Match in Advanced: the Equalizer pill opens a popover with the row, the six-band strip, " +
      "the Match amount, the locked captions and the graph caption; the graph draws the same numbers.",
    viewports: [LAPTOP, MIN_DESKTOP, OWNER_DESK],
    settle: "ready",
    drive: openSmartMatchPopover,
    mustContainAfterDrive: [
      SMART_MATCH_APPLIED,
      SMART_MATCH_REFERENCE_LOUDNESS,
      SMART_MATCH_USE_LOUDNESS,
      ...SMART_MATCH_CAPTIONS,
      SMART_MATCH_GRAPH_CAPTION,
    ],
    mustReach: [SMART_MATCH_PILL, SMART_MATCH_POPOVER_SWITCH, SMART_MATCH_AMOUNT, DELIVERY_FORMAT, EXPORT_MASTER],
    axe: true,
    assert: async (page, report) => {
      await smartMatchStripCheck(0)(page, report);
      await smartMatchBarsCheck({ capped: 0, on: true })(page, report);
      await useReferenceLoudnessCheck(page, report);
    },
  },
  {
    name: "smart-match-partial",
    label: "smart-match-advanced-partial",
    scenarioId: "S-F1",
    purpose:
      "Smart Match with a very different reference: capped bands are marked in the strip and on the " +
      "graph, the pill carries the partial mark and the line the partial notice.",
    viewports: [LAPTOP, MIN_DESKTOP, OWNER_DESK],
    settle: "ready",
    drive: openSmartMatchPopover,
    mustContainAfterDrive: [SMART_MATCH_PARTIAL, SMART_MATCH_WITHHELD],
    mustReach: [SMART_MATCH_PILL, SMART_MATCH_AMOUNT],
    assert: async (page, report) => {
      await smartMatchStripCheck(3)(page, report);
      await smartMatchBarsCheck({ capped: 3, on: true })(page, report);
      if (!(await page.locator('#jump-smart-match[data-dot="partial"]').count())) report("the header control does not show the partial (warm) dot");
    },
  },
  // Auto gain staging (Beta) in the deck's Loudness Target block (advanced
  // layout plan L2 to L5): the switch, the line and the Clean / Reach target
  // tabs, reachable at every size without hiding Delivery Format or Export.
  {
    name: "auto-gain-staging-on",
    label: "auto-gain-staging-advanced",
    scenarioId: "S-F1",
    purpose:
      "Auto gain staging on, in Loudness Target: the switch, the settled line and the Stay clean / " +
      "Push to target tabs under their visible heading.",
    viewports: [LAPTOP, MIN_DESKTOP, OWNER_DESK],
    settle: "ready",
    mustContainAfterDrive: [AGS_LIMITING_LINE],
    mustReach: [AGS_SWITCH, AGS_LINE, AGS_PRIORITY, DELIVERY_FORMAT, EXPORT_MASTER],
    axe: true,
    assert: async (page, report) => {
      await agsDeckCheck({ on: true, line: AGS_LIMITING_LINE })(page, report);
      await priorityKeysCheck(page, report);
    },
  },
  {
    name: "auto-gain-staging-stopped",
    label: "auto-gain-staging-advanced-stopped",
    scenarioId: "S-F1",
    purpose:
      "Auto gain staging stopped at the clean limit: Reach target goes louder, and the switch " +
      "turns off (one row, tabs gone) and back on (keeping Reach target).",
    viewports: [LAPTOP, MIN_DESKTOP, OWNER_DESK],
    settle: "ready",
    mustContainAfterDrive: [AGS_STOPPED_LINE],
    mustReach: [AGS_SWITCH, AGS_PRIORITY, EXPORT_MASTER],
    assert: async (page, report) => {
      const line = async () =>
        ((await page.locator(".ags-line").first().textContent()) ?? "").trim();
      const wait = (expected, what) =>
        waitForText(page, (text) => text === expected, what, line);
      try {
        await page.getByRole("radio", { name: AGS_PUSH_TO_TARGET }).click();
        await wait(AGS_REACH_LINE, "the Reach target line");
        await page.locator(AGS_SWITCH.selector).click();
        await wait(AGS_OFF_LINE, "the off line");
        await agsTipAfterClickCheck(page, report);
        if ((await page.locator(AGS_PRIORITY.selector).count()) !== 0) {
          report("Loudness priority still shows with the switch off");
        }
        await agsDeckCheck({ on: false, line: AGS_OFF_LINE })(page, report);
        await page.locator(AGS_SWITCH.selector).click();
        await wait(AGS_REACH_LINE, "the Reach target line after switching back on");
      } catch (error) {
        report(String(error));
      }
    },
  },
  // Advanced layout plan gates R1 to R4, R6 and R7, at every layout size,
  // through every state the plan names. Each preview state walks its steps in
  // one page; every step is measured against main's numbers and screenshotted
  // as advanced-layout-<state>-<viewport>.png.
  {
    // smart-match-none is the clean seed whose reference pick resolves.
    name: "smart-match-none",
    label: "advanced-layout-track",
    scenarioId: "S-F1",
    purpose:
      "Advanced layout gates: idle, Smart Match and gain staging measuring (held), both in use, the " +
      "popover open and closed (R6), Match amount 0; rail, workspace and deck against main.",
    viewports: LAYOUT_VIEWPORTS,
    settle: "ready",
    previewHold: true,
    beforeScreenshot: advancedLayoutProbe([
      { state: "idle", check: idleLayoutCheck, axe: true },
      { state: "sm-measuring", run: smartMatchMeasuringStart, check: smartMatchMeasuringCheck, after: smartMatchMeasuringEnd, axe: true },
      { state: "ags-measuring", run: agsMeasuringStart, check: agsMeasuringCheck, after: agsMeasuringEnd },
      { state: "both-in-use", check: bothInUseCheck, axe: true },
      { state: "popover-open", run: popoverR6Check, check: popoverPlacementCheck, axe: true },
      { state: "popover-closed", run: closePopoverWithEscape },
      { state: "sm-amount-0", run: setMatchAmountZero, check: smartMatchBarsCheck({ capped: 0, on: true, solids: 0 }) },
    ]),
  },
  {
    name: "smart-match-off",
    label: "advanced-layout-smart-match-off",
    scenarioId: "S-F1",
    purpose: "Advanced layout gates with Smart Match switched off: off pill, dimmed outlines only.",
    viewports: LAYOUT_VIEWPORTS,
    settle: "ready",
    beforeScreenshot: advancedLayoutProbe([
      { state: "sm-switched-off", check: switchedOffCheck },
    ]),
  },
  {
    name: "smart-match-partial",
    label: "advanced-layout-smart-match-partial",
    scenarioId: "S-F1",
    purpose: "Advanced layout gates with a partial match: partial pill, capped bars.",
    viewports: LAYOUT_VIEWPORTS,
    settle: "ready",
    beforeScreenshot: advancedLayoutProbe([
      {
        state: "sm-partial",
        check: async (page, report) => {
          await smartMatchBarsCheck({ capped: 3, on: true })(page, report);
          if (!(await page.locator('#jump-smart-match[data-dot="partial"]').count())) report("sm-partial: the dot is not warm");
          await headerControlCheck(page, report, { reference: true });
        },
      },
    ]),
  },
  {
    name: "auto-gain-staging-on",
    label: "advanced-layout-gain-staging-on",
    scenarioId: "S-F1",
    purpose: "Advanced layout gates with gain staging on and settled.",
    viewports: LAYOUT_VIEWPORTS,
    settle: "ready",
    beforeScreenshot: advancedLayoutProbe([
      { state: "ags-on-settled", check: agsDeckCheck({ on: true, line: AGS_LIMITING_LINE }), axe: true },
    ]),
  },
  {
    name: "auto-gain-staging-stopped",
    label: "advanced-layout-gain-staging-stopped",
    scenarioId: "S-F1",
    purpose: "Advanced layout gates with gain staging stopped at the clean limit, then on Reach target.",
    viewports: LAYOUT_VIEWPORTS,
    settle: "ready",
    beforeScreenshot: advancedLayoutProbe([
      { state: "ags-stopped", check: agsDeckCheck({ on: true, line: AGS_STOPPED_LINE }) },
      { state: "ags-reach-target", run: chooseReachTarget, check: agsDeckCheck({ on: true, line: AGS_REACH_LINE }) },
    ]),
  },
  {
    name: "album-4",
    label: "advanced-layout-album",
    scenarioId: "S-F2",
    purpose: "Advanced layout gates in Album: both controls visible and disabled, their sentences as tooltips.",
    viewports: LAYOUT_VIEWPORTS,
    settle: "album",
    beforeScreenshot: advancedLayoutProbe([
      { state: "album", check: albumLayoutCheck, axe: true },
    ], "album"),
  },
  {
    name: "warning",
    scenarioId: "S-F1",
    purpose:
      "S-F1 (warnings): a warning and a critical both reach the review surface.",
    // Audit A-02: the open warning receipt is axe-gated at BOTH supported
    // desktop sizes, so the minimum viewport joined the laptop one here.
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    drive: exportWithReview,
    mustContainAfterDrive: [
      "Delivered loudness is very high",
      "True peak exceeds the delivery ceiling",
    ],
    // U11: opens the review gate, so this covers the overlay entrance in both
    // motion modes — the warning must be readable either way.
    reducedMotionVariant: true,
    // Audit A-02: scanned while the receipt is OPEN (the drive leaves it up),
    // so the modal's own accessibility is what the scan measures.
    axe: true,
    // Audit U-02: settled receipt geometry, measured only in the
    // reduced-motion pass (returns null in the normal-motion pass).
    beforeScreenshot: receiptGeometryProbe,
    // Audit A-03 — real-browser focus containment + restoration. Runs AFTER
    // the screenshot and axe scan (both need the receipt open): Tab from Done
    // must stay inside the receipt; Escape must close it and hand focus to
    // the persistent rail Export button.
    assert: async (page, report) => {
      const contained = await page.evaluate(() => {
        const done = document.querySelector(".receipt-action-done");
        if (!(done instanceof HTMLElement)) return { ran: false };
        done.focus();
        return { ran: true };
      });
      if (!contained.ran) {
        report("A-03: the receipt's Done button was not found — the drive did not leave the receipt open");
        return;
      }
      await page.keyboard.press("Tab");
      const afterTab = await page.evaluate(() => {
        const receipt = document.querySelector(".receipt");
        return {
          insideReceipt:
            !!receipt && receipt.contains(document.activeElement),
          active: `${document.activeElement?.tagName}.${String(
            document.activeElement?.className ?? "",
          ).slice(0, 60)}`,
        };
      });
      if (!afterTab.insideReceipt) {
        report(
          `A-03: Tab escaped the open receipt to ${afterTab.active} — focus is not contained`,
        );
      }
      await page.keyboard.press("Escape");
      await page.waitForTimeout(50);
      const afterEscape = await page.evaluate(() => ({
        receiptOpen: !!document.querySelector(".receipt"),
        exportOwnsFocus:
          document.activeElement ===
          document.querySelector("button.right-rail-export"),
        active: `${document.activeElement?.tagName}.${String(
          document.activeElement?.className ?? "",
        ).slice(0, 60)}`,
      }));
      if (afterEscape.receiptOpen) {
        report("A-03: Escape did not close the receipt");
      }
      if (!afterEscape.exportOwnsFocus) {
        report(
          `A-03: after Escape, focus is on ${afterEscape.active} instead of the persistent Export button`,
        );
      }
    },
  },
  {
    name: "long-copy",
    scenarioId: "S-F1",
    purpose:
      "S-F1 (long copy): pathological filename length must not overflow or hide controls.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "ready",
    mustContain: ["READY"],
    mustHaveControls: ["Export Master"],
    // U10(c): long copy is exactly what pushes the lower rail cards down, so
    // this is where "Delivery Format still reachable" is worth asking.
    mustReach: [DELIVERY_FORMAT, EXPORT_MASTER],
  },
  {
    name: "export-success",
    scenarioId: "S-F3",
    purpose: "S-F3 (write): save dialog returns a path; the export completes.",
    viewports: [LAPTOP],
    settle: "ready",
    drive: exportClean,
    mustContainAfterDrive: ["preview-master.wav"],
  },
  {
    name: "export-cancel",
    scenarioId: "S-F3",
    purpose:
      "S-F3 (no write): save dialog cancelled; the UI must NOT claim success.",
    viewports: [LAPTOP],
    settle: "ready",
    drive: (page) => exportClean(page, false),
    // U10: a cancelled export must leave no trace of success — not the output
    // path, and not any of the language a completed export uses. Claiming a
    // file was written when the user cancelled is the single worst thing this
    // surface could do.
    mustNotContainAfterDrive: [
      "preview-master.wav",
      "Reveal in file manager",
      "Ready to ship",
    ],
  },
  {
    name: "album-1",
    scenarioId: "S-F2",
    purpose:
      "S-F2 (one track): album mode with a single track — the degenerate case.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "album",
    mustContain: ["ALBUM", "1 TRACK"],
    mustReach: [DELIVERY_FORMAT, EXPORT_ALBUM],
  },
  {
    name: "album-4",
    scenarioId: "S-F2",
    purpose:
      "S-F2 (four tracks): follow/override states, ordering, and common settings.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "album",
    mustContain: ["ALBUM", "4 TRACKS", "ALBUM FLOW", "01 - Preview Track 1.wav"],
    mustReach: [DELIVERY_FORMAT, EXPORT_ALBUM],
    // U11: the album sequence arc and its settle animation live here.
    reducedMotionVariant: true,
    assert: albumFlowControlsCheck,
  },
  {
    name: "album-12",
    scenarioId: "S-F2",
    purpose:
      "S-F2 (twelve tracks): scrolling, reorder boundaries, selection retention.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "album",
    mustContain: ["ALBUM", "12 TRACKS", "12 - Preview Track 12.wav"],
    checkAlbumRows: 12,
    // U10(c): twelve rows is the case that pushes the album's terminal action
    // furthest down the rail.
    mustReach: [DELIVERY_FORMAT, EXPORT_ALBUM],
  },
  {
    name: "album-long",
    scenarioId: "S-F2",
    purpose:
      "S-F2 (long names): full-name discovery must not depend on clipped labels.",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "album",
    mustContain: ["ALBUM", "12 TRACKS"],
    checkAlbumRows: 12,
    mustReach: [DELIVERY_FORMAT, EXPORT_ALBUM],
  },
  {
    // Audit T-02. This scenario used to settle mid-analysis and screenshot —
    // it never clicked Export Album, and the old mock could not have produced
    // an advisory anyway. It now drives the real export and proves the four
    // SUPPORTED post-export delivery advisories. The compatibility query
    // stays ?scenario=album-warning; the evidence label says what the
    // scenario actually proves.
    name: "album-warning",
    label: "album-advisory",
    scenarioId: "S-F2",
    purpose:
      "S-F2 (album advisories): a real Export Album run surfaces the supported " +
      "post-export delivery advisories (upsample, upmix, fold, override).",
    viewports: [LAPTOP, MIN_DESKTOP],
    settle: "album-ready",
    drive: driveAlbumExport,
    mustContainAfterDrive: [
      "Last export:",
      "Upsampled source 44.1 kHz",
      "Upmixed source mono",
      "Folded source 4 ch to stereo",
      "Override: track 3 rendered with its own settings",
      "Track results (4)",
      "Target -14.0 LUFS",
      "-1.05 dBTP",
    ],
  },
  {
    // S-E1 (plan scenario family). Proving unit U10; closing owner U15, whose
    // listening pass judges what this cannot: how the switch SOUNDS.
    // Reuses the `clean` preview state but is a distinct named case, so it
    // carries its own label for screenshots and evidence records.
    name: "clean",
    label: "S-E1-rapid-ab",
    scenarioId: "S-E1",
    purpose:
      "S-E1: analyze, then switch Original->Mastered, Mastered->Original, and " +
      "rapidly in both directions with Volume Match off and on. Playhead is " +
      "preserved; no directional stall, stale readiness error, or inconsistent state.",
    viewports: [LAPTOP],
    settle: "ready",
    drive: rapidAbSwitching,
    // A stale readiness error must not surface after the switches resolved.
    mustNotContainAfterDrive: ["Mastered preview is still preparing"],
    assert: async (page, report) => {
      const run = await abRun(page);
      if (!run) {
        report("S-E1: the A/B run recorded nothing — the driver did not execute");
        return;
      }
      if (!run.volumeMatchToggled) {
        report(
          "S-E1: Volume Match was never toggled, so only half the matrix ran — " +
            "the control was not found",
        );
      }
      // Without this the whole scenario is vacuous: a transport pinned at 0
      // can never dip to 0, so every playhead assertion below would pass on a
      // completely dead app.
      if (typeof run.startPlayhead !== "number" || run.startPlayhead <= 0.05) {
        report(
          `S-E1: playback never started (playhead ${run.startPlayhead}) — the ` +
            "switching run proves nothing about playhead preservation",
        );
      }
      if (run.samples.length < 6) {
        report(
          `S-E1: only ${run.samples.length} of 6 switches completed — a direction stalled`,
        );
      }
      if (run.samples.some((value) => value === null)) {
        report(
          "S-E1: the playhead was unreadable during switching — the waveform " +
            "slider lost its aria-valuenow",
        );
      }
      // The playhead must survive the switch. A reset to zero is the specific
      // failure the scenario names ("no near-zero dip"): switching source is
      // not supposed to rewind the track.
      const dipped = run.samples.filter(
        (value) => typeof value === "number" && value < 0.05,
      );
      if (run.startPlayhead !== null && run.startPlayhead > 0.05 && dipped.length > 0) {
        report(
          `S-E1: playhead dipped to ~0 during switching (started at ${run.startPlayhead}, ` +
            `saw ${JSON.stringify(dipped)}) — the switch rewound the track`,
        );
      }
      // Each switch must land on the side it was asked for. A null or "false"
      // here is a stalled direction: the click was accepted, the state was not.
      run.pressedStates.forEach((state, index) => {
        if (state !== "true") {
          report(
            `S-E1: switch ${index + 1} (to ${index % 2 === 0 ? "Mastered" : "Original"}) ` +
              `did not take — aria-pressed was ${state}`,
          );
        }
      });
    },
  },
];

// ---------------------------------------------------------------------------
// Console policy
// ---------------------------------------------------------------------------
//
// Any console error or warning fails the lane. That is the point: the preview
// mock warns on an unhandled command or listen channel, so a drifted contract
// becomes a red lane instead of noise nobody reads.
//
// The allowlist below is for behavior that is DELIBERATELY unsupported in a
// browser and named as such. Each entry needs a reason.
const CONSOLE_ALLOWLIST = [
  {
    // Favicon is served from /src in dev-shaped HTML; a 404 here says nothing
    // about the app.
    pattern: /favicon/i,
    reason: "favicon 404 in the built preview is unrelated to app behavior",
  },
  {
    // Named native-only commands. The mock logs these at info level with a
    // distinct prefix precisely so "we know" is distinguishable from "nobody
    // looked". They are info, not warn, so they would not fail anyway — listed
    // so the allowlist documents the whole contract in one place.
    pattern: /\[preview-mock\] native-only command, not simulated:/,
    reason: "installing an update cannot be proved in a browser (U16 owns it)",
  },
  {
    pattern: /\[preview-mock\] (open|save)\(\) returned/,
    reason: "native dialog outcomes are scenario-driven, logged at info level",
  },
];

function isAllowedConsole(text) {
  return CONSOLE_ALLOWLIST.some((entry) => entry.pattern.test(text));
}

// ---------------------------------------------------------------------------
// Drivers
// ---------------------------------------------------------------------------

/**
 * Drive the real two-step export: "Export With Review" opens the review gate
 * ("Adjust Settings" / "Export Anyway"), and only the second click reaches the
 * save dialog. Clicking once and asserting on the result would test the gate,
 * not the export.
 */
async function exportWithReview(page) {
  const open = page
    .locator("button", { hasText: /^Export With Review$/ })
    .first();
  if ((await open.count()) === 0) {
    throw new Error("Export With Review button not found");
  }
  await open.click();

  const confirm = page.locator("button", { hasText: /^Export Anyway$/ }).first();
  await waitForControl(page, /^Export Anyway$/, "the export review gate");
  await confirm.click();

  // Render + save dialog + receipt all resolve immediately in the preview, but
  // React commits are async. Wait for the DOM to actually change.
  const before = await documentText(page);
  await waitForText(
    page,
    (text) => text !== before,
    "the export to resolve",
    documentText,
  ).catch(() => {
    // A cancelled export legitimately changes little or nothing. That is the
    // expected outcome for export-cancel, so absence of change is not an error
    // here -- the scenario's assertions decide whether it was correct.
  });
}

/**
 * Audit A-02 — WCAG 2.0/2.1 A+AA axe scan of the live app state.
 *
 * Violations fail the lane. Incomplete results are persisted as review
 * evidence, not passes, and never silently discarded. A scan that runs zero
 * rules proves nothing and is itself a failure. No rule is suppressed here
 * to green the lane — a real violation gets a focused fix commit instead.
 */
async function runAxeScan(page, report, contextLabel) {
  await page.evaluate(axeSource);
  const results = await page.evaluate(async () =>
    window.axe.run(document, {
      runOnly: {
        type: "tag",
        values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"],
      },
    }),
  );
  const compact = (list) =>
    list.map((rule) => ({
      id: rule.id,
      impact: rule.impact ?? null,
      nodes: rule.nodes.length,
      targets: rule.nodes.slice(0, 5).map((node) => node.target.join(" ")),
      failureSummary:
        rule.nodes[0]?.failureSummary ?? rule.description ?? rule.id,
    }));
  const payload = {
    totalRules:
      results.passes.length +
      results.incomplete.length +
      results.violations.length,
    passes: results.passes.length,
    violations: compact(results.violations),
    incomplete: compact(results.incomplete),
  };
  if (payload.totalRules === 0) {
    report(`axe scan at ${contextLabel} ran zero rules — the scan proves nothing`);
  }
  for (const violation of payload.violations) {
    report(
      `axe violation "${violation.id}" (${violation.impact}, ${violation.nodes} node(s)) ` +
        `at ${contextLabel}: ${violation.failureSummary} [${violation.targets.join(", ")}]`,
    );
  }
  return payload;
}

/**
 * Audit T-02 — drive the real Export Album action and bring the post-export
 * receipt (with its delivery advisories) into view for the screenshot.
 */
async function driveAlbumExport(page) {
  const exportAlbum = page
    .locator("button", { hasText: /^Export Album$/ })
    .first();
  if ((await exportAlbum.count()) === 0) {
    throw new Error("Export Album button not found");
  }
  await exportAlbum.click();
  await waitForText(
    page,
    (text) => text.includes("Last export:"),
    "the album export receipt",
    documentText,
  );
  const completion = page.getByRole("region", { name: "Album export receipt", exact: true });
  if (!(await completion.isVisible()) || (await page.locator(".album-receipt-tracks").getAttribute("open")) === null) {
    throw new Error("Successful Album export did not expose its receipt and track measurements");
  }
  if (await page.locator(".album-track-result").count() !== 4) {
    throw new Error("Album receipt omitted delivered track results");
  }
  if (!(await completion.textContent()).includes("Continuous file true peak -1.05 dBTP")) {
    throw new Error("Album receipt omitted the independently reported continuous-file peak");
  }
  const exposed = await completion.evaluate(el => {
    const r = el.getBoundingClientRect();
    const points = [[r.left + 12, r.top + 12], [r.right - 12, r.top + 12],
      [r.left + 12, r.bottom - 12], [r.right - 12, r.bottom - 12]];
    return r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight
      && points.every(([x, y]) => el.contains(document.elementFromPoint(x, y)));
  });
  if (!exposed) throw new Error("Album receipt is clipped or covered by the rail/viewport");
}

/**
 * Audit T-01 — drive the clean seed into LOADED Standard through the same
 * affordance a user clicks. Dirty advanced edits open the reset confirm; the
 * clean seed usually skips it, but the drive tolerates both.
 */
async function driveToLoadedStandard(page) {
  const back = page.locator("button.top-advanced").first();
  if ((await back.count()) === 0) {
    throw new Error("top view affordance (button.top-advanced) not found");
  }
  await back.click();
  const reset = page.locator("button", { hasText: /^Reset & continue$/ }).first();
  await reset
    .waitFor({ state: "visible", timeout: 1_000 })
    .then(() => reset.click())
    .catch(() => {
      /* no confirm modal — settings were clean */
    });
  await page.waitForSelector(".standard-view", { timeout: SETTLE_TIMEOUT_MS });
}

async function exportClean(page, expectReceipt = true, filename = "preview-master.wav") {
  await waitForControl(page, /^Export Master$/, "the clean export action");
  await page.locator("button", { hasText: /^Export Master$/ }).first().click();
  if (await page.locator("button", { hasText: /^Export Anyway$/ }).count()) {
    throw new Error("Clean export unexpectedly required review");
  }
  if (expectReceipt) {
    await waitForText(page, text => text.includes(filename), "the completed export receipt", documentText);
  }
}

/**
 * Create Master is disabled while a song is analyzed and while it reads
 * "Creating…", so its dimmed label is one everybody sees (2026-12-23: 1.1:1).
 */
async function createMasterReadableCheck(page, report) {
  const setDisabled = (off) => page.evaluate((value) => {
    document.querySelector("button.std-create-master").disabled = value;
  }, off);
  await setDisabled(true);
  await reportUnreadable(page, report, "button.std-create-master", "Disabled Create Master");
  await setDisabled(false);
}

/** The flow name must fit its menu and the amount needs a slider you can drag. */
async function albumFlowControlsCheck(page, report) {
  const flow = await page.evaluate(() => {
    const select = document.querySelector("#album-arc-select");
    const range = document.querySelector("#album-intensity-range");
    if (!select || !range) return null;
    const style = getComputedStyle(select);
    const g = document.createElement("canvas").getContext("2d");
    g.font = style.font;
    const longest = Math.max(...[...select.options].map((o) => g.measureText(o.text).width));
    // 20px: the platform's own arrow.
    const needed = longest + parseFloat(style.paddingLeft) + parseFloat(style.paddingRight) + 20;
    return { select: select.getBoundingClientRect().width, needed, range: range.getBoundingClientRect().width };
  });
  if (!flow) return report("Album flow menu or Flow amount slider is missing");
  if (flow.select < flow.needed) report(`Album flow menu cuts its longest name (${flow.select.toFixed(0)} < ${flow.needed.toFixed(0)})`);
  if (flow.range < 120) report(`Flow amount slider is too short to drag (${flow.range.toFixed(0)} < 120)`);
}

async function advancedRailReadableCheck(page, report) {
  const gaps = await page.evaluate(() => {
    const fields = [...document.querySelectorAll(".rail-card-advanced .advanced-grid .adv-field")];
    return fields.flatMap((field, i) => {
      const next = fields[i + 1];
      const value = field.querySelector(".adv-value")?.getBoundingClientRect();
      const label = next?.querySelector(".adv-label-text")?.getBoundingClientRect();
      if (!value || !label || Math.abs(value.top - label.top) > 8 || label.left < value.left) return [];
      return [{ text: next.querySelector(".adv-label-text").textContent, gap: label.left - value.right }];
    });
  });
  if (gaps.length === 0) report("Advanced controls: no side-by-side labels found to measure");
  for (const { text, gap } of gaps) {
    if (gap < 8) report(`Advanced controls: "${text}" runs into the value beside it (${gap.toFixed(1)}px apart, needs 8)`);
  }
  // Centred: at the edge the rail's fade or its sticky button covers a row.
  await page.locator(".gr-meters").first().evaluate((el) => el.scrollIntoView({ block: "center" }));
  await reportUnreadable(page, report, ".gr-meter-label, .gr-meter-value", "Idle compressor row");
}

async function standardControlsGeometryProbe(page, report) {
  // Smart Match (plan Slice 7): its buttons and name chip join the controls
  // that must be visible and clickable before any scrolling.
  const controls = await page.locator('.std-zone-chip, .std-tile, .std-seg-option, .std-create-master, .std-smart-match button, .std-smart-match .smart-match-name').evaluateAll(nodes => nodes.map(node => {
    const r = node.getBoundingClientRect();
    const hit = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
    return { label: node.textContent?.trim(), top: r.top, bottom: r.bottom,
      visible: r.width > 0 && r.height > 0 && r.top >= 0 && r.left >= 0 && r.bottom <= innerHeight && r.right <= innerWidth,
      topmost: !!hit && (hit === node || node.contains(hit)) };
  }));
  if (controls.length < 13) report(`Standard primary controls missing: found ${controls.length}, expected at least 13`);
  for (const control of controls) {
    if (!control.visible || !control.topmost) report(`Standard control ${control.label} is clipped or covered before scrolling (top ${control.top}, bottom ${control.bottom})`);
  }
  // A visible export button alone can pass while the live Peak readout spills
  // out of Preview and is covered by Delivery Format on a short window.
  const preview = await page.locator('.std-rail-preview').evaluate(node => {
    const outer = node.getBoundingClientRect();
    const readouts = [...node.querySelectorAll('.readout, .landing-note')].map(child => {
      const r = child.getBoundingClientRect();
      return { label: child.textContent?.trim(), bottom: r.bottom };
    });
    return { bottom: outer.bottom, readouts };
  });
  for (const readout of preview.readouts) {
    if (readout.bottom > preview.bottom + 1) report(`Standard Preview ${readout.label} overflows its card (${readout.bottom} > ${preview.bottom})`);
  }
  // "Measuring preview level…" comes and goes, so whether the checks above
  // see it is down to timing (2026-12-23: 3 runs in 6). Ask with the line in
  // place every time. Its height must come out of the meter, never push
  // Create Master past the window's edge, and the scale must stay readable.
  const measuring = await page.evaluate(() => {
    const panel = document.querySelector('.std-rail .master-out');
    const create = document.querySelector('.std-create-master');
    const card = document.querySelector('.std-rail-preview');
    const scale = document.querySelector('.std-rail .lufs-scale');
    if (!panel || !create || !card || !scale) return null;
    let added = null;
    if (!panel.querySelector('.landing-note')) {
      added = document.createElement('p');
      added.className = 'landing-note';
      added.textContent = 'Measuring preview level…';
      panel.appendChild(added);
    }
    const labels = [...scale.children].reduce((sum, tick) => sum + tick.getBoundingClientRect().height, 0);
    const result = {
      createBottom: create.getBoundingClientRect().bottom, viewportHeight: innerHeight,
      noteBottom: panel.querySelector('.landing-note').getBoundingClientRect().bottom,
      cardBottom: card.getBoundingClientRect().bottom,
      labels, scaleHeight: scale.getBoundingClientRect().height,
    };
    added?.remove();
    return result;
  });
  if (!measuring) {
    report('Standard meter panel, its scale or Create Master is missing');
  } else {
    if (measuring.createBottom > measuring.viewportHeight) report(`Create Master is pushed past the window while the preview level is measured (${measuring.createBottom} > ${measuring.viewportHeight})`);
    if (measuring.noteBottom > measuring.cardBottom + 1) report(`"Measuring preview level…" overflows the Preview card (${measuring.noteBottom} > ${measuring.cardBottom})`);
    if (measuring.labels > measuring.scaleHeight) report(`The meter's scale labels overlap while the preview level is measured (${measuring.labels} > ${measuring.scaleHeight})`);
  }
  const nameGap = await page.evaluate(() => {
    const badge = document.querySelector('.std-smart-match .smart-match-beta')?.getBoundingClientRect();
    const name = document.querySelector('.std-smart-match .smart-match-name')?.getBoundingClientRect();
    return badge && name ? name.left - badge.right : null;
  });
  if (nameGap !== null && nameGap < 5) report(`The Smart Match reference name touches its Beta badge (${nameGap.toFixed(1)}px apart, needs 5)`);
  // The Smart Match card sits below Loudness, never over it, and its result
  // line is fully inside the card and the window (the card clips overflow,
  // so a line pushed past it would be silently cut).
  const smartMatch = await page.evaluate(() => {
    const card = document.querySelector('.std-smart-match');
    const loudness = document.querySelector('.std-pair-side > .std-step-loudness');
    const line = document.querySelector('.std-smart-match .smart-match-line');
    if (!card || !loudness || !line) return { found: false };
    const c = card.getBoundingClientRect();
    const l = loudness.getBoundingClientRect();
    const t = line.getBoundingClientRect();
    return {
      found: true,
      cardTop: c.top, cardBottom: c.bottom, loudnessBottom: l.bottom,
      lineTop: t.top, lineBottom: t.bottom, lineHeight: t.height,
      viewportHeight: innerHeight,
    };
  });
  if (!smartMatch.found) {
    report('Standard Smart Match row, its line or the Loudness card is missing');
  } else {
    if (smartMatch.cardTop < smartMatch.loudnessBottom - 1) report(`Smart Match card overlaps Loudness (${smartMatch.cardTop} < ${smartMatch.loudnessBottom})`);
    if (smartMatch.lineHeight <= 0) report('Smart Match line renders to nothing');
    if (smartMatch.lineBottom > smartMatch.cardBottom + 1) report(`Smart Match line is cut by its card (${smartMatch.lineBottom} > ${smartMatch.cardBottom})`);
    if (smartMatch.lineBottom > smartMatch.viewportHeight) report(`Smart Match line is below the window (${smartMatch.lineBottom} > ${smartMatch.viewportHeight})`);
  }
  return { controls, preview, smartMatch };
}

/**
 * Smart Match in Standard after a pick: the switch turns it off and back on,
 * and Remove returns the row to Choose reference. Runs after the screenshot.
 */
async function smartMatchStandardInteractions(page, report) {
  const line = () => page.locator('.std-smart-match .smart-match-line').first().textContent();
  const toggle = page.locator(`.std-smart-match ${SMART_MATCH_SWITCH.selector}`).first();
  await toggle.click();
  await page.waitForTimeout(150);
  if ((await toggle.getAttribute('aria-checked')) !== 'false') report('Smart Match switch did not turn off');
  const off = await line();
  if (off !== SMART_MATCH_OFF) report(`after switching off the line reads "${off}", expected "${SMART_MATCH_OFF}"`);
  await toggle.click();
  await page.waitForTimeout(150);
  const on = await line();
  if (on !== SMART_MATCH_APPLIED_STANDARD) report(`after switching back on the line reads "${on}", expected the applied sentence`);
  await page.locator('.std-smart-match button[aria-label="Remove reference"]').first().click();
  await page.waitForTimeout(150);
  if ((await page.locator('.std-smart-match button.smart-match-choose').count()) !== 1) report('Remove reference did not bring back Choose reference');
  const prompt = await line();
  if (prompt !== `${SMART_MATCH_NONE_LINE}${SMART_MATCH_STANDARD_NOTE}`) report(`after Remove the line reads "${prompt}", expected the invitation and Standard's note`);
  const note = await page.locator('.std-smart-match .smart-match-note').first().textContent().catch(() => null);
  if (note !== SMART_MATCH_STANDARD_NOTE) report(`Standard's Smart Match note reads "${note}"`);
}

/** Put one recent reference in the app window's storage and load again. */
async function seedRecentReferences(page, settle) {
  await page.evaluate(
    ([key, value]) => localStorage.setItem(key, value),
    [RECENT_REFERENCES_KEY, RECENT_REFERENCES_SEED],
  );
  await page.reload({ waitUntil: "networkidle" });
  await waitForMarker(page, SETTLE_MARKERS[settle], settle);
}

/** The open reference menu: its choices, and whether it is whole on screen. */
async function referenceMenuState(page) {
  return page.evaluate(() => {
    const menu = document.querySelector(".smart-match-menu");
    if (!menu) return { found: false };
    const r = menu.getBoundingClientRect();
    return {
      found: true,
      role: menu.getAttribute("role"),
      items: [...menu.querySelectorAll('[role="menuitem"]')].map((el) => el.textContent),
      itemHeights: [...menu.querySelectorAll('[role="menuitem"]')].map((el) => el.getBoundingClientRect().height),
      focused: document.activeElement?.textContent ?? null,
      inside: r.top >= 0 && r.left >= 0 && r.bottom <= innerHeight && r.right <= innerWidth,
      scrolls: menu.scrollHeight > menu.clientHeight + 1,
      rect: [r.left, r.top, r.right, r.bottom].map(Math.round),
      playing: !!document.querySelector('button[aria-label="Pause"]'),
    };
  });
}

/**
 * Reusing a reference in Standard: the menu under "Choose reference…" is
 * whole inside the window (the row sits at the window's bottom edge at
 * 1360x740), offers the file dialog first and then the recent reference,
 * and is worked from the keyboard without the transport hearing of it:
 * arrows move, Escape closes to the button, Enter on a recent reference
 * applies it with no file.
 */
async function referenceMenuCheck(page, report) {
  const open = await referenceMenuState(page);
  if (!open.found) {
    report("the reference menu is not open");
    return;
  }
  if (open.role !== "menu") report(`the reference menu has role "${open.role}"`);
  if (JSON.stringify(open.items) !== JSON.stringify(SMART_MATCH_MENU_ITEMS)) report(`the reference menu offers ${JSON.stringify(open.items)}`);
  if (!open.inside) report(`the reference menu is not whole inside the window (${open.rect.join(", ")})`);
  if (open.scrolls) report("the reference menu scrolls with two choices");
  if (open.itemHeights.some((h) => h < 24)) report(`a menu choice is under 24 px tall (${open.itemHeights.join(", ")})`);
  if (open.focused !== SMART_MATCH_MENU_ITEMS[0]) report(`opening the menu put focus on "${open.focused}"`);
  // Escape closes it and puts focus back on the button.
  await page.keyboard.press("Escape");
  await page.waitForTimeout(100);
  if ((await page.locator(".smart-match-menu").count()) !== 0) report("Escape did not close the reference menu");
  const back = await page.evaluate(() => document.activeElement?.className ?? "");
  if (!back.includes("smart-match-choose")) report(`after Escape focus is on "${back}", expected the Choose reference button`);
  // Down opens it from the button; Down again moves to the recent reference.
  await page.keyboard.press("ArrowDown");
  await page.waitForSelector(".smart-match-menu");
  await page.keyboard.press("ArrowDown");
  const moved = await referenceMenuState(page);
  if (moved.focused !== RECENT_REFERENCE_NAME) report(`ArrowDown put focus on "${moved.focused}"`);
  // Space is the transport's Play everywhere else: here it must only choose.
  await page.keyboard.press("Space");
  await page.waitForTimeout(400);
  const after = await page.evaluate(() => ({
    menu: !!document.querySelector(".smart-match-menu"),
    name: document.querySelector(".std-smart-match .smart-match-name")?.getAttribute("title") ?? null,
    loudness: document.querySelector(".std-smart-match .smart-match-reference-loudness-value")?.textContent ?? null,
    playing: !!document.querySelector('button[aria-label="Pause"]'),
  }));
  if (after.menu) report("choosing a recent reference left the menu open");
  if (after.name !== RECENT_REFERENCE_NAME) report(`the recent reference was not applied (the row names "${after.name}")`);
  if (after.loudness !== SMART_MATCH_REFERENCE_LOUDNESS) report(`the recent reference's loudness reads "${after.loudness}"`);
  if (moved.playing || after.playing) report("a key meant for the reference menu started playback");
}

/**
 * "Use for every song" from the Advanced popover's menu, in Track Master
 * with four songs. The popover stays open under its menu; with no other
 * reference to replace the copy just happens; on a second song, where three
 * others now have one, it asks first, and Escape cancels the question only.
 */
async function useForEverySongCheck(page, report) {
  const openMenu = async (button) => {
    await page.locator(`.smart-match-popover button.${button}`).click();
    await page.waitForSelector(".smart-match-menu");
  };
  const choose = (label) =>
    page.locator('.smart-match-menu [role="menuitem"]', { hasText: label }).first().click();
  const popoverOpen = async () => (await page.locator(".smart-match-popover").count()) === 1;

  await openSmartMatchPopover(page);
  await openMenu("smart-match-choose");
  const first = await referenceMenuState(page);
  if (!first.inside) report(`the reference menu is not whole inside the window (${first.rect.join(", ")})`);
  if (!(await popoverOpen())) report("opening the reference menu closed the popover");
  await choose(RECENT_REFERENCE_NAME);
  await page.waitForTimeout(300);
  if (!(await popoverOpen())) report("choosing a recent reference closed the popover");

  await openMenu("smart-match-change");
  const second = await referenceMenuState(page);
  if (!second.items?.includes(SMART_MATCH_EVERY_SONG)) report(`with a reference and other songs the menu offers ${JSON.stringify(second.items)}`);
  await choose(SMART_MATCH_EVERY_SONG);
  await page.waitForTimeout(300);
  // The popover is itself a (non-modal) dialog: the question is the modal one.
  const question = page.locator('.modal-scrim[role="dialog"]');
  if ((await question.count()) !== 0) report("it asked before copying though no other song had a reference");

  // The second song now has the copy; from there it would replace three.
  await page.keyboard.press("Escape");
  await page.locator("button.track-pick").nth(1).click();
  await page.waitForTimeout(400);
  await openSmartMatchPopover(page);
  const copied = await page.locator(".smart-match-popover .smart-match-name").first().getAttribute("title");
  if (copied !== RECENT_REFERENCE_NAME) report(`the second song's reference is "${copied}", expected the copy`);
  await openMenu("smart-match-change");
  await choose(SMART_MATCH_EVERY_SONG);
  await question.waitFor({ state: "visible", timeout: 2_000 }).catch(() => {});
  const asked = await question.locator(".modal-body").textContent({ timeout: 1_000 }).catch(() => null);
  const expected = `3 other songs already have a reference. Replace them with "${RECENT_REFERENCE_NAME}"?`;
  if (asked !== expected) report(`the question reads "${asked}", expected "${expected}"`);
  await page.keyboard.press("Escape");
  await page.waitForTimeout(200);
  if ((await question.count()) !== 0) report("Escape did not cancel the question");
  if (!(await popoverOpen())) report("cancelling the question closed the popover under it");
  const focus = await page.evaluate(() => document.activeElement?.className ?? "");
  if (!focus.includes("smart-match-change")) report(`after cancelling, focus is on "${focus}", expected the Change… button`);
}

/**
 * Standard, the reference's loudness (2026-12-11): its line is whole, inside
 * the Smart Match card and the window; the Loudness step nearest to it
 * carries the mark, whole and inside that step, and no step changes height
 * for it; Standard has no "Use reference loudness" button; a reference with
 * no loudness offers "Measure again" instead, inside the window.
 */
function standardReferenceLoudnessCheck({ closest }) {
  return async (page, report) => {
    const state = await page.evaluate(() => {
      const box = (el) => {
        if (!el) return null;
        const r = el.getBoundingClientRect();
        return { top: r.top, bottom: r.bottom, left: r.left, right: r.right, height: r.height, width: r.width };
      };
      const card = document.querySelector(".std-smart-match");
      const line = document.querySelector(".std-smart-match .smart-match-reference-loudness");
      const value = document.querySelector(".std-smart-match .smart-match-reference-loudness-value");
      const again = document.querySelector(".std-smart-match .smart-match-measure-again");
      const marks = [...document.querySelectorAll(".std-seg-closest")];
      const mark = marks[0] ?? null;
      const option = mark?.closest(".std-seg-option") ?? null;
      return {
        card: box(card),
        line: box(line),
        text: value?.textContent ?? null,
        valueCut: value ? value.scrollWidth > value.clientWidth + 1 : null,
        again: box(again),
        againText: again?.textContent ?? null,
        use: document.querySelectorAll(".std-smart-match .smart-match-use-loudness").length,
        marks: marks.length,
        markText: mark?.textContent ?? null,
        markCut: mark ? mark.scrollWidth > mark.clientWidth + 1 : null,
        mark: box(mark),
        option: box(option),
        optionLabel: option?.querySelector(".std-seg-label")?.textContent ?? null,
        optionHeights: [...document.querySelectorAll(".std-seg-option")].map((el) => el.getBoundingClientRect().height),
        viewportHeight: innerHeight,
      };
    });
    if (!state.line || !state.card) {
      report("Standard shows no reference loudness line");
      return;
    }
    if (state.valueCut) report(`the reference loudness line is cut off ("${state.text}")`);
    if (state.line.bottom > state.card.bottom + 1) report(`the reference loudness line is cut by its card (${state.line.bottom} > ${state.card.bottom})`);
    if (state.line.bottom > state.viewportHeight) report(`the reference loudness line is below the window (${state.line.bottom} > ${state.viewportHeight})`);
    if (state.use !== 0) report('Standard shows "Use reference loudness"; it belongs to Advanced');
    if (closest === null) {
      if (state.text !== SMART_MATCH_REFERENCE_UNMEASURED) report(`the reference loudness line reads "${state.text}", expected "${SMART_MATCH_REFERENCE_UNMEASURED}"`);
      if (state.againText !== SMART_MATCH_MEASURE_AGAIN) report(`"Measure again" is missing (found "${state.againText}")`);
      else if (state.again.bottom > state.viewportHeight || state.again.height < 12) report(`"Measure again" is not whole inside the window (${state.again.top} to ${state.again.bottom})`);
      if (state.marks !== 0) report("a Loudness step is marked though the reference has no loudness");
      return;
    }
    if (state.text !== SMART_MATCH_REFERENCE_LOUDNESS) report(`the reference loudness line reads "${state.text}", expected "${SMART_MATCH_REFERENCE_LOUDNESS}"`);
    if (state.again) report('"Measure again" shows for a reference that has a loudness');
    if (state.marks !== 1) report(`${state.marks} Loudness steps are marked, expected 1`);
    if (state.markText !== SMART_MATCH_CLOSEST) report(`the mark reads "${state.markText}"`);
    if (state.optionLabel !== closest) report(`the mark is on "${state.optionLabel}", expected "${closest}"`);
    if (state.markCut) report("the mark is cut off");
    if (state.mark && state.option) {
      const inside =
        state.mark.left >= state.option.left - 0.5 && state.mark.right <= state.option.right + 0.5 &&
        state.mark.top >= state.option.top - 0.5 && state.mark.bottom <= state.option.bottom + 0.5;
      if (!inside) report("the mark is not inside its Loudness step");
    }
    const heights = state.optionHeights.map((h) => Math.round(h * 10) / 10);
    if (new Set(heights).size !== 1) report(`the Loudness steps differ in height with the mark on one (${heights.join(", ")})`);
  };
}

/**
 * Advanced, "Use reference loudness" (2026-12-11): the button sits in the
 * popover beside the reference's loudness; pressing it sets the song's
 * loudness target to that figure, and it then has nothing left to do.
 * Changes the target, so it runs last.
 */
async function useReferenceLoudnessCheck(page, report) {
  const button = page.locator(".smart-match-popover button.smart-match-use-loudness");
  if ((await button.count()) !== 1) {
    report('the popover has no "Use reference loudness" button');
    return;
  }
  if (await button.isDisabled()) report('"Use reference loudness" is disabled before the target is the reference\'s');
  const target = () => page.locator(".deck-tone-target").first().innerText();
  const before = await target();
  if (before.includes("-8.3")) report("the loudness target already reads the reference's loudness");
  await button.click();
  await page.waitForTimeout(200);
  const after = await target();
  if (!after.includes("-8.3")) report(`after "Use reference loudness" the Loudness Target block reads "${after.replace(/\s+/g, " ").slice(0, 80)}"`);
  if (!(await button.isDisabled())) report('"Use reference loudness" stays enabled with the target at the reference\'s loudness');
  if (!(await page.locator(".smart-match-popover").count())) report("the popover closed when the button was pressed");
}

/**
 * Smart Match in Advanced: six bands with a gap and a closed value each, and
 * the expected number of bands marked as limited by a cap.
 */
function smartMatchStripCheck(expectedCapped) {
  return async (page, report) => {
    const strip = await page.evaluate(() => {
      const table = document.querySelector('table.smart-match-strip');
      if (!table) return { found: false };
      const rows = [...table.querySelectorAll('tbody tr')];
      return {
        found: true,
        heads: [...table.querySelectorAll('thead th')].length,
        cells: rows.map((row) => [...row.querySelectorAll('td')].map((td) => td.textContent)),
        capped: table.querySelectorAll('td.is-capped').length,
      };
    });
    if (!strip.found) {
      report('Smart Match strip not found in Advanced');
      return;
    }
    if (strip.heads !== 7) report(`Smart Match strip has ${strip.heads} header cells, expected 7`);
    if (strip.cells.length !== 2 || strip.cells.some((row) => row.length !== 6)) report(`Smart Match strip shape is ${JSON.stringify(strip.cells)}`);
    if (strip.cells.flat().some((cell) => cell === '—')) report('Smart Match strip shows a dash where numbers should be');
    if (strip.capped !== expectedCapped) report(`Smart Match strip marks ${strip.capped} capped bands, expected ${expectedCapped}`);
  };
}

// ---------------------------------------------------------------------------
// Advanced layout plan (2026-11-30): the Smart Match pill, popover and graph
// bars, the gain staging row in Loudness Target, and the layout gates.
// ---------------------------------------------------------------------------

async function openSmartMatchPopover(page) {
  await page.locator(SMART_MATCH_PILL.selector).click();
  await page.waitForSelector(".smart-match-popover");
}

/**
 * Test-only hold on a preview command (planning ruling 7, Checkpoint L-A).
 * The preview mock answers instantly, so the measuring states would flash
 * past. The harness rewrites the browser-only preview-mock chunk as it loads
 * so that `mockInvoke` waits while a command is held. Nothing in the app or in
 * any build changes: the rewrite exists only in this browser session.
 */
async function installPreviewHold(page) {
  await page.route("**/assets/preview-mock-*.js", async (route) => {
    const response = await route.fetch();
    const source = await response.text();
    const match = source.match(/([A-Za-z_$][\w$]*) as mockInvoke\b/);
    if (!match) {
      throw new Error("preview hold: the preview-mock chunk no longer exports `<name> as mockInvoke`");
    }
    const body =
      source.replace(match[0], "__previewHeldInvoke as mockInvoke") +
      `\nasync function __previewHeldInvoke(cmd, args) {\n` +
      `  const hold = globalThis.__previewHold;\n` +
      `  if (hold && hold.commands.includes(cmd)) await new Promise((resolve) => hold.waiters.push(resolve));\n` +
      `  return ${match[1]}(cmd, args);\n}\n`;
    await route.fulfill({ status: 200, contentType: "text/javascript; charset=utf-8", body });
  });
}

const holdPreview = (page, commands) =>
  page.evaluate((list) => {
    globalThis.__previewHold = { commands: list, waiters: [] };
  }, commands);

const releasePreview = (page) =>
  page.evaluate(() => {
    const hold = globalThis.__previewHold;
    if (!hold) return;
    hold.commands = [];
    hold.waiters.splice(0).forEach((resolve) => resolve());
  });

const pillStatus = (page) =>
  page.evaluate(() => {
    const pill = document.querySelector("#jump-smart-match");
    const status = pill && document.getElementById(pill.getAttribute("aria-describedby") ?? "");
    return (status?.textContent ?? "").trim();
  });

/** R7: the result line is the pill's one live status, as it was the card's. */
async function smartMatchStatusCheck(page, report, expected) {
  const status = await page.evaluate(() => {
    const pill = document.querySelector("#jump-smart-match");
    const id = pill?.getAttribute("aria-describedby");
    const el = id ? document.getElementById(id) : null;
    return {
      count: document.querySelectorAll('[role="status"]').length,
      smartMatchStatuses: [...document.querySelectorAll('[role="status"]')].filter((node) =>
        /Smart Match|Matching|Match to|reference|Pick a song|Listening to your/.test(node.textContent ?? ""),
      ).length,
      role: el?.getAttribute("role"),
      live: el?.getAttribute("aria-live"),
      text: (el?.textContent ?? "").trim(),
    };
  });
  if (status.role !== "status" || status.live !== "polite") {
    report(`R7: the pill's described-by line is not a polite live status (${status.role}/${status.live})`);
  }
  if (status.smartMatchStatuses !== 1) report(`R7: ${status.smartMatchStatuses} Smart Match live statuses, expected 1`);
  if (expected && status.text !== expected) report(`Smart Match line reads "${status.text}", expected "${expected}"`);
}

/** The bars on the graph carry the table's numbers (R5) and the plan's look. */
function smartMatchBarsCheck({ capped, on, solids }) {
  return async (page, report) => {
    const bars = await page.evaluate(() => {
      const layer = document.querySelector(".equalizer-block g.eq-sm-bars");
      if (!layer) return { found: false };
      const svg = layer.ownerSVGElement;
      const scale = svg.getBoundingClientRect().height / svg.viewBox.baseVal.height;
      const table = document.querySelector(".smart-match-popover table.smart-match-strip");
      const cells = table
        ? [...table.querySelectorAll("tbody tr")].map((row) =>
            // A withheld boost carries the note's mark after its 0.0.
            [...row.querySelectorAll("td")].map((td) => Number((td.textContent ?? "").replace("−", "-").replace("+", "").replace("*", ""))),
          )
        : null;
      const plot = svg.getBoundingClientRect();
      const labels = [...layer.querySelectorAll("text.eq-sm-value")].map((t) => {
        const group = t.closest("g.eq-sm-band");
        const gap = group.querySelector("rect.eq-sm-gap") ?? group.querySelector("rect.eq-sm-closed");
        const r = t.getBoundingClientRect();
        const g = gap.getBoundingClientRect();
        return {
          px: parseFloat(getComputedStyle(t).fontSize) * scale,
          left: r.left,
          right: r.right,
          bandLeft: g.left - 2.5 * scale,
          bandRight: g.right + 2.5 * scale,
          inPlot: r.top >= plot.top - 1 && r.bottom <= plot.bottom + 1,
        };
      });
      return {
        found: true,
        off: layer.classList.contains("is-off"),
        pointerEvents: layer.getAttribute("pointer-events"),
        underCurve: !!(layer.compareDocumentPosition(svg.querySelector(".eq-response-fill")) & Node.DOCUMENT_POSITION_FOLLOWING),
        gaps: [...layer.querySelectorAll("rect.eq-sm-gap")].map((r) => Number(r.getAttribute("data-db"))),
        closed: [...layer.querySelectorAll("rect.eq-sm-closed")].map((r) => Number(r.getAttribute("data-db"))),
        caps: layer.querySelectorAll(".eq-sm-cap").length,
        cells,
        labels,
      };
    });
    if (!bars.found) {
      report("the Smart Match bars are not drawn on the Equalizer graph");
      return;
    }
    if (bars.off === on) report(`the bars are ${bars.off ? "dimmed (off)" : "on"}, expected ${on ? "on" : "off"}`);
    if (bars.pointerEvents !== "none") report("the bars take pointer events");
    if (!bars.underCurve) report("the bars are not drawn under the response curve");
    if (bars.caps !== capped) report(`the graph marks ${bars.caps} capped bands, expected ${capped}`);
    if (solids !== undefined && bars.closed.length !== solids) report(`${bars.closed.length} solid bars, expected ${solids}`);
    if (bars.cells) {
      const gapCells = bars.cells[0].filter((v) => v !== 0);
      const closedCells = bars.cells[1].filter((v) => v !== 0);
      const round = (list) => list.map((v) => Math.round(v * 10) / 10);
      if (JSON.stringify(round(bars.gaps)) !== JSON.stringify(gapCells)) {
        report(`R5: graph gaps ${JSON.stringify(bars.gaps)} differ from the table ${JSON.stringify(bars.cells[0])}`);
      }
      if (JSON.stringify(round(bars.closed).filter((v) => v !== 0)) !== JSON.stringify(closedCells)) {
        report(`R5: graph corrections ${JSON.stringify(bars.closed)} differ from the table ${JSON.stringify(bars.cells[1])}`);
      }
    }
    for (const label of bars.labels) {
      if (label.px < 10.9) report(`a bar value prints at ${label.px.toFixed(1)} px, under 11`);
      if (label.left < label.bandLeft - 0.5 || label.right > label.bandRight + 0.5) report("a bar value spills out of its band");
      if (!label.inPlot) report("a bar value leaves the plot");
    }
  };
}

/** The gain staging row in the deck (L2 to L5). */
function agsDeckCheck({ on, line }) {
  return async (page, report) => {
    const state = await page.evaluate(() => {
      const row = document.querySelector(".loudness-target-block .ags-row");
      if (!row) return { found: false };
      const block = row.closest(".loudness-target-block").getBoundingClientRect();
      const lineEl = row.querySelector(".ags-line");
      const group = row.querySelector('[role="radiogroup"]');
      const name = group && document.getElementById(group.getAttribute("aria-labelledby") ?? "");
      const visible = (el) => {
        const r = el.getBoundingClientRect();
        return r.width > 2 && r.height > 2;
      };
      const slot = row.closest(".ags-slot").getBoundingClientRect();
      const kids = [...row.children].filter((el) => getComputedStyle(el).position !== "absolute" && visible(el));
      return {
        found: true,
        inRail: !!row.closest(".right-rail"),
        on: row.querySelector(".ags-switch")?.getAttribute("aria-checked"),
        status: lineEl?.getAttribute("role"),
        live: lineEl?.getAttribute("aria-live"),
        text: (lineEl?.textContent ?? "").trim(),
        lineVisible: !!lineEl && visible(lineEl),
        lineClamp: lineEl ? Number(getComputedStyle(lineEl).webkitLineClamp) : null,
        lineCut: lineEl ? lineEl.scrollHeight > lineEl.clientHeight + 1 : null,
        hint: (() => {
          const el = row.querySelector(".ags-hint");
          return el ? { text: (el.textContent ?? "").trim(), drawn: !("clampedAway" in el.dataset) } : null;
        })(),
        // The track header's toggle: a button with aria-pressed.
        previewLufs: (() => {
          const toggle = [...document.querySelectorAll("button.toolbar-toggle")].find(
            (el) => (el.textContent ?? "").trim() === "Preview LUFS",
          );
          return toggle ? toggle.getAttribute("aria-pressed") === "true" : null;
        })(),
        truncatedMark: "truncated" in row.dataset,
        tip: (row.querySelector(".ags-tip")?.textContent ?? "").trim(),
        radios: group ? [...group.querySelectorAll('[role="radio"]')].map((el) => `${el.textContent}:${el.getAttribute("aria-checked")}`) : [],
        groupName: name ? (name.textContent ?? "").trim() : null,
        groupNameVisible: name ? visible(name) : null,
        groupNameCut: name ? name.scrollWidth > name.clientWidth + 1 : null,
        groupNameGaveWay: name ? "clampedAway" in name.dataset : null,
        radioWrapped: group
          ? [...group.querySelectorAll('[role="radio"]')].some(
              (el) => el.getBoundingClientRect().height > 1.6 * parseFloat(getComputedStyle(el).lineHeight) + 8,
            )
          : null,
        insideBlock: kids.every((el) => {
          const r = el.getBoundingClientRect();
          return r.bottom <= block.bottom + 0.5 && r.top >= slot.top - 0.5;
        }),
        visibleRows: kids.length,
      };
    });
    if (!state.found) {
      report("the auto gain staging row is not in the Loudness Target block");
      return;
    }
    if (state.inRail) report("the auto gain staging row is in the rail");
    if (state.status !== "status" || state.live !== "polite") report("R7: the gain staging line is not a polite live status");
    if (line && state.text !== line) report(`gain staging line reads "${state.text}", expected "${line}"`);
    if (!state.insideBlock) report("gain staging content leaves the Loudness Target block");
    if (on) {
      if (state.on !== "true") report(`the gain staging switch is aria-checked=${state.on}, expected true`);
      if (!state.lineVisible) report("L5: the gain staging line shows no whole line while on");
      if (state.groupName !== AGS_PRIORITY_HEADING) report(`the tabs are named "${state.groupName}", expected "${AGS_PRIORITY_HEADING}"`);
      // Visible since 2026-12-11 (owner; it replaces L4), whole and on one
      // line, wherever the status line still has a whole line beside it. In
      // the deck's shortest wide sizes (the V11 band) it gives way, as the
      // compare hint does, and stays the tabs' accessible name.
      const size = page.viewportSize();
      const shortWide = !!size && size.width >= 1700 && size.height >= 820 && size.height <= 959;
      if (state.groupNameGaveWay && !shortWide) report("the tabs' heading gave way at a size with room for it");
      if (!state.groupNameGaveWay && !state.groupNameVisible) report("the tabs' heading is not visible text");
      if (state.groupNameGaveWay && state.lineClamp !== 1) report(`the tabs' heading gave way though the status line has ${state.lineClamp} lines`);
      if (state.groupNameVisible && state.groupNameCut) report("the tabs' heading is cut off");
      if (state.radioWrapped) report(`a tab's name wraps to a second line: ${JSON.stringify(state.radios)}`);
      if (state.radios.length !== 2) report(`the tabs read ${JSON.stringify(state.radios)}`);
      // The compare-by-ear hint (2026-12-08): present while `Preview LUFS` is
      // off, never at the cost of a line the status line needs, and in the
      // tooltip wherever no whole line is left for it.
      if (state.previewLufs === false) {
        if (!state.hint) report("the compare-by-ear hint is missing while the switch is on and Preview LUFS is off");
        else {
          if (state.hint.text !== AGS_COMPARE_HINT) report(`the compare-by-ear hint reads "${state.hint.text}"`);
          if (state.hint.drawn && state.lineCut) report("the compare-by-ear hint is drawn while the gain staging status line is cut short");
          if (!state.hint.drawn && !(state.truncatedMark && state.tip.endsWith(AGS_COMPARE_HINT))) report("the compare-by-ear hint is neither drawn nor in the row's tooltip");
        }
      } else if (state.previewLufs === true && state.hint) {
        report("the compare-by-ear hint shows while Preview LUFS is on");
      } else if (state.previewLufs === null) {
        report("the Preview LUFS checkbox was not found, so the compare-by-ear hint was not checked");
      }
    } else {
      if (state.on !== "false") report(`the gain staging switch is aria-checked=${state.on}, expected false`);
      if (state.lineVisible) report("L3: the off sentence is visible text");
      if (state.visibleRows !== 1) report(`L3: the off state shows ${state.visibleRows} rows, expected 1`);
    }
  };
}

/**
 * The Smart Match header control after the owner's look (planning ruling,
 * 2026-11-30): a sibling of the gain staging head row. Its label and Beta tag
 * compute to the same type; it fits its header by dropping the Beta tag, then
 * the name, then shortening the label, always keeping the amount with a
 * reference; its accessible name never changes; its tooltip sits above the
 * header, off the plot and inside the window.
 */
async function headerControlCheck(page, report, { reference }) {
  // At rest: no hover (and its 90 ms transition) left over from a tooltip check.
  await page.mouse.move(2, 2);
  await page.waitForTimeout(250);
  const state = await page.evaluate(() => {
    const keys = ["fontSize", "fontWeight", "letterSpacing", "textTransform", "color", "fontFamily"];
    const pick = (el) => (el ? Object.fromEntries(keys.map((k) => [k, getComputedStyle(el)[k]])) : null);
    const button = document.querySelector("#jump-smart-match");
    const shown = (selector) => {
      const el = button.querySelector(selector);
      return !!el && getComputedStyle(el).display !== "none" && el.getBoundingClientRect().width > 0;
    };
    return {
      label: JSON.stringify(pick(button.querySelector(".smart-match-pill-label-full"))) ===
        JSON.stringify(pick(document.querySelector(".ags-label"))),
      beta: JSON.stringify(pick(button.querySelector(".smart-match-beta"))) ===
        JSON.stringify(pick(document.querySelector(".ags-beta"))),
      fit: button.dataset.fit,
      overflows: button.scrollWidth > button.clientWidth + 1,
      fullLabel: shown(".smart-match-pill-label-full"),
      shortLabel: shown(".smart-match-pill-label-short"),
      betaShown: shown(".smart-match-beta"),
      name: shown(".smart-match-pill-name"),
      amount: shown(".smart-match-pill-amount"),
      border: getComputedStyle(button).borderTopColor,
      radius: getComputedStyle(button).borderTopLeftRadius,
      radiusToken: getComputedStyle(document.documentElement).getPropertyValue("--radius-sm").trim(),
      ariaLabel: button.getAttribute("aria-label"),
    };
  });
  const say = (message) => report(`header control (fit ${state.fit}): ${message}`);
  if (!state.label) say("its label's type differs from AUTO GAIN STAGING's");
  if (!state.beta) say("its Beta tag differs from the gain staging Beta tag");
  if (state.overflows) say("its content overflows the header");
  if (state.radius !== state.radiusToken) say(`its radius is ${state.radius}, not the deck's ${state.radiusToken}`);
  if (state.border !== "rgba(0, 0, 0, 0)") say(`it has a border at rest (${state.border})`);
  const fit = Number(state.fit);
  if (state.betaShown !== fit < 1) say("the Beta tag is not dropped first");
  if (reference && state.name !== fit < 2) say("the name is not dropped second");
  if (state.fullLabel !== fit < 3 || state.shortLabel !== fit >= 3) say("the label does not shorten last");
  if (reference && !state.amount) say("the amount is missing with a reference set");
  if (!reference && state.amount) say("an amount shows without a reference");
  if (reference ? !state.ariaLabel?.startsWith("Smart Match, ") : state.ariaLabel !== "Smart Match Beta") {
    say(`its accessible name is "${state.ariaLabel}"`);
  }
  // Ruling 6: the tooltip sits above the header, off the plot.
  await page.locator(SMART_MATCH_PILL.selector).hover();
  const tip = await page
    .waitForSelector(".smart-match-pill-tip", { timeout: 3000 })
    .then(() =>
      page.evaluate(() => {
        const t = document.querySelector(".smart-match-pill-tip").getBoundingClientRect();
        const head = document.querySelector(".equalizer-block-head").getBoundingClientRect();
        const plot = document.querySelector(".equalizer-block .eq-overlay").getBoundingClientRect();
        return {
          aboveHead: t.bottom <= head.top + 0.5,
          overPlot: t.bottom > plot.top && t.top < plot.bottom && t.right > plot.left && t.left < plot.right,
          inside: t.left >= 0 && t.top >= 0 && t.right <= document.documentElement.clientWidth && t.bottom <= document.documentElement.clientHeight,
        };
      }),
    )
    .catch(() => null);
  if (!tip) say("hovering shows no tooltip");
  else {
    if (!tip.aboveHead) say("its tooltip is not above the header");
    if (tip.overPlot) say("its tooltip covers the Equalizer plot");
    if (!tip.inside) say("its tooltip leaves the window");
  }
  await page.mouse.move(2, 2);
}

/** Hover a trigger and read the tooltip it shows (L3, L5, L12). */
async function tooltipCheck(page, report, trigger, tip, expected, what) {
  await page.locator(trigger).first().hover();
  const shown = await page
    .waitForFunction(
      (selector) => {
        const el = document.querySelector(selector);
        return !!el && getComputedStyle(el).opacity === "1" && getComputedStyle(el).visibility === "visible";
      },
      tip,
      { timeout: 3000 },
    )
    .then(() => true)
    .catch(() => false);
  if (!shown) report(`${what}: hovering does not show the tooltip`);
  const text = ((await page.locator(tip).first().textContent()) ?? "").trim();
  if (text !== expected) report(`${what}: tooltip reads "${text}", expected "${expected}"`);
  await page.mouse.move(2, 2);
}

// Owner report on installed 0.9.5 (2026-12-14): he switched auto gain staging
// off with the mouse and its pop-up stayed over the loudness number and the
// profile dropdown until he clicked somewhere else. A mouse click leaves
// focus on the switch, and the pop-up showed for any focus inside the head
// row. It is for hover and for keyboard focus, and (his answer the same day,
// "Yes, hide on click") a click puts it away at once, until the pointer or
// focus leaves and comes back. Call right after a mouse click on the switch
// that leaves the row with a pop-up to show (off).
const agsTipShown = (page) =>
  page.evaluate(() => {
    const tip = document.querySelector(".ags-tip");
    if (!tip) return false;
    const style = getComputedStyle(tip);
    return style.visibility === "visible" && style.opacity !== "0";
  });

async function agsTipAfterClickCheck(page, report) {
  const tipShown = () => agsTipShown(page);
  const focusOnSwitch = () =>
    page.evaluate((selector) => document.activeElement === document.querySelector(selector), AGS_SWITCH.selector);
  const checked = () => page.locator(AGS_SWITCH.selector).getAttribute("aria-checked");
  // The pop-up fades over 120 ms.
  const settle = () => page.waitForTimeout(300);
  if (!(await focusOnSwitch())) {
    report("the mouse click did not leave focus on the gain staging switch, so the pop-up check proves nothing");
  }
  // The owner's answer, 2026-12-14 ("Yes, hide on click"): it goes at once,
  // with the pointer still on the switch, so the loudness behind it is seen.
  await settle();
  if (await tipShown()) report("the gain staging pop-up is up straight after a mouse click on the switch, with the pointer still on it");
  await page.mouse.move(2, 2);
  await settle();
  if (await tipShown()) report("the gain staging pop-up stays up after a mouse click, with the pointer moved away");
  // It comes back on the next hover.
  await page.locator(".ags-head").first().hover();
  await settle();
  if (!(await tipShown())) report("the gain staging pop-up does not come back when the pointer returns after a click");
  await page.mouse.move(2, 2);
  await settle();
  // Keyboard focus still shows it: leave the switch and Tab back to it.
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Tab");
  await settle();
  if (!(await focusOnSwitch())) {
    report("Shift+Tab then Tab did not come back to the gain staging switch");
    return;
  }
  if (!(await tipShown())) report("the gain staging pop-up does not show on keyboard focus");
  // Enter flips the switch (Space is the transport) and puts the pop-up away
  // too; flipped back, it stays away while focus stays on the switch.
  for (const step of ["on", "back off"]) {
    const before = await checked();
    await page.keyboard.press("Enter");
    await page
      .waitForFunction(
        ([selector, was]) => document.querySelector(selector)?.getAttribute("aria-checked") !== was,
        [AGS_SWITCH.selector, before],
        { timeout: 3000 },
      )
      .catch(() => {});
    await settle();
    if ((await checked()) === before) {
      report(`Enter did not flip the gain staging switch ${step}`);
      return;
    }
    if (await tipShown()) report(`the gain staging pop-up is up after Enter flipped the switch ${step}`);
  }
  // It comes back when focus leaves and returns, and goes when focus leaves.
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Tab");
  await settle();
  if (!(await focusOnSwitch())) report("Shift+Tab then Tab did not come back to the gain staging switch after Enter");
  else if (!(await tipShown())) report("the gain staging pop-up does not come back on keyboard focus after Enter");
  await page.keyboard.press("Shift+Tab");
  await settle();
  if (await tipShown()) report("the gain staging pop-up stays up after keyboard focus has left the switch");
}

async function idleLayoutCheck(page, report) {
  if ((await page.locator(SMART_MATCH_PILL.selector).getAttribute("aria-label")) !== "Smart Match Beta") {
    report("the idle header control's accessible name is not Smart Match Beta");
  }
  if (!(await page.locator('#jump-smart-match[data-dot="hollow"]').count())) report("the idle header control's dot is not hollow");
  await smartMatchStatusCheck(page, report, SMART_MATCH_NONE_LINE);
  await agsDeckCheck({ on: false, line: AGS_OFF_LINE })(page, report);
  await tooltipCheck(page, report, ".ags-head", ".ags-tip", AGS_OFF_LINE, "gain staging (off)");
  await tooltipCheck(page, report, SMART_MATCH_PILL.selector, ".smart-match-pill-tip", SMART_MATCH_NONE_LINE, "Smart Match pill");
  await headerControlCheck(page, report, { reference: false });
  if (await page.locator("g.eq-sm-bars").count()) report("bars are drawn without a reference");
}

async function smartMatchMeasuringStart(page) {
  await holdPreview(page, ["measure_smart_match_reference"]);
  await openSmartMatchPopover(page);
  await page.locator(".smart-match-popover .smart-match-choose").click();
  await page.waitForSelector('#jump-smart-match[aria-busy="true"]');
  await page.keyboard.press("Escape");
  await page.waitForSelector(".smart-match-popover", { state: "detached" });
}

async function smartMatchMeasuringCheck(page, report) {
  await smartMatchStatusCheck(page, report, SMART_MATCH_MEASURING);
}

async function smartMatchMeasuringEnd(page) {
  await releasePreview(page);
  await waitForText(page, (text) => text === SMART_MATCH_APPLIED, "the applied line after the measured pick", pillStatus);
}

async function agsMeasuringStart(page) {
  await holdPreview(page, ["auto_gain_staging_readout"]);
  await page.locator(AGS_SWITCH.selector).click();
  await page.waitForFunction(
    (expected) => (document.querySelector(".ags-line")?.textContent ?? "").trim() === expected,
    AGS_MEASURING_LINE,
  );
}

async function agsMeasuringCheck(page, report) {
  await agsDeckCheck({ on: true, line: AGS_MEASURING_LINE })(page, report);
  if ((await page.locator('.ags-row[aria-busy="true"]').count()) !== 1) report("the measuring gain staging row is not busy");
}

async function agsMeasuringEnd(page) {
  await releasePreview(page);
  await page.waitForFunction(
    (measuring) => {
      const text = (document.querySelector(".ags-line")?.textContent ?? "").trim();
      return text !== "" && text !== measuring && !text.endsWith("refining…");
    },
    AGS_MEASURING_LINE,
  );
}

async function bothInUseCheck(page, report) {
  if (!(await page.locator('#jump-smart-match[data-dot="on"]').count())) report("both in use: the header control's dot is not on");
  await headerControlCheck(page, report, { reference: true });
  await smartMatchStatusCheck(page, report, SMART_MATCH_APPLIED);
  await agsDeckCheck({ on: true })(page, report);
  if (!(await page.locator("g.eq-sm-bars:not(.is-off)").count())) report("both in use: the graph draws no bars");
}

/** R6 (as amended at Checkpoint L-A: click and Enter open; Space stays play/pause). */
async function popoverR6Check(page, report) {
  const pill = page.locator(SMART_MATCH_PILL.selector);
  const open = () => page.locator(".smart-match-popover").count();
  const closed = (what) =>
    page
      .waitForSelector(".smart-match-popover", { state: "detached", timeout: 3000 })
      .catch(() => report(`R6: ${what} did not close the popover`));
  const pillFocused = () => pill.evaluate((el) => el === document.activeElement);

  await pill.focus();
  await page.keyboard.press("Enter");
  await page.waitForSelector(".smart-match-popover", { timeout: 3000 }).catch(() => report("R6: Enter did not open the popover"));
  if ((await pill.getAttribute("aria-expanded")) !== "true") report("R6: the pill is not aria-expanded while open");
  await page.keyboard.press("Escape");
  await closed("Escape");
  if (!(await pillFocused())) report("R6: Escape did not return focus to the pill");

  await pill.click();
  await page.waitForSelector(".smart-match-popover");
  await page.locator(".intensity-block .section-label").click();
  await closed("an outside click");

  await pill.focus();
  await page.keyboard.press("Enter");
  await page.waitForSelector(".smart-match-popover");
  await page.keyboard.press("Tab");
  if (!(await page.evaluate(() => !!document.activeElement?.closest(".smart-match-popover")))) {
    report("R6: Tab from the pill did not enter the popover");
  }
  await page.keyboard.press("Shift+Tab");
  if (!(await pillFocused())) report("R6: Shift+Tab from the popover's first control did not return to the pill");
  for (let i = 0; i < 14 && (await open()); i += 1) await page.keyboard.press("Tab");
  if (await open()) report("R6: tabbing past the popover's last control did not close it");
  else if (await page.evaluate(() => document.activeElement === document.body)) {
    report("R6: focus fell to the page after tabbing out of the popover");
  }

  await pill.click();
  await page.waitForSelector(".smart-match-popover");
  await page.locator(".loudness-target-block select.loudness-profile-select").focus();
  await closed("focus leaving it");

  await pill.click();
  await page.waitForSelector(".smart-match-popover");
}

/** R6: fully inside the window and not clipped or covered. */
async function popoverPlacementCheck(page, report) {
  const placed = await page.evaluate(() => {
    const el = document.querySelector(".smart-match-popover");
    if (!el) return null;
    const r = el.getBoundingClientRect();
    const vw = document.documentElement.clientWidth;
    const vh = document.documentElement.clientHeight;
    // Sampled just inside the 10 px rounded corners (a point in the cut-away
    // corner is not part of the popover), plus the middle of each edge.
    const inset = 8;
    const points = [
      [r.left + inset, r.top + inset],
      [r.right - inset, r.top + inset],
      [r.left + inset, r.bottom - inset],
      [r.right - inset, r.bottom - inset],
      [r.left + r.width / 2, r.top + 2],
      [r.left + r.width / 2, r.bottom - 2],
      [r.left + 2, r.top + r.height / 2],
      [r.right - 2, r.top + r.height / 2],
      [r.left + r.width / 2, r.top + r.height / 2],
    ];
    return {
      rect: { left: r.left, top: r.top, right: r.right, bottom: r.bottom },
      inside: r.left >= 0 && r.top >= 0 && r.right <= vw && r.bottom <= vh,
      covered: points
        .map(([x, y]) => ({ x: Math.round(x), y: Math.round(y), hit: document.elementFromPoint(x, y) }))
        .filter((p) => !el.contains(p.hit))
        .map((p) => `(${p.x},${p.y}) ${p.hit?.tagName ?? "nothing"}.${String(p.hit?.className?.baseVal ?? p.hit?.className ?? "")}`.slice(0, 120)),
      scrolls: el.scrollHeight > el.clientHeight + 1,
    };
  });
  if (!placed) {
    report("R6: the popover is not open for the placement check");
    return;
  }
  if (!placed.inside) report(`R6: the popover leaves the window ${JSON.stringify(placed.rect)}`);
  if (placed.covered.length) report(`R6: part of the popover is clipped or covered: ${placed.covered.join("; ")}`);
  if (placed.scrolls) report("R6: the popover has to scroll inside itself");
  await smartMatchStatusCheck(page, report, SMART_MATCH_APPLIED);
  await smartMatchStripCheck(0)(page, report);
  await smartMatchBarsCheck({ capped: 0, on: true })(page, report);
  const captions = await page.locator(".smart-match-popover .smart-match-caption").allTextContents();
  if (JSON.stringify(captions) !== JSON.stringify([...SMART_MATCH_CAPTIONS, SMART_MATCH_GRAPH_CAPTION])) {
    report(`R4: the popover's captions read ${JSON.stringify(captions)}`);
  }
}

async function closePopoverWithEscape(page) {
  await page.locator(".smart-match-popover").focus();
  await page.keyboard.press("Escape");
  await page.waitForSelector(".smart-match-popover", { state: "detached" });
}

async function setMatchAmountZero(page) {
  await openSmartMatchPopover(page);
  const field = page.getByLabel("Match amount value", { exact: true });
  await field.fill("0");
  await field.press("Enter");
  await page.waitForFunction(() => document.querySelector(".smart-match-pill-amount")?.textContent === "0%");
  await page.keyboard.press("Escape");
  await page.waitForSelector(".smart-match-popover", { state: "detached" });
}

async function switchedOffCheck(page, report) {
  if (!(await page.locator('#jump-smart-match[data-dot="hollow"]').count())) report("the switched-off header control's dot is not hollow");
  await headerControlCheck(page, report, { reference: true });
  await smartMatchStatusCheck(page, report, SMART_MATCH_OFF);
  await smartMatchBarsCheck({ capped: 0, on: false, solids: 0 })(page, report);
}

/**
 * V5 (since-beta verification): the Loudness priority radios are a radio
 * group in a real browser against the real transport. One Tab stop on the
 * checked radio; Right/Left (and Down/Up) move the choice and focus, wrapping;
 * Space chooses the focused radio; Enter still chooses. None of Space or the
 * arrows plays the song or moves the playhead. Ends on Clean, as it started.
 */
async function priorityKeysCheck(page, report) {
  const say = (message) => report(`V5 priority keys: ${message}`);
  const read = () =>
    page.evaluate(() => {
      const radios = [...document.querySelectorAll('.ags-priority [role="radio"]')];
      const slider = document.querySelector('[role="slider"][aria-valuenow]');
      return {
        state: radios.map((el) => `${(el.textContent ?? "").trim()}:${el.getAttribute("aria-checked")}:${el.tabIndex}`).join(","),
        focused: radios.indexOf(document.activeElement),
        playhead: slider ? Number(slider.getAttribute("aria-valuenow")) : null,
        playing: !!document.querySelector('button[aria-label="Pause"]'),
      };
    });
  const expect = async (step, state, focused, start) => {
    const now = await read();
    if (now.state !== state) say(`after ${step} the radios read ${now.state}, expected ${state}`);
    if (now.focused !== focused) say(`after ${step} focus is on radio ${now.focused}, expected ${focused}`);
    if (now.playing) say(`after ${step} the song is playing`);
    if (now.playhead !== start.playhead) say(`after ${step} the playhead moved from ${start.playhead} to ${now.playhead}`);
  };
  const CLEAN = `${AGS_STAY_CLEAN}:true:0,${AGS_PUSH_TO_TARGET}:false:-1`;
  const REACH = `${AGS_STAY_CLEAN}:false:-1,${AGS_PUSH_TO_TARGET}:true:0`;
  try {
    await page.getByRole("radio", { name: AGS_STAY_CLEAN, exact: true }).focus();
    const start = await read();
    if (start.state !== CLEAN) say(`the group starts as ${start.state}, expected ${CLEAN}`);
    if (start.playing) say("the song is already playing before the check");
    await page.keyboard.press("ArrowRight");
    await expect("ArrowRight", REACH, 1, start);
    await page.keyboard.press("ArrowRight");
    await expect("ArrowRight (wrap)", CLEAN, 0, start);
    await page.keyboard.press("ArrowLeft");
    await expect("ArrowLeft (wrap)", REACH, 1, start);
    await page.keyboard.press("ArrowDown");
    await expect("ArrowDown", CLEAN, 0, start);
    await page.keyboard.press("ArrowUp");
    await expect("ArrowUp", REACH, 1, start);
    await page.getByRole("radio", { name: AGS_STAY_CLEAN, exact: true }).focus();
    await page.keyboard.press("Space");
    await expect("Space on Clean", CLEAN, 0, start);
    await page.getByRole("radio", { name: AGS_PUSH_TO_TARGET, exact: true }).focus();
    await page.keyboard.press("Enter");
    await expect("Enter on Reach target", REACH, 1, start);
    await page.getByRole("radio", { name: AGS_STAY_CLEAN, exact: true }).click();
  } catch (error) {
    say(String(error));
  }
}

async function chooseReachTarget(page) {
  await page.getByRole("radio", { name: AGS_PUSH_TO_TARGET }).click();
  await page.waitForFunction(
    (expected) => (document.querySelector(".ags-line")?.textContent ?? "").trim() === expected,
    AGS_REACH_LINE,
  );
}

async function albumLayoutCheck(page, report) {
  const pill = page.locator(SMART_MATCH_PILL.selector);
  if (!(await pill.isDisabled())) report("L12: the Smart Match pill is not disabled in Album");
  if (!(await page.locator(AGS_SWITCH.selector).isDisabled())) report("L12: the gain staging switch is not disabled in Album");
  await smartMatchStatusCheck(page, report, SMART_MATCH_ALBUM_LINE);
  await agsDeckCheck({ on: false, line: AGS_ALBUM_LINE })(page, report);
  if (await page.locator("g.eq-sm-bars").count()) report("bars are drawn in Album");
  await tooltipCheck(page, report, ".ags-head", ".ags-tip", AGS_ALBUM_LINE, "gain staging (Album)");
  // A click on the disabled switch puts the pop-up away too (owner,
  // 2026-12-14), with the pointer still there, and the next hover shows it.
  await page.locator(AGS_SWITCH.selector).first().click({ force: true });
  await page.waitForTimeout(300);
  if (await agsTipShown(page)) report("L12: the gain staging pop-up is up straight after a click on the disabled switch in Album");
  await page.mouse.move(2, 2);
  await page.locator(".ags-head").first().hover();
  await page.waitForTimeout(300);
  if (!(await agsTipShown(page))) report("L12: the gain staging pop-up does not come back on the next hover in Album");
  await page.mouse.move(2, 2);
  await page.evaluate(() => document.activeElement instanceof HTMLElement && document.activeElement.blur());
  await tooltipCheck(page, report, ".smart-match-pill-anchor", ".smart-match-pill-tip", SMART_MATCH_ALBUM_LINE, "Smart Match pill (Album)");
  // Keyboard users reach both sentences through the focusable anchors.
  for (const selector of [".ags-head", ".smart-match-pill-anchor"]) {
    const focusable = await page.locator(selector).first().evaluate((el) => el.tabIndex >= 0);
    if (!focusable) report(`L12: ${selector} cannot take focus in Album`);
  }
  // And the gain staging sentence shows when Tab lands on its head row (the
  // pop-up is for keyboard focus, not for the focus a mouse click leaves).
  let onHead = false;
  for (let presses = 0; presses < 150 && !onHead; presses += 1) {
    await page.keyboard.press("Tab");
    onHead = await page.evaluate(() => document.activeElement?.classList.contains("ags-head") ?? false);
  }
  if (!onHead) report("L12: Tab never lands on the gain staging head row in Album");
  else {
    await page.waitForTimeout(300);
    if (!(await agsTipShown(page))) report("L12: the gain staging pop-up does not show on keyboard focus in Album");
  }
  // Leave the page as it was for the checks and the screenshot that follow.
  await page.evaluate(() => document.activeElement instanceof HTMLElement && document.activeElement.blur());
}

/** Every number the layout gates read, against main's at this size. */
async function measureLayoutState(page, report, { state, mode, viewportLabel, width, height }) {
  const m = await readLayoutExtents(page);
  const main = MAIN_LAYOUT_BASELINE.results.find(
    (r) => r.scenario === (mode === "album" ? "album-4" : "clean") && r.view.width === width && r.view.height === height,
  );
  const say = (gate, message) => report(`${gate} ${state}@${viewportLabel}: ${message}`);
  if (!main) {
    say("baseline", `no main measurement for ${mode} at this size`);
    return { state, measured: m };
  }
  if (m.railFeatureElements !== 0) say("R1", `the rail holds ${m.railFeatureElements} Smart Match / gain staging element(s)`);
  // On the baseline's platform: equal within 1 px, as the plan says. On any
  // other, the rail may be shorter (its text wraps differently) but a rail
  // taller than main's still fails, which is what catches something being
  // put back into it.
  const railGrowth = m.rail.scrollHeight - main.rail.scrollHeight;
  if (LAYOUT_BASELINE_IS_THIS_PLATFORM ? Math.abs(railGrowth) > 1 : railGrowth > 1) {
    say("R1", `rail scroll height ${m.rail.scrollHeight}, main ${main.rail.scrollHeight}`);
  }
  if (m.rail.overflow > main.rail.overflow + 1) say("R2", `the rail scrolls ${m.rail.overflow} px, main ${main.rail.overflow}`);
  if (m.workspace.overflow > main.workspace.overflow + 1) {
    say("R2", `the workspace scrolls ${m.workspace.overflow} px, main ${main.workspace.overflow}`);
  }
  const allowance = width === MIN_DESKTOP[0] && height === MIN_DESKTOP[1] ? 24 : 1;
  if (m.deck.height - main.deck.height > allowance || main.deck.height - m.deck.height > 1) {
    say("R3", `deck ${m.deck.height.toFixed(1)} px, main ${main.deck.height.toFixed(1)}`);
  }
  // Nothing newly cut off inside the deck (it clips at the console sizes).
  const mainPairCut = Math.max(main.deck.cut["equalizer-block"] ?? 0, main.deck.cut["loudness-target-block"] ?? 0);
  for (const [cell, cut] of Object.entries(m.deck.cut)) {
    const before = main.deck.cut[cell] ?? mainPairCut;
    if (cut > before + 0.5) say("R3", `${cell} content is cut off by ${cut} px (main ${before})`);
  }
  // L6: the plot keeps its height, and 280 px of width where it had it.
  if (Math.abs(m.eqPlot.height - main.eqPlot.height) > 1) {
    say("L6", `EQ plot height ${m.eqPlot.height.toFixed(1)}, main ${main.eqPlot.height.toFixed(1)}`);
  }
  const widthFloor = main.eqPlot.width >= 280 ? 280 : main.eqPlot.width;
  if (m.eqPlot.width < widthFloor - 0.5) say("L6", `EQ plot width ${m.eqPlot.width.toFixed(1)}, floor ${widthFloor.toFixed(1)}`);
  const list = layoutDeckHeights.get(viewportLabel) ?? [];
  list.push({ state, height: m.deck.height });
  layoutDeckHeights.set(viewportLabel, list);
  return {
    state,
    rail: m.rail,
    workspace: m.workspace,
    deck: m.deck.height,
    cut: m.deck.cut,
    eqPlot: { width: m.eqPlot.width, height: m.eqPlot.height },
    loudnessBlock: { width: m.loudnessBlock.width, height: m.loudnessBlock.height },
    main: { rail: main.rail, workspace: main.workspace, deck: main.deck.height, eqPlot: main.eqPlot },
  };
}

function advancedLayoutProbe(steps, mode = "track") {
  return async (page, report, { viewportLabel }) => {
    const [width, height] = viewportLabel.split("x").map(Number);
    const states = [];
    for (const step of steps) {
      try {
        if (step.run) await step.run(page, report);
        await page.mouse.move(2, 2);
        await page.waitForTimeout(200);
        states.push(await measureLayoutState(page, report, { state: step.state, mode, viewportLabel, width, height }));
        if (step.check) await step.check(page, report);
        if (step.axe) await runAxeScan(page, report, `advanced-layout ${step.state}@${viewportLabel}`);
        // At the smallest size the console scrolls: bring the deck in view.
        if (height < 820 && !(await page.locator(".smart-match-popover").count())) {
          await page.locator(".knobs-row").scrollIntoViewIfNeeded();
        }
        await page.screenshot({ path: path.join(outDir, `advanced-layout-${step.state}-${viewportLabel}.png`) });
        if (step.after) await step.after(page, report);
      } catch (error) {
        report(`${step.state}@${viewportLabel}: ${error?.message ?? error}`);
        await releasePreview(page).catch(() => {});
      }
    }
    return { states };
  };
}

/**
 * Audit U-02 — export-receipt shell geometry, measured in the reduced-motion
 * pass (the entrance animation is off, so rectangles are settled) after two
 * animation frames, BEFORE any reachability helper scrolls anything.
 *
 * The contract: the receipt card fits the viewport; Done / Show file / Close
 * are initially visible and topmost at their centres (no scrolling needed to
 * reach an action); only the information body (.receipt-scroll-region)
 * scrolls, and scrolling it does not move the actions or footer; the close
 * target is at least 24x24 px (WCAG 2.5.8).
 */
async function receiptGeometryProbe(page, report, context) {
  if (context.motion !== "reduce") return null;
  await page.evaluate(
    () =>
      new Promise((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(resolve)),
      ),
  );
  const geometry = await page.evaluate(() => {
    const receipt = document.querySelector(".receipt");
    const actions = document.querySelector(".receipt-actions");
    const closeBtn = document.querySelector(".receipt-close");
    const footer = document.querySelector(".receipt-footer");
    const scrollRegion = document.querySelector(".receipt-scroll-region");
    if (!receipt || !actions || !closeBtn) return { found: false };
    const rect = (el) => {
      const b = el.getBoundingClientRect();
      return {
        left: Math.round(b.left),
        right: Math.round(b.right),
        top: Math.round(b.top),
        bottom: Math.round(b.bottom),
        width: Math.round(b.width),
        height: Math.round(b.height),
      };
    };
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const inside = (inner, outer) =>
      inner.left >= outer.left - 1 &&
      inner.right <= outer.right + 1 &&
      inner.top >= outer.top - 1 &&
      inner.bottom <= outer.bottom + 1;

    const controlProbe = (el) => {
      if (!el) return { missing: true };
      const b = el.getBoundingClientRect();
      const topmost = document.elementFromPoint(
        b.left + b.width / 2,
        b.top + b.height / 2,
      );
      return {
        rect: rect(el),
        inViewport: b.top >= 0 && b.bottom <= vh && b.left >= 0 && b.right <= vw,
        topmostOk: !!topmost && (topmost === el || el.contains(topmost)),
        topmost: topmost
          ? `${topmost.tagName}.${String(topmost.className).slice(0, 60)}`
          : "nothing",
      };
    };
    const controls = {
      done: controlProbe(document.querySelector(".receipt-action-done")),
      showFile: controlProbe(document.querySelector(".receipt-action-show")),
      close: controlProbe(closeBtn),
    };

    // Scroll the information body; the action/footer rows must not move.
    let scrollInvariance = null;
    if (scrollRegion) {
      const before = {
        actions: rect(actions),
        footer: footer ? rect(footer) : null,
      };
      scrollRegion.scrollTop = 200;
      const after = {
        actions: rect(actions),
        footer: footer ? rect(footer) : null,
        scrolledTo: scrollRegion.scrollTop,
      };
      scrollRegion.scrollTop = 0;
      scrollInvariance = { before, after };
    }

    const receiptRect = rect(receipt);
    return {
      found: true,
      viewport: { width: vw, height: vh },
      receipt: receiptRect,
      receiptFits: receiptRect.top >= 0 && receiptRect.bottom <= vh,
      actions: rect(actions),
      actionsInsideReceipt: inside(rect(actions), receiptRect),
      actionsBottomInViewport: rect(actions).bottom <= vh,
      close: rect(closeBtn),
      hasScrollRegion: !!scrollRegion,
      controls,
      scrollInvariance,
    };
  });

  if (!geometry.found) {
    report("U-02: receipt geometry probe found no open receipt/actions/close");
    return geometry;
  }
  if (!geometry.receiptFits) {
    report(
      `U-02: the receipt card itself overflows the viewport (top ${geometry.receipt.top}, bottom ${geometry.receipt.bottom} in ${geometry.viewport.height}px)`,
    );
  }
  if (!geometry.actionsInsideReceipt || !geometry.actionsBottomInViewport) {
    report(
      `U-02: receipt actions are not fully inside the visible shell (actions bottom ${geometry.actions.bottom}, receipt bottom ${geometry.receipt.bottom}, viewport ${geometry.viewport.height})`,
    );
  }
  if (geometry.close.width < 24 || geometry.close.height < 24) {
    report(
      `U-02: receipt close target is ${geometry.close.width}x${geometry.close.height}px — below the 24x24 WCAG 2.5.8 minimum`,
    );
  }
  if (!geometry.hasScrollRegion) {
    report(
      "U-02: no .receipt-scroll-region — the whole card scrolls, so actions and close scroll away with the content",
    );
  }
  for (const [name, control] of Object.entries(geometry.controls)) {
    if (control.missing) {
      // Phase-A review #7: no exemptions — the contract names Done, Show
      // file, AND Close as required. The probed receipt is a successful
      // export, which always carries Show file; tolerating its absence let
      // the gate pass a receipt that lost an action.
      report(`U-02: receipt control "${name}" missing`);
      continue;
    }
    if (!control.inViewport) {
      report(
        `U-02: "${name}" is not initially visible (rect ${JSON.stringify(control.rect)}) before any scroll`,
      );
    }
    if (!control.topmostOk) {
      report(
        `U-02: "${name}" is covered at its centre by ${control.topmost}`,
      );
    }
  }
  if (geometry.scrollInvariance) {
    const { before, after } = geometry.scrollInvariance;
    // Phase-A review #7: a probe that could not scroll proved nothing —
    // fail closed, like the export-overlap probe's "no overlap = failure".
    // The warning receipt's body genuinely overflows at both supported
    // viewports, so zero travel means the fixture (or the shell) broke.
    if (after.scrolledTo <= 0) {
      report(
        "U-02: the receipt body did not scroll (scrolledTo=0) — the overflow fixture proved nothing about scroll invariance",
      );
    } else if (
      before.actions.top !== after.actions.top ||
      (before.footer && after.footer && before.footer.top !== after.footer.top)
    ) {
      report(
        "U-02: scrolling the receipt body moved the actions/footer — they are inside the scroll region",
      );
    }
  }
  return geometry;
}

/**
 * Audit U-01 — the sticky EXPORT surface, measured where it matters.
 *
 * Never model CSS precedence as "last matching text block wins": specificity,
 * `!important`, media conditions, and source order all participate, so only
 * `getComputedStyle` on a live page is authoritative. This probe:
 *   1. walks the rail's scroll range until a `.rail-section` box genuinely
 *      intersects the `.right-rail-export-group` box (no overlap = the probe proved
 *      nothing, which is itself a failure);
 *   2. requires the computed background alpha at that moment to be >= 0.999 —
 *      a merely translucent surface is not a pass;
 *   3. asks `elementFromPoint` at an actual intersection point and requires
 *      the topmost element to be EXPORT or a descendant of it.
 * The returned payload lands in summary.json beside the screenshot taken in
 * the SAME frame, so the image and the measurements describe one state.
 */
async function transportAndOrderProbe(page,report) {
  await page.evaluate(()=>window.__previewDropAudio(["/preview/Reorder-two.wav","/preview/Reorder-three.wav"]));
  await page.waitForFunction(()=>document.querySelectorAll('[data-reorder-id]').length===3);
  const records=[];
  for (const mode of ['Track Master','Album Master']) {
    await page.getByRole('button',{name:mode,exact:true}).click();
    const rows=page.locator('.track-list [data-reorder-id]');
    const before=await rows.evaluateAll(rows=>rows.map(r=>r.dataset.reorderId));
    const selected=await page.locator('.track-row.active').getAttribute('data-reorder-id');
    const start=await rows.nth(0).locator('.track-drag-handle').boundingBox();
    const end=await rows.nth(2).boundingBox();
    await page.mouse.move(start.x+start.width/2,start.y+start.height/2);await page.mouse.down();
    await page.mouse.move(start.x+start.width/2,end.y+end.height-3,{steps:12});
    if (!await page.locator('.insert-after').count()) report(`${mode}: missing insertion indicator`);
    await page.mouse.up();
    const after=await rows.evaluateAll(rows=>rows.map(r=>r.dataset.reorderId));
    if (JSON.stringify(after)!==JSON.stringify([before[1],before[2],before[0]])) report(`${mode}: drag did not reorder ${before} -> ${after}`);
    if (await page.locator('.track-row.active').getAttribute('data-reorder-id')!==selected) report(`${mode}: reorder changed selection`);
    const handle=rows.nth(2).locator('.track-drag-handle');await handle.focus();await handle.press('ArrowUp');
    const keyboard=await rows.evaluateAll(rows=>rows.map(r=>r.dataset.reorderId));
    if (keyboard[1]!==before[0]) report(`${mode}: keyboard reorder failed`);
    await page.locator('.track-pick').first().click();
    await page.waitForFunction(()=>document.querySelector('.wf-deck .play-btn'));
    await page.locator('.wf-deck .play-btn').focus();await page.keyboard.press('ArrowRight');
    await page.getByRole('button',{name:'Return to start',exact:true}).click();
    if (!(await page.locator('.wf-deck-transport .time').innerText()).startsWith('0:00')) report(`${mode}: return-to-start did not reach zero`);
    records.push({mode,before,after,keyboard});
  }
  await page.getByRole('button',{name:'Track Master',exact:true}).click();
  await driveToLoadedStandard(page);
  const standard=page.locator('.std-track-item');
  const id=await standard.first().getAttribute('data-reorder-id');
  await standard.first().locator('.track-drag-handle').press('ArrowDown');
  if (await standard.nth(1).getAttribute('data-reorder-id')!==id) report('Standard: keyboard reorder failed');
  await page.getByRole('button',{name:'Return to start',exact:true}).click();
  await page.evaluate(()=>window.__previewDropAudio(Array.from({length:18},(_,i)=>`/preview/Scroll-${i}.wav`)));
  await page.waitForFunction(()=>document.querySelectorAll('.std-track-item').length===21);
  const list=page.locator('.std-tracks-list');
  const listBox=await list.boundingBox();
  const firstHandle=await standard.first().locator('.track-drag-handle').boundingBox();
  await page.mouse.move(firstHandle.x+firstHandle.width/2,firstHandle.y+firstHandle.height/2);
  await page.mouse.down();
  await page.mouse.move(firstHandle.x+firstHandle.width/2,listBox.y+listBox.height-3,{steps:12});
  await page.waitForFunction(()=>document.querySelector('.std-tracks-list').scrollTop>40);
  await page.mouse.up();
  records.push({standardEdgeScroll:await list.evaluate(el=>el.scrollTop)});
  return records;
}

async function mp3ExportProbe(page,report) {
  const intensity=await page.locator('[aria-label="Intensity"]').getAttribute('aria-valuenow');
  await page.getByLabel('Export file format',{exact:true}).selectOption('mp3');
  if (await page.getByLabel('MP3 bitrate',{exact:true}).inputValue()!=='320') report('MP3 default bitrate is not 320');
  await page.getByLabel('MP3 bitrate',{exact:true}).selectOption('192');
  if (await page.locator('[aria-label="Intensity"]').getAttribute('aria-valuenow')!==intensity) report('Changing format changed Intensity');
  await exportClean(page,true,"preview-master.mp3");
  if (!(await documentText(page)).includes('192 kbps')) report('MP3 receipt does not show delivered bitrate');
  const formats = [];
  for (const [format, label] of [['flac','FLAC'],['m4a','AAC / M4A'],['aac','AAC (ADTS)'],['ogg','Ogg Vorbis'],['aiff','AIFF']]) {
    await page.getByRole('button', {name:'Close', exact:true}).click();
    await page.getByLabel('Export file format',{exact:true}).selectOption(format);
    if (format === 'm4a' || format === 'aac') {
      if (await page.getByLabel('AAC target bitrate').inputValue() !== '256') report('AAC default bitrate is not 256');
    }
    if (format === 'ogg' && await page.getByLabel('Vorbis quality').inputValue() !== '6') report('Vorbis default quality is not 6');
    if (await page.locator('[aria-label="Intensity"]').getAttribute('aria-valuenow') !== intensity) report(`${format} changed Intensity`);
    await exportClean(page,true,`preview-master.${format}`);
    if (!(await page.getByRole('dialog').innerText()).includes(label)) report(`${format} receipt missing delivered identity`);
    formats.push(format);
  }
  await page.waitForFunction(() => getComputedStyle(document.querySelector('.receipt-backdrop')).opacity === '1' && getComputedStyle(document.querySelector('.receipt')).opacity === '1');
  return {bitrate:192, formats};
}

async function railModeConsistencyProbe(page, report) {
  const labels = await advancedLabelProbe(page, report);
  await page.waitForFunction(() => Number(document.querySelector('input[aria-label="Width"]')?.value) > 0);
  // Observe every DOM update as well as painted frames: a settled screenshot
  // alone cannot catch the brief zero fallback during asynchronous mode changes.
  await page.evaluate(() => {
    window.__railWidthSamples = [];
    const sample = () => {
      const width = document.querySelector('input[aria-label="Width"]');
      if (width) window.__railWidthSamples.push(Number(width.value));
    };
    const observer = new MutationObserver(sample);
    observer.observe(document.querySelector('.right-rail'), {subtree:true, attributes:true, childList:true, characterData:true});
    let frame;
    const tick = () => { sample(); frame = requestAnimationFrame(tick); };
    tick();
    window.__stopRailWidthSamples = () => { observer.disconnect(); cancelAnimationFrame(frame); };
  });
  const states = [];
  for (const mode of ['Track Master', 'Album Master', 'Track Master', 'Album Master']) {
    await page.getByRole('button', {name:mode, exact:true}).click();
    await page.getByRole('tab', {name:'Manual', exact:true}).click();
    for (const interaction of mode === 'Album Master' ? ['hidden', 'hover', 'focus'] : ['hidden']) {
      const anchor = page.locator('.adv-slider-tooltip-anchor');
      if (interaction === 'hover') await anchor.hover();
      if (interaction === 'focus') await anchor.focus();
      if (interaction !== 'hidden') await page.waitForFunction(() => getComputedStyle(document.querySelector('.adv-field-tooltip')).opacity === '1');
      const result = await page.evaluate(() => {
        const rail = document.querySelector('.right-rail');
        const tooltip = document.querySelector('.adv-field-tooltip');
        const rect = (e) => { const r=e.getBoundingClientRect(); return {left:r.left,right:r.right,top:r.top,bottom:r.bottom,width:r.width}; };
        rail.scrollTop = 0;
        const top = rect(document.querySelector('.right-rail-export'));
        rail.scrollTop = rail.scrollHeight;
        const bottom = rect(document.querySelector('.right-rail-export'));
        const sections = [...rail.querySelectorAll('.rail-section')].map(e => ({class:e.className,...rect(e)}));
        const result = {header:rect(document.querySelector(".track-header")), waveform:rect(document.querySelector(".wf-deck")), rail:rect(rail), width:rail.clientWidth, scrollWidth:rail.scrollWidth, top, bottom, sections, tooltip:tooltip ? rect(tooltip) : null};
        rail.scrollTop = 0;
        return result;
      });
      states.push({mode,interaction,...result});
      if (result.scrollWidth > result.width + 1) report(`${mode} (${interaction}) horizontal rail overflow: ${result.scrollWidth} > ${result.width}`);
      if (result.sections.some(s => s.left < result.rail.left - 1 || s.right > result.rail.right + 1)) report(`${mode}: rail sections extend outside the rail`);
      if (result.tooltip && (result.tooltip.left < result.rail.left || result.tooltip.right > result.rail.right)) report(`${mode}: tooltip extends outside the rail`);
      const reference = states[0];
      for (const surface of ['header','waveform']) {
        for (const key of ['top','bottom','left','right']) {
          if (Math.abs(result[surface][key]-reference[surface][key])>1) report(`${mode}: ${surface} ${key} shifts by ${result[surface][key]-reference[surface][key]} pixels`);
        }
      }
      for (const key of ['left', 'right', 'bottom']) {
        if (Math.abs(result.top[key] - reference.top[key]) > 1 || Math.abs(result.bottom[key] - reference.bottom[key]) > 1) report(`${mode} (${interaction}): Export ${key} differs between modes or scroll positions`);
      }
    }
    await page.mouse.move(0, 0);
    await page.locator('input[aria-label="Width"]').focus();
  }
  const samples = await page.evaluate(() => { window.__stopRailWidthSamples(); return window.__railWidthSamples; });
  if (!samples.length || samples.some(v => !Number.isFinite(v) || v <= 0)) report(`Width dropped to an unresolved/zero position during mode switches: ${JSON.stringify([...new Set(samples)])}`);
  return {states, labels, widthSampleCount:samples.length, widthValues:[...new Set(samples)]};
}

async function exportOverlapProbe(page, report) {
  // Expanding Manual ensures this exercises real scroll overlap even after
  // removing the Tools row shortened the rail.
  await page.getByRole("tab", { name: "Manual", exact: true }).click();
  if (await page.locator(".right-rail-tools, .right-rail-audit").count()) {
    report("The removed Tools/audit action is still exposed");
  }
  const result = await page.evaluate(() => {
    const rail = document.querySelector(".right-rail");
    const footer = document.querySelector(".right-rail-export-group");
    if (!rail || !footer) return { found: false };

    const sections = Array.from(
      document.querySelectorAll(".right-rail .rail-section"),
    );
    const intersect = (a, b) => {
      const left = Math.max(a.left, b.left);
      const right = Math.min(a.right, b.right);
      const top = Math.max(a.top, b.top);
      const bottom = Math.min(a.bottom, b.bottom);
      // Require a meaningful overlap, not a 1px rounding kiss.
      return right - left > 4 && bottom - top > 4
        ? { left, right, top, bottom }
        : null;
    };

    let overlap = null;
    let overlapCount = 0;
    const maxScroll = rail.scrollHeight - rail.clientHeight;
    for (let scrollTop = 0; scrollTop <= maxScroll; scrollTop += 8) {
      rail.scrollTop = scrollTop;
      const footerRect = footer.getBoundingClientRect();
      const hits = sections
        .map((section) => intersect(section.getBoundingClientRect(), footerRect))
        .filter(Boolean);
      if (hits.length > 0) {
        overlap = hits[0];
        overlapCount = hits.length;
        break;
      }
    }

    const style = getComputedStyle(footer);
    const backgroundColor = style.backgroundColor;
    // Computed colors normalize to rgb(...) (alpha 1) or rgba(..., a).
    const match = backgroundColor.match(/^rgba?\(([^)]+)\)$/);
    const parts = match ? match[1].split(",").map((p) => parseFloat(p)) : [];
    const alpha = parts.length === 4 ? parts[3] : match ? 1 : 0;

    let sampledPoint = null;
    let topmostElement = null;
    let footerTopmost = null;
    if (overlap) {
      const x = (overlap.left + overlap.right) / 2;
      const y = (overlap.top + overlap.bottom) / 2;
      const topmost = document.elementFromPoint(x, y);
      sampledPoint = { x: Math.round(x), y: Math.round(y) };
      topmostElement = topmost
        ? `${topmost.tagName}.${String(topmost.className).slice(0, 80)}`
        : "nothing";
      footerTopmost = !!topmost && (topmost === footer || footer.contains(topmost));
    }

    return {
      found: true,
      railScrollTop: rail.scrollTop,
      maxScroll,
      overlapCount,
      backgroundColor,
      alpha,
      sampledPoint,
      topmostElement,
      footerTopmost,
    };
  });

  if (!result.found) {
    report(
      "footer overlap probe: .right-rail or .right-rail-export-group not found — the rail did not render",
    );
    return result;
  }
  if (result.overlapCount === 0) {
    report(
      `no rail section ever intersected the sticky EXPORT surface across the full ` +
        `scroll range (max ${result.maxScroll}px) — the probe proved nothing at this viewport`,
    );
  }
  if (result.alpha < 0.999) {
    report(
      `sticky EXPORT computed background is not opaque: ${result.backgroundColor} ` +
        `(alpha ${result.alpha}) — scrolled rail content can paint through it`,
    );
  }
  if (result.overlapCount > 0 && !result.footerTopmost) {
    report(
      `at the sampled overlap point the topmost element is ${result.topmostElement}, ` +
        `not the EXPORT surface — content paints or hits above it`,
    );
  }
  return result;
}

/**
 * S-E1 — rapid Original/Mastered switching, both directions, Volume Match off
 * and on.
 *
 * The scenario the plan names is not "does the toggle work" — that is covered
 * by a single switch. It is what happens when a mastering engineer does what
 * they actually do: flip back and forth quickly while listening, with Volume
 * Match in either state. The failure modes it is looking for are a playhead
 * that resets to zero, a direction that stalls (one way works, the other
 * sticks), and a stale readiness error surfacing after the switch resolved.
 *
 * So: start playback, then flip 6 times alternating direction, toggling Volume
 * Match halfway through, sampling the transport clock throughout. The
 * scenario's assertions check what the run left behind.
 */
async function rapidAbSwitching(page) {
  // The waveform mounts a moment AFTER the READY marker, and it is what
  // publishes the playhead. Waiting for the marker alone samples a slider that
  // does not exist yet and reports "unreadable" about a healthy app.
  await page.waitForSelector('[role="slider"][aria-valuenow]', {
    timeout: SETTLE_TIMEOUT_MS,
  });

  // Play is an icon button: its accessible name is an aria-label, and matching
  // on text content finds nothing. A silently-missed click would leave the
  // playhead pinned at 0 and make every "did it dip to zero" assertion vacuous,
  // so this resolves by ROLE AND NAME and the scenario asserts playback
  // actually started.
  await page
    .getByRole("button", { name: "Play", exact: true })
    .first()
    .click()
    .catch(() => {});

  // The playhead is published as aria-valuenow on the waveform slider — a real
  // number the app already exposes, not a test-only hook. A null here means the
  // slider is missing, and the scenario asserts on that rather than shrugging.
  const readPlayhead = () =>
    page.evaluate(() => {
      const el = document.querySelector('[role="slider"][aria-valuenow]');
      if (!el) return null;
      const raw = el.getAttribute("aria-valuenow");
      const value = raw === null ? NaN : Number(raw);
      return Number.isFinite(value) ? value : null;
    });

  const original = page.locator("button", { hasText: /^Original$/ }).first();
  const mastered = page.locator("button", { hasText: /^Mastered$/ }).first();

  // Wait for the transport to actually move before switching. "Rapid A/B while
  // playing" is the scenario; doing it against a stopped transport would prove
  // something easier and less useful.
  let startPlayhead = await readPlayhead();
  const moveDeadline = Date.now() + 5_000;
  while (Date.now() < moveDeadline) {
    const now = await readPlayhead();
    if (typeof now === "number" && now > 0.05) {
      startPlayhead = now;
      break;
    }
    await page.waitForTimeout(150);
  }
  const samples = [];
  const pressedStates = [];
  let volumeMatchToggled = false;

  for (let i = 0; i < 6; i += 1) {
    // Halfway through, flip Volume Match so both halves of the matrix are
    // exercised inside one continuous switching run.
    if (i === 3) {
      const vm = page.locator("button", { hasText: /Volume Match/ }).first();
      if ((await vm.count()) > 0) {
        await vm.click().catch(() => {});
        volumeMatchToggled = true;
      }
    }
    const wantMastered = i % 2 === 0;
    const target = wantMastered ? mastered : original;
    if ((await target.count()) === 0) break;
    await target.click().catch(() => {});
    // Deliberately short — "rapid" is the point. Long enough for React to
    // commit, far shorter than the mock's 2.5s landing window, so switches
    // genuinely overlap in-flight work.
    await page.waitForTimeout(120);
    samples.push(await readPlayhead());
    pressedStates.push(
      await page.evaluate((want) => {
        const label = want ? "Mastered" : "Original";
        const btn = Array.from(document.querySelectorAll("button")).find(
          (b) => (b.textContent ?? "").trim() === label,
        );
        return btn ? btn.getAttribute("aria-pressed") : null;
      }, wantMastered),
    );
  }

  // Handed to the scenario's assertions via the page, so the checks live with
  // the scenario definition rather than buried in the driver.
  await page.evaluate(
    (payload) => {
      window.__abRun = payload;
    },
    { startPlayhead, samples, pressedStates, volumeMatchToggled },
  );
}

/** Read back what rapidAbSwitching recorded, for scenario assertions. */
const abRun = (page) => page.evaluate(() => window.__abRun ?? null);

async function waitForControl(page, pattern, description) {
  const deadline = Date.now() + SETTLE_TIMEOUT_MS;
  let names = [];
  while (Date.now() < deadline) {
    names = await controlNames(page);
    if (names.some((name) => pattern.test(name))) return;
    await page.waitForTimeout(200);
  }
  throw new Error(
    `${description} never appeared; controls present: ${JSON.stringify(names.slice(-16))}`,
  );
}

// innerText respects layout, so it reflects what is actually laid out and
// visible -- but the desktop right rail is a scroll container, and innerText
// omits content scrolled out of it. Two different questions therefore need two
// different reads:
//
//   bodyText     -> "is this VISIBLE right now" (innerText)
//   documentText -> "does this EXIST in the DOM at all" (textContent)
//
// Using innerText for existence checks silently under-reports every control
// below the rail's fold, which is exactly the mistake this comment exists to
// stop the next person repeating.
const bodyText = (page) =>
  page.evaluate(() => document.body.innerText.replace(/\s+/g, " "));

const documentText = (page) =>
  page.evaluate(() => (document.body.textContent ?? "").replace(/\s+/g, " "));

const controlNames = (page) =>
  page.evaluate(() =>
    Array.from(document.querySelectorAll("button")).map((element) =>
      (element.getAttribute("aria-label") || element.textContent || "").trim(),
    ),
  );

/**
 * U10(c) — REACHABILITY, which is a different question from the two this lane
 * already answered.
 *
 * `mustContainAfterDrive` (textContent) proves a thing EXISTS. `horizontal
 * overflow` proves the page does not spill sideways. Neither proves a user at
 * the minimum supported size can actually GET to a control: a card can exist,
 * inside a scroll container, under a sticky footer, clipped by an ancestor
 * with `overflow: hidden` and no scrollport of its own — present in the DOM,
 * unreachable in the app.
 *
 * So this scrolls the element into view the way a user would and then asks the
 * platform three questions that a purely-DOM check cannot:
 *   1. does it have a real box (non-zero width and height)?
 *   2. after scrolling, is that box inside the viewport?
 *   3. is it the topmost thing at its own centre — i.e. nothing is covering it?
 *
 * (3) is the one that matters most, because a control hidden under a sticky
 * export bar looks perfect in every DOM assertion ever written.
 */
async function reachability(page, target) {
  return page.evaluate(({ selector, text }) => {
    const candidates = Array.from(document.querySelectorAll(selector));
    const el = text
      ? candidates.find((node) =>
          (node.textContent ?? "").replace(/\s+/g, " ").includes(text),
        )
      : candidates[0];
    if (!el) return { found: false };

    el.scrollIntoView({ block: "center", inline: "nearest", behavior: "instant" });

    const rect = el.getBoundingClientRect();
    const vw = document.documentElement.clientWidth;
    const vh = document.documentElement.clientHeight;
    const hasBox = rect.width > 0 && rect.height > 0;
    const inViewport =
      rect.top >= 0 && rect.left >= 0 && rect.bottom <= vh && rect.right <= vw;

    // Probe the centre of the element. If something else is painted there, the
    // control is covered and a click would land on the coverer.
    //
    // Reachable means the topmost element is the control ITSELF or something
    // INSIDE it (its label, its icon). An ANCESTOR coming back topmost is a
    // failure, not a pass: that is what a `::after { inset: 0 }` sheet over a
    // sticky export group looks like — the pseudo-element is not a node, so
    // elementFromPoint reports the element that generated it, which happens to
    // be the button's own parent. Accepting `topmost.contains(el)` here made
    // the check pass while Playwright's click on the same button timed out.
    const cx = rect.left + rect.width / 2;
    const cy = rect.top + rect.height / 2;
    const topmost = document.elementFromPoint(cx, cy);
    const notCovered = !!topmost && (topmost === el || el.contains(topmost));

    return {
      found: true,
      hasBox,
      inViewport,
      notCovered,
      rect: {
        top: Math.round(rect.top),
        bottom: Math.round(rect.bottom),
        height: Math.round(rect.height),
      },
      viewport: { width: vw, height: vh },
      coveredBy: notCovered
        ? null
        : `${topmost?.tagName ?? "nothing"}.${topmost?.className ?? ""}`.slice(0, 120),
    };
  }, target);
}

/**
 * Wait until a named terminal marker appears in the page text.
 *
 * Deliberately NOT "wait until the text stops changing": the preview's staged
 * analysis pauses 800ms between stages, so text-stability polling reports
 * "settled" mid-analysis and every downstream assertion then fails against a
 * loading screen. Waiting for an explicit terminal marker is the only honest
 * signal, and a marker that never arrives is a real failure, not a timeout to
 * paper over.
 */
async function waitForMarker(page, marker, label) {
  if (!marker) return bodyText(page);
  const deadline = Date.now() + SETTLE_TIMEOUT_MS;
  let last = "";
  while (Date.now() < deadline) {
    last = await bodyText(page);
    if (marker(last)) return last;
    await page.waitForTimeout(200);
  }
  throw new Error(
    `never reached the "${label}" state within ${SETTLE_TIMEOUT_MS}ms; last text began: ${last.slice(0, 200)}`,
  );
}

/** Wait for a post-interaction condition, or throw with what was seen. */
async function waitForText(page, predicate, description, read = bodyText) {
  const deadline = Date.now() + SETTLE_TIMEOUT_MS;
  let last = "";
  while (Date.now() < deadline) {
    last = await read(page);
    if (predicate(last)) return last;
    await page.waitForTimeout(200);
  }
  throw new Error(
    `${description} did not happen within ${SETTLE_TIMEOUT_MS}ms; last text began: ${last.slice(0, 200)}`,
  );
}

const SETTLE_MARKERS = {
  empty: (text) => text.includes("Drop audio. Hear it mastered."),
  ready: (text) => text.includes("READY"),
  album: (text) => /\d+ TRACKS?\b/.test(text),
  // Audit T-02: the album EXPORT drive needs every track analyzed first —
  // the count present AND no analysis still running.
  "album-ready": (text) =>
    /4 TRACKS\b/.test(text) && !/analyzing/i.test(text),
};

// ---------------------------------------------------------------------------
// Run
// ---------------------------------------------------------------------------

await mkdir(outDir, { recursive: true });

const failures = [];
const records = [];
// Audit A-02 — one row per completed axe scan; checked against the expected
// matrix after the run so a silently skipped, duplicated, or empty scan is a
// failure, not a quiet gap.
const axeRuns = [];
const browser = await launchHeadless();

// What a page did, kept for the case where its scenario throws (2026-12-14).
// A thrown scenario used to report only the thrown message: once, a page
// stayed blank through the whole settle and nothing said why. These are
// evidence only; what passes and fails is unchanged (console errors and
// page errors still fail a scenario that runs to its end, below).
const DIAGNOSTIC_KEEP = 200;
const DIAGNOSTIC_SHOW = 12;
const DIAGNOSTIC_TEXT = 300;

function pageDiagnostics(page) {
  const keep = (list, entry) => {
    list.push(entry);
    if (list.length > DIAGNOSTIC_KEEP) list.shift();
  };
  const short = (text) =>
    text.length > DIAGNOSTIC_TEXT ? `${text.slice(0, DIAGNOSTIC_TEXT)}…` : text;
  const at = () => new Date().toISOString().slice(11, 23);
  const seen = {
    console: [],
    pageErrors: [],
    failedRequests: [],
    badResponses: [],
    crashed: null,
    closed: null,
  };
  // Every console message, of every type and unfiltered: the failure checks
  // keep their own filtered list.
  page.on("console", (message) =>
    keep(seen.console, { at: at(), type: message.type(), text: short(message.text()) }),
  );
  page.on("pageerror", (error) =>
    keep(seen.pageErrors, { at: at(), text: short(String(error?.stack ?? error?.message ?? error)) }),
  );
  page.on("requestfailed", (request) =>
    keep(seen.failedRequests, {
      at: at(),
      method: request.method(),
      type: request.resourceType(),
      url: short(request.url()),
      error: request.failure()?.errorText ?? "unknown",
    }),
  );
  page.on("response", (response) => {
    if (response.status() < 400) return;
    keep(seen.badResponses, {
      at: at(),
      status: response.status(),
      type: response.request().resourceType(),
      url: short(response.url()),
    });
  });
  page.on("crash", () => {
    seen.crashed = at();
  });
  page.on("close", () => {
    seen.closed = at();
  });
  return seen;
}

/** The page as it stood when its scenario threw: is it there, and is it empty? */
async function pageSnapshot(page) {
  const snapshot = page
    .evaluate(() => ({
      url: location.href,
      readyState: document.readyState,
      title: document.title,
      bodyTextLength: (document.body?.innerText ?? "").length,
      bodyElements: document.body?.querySelectorAll("*").length ?? 0,
      appRootChildren: document.getElementById("root")?.childElementCount ?? null,
    }))
    .catch((error) => ({ unavailable: String(error?.message ?? error) }));
  const timeout = new Promise((resolve) =>
    setTimeout(() => resolve({ unavailable: "the page did not answer within 2 s" }), 2_000),
  );
  return Promise.race([snapshot, timeout]);
}

/** The lines a thrown scenario's failure carries; the full record is in `file`. */
function diagnosticLines(seen, snapshot, file) {
  const list = (name, entries) => {
    if (entries.length === 0) return `    ${name}: none`;
    const shown = entries.slice(-DIAGNOSTIC_SHOW);
    const head =
      shown.length < entries.length
        ? `    ${name} (last ${shown.length} of ${entries.length}):`
        : `    ${name} (${entries.length}):`;
    return [head, ...shown.map((entry) => `      ${JSON.stringify(entry)}`)].join("\n");
  };
  return [
    `    the page at the throw: ${JSON.stringify(snapshot)}`,
    `    renderer crashed: ${seen.crashed ?? "no"}; page closed: ${seen.closed ?? "no"}`,
    list("page errors", seen.pageErrors),
    list("failed requests", seen.failedRequests),
    list("responses 400 and up", seen.badResponses),
    list("console messages", seen.console),
    `    all of it: ${file}`,
  ].join("\n");
}

/** Record a failure with everything needed to act on it without re-running. */
function fail({ scenario, route, viewport, screenshot, message }) {
  failures.push(
    `[scenario=${scenario}] [route=${route}] [viewport=${viewport}] ${message}\n    screenshot: ${screenshot}`,
  );
}

for (const scenario of SCENARIOS) {
  if (onlyLabels && !onlyLabels.includes(scenario.label ?? scenario.name)) continue;
  // A scenario may reuse a preview state under its own name (e.g. the S-E1
  // rapid-A/B case drives the `clean` state), so evidence is keyed by label.
  const label = scenario.label ?? scenario.name;
  // U11 — a scenario may additionally be run with prefers-reduced-motion
  // forced, producing the reduced-motion equivalent screenshot the unit's
  // acceptance asks for. The assertions are identical: reduced motion is
  // supposed to change how a state ARRIVES, never which state you arrive at,
  // so a scenario that only passes with motion enabled is a real failure.
  const motionModes = scenario.reducedMotionVariant
    ? ["no-preference", "reduce"]
    : ["no-preference"];
  for (const motion of motionModes) {
  const motionSuffix = motion === "reduce" ? "-reduced-motion" : "";
  for (const [width, height] of scenario.viewports) {
    const viewportLabel = `${width}x${height}`;
    const route = `/app?scenario=${scenario.name}`;
    const url = `${baseUrl}${route}`;
    const screenshot = path.join(
      outDir,
      `${label}${motionSuffix}-${viewportLabel}.png`,
    );

    const context = await browser.newContext({
      viewport: { width, height },
      reducedMotion: motion,
    });
    const page = await context.newPage();
    const consoleMessages = [];
    const pageErrors = [];

    page.on("console", (message) => {
      if (!["error", "warning", "warn"].includes(message.type())) return;
      const text = message.text();
      if (isAllowedConsole(text)) return;
      consoleMessages.push({ type: message.type(), text });
    });
    page.on("pageerror", (error) => pageErrors.push(error.message));
    const seen = pageDiagnostics(page);

    try {
      if (forceBlankScenario === label || forceBlankScenario === scenario.name) {
        await page.route("**/*", (request) =>
          request.request().resourceType() === "script" ? request.abort() : request.continue(),
        );
      }
      if (scenario.previewHold) await installPreviewHold(page);
      await page.goto(url, { waitUntil: "networkidle" });
      let text = await waitForMarker(
        page,
        SETTLE_MARKERS[scenario.settle],
        scenario.settle,
      );

      // The waveform's peaks land ~800ms AFTER analysis reports READY (the
      // preview mock reproduces the real decode gap on purpose). Screenshotting
      // the instant READY appears therefore captured "No waveform yet." in a
      // ready-looking window — which is honest about that instant and
      // misleading as evidence: anyone reviewing these images for the U11
      // visual pass would report an empty waveform as a defect.
      // Non-fatal: a scenario whose analysis is deliberately still pending
      // (the album cases) has no waveform to wait for, and that is not an
      // error.
      await page
        .waitForSelector('[role="slider"][aria-valuenow]', { timeout: 2_500 })
        .catch(() => {});

      if (scenario.drive) {
        await scenario.drive(page);
        text = await bodyText(page);
      }

      const report = (message) =>
        fail({
          scenario: label,
          route,
          viewport: viewportLabel,
          screenshot,
          message,
        });

      // General pre-screenshot hook: runs after settle/drive but BEFORE the
      // screenshot, so its measurements and the captured image describe the
      // same frame (e.g. the U-01 export-overlap probe leaves the rail
      // scrolled to the exact overlap it measured). Its serializable payload
      // travels into summary.json on this scenario's record. The legacy
      // window.__abRun payload for `assert` scenarios is kept until a
      // separate migration.
      let preScreenshotEvidence = null;
      if (scenario.beforeScreenshot) {
        preScreenshotEvidence = await scenario.beforeScreenshot(page, report, {
          motion,
          viewportLabel,
          label,
        });
      }

      // Phase-A review #1 — an axe scan must describe the SETTLED state, not
      // a frame of the 160ms overlay entrance: axe composites real pixels,
      // so a mid-animation receipt scanned its muted text at partial opacity
      // (measured 4.07–4.45:1 in the review's run while the settled page
      // passes). Await every FINITE animation — infinite ones (spinners, the
      // verified-check draw) never finish and are excluded — looping because
      // a settling state change can start a follow-on animation. If nothing
      // finite is at rest within the deadline, fail closed: "the wait didn't
      // work" must be a red, never a silent early scan. Scoped to axe-gated
      // scenarios: their states are idle by construction, while interaction
      // scenarios like S-E1 legitimately retrigger transitions.
      if (scenario.axe && motion === "no-preference") {
        const unsettled = await page.evaluate(async () => {
          const finite = (animation) => {
            const timing = animation.effect?.getTiming?.();
            return Boolean(timing) && timing.iterations !== Infinity;
          };
          const runningFinite = () =>
            document
              .getAnimations()
              .filter(finite)
              .filter((animation) => animation.playState === "running");
          const deadline = Date.now() + 5_000;
          let running = runningFinite();
          while (running.length > 0 && Date.now() < deadline) {
            await Promise.all(
              running.map((animation) => animation.finished.catch(() => {})),
            );
            running = runningFinite();
          }
          return running.length;
        });
        if (unsettled > 0) {
          report(
            `animation settle failed: ${unsettled} finite animation(s) still running before the axe scan`,
          );
        }
      }

      // Audit A-02 — axe scan of this exact settled/driven state, composed
      // WITH (never instead of) any pre-screenshot collector above. Runs only
      // in the normal-motion pass so the coverage ledger counts each
      // state/viewport exactly once.
      let axe = null;
      if (scenario.axe && motion === "no-preference") {
        if (forceAxeFailScenario === label || forceAxeFailScenario === scenario.name) {
          // Self-test: a known-unreadable element planted AFTER settle. If
          // the scan cannot flag this, the gate is decorative.
          await page.evaluate(() => {
            const probe = document.createElement("div");
            probe.id = "axe-self-test-low-contrast";
            probe.textContent = "axe self-test: deliberately unreadable";
            probe.style.cssText =
              "position:fixed;bottom:4px;left:4px;font-size:12px;color:#141821;background:#0d1017;z-index:99999";
            document.body.appendChild(probe);
          });
        }
        axe = await runAxeScan(page, report, `${label}@${viewportLabel}`);
        axeRuns.push({
          label,
          viewport: viewportLabel,
          totalRules: axe.totalRules,
        });
      }

      const domText = await documentText(page);
      const controls = await controlNames(page);

      // Accessibility text can exist while an old gradient's transparent text
      // fill makes the new plain title invisible, including in native WebKit.
      const unpaintedTitles = await page.locator('.track-identity h1').evaluateAll(nodes =>
        nodes.filter(node => {
          const style = getComputedStyle(node);
          const fill = style.getPropertyValue('-webkit-text-fill-color');
          return (fill === 'transparent' || fill === 'rgba(0, 0, 0, 0)') && style.backgroundImage === 'none';
        }).map(node => node.textContent));
      if (unpaintedTitles.length) report(`Track title has no visible text paint: ${unpaintedTitles.join(', ')}`);

      await page.screenshot({ path: screenshot, fullPage: false });

      const metrics = await page.evaluate(() => {
        const doc = document.documentElement;
        return {
          horizontalOverflow:
            Math.max(doc.scrollWidth, document.body.scrollWidth) >
            doc.clientWidth + 1,
          scrollWidth: Math.max(doc.scrollWidth, document.body.scrollWidth),
          clientWidth: doc.clientWidth,
          brokenImages: Array.from(document.images)
            .filter((image) => !image.complete || image.naturalWidth === 0)
            .map((image) => image.currentSrc || image.src),
          // Album rows carry a two-digit position prefix in their label.
          albumRowCount: document.querySelectorAll(
            '[aria-label="Track order controls"]',
          ).length,
          focusableCount: document.querySelectorAll(
            "button:not([disabled]), a[href], input, select, textarea",
          ).length,
        };
      });

      // Deliberate self-test hook.
      if (forceFailScenario === label || forceFailScenario === scenario.name) {
        report("forced assertion failure (--force-fail)");
      }

      if (metrics.horizontalOverflow) {
        report(
          `horizontal overflow (${metrics.scrollWidth} > ${metrics.clientWidth})`,
        );
      }
      if (metrics.brokenImages.length > 0) {
        report(`broken images: ${metrics.brokenImages.join(", ")}`);
      }
      if (metrics.focusableCount === 0) {
        report("no focusable control rendered — the shell did not boot");
      }
      for (const needle of scenario.mustContain ?? []) {
        if (!text.includes(needle)) {
          report(`expected visible text missing: "${needle}"`);
        }
      }
      for (const needle of scenario.mustNotContain ?? []) {
        if (text.includes(needle)) {
          report(`forbidden text present: "${needle}"`);
        }
      }
      for (const name of scenario.mustHaveControls ?? []) {
        if (!controls.includes(name)) {
          report(`expected control missing: "${name}"`);
        }
      }
      for (const name of scenario.mustNotHaveControls ?? []) {
        if (controls.includes(name)) {
          report(`forbidden control present: "${name}"`);
        }
      }
      for (const needle of scenario.mustContainAfterDrive ?? []) {
        if (!domText.includes(needle)) {
          report(`expected text missing after interaction: "${needle}"`);
        }
      }
      for (const needle of scenario.mustNotContainAfterDrive ?? []) {
        if (domText.includes(needle)) {
          report(`forbidden text present after interaction: "${needle}"`);
        }
      }
      if (
        scenario.checkAlbumRows &&
        metrics.albumRowCount !== scenario.checkAlbumRows
      ) {
        report(
          `album row count is ${metrics.albumRowCount}, expected ${scenario.checkAlbumRows}`,
        );
      }

      // U10(c) — reachability at the supported minimum size.
      const reachRecords = [];
      for (const target of scenario.mustReach ?? []) {
        const result = await reachability(page, target);
        reachRecords.push({ label: target.label, ...result });
        if (!result.found) {
          report(
            `"${target.label}" not found (selector ${target.selector}${
              target.text ? ` containing "${target.text}"` : ""
            })`,
          );
          continue;
        }
        if (!result.hasBox) {
          report(`"${target.label}" has no layout box — it renders to nothing`);
        }
        if (!result.inViewport) {
          report(
            `"${target.label}" cannot be scrolled into view at ${viewportLabel}: ` +
              `box top=${result.rect.top} bottom=${result.rect.bottom} in a ${result.viewport.height}px viewport`,
          );
        }
        if (!result.notCovered) {
          report(
            `"${target.label}" is covered at its centre by ${result.coveredBy} — a click would not reach it`,
          );
        }
      }

      // Scenario-specific assertions that need more than text matching.
      let driverPayload = null;
      if (scenario.assert) {
        await scenario.assert(page, report);
        // Whatever the driver recorded travels into the evidence file, so a
        // pass is a measurement someone can read rather than the absence of a
        // complaint.
        driverPayload = await page
          .evaluate(() => window.__abRun ?? null)
          .catch(() => null);
      }
      if (consoleMessages.length > 0) {
        report(`console errors/warnings: ${JSON.stringify(consoleMessages)}`);
      }
      if (pageErrors.length > 0) {
        report(`page errors: ${JSON.stringify(pageErrors)}`);
      }

      records.push({
        scenario: label + motionSuffix,
        scenarioId: scenario.scenarioId ?? null,
        previewState: scenario.name,
        motion,
        purpose: scenario.purpose,
        route,
        viewport: viewportLabel,
        screenshot,
        metrics,
        reachability: reachRecords,
        preScreenshotEvidence,
        axe,
        driverPayload,
        consoleMessages,
        pageErrors,
      });
    } catch (error) {
      const snapshot = await pageSnapshot(page);
      await page
        .screenshot({ path: screenshot, fullPage: false })
        .catch(() => {});
      const diagnostics = path.join(
        outDir,
        `${label}${motionSuffix}-${viewportLabel}.diagnostics.json`,
      );
      await writeFile(
        diagnostics,
        `${JSON.stringify({ scenario: label + motionSuffix, route, viewport: viewportLabel, threw: String(error?.stack ?? error), snapshot, ...seen }, null, 2)}\n`,
      ).catch(() => {});
      fail({
        scenario: scenario.name,
        route,
        viewport: viewportLabel,
        screenshot,
        message: `threw: ${error?.message ?? error}\n${diagnosticLines(seen, snapshot, diagnostics)}`,
      });
    } finally {
      await context.close();
    }
  }
  }
}

// Audit A-02 — the axe coverage ledger. Every expected state/viewport must
// have been scanned exactly once with a positive rule total. Task 8 extends
// this matrix with the loaded-Standard scenario at both viewports.
const EXPECTED_AXE_MATRIX = [
  ["clean", "1440x900"],
  ["clean", "1360x740"],
  ["standard-clean", "1440x900"],
  ["standard-clean", "1360x740"],
  ["warning", "1440x900"],
  ["warning", "1360x740"],
];
for (const [expectedLabel, expectedViewport] of onlyLabels ? [] : EXPECTED_AXE_MATRIX) {
  const hits = axeRuns.filter(
    (run) => run.label === expectedLabel && run.viewport === expectedViewport,
  );
  if (hits.length !== 1) {
    failures.push(
      `[axeCoverage] expected exactly one axe scan for ${expectedLabel}@${expectedViewport}, got ${hits.length}`,
    );
  } else if (!(hits[0].totalRules > 0)) {
    failures.push(
      `[axeCoverage] the axe scan for ${expectedLabel}@${expectedViewport} ran zero rules`,
    );
  }
}

// Advanced layout plan R3: at each size the deck has ONE height across every
// state, and every state the plan names was measured at every layout size.
for (const [width, height] of onlyLabels ? [] : LAYOUT_VIEWPORTS) {
  const viewport = `${width}x${height}`;
  const list = layoutDeckHeights.get(viewport) ?? [];
  const heights = list.map((entry) => entry.height);
  if (heights.length && Math.max(...heights) - Math.min(...heights) > 0.5) {
    failures.push(`[advanced-layout] R3: the deck changes height across states at ${viewport}: ${JSON.stringify(list)}`);
  }
  for (const state of EXPECTED_LAYOUT_STATES) {
    if (!list.some((entry) => entry.state === state)) {
      failures.push(`[advanced-layout] state "${state}" was not measured at ${viewport}`);
    }
  }
}

const browserStamp = runtimeStamp(browser);
await browser.close();

await writeFile(
  path.join(outDir, "summary.json"),
  `${JSON.stringify(
    {
      baseUrl,
      outDir,
      evidenceLayer: "browser-headless",
      browser: browserStamp,
      // Audit A-02 — which states were axe-scanned and with how many rules;
      // per-scan violations/incomplete detail lives on each scenario record.
      axeCoverage: axeRuns,
      // Advanced layout plan R3: deck heights per size, per state.
      advancedLayoutDeckHeights: Object.fromEntries(layoutDeckHeights),
      consoleAllowlist: CONSOLE_ALLOWLIST.map((entry) => ({
        pattern: String(entry.pattern),
        reason: entry.reason,
      })),
      // U10(d) — which plan scenario families this run actually covered, so
      // "the set is closed" can be checked against a file instead of asserted
      // from memory. Scenario IDs map to the traceability table in
      // docs/plans/2026-07-24-001-feat-public-beta-quality-plan.md.
      scenarioCoverage: Object.fromEntries(
        [...new Set(records.map((r) => r.scenarioId).filter(Boolean))]
          .sort()
          .map((id) => [
            id,
            records
              .filter((r) => r.scenarioId === id)
              .map((r) => `${r.scenario}@${r.viewport}`),
          ]),
      ),
      scenarios: records,
      failures,
    },
    null,
    2,
  )}\n`,
);

if (failures.length > 0) {
  console.error(`App headless verification FAILED. Evidence: ${outDir}`);
  for (const failure of failures) console.error(`- ${failure}`);
  process.exit(1);
}

console.log(
  `App headless verification passed (${records.length} scenario/viewport checks). Evidence: ${outDir}`,
);
