# Advanced layout relocation: baselines (Slice 0)

Measured 2026-11-30 with `scripts/measure-advanced-layout.mjs` (Playwright's
bundled Chromium against the preview mock, Advanced view as seeded, default
rail state). Synthetic layout evidence only.

- **main**: `5a18eaf`, exported with `git archive` to a scratch folder,
  built there and served on port 5291. The main checkout was not touched.
- **tip**: the branch start, `d9002f6` (`claude/auto-gain-staging-bf8b35`
  plus the plan), built in this worktree and served on port 5292.

Raw numbers: [main-5a18eaf.json](main-5a18eaf.json),
[branch-tip-d9002f6.json](branch-tip-d9002f6.json).

## The owner's size

The plan read 1760×990 from the owner's screenshot and said: if main itself
scrolls there, use the smallest height at 1760 wide where it does not, and say
so. **Main's right rail already scrolls 135 px at 1760×990** (Delivery Format
sits just under the fold; the workspace does not scroll). A one-pixel sweep at
1760 wide found main's rail stops scrolling at **1760×1125** (Track and Album
alike). So:

- `OWNER_DESK` = **1760×1125** (the gate size the plan asked for);
- `OWNER_SCREENSHOT` = 1760×990 is measured as well, so the owner's literal
  size stays covered by the relative gates (R2, R3 compare with main there).

## Numbers

Rail: `scrollHeight / clientHeight (+overflow)` of `.right-rail`. Workspace:
overflow of `main.workspace`. Deck: `.knobs-row` height in px. EQ: the compact
plot's rendered size. Feature els: `.smart-match-*` / `.ags-*` elements inside
the rail.

| Build | Scenario | Size | Rail | Workspace | Deck | EQ plot | Feature els |
| --- | --- | --- | --- | --- | --- | --- | --- |
| main | clean | MIN_DESKTOP 1360x740 | 1051 / 650 (+401) | +473 | 211.4 | 221x138 | 0 |
| main | clean | LAPTOP 1440x900 | 1050 / 810 (+240) | +0 | 187.5 | 383x128 | 0 |
| main | clean | OWNER_DESK 1760x1125 | 1035 / 1035 (+0) | +0 | 257.5 | 348x186 | 0 |
| main | clean | OWNER_SCREENSHOT 1760x990 | 1035 / 900 (+135) | +0 | 195.0 | 348x123 | 0 |
| main | album-4 | MIN_DESKTOP 1360x740 | 1051 / 650 (+401) | +473 | 211.4 | 221x138 | 0 |
| main | album-4 | LAPTOP 1440x900 | 1050 / 810 (+240) | +0 | 187.5 | 383x128 | 0 |
| main | album-4 | OWNER_DESK 1760x1125 | 1035 / 1035 (+0) | +0 | 257.5 | 348x186 | 0 |
| main | album-4 | OWNER_SCREENSHOT 1760x990 | 1035 / 900 (+135) | +0 | 195.0 | 348x123 | 0 |
| tip | clean | MIN_DESKTOP 1360x740 | 1424 / 650 (+774) | +473 | 211.4 | 221x138 | 20 |
| tip | clean | LAPTOP 1440x900 | 1424 / 810 (+614) | +0 | 187.5 | 383x128 | 20 |
| tip | clean | OWNER_DESK 1760x1125 | 1380 / 1035 (+345) | +0 | 257.5 | 348x186 | 20 |
| tip | clean | OWNER_SCREENSHOT 1760x990 | 1380 / 900 (+480) | +0 | 195.0 | 348x123 | 20 |
| tip | album-4 | MIN_DESKTOP 1360x740 | 1216 / 650 (+566) | +473 | 211.4 | 221x138 | 17 |
| tip | album-4 | LAPTOP 1440x900 | 1215 / 810 (+405) | +0 | 187.5 | 383x128 | 17 |
| tip | album-4 | OWNER_DESK 1760x1125 | 1185 / 1035 (+150) | +0 | 257.5 | 348x186 | 17 |
| tip | album-4 | OWNER_SCREENSHOT 1760x990 | 1185 / 900 (+285) | +0 | 195.0 | 348x123 | 17 |
| tip | smart-match-none | MIN_DESKTOP 1360x740 | 1424 / 650 (+774) | +473 | 211.4 | 221x138 | 20 |
| tip | smart-match-none | LAPTOP 1440x900 | 1424 / 810 (+614) | +0 | 187.5 | 383x128 | 20 |
| tip | smart-match-none | OWNER_DESK 1760x1125 | 1380 / 1035 (+345) | +0 | 257.5 | 348x186 | 20 |
| tip | smart-match-none | OWNER_SCREENSHOT 1760x990 | 1380 / 900 (+480) | +0 | 195.0 | 348x123 | 20 |
| tip | smart-match-active | MIN_DESKTOP 1360x740 | 1466 / 650 (+816) | +473 | 211.4 | 221x138 | 24 |
| tip | smart-match-active | LAPTOP 1440x900 | 1466 / 810 (+656) | +0 | 187.5 | 383x128 | 24 |
| tip | smart-match-active | OWNER_DESK 1760x1125 | 1410 / 1035 (+375) | +0 | 257.5 | 348x186 | 24 |
| tip | smart-match-active | OWNER_SCREENSHOT 1760x990 | 1410 / 900 (+510) | +0 | 195.0 | 348x123 | 24 |
| tip | smart-match-off | MIN_DESKTOP 1360x740 | 1451 / 650 (+801) | +473 | 211.4 | 221x138 | 24 |
| tip | smart-match-off | LAPTOP 1440x900 | 1451 / 810 (+641) | +0 | 187.5 | 383x128 | 24 |
| tip | smart-match-off | OWNER_DESK 1760x1125 | 1380 / 1035 (+345) | +0 | 257.5 | 348x186 | 24 |
| tip | smart-match-off | OWNER_SCREENSHOT 1760x990 | 1380 / 900 (+480) | +0 | 195.0 | 348x123 | 24 |
| tip | smart-match-partial | MIN_DESKTOP 1360x740 | 1496 / 650 (+846) | +473 | 211.4 | 221x138 | 24 |
| tip | smart-match-partial | LAPTOP 1440x900 | 1495 / 810 (+685) | +0 | 187.5 | 383x128 | 24 |
| tip | smart-match-partial | OWNER_DESK 1760x1125 | 1424 / 1035 (+389) | +0 | 257.5 | 348x186 | 24 |
| tip | smart-match-partial | OWNER_SCREENSHOT 1760x990 | 1424 / 900 (+524) | +0 | 195.0 | 348x123 | 24 |
| tip | auto-gain-staging-on | MIN_DESKTOP 1360x740 | 1467 / 650 (+817) | +473 | 211.4 | 221x138 | 23 |
| tip | auto-gain-staging-on | LAPTOP 1440x900 | 1466 / 810 (+656) | +0 | 187.5 | 383x128 | 23 |
| tip | auto-gain-staging-on | OWNER_DESK 1760x1125 | 1437 / 1035 (+402) | +0 | 257.5 | 348x186 | 23 |
| tip | auto-gain-staging-on | OWNER_SCREENSHOT 1760x990 | 1437 / 900 (+537) | +0 | 195.0 | 348x123 | 23 |
| tip | auto-gain-staging-stopped | MIN_DESKTOP 1360x740 | 1467 / 650 (+817) | +473 | 211.4 | 221x138 | 23 |
| tip | auto-gain-staging-stopped | LAPTOP 1440x900 | 1466 / 810 (+656) | +0 | 187.5 | 383x128 | 23 |
| tip | auto-gain-staging-stopped | OWNER_DESK 1760x1125 | 1437 / 1035 (+402) | +0 | 257.5 | 348x186 | 23 |
| tip | auto-gain-staging-stopped | OWNER_SCREENSHOT 1760x990 | 1437 / 900 (+537) | +0 | 195.0 | 348x123 | 23 |

## What the numbers say

- At the console sizes (LAPTOP, OWNER_DESK, OWNER_SCREENSHOT) the deck's
  height is set by the console grid, not by its content, and is the same on
  main and the tip. The risk there is content cut off inside the deck, not a
  taller deck; the measurement records each deck cell's cut-off too (main
  already cuts the Intensity caption by 5.6 px at 1760×990).
- At MIN_DESKTOP the console flows and the workspace scrolls 473 px on main;
  the deck's height there follows its content.
- The tip's rail is 345 px (Track) and 150 px (Album) taller than main's at
  1760 wide, and up to 402 px taller with Smart Match partial or gain staging
  on. That is the scroll the owner reported.

## Checkpoint L-B: the branch against main

From the full `npm run verify:headless` run at Checkpoint L-B, rerun after
the Smart Match header control's restyle and the deck tidy-ups (0 failures;
no number changed), raw per-state numbers in
[branch-checkpoint-lb.json](branch-checkpoint-lb.json).
Each size covers the 13 states the plan names: idle; Smart Match measuring
(held), on, switched off, partial and at amount 0; gain staging measuring
(held), on and settled, stopped at the clean limit and on Reach target; both
in use; the popover open and closed; Album with both disabled. Every value is
the same in all 13 states.

| Size | States | Rail scroll / view (R1) | Rail overflow (R2) | Workspace overflow (R2) | Deck (R3) | EQ plot (L6) |
| --- | --- | --- | --- | --- | --- | --- |
| 1360x740 | 13 | 1051/650 (main track 1051/650) | +401 (main +401) | +473 (main +473) | 211.4 (main 211.4) | 221x138 (main 221x138) |
| 1440x900 | 13 | 1050/810 (main track 1050/810) | +240 (main +240) | +0 (main +0) | 187.5 (main 187.5) | 293x128 (main 383x128) |
| 1760x1125 | 13 | 1035/1035 (main track 1035/1035) | +0 (main +0) | +0 (main +0) | 257.5 (main 257.5) | 328x186 (main 348x186) |
| 1760x990 | 13 | 1035/900 (main track 1035/900) | +135 (main +135) | +0 (main +0) | 195.0 (main 195.0) | 328x123 (main 348x123) |

The EQ plot is narrower at 1440 and 1760 because Loudness Target takes up to
240 px from it (L6); its height is unchanged and it stays above 280 px. At
1360×740 neither changes.

## Since-beta verification V11: the shortest console height

At 1700 px wide and up and 820 to 869 px tall the deck sits at its 145 px
floor (up to about 169 px) and the gain staging line was hidden while on.
Main's numbers at 1760×820 and 1920×820 were added to
[main-5a18eaf.json](main-5a18eaf.json) (same main build, re-served; a
recheck at 1760×990 matched the recorded numbers). The branch's are in
[branch-v11-console-short.json](branch-v11-console-short.json), and both
sizes are now in the headless layout gate, all 13 states each.

| Size | Rail scroll / view (R1) | Rail overflow (R2) | Workspace (R2) | Deck (R3) | EQ plot (L6) | Cut off: Intensity, Tone Shape, EQ + Loudness |
| --- | --- | --- | --- | --- | --- | --- |
| 1760x820 | 1051/730 (main 1051/730) | +321 (main +321) | +0 (main +0) | 145.0 (main 145.0) | 482x79 (main 552x79) | 37.2, 5.2, 0 (main 37.2, 5.2, 0) |
| 1920x820 | 1051/730 (main 1051/730) | +321 (main +321) | +0 (main +0) | 145.0 (main 145.0) | 642x79 (main 712x79) | 37.2, 5.2, 0 (main 37.2, 5.2, 0) |

- The Intensity caption cut (37.2 px) and Tone Shape's values (5.2 px) are
  main's own at these sizes: pre-existing, left as they are.
- Before the fix the branch's gain staging tabs ran 7.8 px past the deck's
  inner edge and no line showed; the gate now fails on that build (L5, R3).
- With the fix (the Loudness Target header on one row in that band) one line
  shows at every console size from 1360 px wide; only 1280×820, below the
  supported width, has none.
