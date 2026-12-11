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
| L5 | The status line never makes the deck taller. | When it does not fit, it clamps with an ellipsis; the full text is always available on hover, on keyboard focus and to assistive technology. (2026-12-08: the compare-by-ear hint follows the status line under the same rule. It never takes a line the status line needs: it is drawn when a whole line is left over, counted against a two-line status, and is otherwise in the tooltip, which then opens on the switch's hover and focus.) |
| L6 | The Loudness Target column may take width from the Equalizer, up to 240 px wide. | The Equalizer plot never gets narrower than its existing 280 px minimum. |
| L7 | The Advanced Controls card's reset no longer turns auto gain staging off. | The switch is no longer in that card. "Reset all" and the return to Standard still turn it off (`src/lib/standard-managed.ts` is unchanged). The Equalizer's reset touches neither feature. |
| L8 | Smart Match in Advanced is a pill in the Equalizer header, between the `EQUALIZER` label and the reset button. | The pill keeps `id="jump-smart-match"`. Its states are in "Smart Match pill" below. |
| L9 | Clicking the pill opens a popover that holds today's Advanced card unchanged: the row, the six-band table, the Match amount field and both captions. | Nothing the card showed is lost. The popover costs no layout height. With no reference chosen, the popover is where "Choose reference…" lives. |
| L10 | The per-band gap and correction are also drawn on the compact EQ graph. | Outline bar: the gap. Solid bar: the correction. Same numbers as the table, on the plot's own dB scale and the six bands' real frequency edges. |
| L11 | One new string is approved: `On the graph, the outline is the gap and the solid bar is what was closed.` | It is a third caption inside the popover, under the table. A second, `Match`, was approved at Checkpoint L-A (see the pill table). No other new visible string. |
| L12 | In Album, both controls stay visible and disabled, as today. | Their existing Album sentences become tooltips and assistive text, not visible lines. |
| L13 | The work happens on a new branch and worktree stacked on `claude/auto-gain-staging-bf8b35`. | The owner is running the test build from the gain-staging worktree; editing it would hot-reload his app mid-test. Do not edit that worktree or the Smart Match worktree. |
| L14 | Checkpoints are graded by the planning session. The final look is the owner's. | Stop at each checkpoint with screenshots. |

### Smart Match pill

Restyled after the owner's look at the live build (planning ruling,
2026-11-30): the control is now a flat header button, a sibling of the Auto
gain staging head row — no border at rest, the deck's control radius, the
icon-button hover and focus treatment, a state dot, the label in the gain
staging label's exact type with the same Beta tag, and with a reference the
name and amount in normal case, dimmer than the label. A narrow header drops
the Beta tag, then the name, then shortens the label to `MATCH`; the amount
stays; the accessible name never changes. Its tooltip sits above the header.
The table below is the original one, with the dot standing in for the old
on, off, partial and busy styling.

| State | What the pill shows |
| --- | --- |
| No reference | `Smart Match` and the Beta tag. |
| Reference on | The label, then the reference name (the existing `displayReferenceName`, shortened to fit), then the amount as a percentage; the accent dot. (A dim `Match` prefix added at Checkpoint L-A was replaced by the restyle; `Match` survives only as the narrow-width label.) |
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
  at no less than 11 px, and only where it fits inside that band's width
  without touching its neighbour (ruling at Checkpoint L-A: the plot is
  221 px wide at 1360×740); the bar itself always shows.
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
| **R1** Rail restored | In Advanced, Track and Album, the rail has no `.smart-match-*` or `.ags-*` element, and its scroll height at each size equals main's within 1 px. (Amended 2026-12-08: main's numbers are a Windows measurement, and where the rail scrolls its height follows the platform's fonts. On Windows the verifier still asks for equal within 1 px. On any other platform, such as the Linux CI job, it asks only that the rail is not taller than main's.) |
| **R2** No new scroll | At `OWNER_DESK` and `LAPTOP`, in every state, neither the rail nor the workspace scrolls vertically further than main does at that size. |
| **R3** Deck never jumps | At each size the deck (`.knobs-row`) has one height across every state. At `OWNER_DESK` and `LAPTOP` that height equals main's within 1 px. At `MIN_DESKTOP`, where Advanced already scrolls, it may exceed main's by at most 24 px. |
| **R4** Nothing lost | Every control and sentence the two rail blocks offered is reachable: the gain staging switch, line and tabs in the deck; the Smart Match row, table, amount and captions in the popover. |
| **R5** Truthful bars | The bars are drawn from the same `view.bands` numbers as the table. A unit test pins bar geometry against known values, including a capped band and a clamped one. |
| **R6** Popover | Opens on click and Enter; closes on Escape, an outside click and focus leaving it; returns focus to the pill; sits fully inside the window at all three sizes; is not clipped by the deck. (Amended at Checkpoint L-A: this plan said Space too, which was wrong; Space is play/pause on every button by the owner's 2026-08-25 decision.) |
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
3. **Slice 1, how L6 is built.** "The Equalizer plot never gets narrower than
   its existing 280 px minimum" is read as the plot (the SVG) staying at
   least 280 px, so the Equalizer block keeps at least 298 px (the compact
   panel adds 18 px of padding and border). The Equalizer and Loudness
   Target now share one grid column (a new `.deck-tone-target` wrapper in
   `Macros`): the Equalizer's basis is 298 px or, where the deck cannot
   afford that beside Loudness Target's old width, exactly its old width.
   Result: where the plot had width to spare, Loudness Target is 240 px
   (LAPTOP and both 1760 sizes, plot 293 and 328 px); where it had none
   (MIN_DESKTOP, plot 221 px), both keep their old widths exactly. At ≥1700×960
   the Equalizer's old 360 px floor drops to 298 px to make room, as L6
   allows.
4. **Slice 1, the block's look (owner's call).** With the row in it, the
   Loudness Target label, number and select sit at the top of the block
   (they were centred), and the Clean / Reach target tabs sit on its floor,
   so switching gain staging on or off never moves the select or the tabs.
5. **Slice 1, L5 in short windows.** The status line shows only whole lines
   that fit (two at LAPTOP and 1760×990, one at 1440×820). Below one whole
   line, the line leaves the layout and its text stays in the tooltip and
   for assistive technology. *Corrected after the since-beta verification
   (V11):* this entry said that happened only below the supported console
   sizes, which was wrong. At 1700 px wide and up and 820 to 869 px tall
   (the deck at its 145 px floor up to about 169 px), all console sizes, the
   line was hidden while on. The fix is deviation 19. After it, the only
   console size without a line is 1280×820, below the supported 1360 px
   width (the block is 150 px wide there).
6. **Slices 1 and 2, keyboard reach in Album.** A disabled switch and a
   disabled pill cannot take focus, so their Album sentences (now tooltips,
   L12) would be unreachable by keyboard. The gain staging head row and the
   pill's anchor take focus in Album instead, the pattern the Width slider's
   tooltip anchor already uses. The disabled switch's native `title` gave way
   to the same tooltip, so it does not show twice.
7. **Slice 2, the popover lives in a portal.** `.console-controls` keeps an
   identity transform after its entrance animation (`console-rise`, fill
   `both`), which makes it the containing block of any fixed element inside
   it, with `overflow: hidden`: an in-place popover was offset and clipped.
   Rather than change that app-wide animation, the popover is portalled to
   the end of `<body>`. Tab order is kept by hand: pill, the popover's
   controls, then the control after the pill (Shift+Tab from the first goes
   back to the pill). Checked in Chromium at 1440×900.
8. **Slice 2, R6 and Space (drift rule).** R6 says the popover opens on
   click, Enter and Space. In this app Space is play/pause on every button,
   by owner decision (2026-08-25, `useTrackMaster.ts`; only checkboxes,
   radios and modal dialogs are exempt). Following the drift rule, the pill
   keeps that rule: it opens on click and Enter, and Space plays or pauses
   as on every other button. **Ruled at Checkpoint L-A:** keep play/pause;
   the plan was wrong and R6 is amended to click and Enter.
9. **Slices 1 to 3, the landing gate.** Every component edit changes the
   landing capture digest, so `verify:landing-assets` (and the one `npm test`
   case that runs it) reads "stale" until Slice 4's `npm run capture:landing`,
   in the plan's order. Nothing else fails. `AutoGainStagingRow.tsx` was
   missing from `CAPTURE_INPUTS` since the gain staging branch; it and the
   new `SmartMatchPill.tsx` are now listed.
10. **Slice 2, one live status.** The popover shows the card's result line as
    plain text (`SmartMatchRow live={false}`); the pill's always-mounted
    status is the one live region, so a change is announced once whether the
    popover is open or not. The pill's accessible name is "Smart Match, <full
    reference name>, <amount>%", built from existing strings; it is not
    visible text. The card's root lost its rail classes and the jump anchor
    (both now on the pill).
11. **Slice 3, the bars' details.** A capped band's amber cap mark gets a
    dark halo and overhangs the bar slightly: amber on an amber (cut) bar
    was invisible. The fit test for a printed value uses 0.6 em per
    character, a conservative estimate of the UI font's figures. The top
    band edge follows the song's sample rate (min(Nyquist, 16 kHz)), as the
    meter's does; for 32 kHz and up it is 16 kHz.
12. **After L-A, Escape while focus is on the page.** The Match amount's
    number box blurs itself on Enter, so for a moment focus is on `<body>`
    and an Escape reached nothing. A window-level listener, as SourceInsight
    has, now closes the popover in that case (only when focus is on the page
    itself) and returns focus to the pill.
13. **Slice 4, the measuring hold (ruling 7).** The hold lives only in the
    harness: Playwright rewrites the browser-only preview-mock chunk in
    transit so its exported `mockInvoke` waits while
    `globalThis.__previewHold` names a command. Nothing in the app, the
    mock's source or any build changes; if the chunk's export changes shape
    the hold fails loudly.
14. **Slice 4, harness conveniences.** `--only label[,label]` runs chosen
    scenarios for development and skips the coverage matrices, so a
    filtered run cannot stand in for the lane. The state walk for Track
    starts from the `smart-match-none` preview state, the clean seed whose
    reference pick resolves in the mock. The popover's hit test samples
    points 8 px inside its 10 px rounded corners (a point in a cut-away
    corner is not part of it). The rewritten Advanced scenarios also run at
    `OWNER_DESK`.
15. **Housekeeping.** A line-ending-only change to `src-tauri/Cargo.toml`
    appeared in this worktree at 10:51 (not from this work; no content
    change); it was restored with `git checkout`, so R9 stays clean.
16. **Restyle, how it is built.** The Beta tag sits inside the label, as in
    the gain staging head row, so it renders in the same caps. The label and
    Beta rules are grouped with the gain staging ones, so the two cannot
    drift; the harness compares their computed type. The measuring dot uses
    the session dot's existing `busy-pulse` throb on a warm ring, with the old
    pill's fade and progress cursor. The narrow-header levels are measured
    (`data-fit`, written to the DOM, never by React) against the header's
    grid-given width: at 1760 wide a reference drops only the Beta tag, at
    1440×900 also the name, at 1360×740 the label shortens to `MATCH`. The
    name keeps at least 3 rem before it is dropped. The accessible name
    without a reference is now explicit, "Smart Match Beta", the name the old
    pill's content gave. The tooltip is portalled and fixed above the header:
    above the header is outside the deck, which clips its content.
17. **Restyle, tidy-ups in the deck.** (a) With the gain staging row under
    it, the profile select spans the Loudness Target block, so the select,
    the hairline, the row and the tabs share both edges (the select stopped
    at 220 px inside the 240 px block). (b) The hairline gets equal space
    above and below (0.35 rem each; it was 0.35 above, 0.3 below). Nothing
    else in the deck looked inconsistent; nothing outside the deck changed,
    and the deck's height did not change.
18. **Restyle, the harness.** State checks read the dot (`data-dot`) instead
    of the old pill classes; `headerControlCheck` pins the ruling in the
    idle, both-in-use, switched-off and partial states at all four sizes.
19. **Since-beta V11, one status line at the shortest console height.** At
    1700 px wide and up and 820 to 869 px tall the deck is at its 145 px
    floor (to about 169 px), and the gain staging slot had 33 px for an
    18 px head row and 19 to 21 px of tabs: no line, the tabs 7.8 px past
    the deck's inner edge. One line (13.7 px and a gap) cannot come from
    tightening the slot alone without squeezing the tabs below a usable
    size. The fix, in that band only (`min-width: 1700px`, 820 to 959 px
    tall, the band where the console's base rule sets the deck's floor):
    with the gain staging row present, off or on, the block's
    `LOUDNESS TARGET` label and the loudness number share one header row,
    as the Equalizer's label and its control do; the number drops from
    1.55 rem to 1.2 rem so `-23.0 LUFS` fits beside the label in 240 px;
    the block's gaps go from 0.35 to 0.3 rem, the slot's from 0.2 to
    0.15 rem, and the tab tray's padding from 2 to 1 px. That leaves 15.2 px
    for the line at 820 tall (13.7 needed). Off or on, so the switch never
    moves the block's top half. A judgment call: it changes how main's
    Loudness Target header looks in that band, in Advanced only. Deck
    height, rail and workspace equal main's at 1760×820 and 1920×820, now
    in the headless gate (all 13 states). Main cuts the Intensity caption
    by 37.2 px and Tone Shape's values by 5.2 px there too: pre-existing,
    left as they are. Only 1280×820, below the supported 1360 px width,
    still shows no line (the block is 150 px wide).
20. **Since-beta V3, the receipt line.** The engine (read, not changed)
    produces four cases: settings that never carried the switch get no
    field at all (`gain_staging::receipt_digest` returns `None`); stored
    and off, or on but inert, gives `Auto gain staging: off`; on gives the
    gains line; a clean-limit or peak-check stop appends its suffix, and
    only then is `auto_gain_staging_target_lufs` sent. So ruling 2 holds by
    rendering the field only when present; the card adds no check of its
    own against the current settings, which may have changed since the
    export. The `Reached … of ….` sentence comes from one helper,
    `reachedSentence`, that the Advanced line's stop lines now use too, so
    the two cannot format the numbers differently; it reads the delivered
    loudness from the payload (`lufs_integrated`). The second line sits
    0.1 rem under the first so the two read as one entry.
21. **Since-beta V5, where the keys stop.** The radios handle their own
    keys and stop them there (`preventDefault` and `stopPropagation`), so
    the transport handlers on `window` never see Space or an arrow from the
    group; the shared shortcut rules were not widened, so A, L and Home
    still reach the transport from a radio, and modified keys (Ctrl/Cmd+Z)
    pass through. Shift+arrow is consumed too (it would seek 30 s). Enter is
    the button's own click. A harness check drives the radios against the
    real transport and fails on the previous build.
22. **Since-beta V8, per-song picks.** The per-song part was a small change,
    so it is done: the newest pick per song is a map from song to a
    sequence number, and "measuring" is a set of songs, so two songs can
    measure at once and each shows its own state. `updateSettings` takes a
    `trackSettings` option that writes the song's own Track settings
    whatever mode shows; while that song follows the Album settings the
    edit is not pushed to the live chain (Album audition plays the Album
    settings). Removing the reference still supersedes that song's pick. A
    pick whose song was removed is dropped (and its measuring state
    cleared).
23. **Since-beta V9, which readouts wait.** The check is on the readout's
    state, not on whether it is held: with the switch on, an amount above
    0 and Track showing, a `switched_off`, `zero_amount` or
    `album_disabled` readout can only be a held one. The wait respects a
    track with no six-band profile (that line instead of the waiting one).
    While waiting there are no bars on the graph.
24. **Since-beta V10, what counts as failed.** The readout command answers
    `null`, not an error, when a request is superseded or cancelled
    (`audio.rs`, read only), so the hook treats a rejection as a real
    failure for the current settings and stores the existing `unusable`
    readout state for that song. The warning is still logged. The next
    settings change measures again, as before. The loaded Mastered song's
    live line still takes precedence when it is playing.

## Parking lot

Not in this plan:

- Turning either feature on by default, and merging anything to `main`.
- Showing the gain staging values on the signal-chain strip.
- Any change to Standard's layout.
- Adapt's tone triggers, and the limiter versus final-peak-check mismatch.
- The compressor-mode tabs (`role="tab"`, on `main`) have the same key gap
  the Loudness priority radios had before V5: no arrow keys, every tab its
  own Tab stop, Space plays the song. The radios were fixed (since-beta
  verification V5); the tabs were left as `main` has them.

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
- **Slice 1: done** (`55e12fd`). Auto gain staging sits in Loudness Target;
  the rail's Advanced Controls card is main's again.
- **Slice 2: done** (`ae30565`, opacity fix `2744115`). Smart Match is a
  pill in the Equalizer header with the card in a popover;
  `AdvancedPanel.tsx` is byte-identical to main's.
- **Checkpoint L-A: passed** (graded by the planning session, 2026-11-30;
  rulings: Space stays play/pause and R6 is amended; `OWNER_DESK` 1760×1125,
  the portal and the top-aligned, 240 px Loudness Target block accepted; the
  pill gains a dim `Match`; bar values print only where they fit; a
  measuring hold must be test-only). Report: R1 to R3 hold at all four
  sizes in the idle, in-use, popover-open and Album states (numbers in the
  checkpoint report). `npm test` passes except the landing-asset staleness
  gate, which the Slice 4 recapture clears (entry 9).
- **After L-A** (`660d777`, `340fab7`): the pill's dim `Match` (ruling 5);
  Escape closes the popover even while focus is momentarily on the page
  (entry 12).
- **Slice 3: done** (`65fed15`). The bars on the deck's EQ graph, pinned
  by `VisualEqPanel.bars.test.tsx` (geometry with a capped and a clamped
  band, the edges against `analysis.rs` and `smart_match.rs`) and an App
  test that the graph and the table show the same numbers (R5).
- **Slice 4: done** (`eb00e86` harness, `6779123` landing recapture, then
  the documents). The Advanced Smart Match and gain staging scenarios are
  rewritten for the new places; the `advanced-layout-*` scenarios gate R1
  to R4, R6 and R7 in every named state at the four sizes. `npm test`
  1052/1052, `npm run build`, `npm run verify:landing-assets` and
  `npm run verify:headless` pass.
- **After the owner's look** (`42f4511` restyle, `21680f2` tidy-ups,
  `2c44b6c` harness checks, then a landing recapture): the Smart Match header
  control restyled as the gain staging row's sibling (deviation log 16 to
  18). R1 to R3 unchanged; the lanes were rerun.
- **Checkpoint L-B: passed** (graded by the planning session, 2026-11-30,
  at `1f55b21`). The planning session viewed the header and bar screenshots
  at the four sizes, confirmed the footprint (no file under `src-tauri`
  changed; `AdvancedPanel.tsx` byte-identical to main's) and re-ran
  `npm test` itself: 96 files, 1059 passed. The branch is pushed as a
  backup with deployments disabled for it in `vercel.json`; nothing is
  merged to `main`.
- **Independent verification after L-B** (2026-11-30): five Opus testers ran
  everything added since the 0.9.2 beta, with a second agent on each
  serious finding
  ([note](../reviews/2026-11-30-since-beta-verification.md)). For this
  plan's work: R1 to R3 matched main's numbers in all 13 states at all four
  sizes, the popover met R6 at eight window sizes, and the locked copy
  matched byte for byte. Open from it, not yet fixed: the priority radios
  ignore Space and the arrow keys (V5); the gain staging status line is
  hidden entirely at 1720 to 1920 wide and 820 tall, which is a console
  size, so deviation log entry 5 understates it (V11); the export receipt
  card does not show the gain staging line (V3, a gap from the gain
  staging plan's Slice 6).
- **Since-beta interface fixes: done, stopped for grading** (owner's go,
  2026-11-30, with the planning session's rulings; deviation log 19 to 24).
  V3 the receipt shows the gain staging line and, when the drive stopped
  short, the target (`d7aa3d3`). V5 the Loudness priority radios are a radio
  group (`24e5d8d`). V8 a reference pick lands on its own song, in its Track
  settings, and picks are superseded per song (`8d9f232`). V9 no "Nothing to
  change" flash when Smart Match comes back from idle (`8d207c6`). V10 a
  failed gain staging readout shows the no-usable-measurement line
  (`981d191`). V11 one status line at the shortest console height
  (`d3e7a55`), with 1760×820 and 1920×820 in the layout gate; landing
  recapture `861291c`. Nothing under `src-tauri`, `src/bindings.ts` or
  `src/wire-samples.json` changed. Lanes: `npm test` 1077/1077,
  `npm run build`, `npm run verify:landing-assets` (after the recapture it
  asked for) and `npm run verify:headless` (94 checks, 82 before plus the
  six layout scenarios at the two new sizes) pass.

## Amendment after the plan was executed (2026-12-11)

**L4 is replaced** on the owner's decision of 2026-12-11 (the follow-ups'
decision brief, 6a, option A): the gain staging tabs have a visible heading,
"If it can't get this loud cleanly:", and read `Stay clean` and `Push to
target`. The heading takes one small line above the tabs; the tabs' padding
is tighter and their names do not wrap. Measured at 1360x740: heading 11.5
px, tabs 14.7 px, and the status line keeps the two lines it has without the
heading. The headless lane checks that the heading is visible and whole and
that no tab name wraps, at every layout size.
