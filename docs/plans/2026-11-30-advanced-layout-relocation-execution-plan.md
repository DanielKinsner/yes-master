# Advanced layout relocation: execution plan

Date: 2026-11-30. Written by the planning session after the owner's first look
at the test build. It follows the
[Smart Match plan](2026-11-24-smart-match-execution-plan.md) and the
[auto gain staging plan](2026-11-24-auto-gain-staging-execution-plan.md); it
changes where their Advanced controls sit, and nothing about how they sound.

**Drift rule.** If this plan contradicts the current code or documents, verify
reality, follow reality, and note the discrepancy in the deviation log. Do not
invent a new decision.

## The problem, in plain words

Both new features were added to the Advanced right rail. The rail was already
full, so it now scrolls: Per-band Compressor and Delivery Format sit below the
fold at the owner's normal window size. The owner had worked to avoid exactly
that, and asked for it to be fixed. He approved the direction below from a
mockup on 2026-11-30.

## The design, in plain words

Each control moves next to the thing it changes, and the right rail goes back
to what it was before either feature existed.

- **Auto gain staging** moves into the **Loudness Target** block of the bottom
  deck, under the loudness profile select.
- **Smart Match** moves into the **Equalizer** block of the bottom deck: a
  compact pill in the Equalizer header that opens a popover holding today's
  card, and the per-band gap and correction drawn on the EQ graph itself.
- **Standard is not touched.** Its Smart Match row stays as it is.

## Decisions locked

| # | Decision | Consequence |
| --- | --- | --- |
| L1 | The right rail carries no Smart Match or auto gain staging element in Advanced, in Track or Album. | `SmartMatchCard` and the `ags-block` leave `AdvancedPanel`. The rail's cards and order are exactly main's. |
| L2 | Auto gain staging lives in the Loudness Target block (`LoudnessTarget` in `src/App.tsx`), below the profile select, after a hairline. | Head row: label, Beta tag, switch. Then the status line. Then the Clean / Reach target tabs while `view.showPriority` is true. |
| L3 | When the switch is off, its long explanatory sentence is not shown as visible text. | It stays in the DOM for assistive technology and is the head row's hover and keyboard-focus tooltip. The visible off state is one row. |
| L4 | The words "Loudness priority" are not shown as visible text. | They remain the radiogroup's accessible name. The two tabs stay visible. |
| L5 | The status line never makes the deck taller. | When it does not fit, it clamps with an ellipsis; the full text is always available on hover, on keyboard focus and to assistive technology. |
| L6 | The Loudness Target column may take width from the Equalizer, up to 240 px wide. | The Equalizer plot never gets narrower than its existing 280 px minimum. |
| L7 | The Advanced Controls card's reset no longer turns auto gain staging off. | The switch is no longer in that card. "Reset all" and the return to Standard still turn it off (`src/lib/standard-managed.ts` is unchanged). The Equalizer's reset touches neither feature. |
| L8 | Smart Match in Advanced is a pill in the Equalizer header, between the `EQUALIZER` label and the reset button. | The pill keeps `id="jump-smart-match"`. Its states are in "Smart Match pill" below. |
| L9 | Clicking the pill opens a popover that holds today's Advanced card unchanged: the row, the six-band table, the Match amount field and both captions. | Nothing the card showed is lost. The popover costs no layout height. With no reference chosen, the popover is where "Choose reference…" lives. |
| L10 | The per-band gap and correction are also drawn on the compact EQ graph. | Outline bar: the gap. Solid bar: the correction. Same numbers as the table, on the plot's own dB scale and the six bands' real frequency edges. |
| L11 | One new string is approved: `On the graph, the outline is the gap and the solid bar is what was closed.` | It is a third caption inside the popover, under the table. No other new visible string. |
| L12 | In Album, both controls stay visible and disabled, as today. | Their existing Album sentences become tooltips and assistive text, not visible lines. |
| L13 | The work happens on a new branch and worktree stacked on `claude/auto-gain-staging-bf8b35`. | The owner is running the test build from the gain-staging worktree; editing it would hot-reload his app mid-test. Do not edit that worktree or the Smart Match worktree. |
| L14 | Checkpoints are graded by the planning session. The final look is the owner's. | Stop at each checkpoint with screenshots. |

### Smart Match pill

| State | What the pill shows |
| --- | --- |
| No reference | `Smart Match` and the Beta tag. |
| Reference on | The reference name (the existing `displayReferenceName`), then the amount as a percentage, in the on styling. |
| Switched off | The same, in the off styling. |
| Measuring | The existing busy treatment; `aria-busy`. |
| Partial match | The reference-on pill with the existing partial marking. |
| Album | Disabled. |

In every state the existing result line is the pill's tooltip and its
described-by text, and stays an `aria-live="polite"` status, so a screen
reader hears what it hears today.

### Graph bars

- Drawn only in the compact EQ panel inside the deck, under the curve and the
  nodes, with `pointer-events: none`. Dragging nodes behaves exactly as today.
- Cuts use `--eq-cut`, boosts use `--eq-boost`.
- Outline bars show whenever the track and the reference both have a profile
  and the surface is not Album. Solid bars show only while Smart Match is on.
  Switched off: outlines only, dimmed.
- A bar that would leave the plot is clamped at the plot edge.
- A capped band keeps a visible cap mark at the bar's end.
- The correction's value is printed by its bar when it is at least 0.05 dB,
  at no less than 11 px.
- **Invariant:** the bars' band edges are the six-band meter's edges. Take
  them from the code's source of truth (`analysis.rs`, about
  20 / 80 / 250 / 800 / 2500 / 6500 / 16000 Hz), not from this sentence.

## Gates

Measure with the headless harness (`scripts/verify-app-headless.mjs`) at three
window sizes: `MIN_DESKTOP` 1360×740, `LAPTOP` 1440×900, and a new
`OWNER_DESK` 1760×990 (the owner's working size, read from his screenshot).

**States to cover:** Smart Match with no reference, on, switched off, partial
and measuring; auto gain staging off, on and settled, stopped at the clean
limit, Reach target, and measuring; Album with both disabled; the popover
open and closed.

| Gate | Requirement |
| --- | --- |
| **R1** Rail restored | In Advanced, Track and Album, the rail has no `.smart-match-*` or `.ags-*` element, and its scroll height at each size equals main's within 1 px. |
| **R2** No new scroll | At `OWNER_DESK` and `LAPTOP`, in every state, neither the rail nor the workspace scrolls vertically further than main does at that size. |
| **R3** Deck never jumps | At each size the deck (`.knobs-row`) has one height across every state. At `OWNER_DESK` and `LAPTOP` that height equals main's within 1 px. At `MIN_DESKTOP`, where Advanced already scrolls, it may exceed main's by at most 24 px. |
| **R4** Nothing lost | Every control and sentence the two rail blocks offered is reachable: the gain staging switch, line and tabs in the deck; the Smart Match row, table, amount and captions in the popover. |
| **R5** Truthful bars | The bars are drawn from the same `view.bands` numbers as the table. A unit test pins bar geometry against known values, including a capped band and a clamped one. |
| **R6** Popover | Opens on click, Enter and Space; closes on Escape, an outside click and focus leaving it; returns focus to the pill; sits fully inside the window at all three sizes; is not clipped by the deck. |
| **R7** Accessibility | `axe` passes in the new scenarios. The gain staging status and the Smart Match result line are announced as they are today. |
| **R8** Standard unchanged | Standard's Smart Match scenarios pass unmodified. |
| **R9** No engine change | `git diff` shows no change under `src-tauri/`, in `src/bindings.ts` or in the try-it engine. |

Main's numbers come from the main checkout at
`C:\Users\SM - Dan\Documents\GitHub\yes-master` (read it; change nothing
there). If main itself scrolls at 1760×990, use the smallest height at 1760
wide where it does not, and say so.

## Lanes

**Owner lane.** The final look at the new layout, from the new worktree, at
his own window size. His listening test of auto gain staging is separate and
does not wait on this work.

**Executor lane.** Everything below.

## Slices

Per-slice checks are a floor, not a ceiling. After each slice, re-read the
conditional rules in `CLAUDE.md` and `docs/TESTING.md` against the actual
diff and run what they require. Commit each slice on its own.

### Slice 0: preflight and baselines (no product change)

1. Confirm the new branch starts at `dbd28c5` or later on
   `claude/auto-gain-staging-bf8b35`, and the tree is clean.
2. Add the `OWNER_DESK` size to the harness.
3. Record, for main and for the branch tip, at the three sizes: the rail's and
   the workspace's scroll extents, and the deck's height. Save the numbers
   under `docs/reviews/evidence/2026-11-30-advanced-layout/`.

### Slice 1: auto gain staging into the Loudness Target block

- Move the row out of `AdvancedControlsCard` (`src/components/AdvancedPanel.tsx`)
  and render it from `LoudnessTarget` (`src/App.tsx`), passing the view and
  actions down through `Macros`. Apply L2 to L7 and L12.
- Update the tests that pin the old place and the old reset
  (`src/App.compressor-mode.test.tsx` and any other the search finds) to the
  new contract. Do not delete an assertion without replacing it.
- Add tests: the off state shows one row and keeps the sentence for assistive
  technology; the card reset leaves the switch alone; "Reset all" still turns
  it off.
- Check: `npm test`, `npm run build`.

### Slice 2: Smart Match pill and popover

- Remove `SmartMatchCard` from the rail. Add the pill to
  `.equalizer-block-head` and the popover holding the card's content (L8, L9,
  L11, L12). Reuse an existing in-repo overlay pattern; add no dependency.
- Update `src/components/SmartMatchRow.test.tsx` and add tests for each pill
  state and for R6.
- Check: `npm test`, `npm run build`.

### Checkpoint L-A

Stop. Report with screenshots at the three sizes for: both idle; both in use;
the popover open; Album. Include the measured numbers for R1 to R3 so far.
Do not push or merge.

### Slice 3: graph bars

- Draw the bars in `src/components/VisualEqPanel.tsx` (compact mode), using
  its own `freqToX` and `dbToY` (L10, "Graph bars").
- Tests for R5.
- Check: `npm test`, `npm run build`.

### Slice 4: harness, captures, documents

- Rewrite the Advanced Smart Match and auto gain staging scenarios in
  `scripts/verify-app-headless.mjs` for the new places, add the R1 to R3 and
  R6 assertions, and run them at all three sizes.
- `npm run verify:headless`, then `npm run verify:landing-assets`. If it asks
  for new scripted captures, run `npm run capture:landing`. Never touch the
  owner's plates.
- Documents: `docs/APP_BEHAVIOR.md` and `docs/PRODUCT.md` (every sentence that
  says where these controls are; search, do not trust a list),
  `docs/TESTING.md` if scenario names changed, `docs/CHANGELOG.md`,
  `docs/OPEN_THREADS_AND_DECISIONS.md`, and this plan's execution status.

### Checkpoint L-B

Stop. Report in the usual shape: the gate table with numbers, the lanes run,
screenshots at the three sizes for the states above, and the deviation log.
Do not push or merge.

## Do not touch

- Anything under `src-tauri/`, `src/bindings.ts`, the try-it engine, and every
  golden or snapshot reference.
- Every existing visible string. The only new one is L11's.
- The Standard view, and Standard's Smart Match row.
- The rail's existing cards, beyond removing the two blocks.
- How EQ nodes are dragged, hit-tested and reset.
- The owner's landing plates, `vercel.json`, release workflows, version
  numbers.
- The `claude/auto-gain-staging-bf8b35` and `claude/smart-balance-2e58b2`
  worktrees, the main checkout, and `main`.

## Stop and ask

Stop only for these. Otherwise execute without asking.

1. R2 or R3 cannot be met without making the EQ plot shorter than it is
   today, hiding a control, or adding visible text. Report the measured
   trade-off and the best option; the point of this work is that the owner's
   window does not scroll, so do not trade one scroll for another.
2. The landing gate asks for the owner's plates.
3. A change under `src-tauri/` or to the bindings turns out to be needed.
4. A golden, snapshot or fingerprint reference would have to change.
5. Anything in Standard would have to change.

## Deviation log

At each checkpoint, list where this plan was unclear or wrong and what you
did: every judgment call, every claim here that did not match the code, and
every change that reached beyond its slice.

1. **Slice 0, the owner's size.** Main's right rail already scrolls 135 px at
   1760×990 in the preview (Delivery Format sits under the fold). Following
   the plan's rule, `OWNER_DESK` is the smallest 1760-wide height where main
   does not scroll: 1760×1125, found by a one-pixel sweep (Track and Album
   agree). 1760×990 is still measured, as `OWNER_SCREENSHOT`, and R2/R3 are
   checked there against main's own numbers, so the owner's literal size is
   not dropped. The preview's compressor card carries the low-LRA advisory
   and the resolved-compression lines; a real song without that advisory may
   fit at 990 natively.
2. **Slice 0, what "the deck never jumps" means at the console sizes.** At
   LAPTOP and both 1760 sizes the deck's height comes from the console grid
   (`.track-master-console` rows), not from its content, so it cannot grow;
   content that does not fit is cut off by the deck's `overflow: hidden`
   instead. The measurement therefore also records, per deck cell, how far
   any content reaches past the deck's inner bottom edge, and R3 is read as
   "same height and nothing new cut off". Main already cuts the Intensity
   caption by 5.6 px at 1760×990; that is pre-existing and left alone.

## Parking lot

Not in this plan:

- Turning either feature on by default, and merging anything to `main`.
- Showing the gain staging values on the signal-chain strip.
- Any change to Standard's layout.
- Adapt's tone triggers, and the limiter versus final-peak-check mismatch.

## Execution status

Executor: an Opus session in worktree `advanced-layout-06d0cc`, branch
`claude/advanced-layout-06d0cc`, cut from `d9002f6`.

- **Slice 0: done.** The branch starts at `d9002f6` (after `dbd28c5`), clean.
  `OWNER_DESK` and `OWNER_SCREENSHOT` are in the harness;
  `scripts/measure-advanced-layout.mjs` records the rail, workspace and deck
  extents; main's and the tip's numbers are in
  [the evidence folder](../reviews/evidence/2026-11-30-advanced-layout/README.md).
  Main's rail already scrolls at 1760×990, so `OWNER_DESK` is 1760×1125 (see
  the deviation log, entry 1).
