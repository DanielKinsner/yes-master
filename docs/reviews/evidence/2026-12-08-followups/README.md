# Follow-ups after the 0.9.5 line: evidence

Evidence for `docs/reviews/2026-12-08-followups.md`. No audio is kept here.

## Step 1 (`perf-1`, `perf-2`)

### `export-dfca0a8.json`

The export-identity harness `src-tauri/tests/export_baseline.rs` on
`claude/loving-raman-8a1bf0` at `dfca0a8` (build stamp `dfca0a8`, no `+`).
Office Windows PC, Rust 1.100.0, the staged encoder and the two private
fixtures of the recorded runs (`AMS_REAL_FIXTURE_PATH` = "It's a
coat-original-test.wav", `AMS_BRIGHT_FIXTURE_PATH` = `funk.wav`). 1 passed,
631 seconds.

Compared from `../2026-12-01-beta-fixes/` with `compare_baseline.py`
against `../2026-12-08-rebounce-fix/export-c64292c.json` (the fix set),
`main`'s `../2026-12-08-speed-hunt/export-fe4a076.json` and
`export-baseline.json`: `compared 987 fields; 0 differences`, exit 0, for
all three; `check_comparator.py` passed its controls.

The harness has both features off, so it shows that nothing else moved. The
reuse itself is pinned by
`an_export_reuses_auditions_resolution_and_writes_the_same_file` and
`an_export_resolves_for_itself_when_the_file_or_the_settings_differ`.

### Timings

`speed_bench::speed_gain_staging_waits`, release build, `YES_SPEED_RUNS=3`,
`YES_SPEED_PRIORITIES="clean;reach"`, on "It's a coat-original-test.wav"
(4:05) and "Doors Open.wav"; `available_parallelism` 24, offline budget 16.
Medians in seconds (range).

Before, at `d3c188c`:

| | Coat, Clean | Coat, Reach | Doors, Clean | Doors, Reach |
| --- | --- | --- | --- | --- |
| export, switch off | 3.53 (3.43-4.26) | 3.47 (3.32-3.60) | 3.03 (2.95-4.14) | 4.61 (4.11-6.34) |
| export, on, nothing resolved | 4.94 (4.92-5.58) | 4.99 (4.84-5.09) | 4.41 (4.30-4.73) | 7.35 (6.23-9.44) |
| export, on, after audition | 4.98 (4.97-5.54) | 5.36 (4.96-5.84) | 4.47 (4.37-4.54) | 9.14 (8.10-10.22) |
| prepare job after the worker | 0.42 | 0.43 | 0.46 | 0.99 |

After, at `dfca0a8` (second run, on a quiet machine; the first after-run
overlapped other work on the PC and is not used):

| | Coat, Clean | Coat, Reach | Doors, Clean | Doors, Reach |
| --- | --- | --- | --- | --- |
| export, switch off | 2.96 (2.89-3.20) | 2.92 (2.83-3.25) | 2.69 (2.56-2.72) | 3.93 (3.02-4.17) |
| export, on, nothing resolved | 4.72 (4.70-4.81) | 4.64 (4.62-4.68) | 4.29 (4.27-4.31) | 4.76 (4.49-6.27) |
| export, on, after audition | 2.95 (2.87-2.98) | 2.83 (2.82-2.90) | 2.69 (2.68-3.23) | 3.07 (3.04-3.94) |
| reused audition's answer | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 |
| prepare job after the worker | 0.00 | 0.00 | 0.00 | 0.00 |

Audition worker timeline (`v2_worker_timeline`, release build, `Preview
LUFS` on, Volume Match off), seconds after the switch-on:

| | estimate playing | real level applied | exact numbers | settled |
| --- | --- | --- | --- | --- |
| Coat, before | 2.49 | 13.12 | 23.40 | 24.26 |
| Coat, after | 3.15 | 16.66 | 30.69 | 30.69 |
| Doors, before | 2.28 | 8.51 | 16.80 | 17.56 |
| Doors, after | 2.38 | 8.56 | 18.34 | 18.34 |

The after-run of the timeline overlapped other work on the PC, so its
absolute times are slower; the figure that matters is the gap between
"exact numbers" and "settled": 0.86 s and 0.76 s before, 0.00 s after. (The
timeline's settings convert the sample rate on every pass, which is why its
searches are slower than the bench's.)

## Step 2 (`perf-5`, `perf-3`, `rob-1`)

### `export-2537066.json`

The same harness at `2537066` (build stamp `2537066`, no `+`), same PC,
toolchain and fixtures. 1 passed, 473 seconds. Compared with
`compare_baseline.py` against `export-dfca0a8.json` (step 1),
`../2026-12-08-rebounce-fix/export-c64292c.json`,
`../2026-12-08-speed-hunt/export-fe4a076.json` and
`../2026-12-01-beta-fixes/export-baseline.json`: `compared 987 fields; 0
differences` for all four; `check_comparator.py` passed its controls.

Fixture lanes at `2537066`, "It's a coat" with `funk.wav` and "Doors Open"
with `funk.wav`: 56 test binaries, 937 passed, 0 failed, 60 ignored, in
each. `cargo fmt --check` and strict clippy, with and without
`gain-staging-research`: clean.

### Timings

`speed_bench::speed_ticket_waits`, release build, `YES_SPEED_RUNS=3`, on
the same two songs; `available_parallelism` 24, offline budget 16. The
Advanced line's request for settings that are already resolved; "busy"
means another thread holds the preview-worker permit and measures another
chain's level in it. Medians in seconds (range).

| | Coat | Doors |
| --- | --- | --- |
| **`9eaed21`, before** | | |
| line, resolved, ticket free | 0.000 | 0.000 |
| line, resolved, ticket busy | 1.312 (1.270-10.695) | 0.814 (0.702-5.488) |
| **`b4aa5a8`, after `28b6427` and `e7a0456`** | | |
| line, resolved, ticket free | 0.000 | 0.000 |
| line, resolved, before prewarm | 0.075 (0.062-0.079) | 0.057 (0.056-0.058) |
| line, resolved, ticket busy | 0.000 | 0.000 |
| line, resolved, before prewarm, busy | 0.776 (0.707-0.822) | 0.508 (0.502-0.525) |
| **`2537066`, after** | | |
| line, resolved, ticket free | 0.000 | 0.000 |
| line, resolved, before prewarm | 0.000 | 0.000 |
| line, resolved, ticket busy | 0.000 | 0.000 |
| line, resolved, before prewarm, busy | 0.000 | 0.000 |
| (the job holding the permit, for scale) | 3.797 (1.848-20.417) | 2.862 (1.720-9.935) |

The `2537066` run overlapped other sessions' builds and a disk clean-up on
the PC, which is why the job holding the permit took so long there. The
line's rows are waits for that job, so a busy machine can only lengthen
them; they read 0.000 in every run.

`speed_gain_staging_waits` and `v2_worker_timeline` were run again at
`2537066` in the same busy window. What does not depend on the machine's
load: "reused audition's answer" 3 of 3 in all four cases, "prepare job
after the worker" 0.000 s in all four. The absolute times are not recorded
as evidence. For the record of the open question in the note, the timeline
read: "It's a coat", `Preview LUFS` on, estimate playing 1.27 s, real level
applied 6.34 s, exact numbers and settled 11.14 s; "Doors Open", 1.12 s,
4.27 s, 8.69 s. Step 1's rows above were 2.49, 13.12, 23.40 and 2.28, 8.51,
16.80.

### Fault checks

Each rule was removed in turn and the named test failed, then restored:
the cache read before the permit
(`the_advanced_line_reads_a_resolved_answer_while_the_permit_is_held`), the
remembered rate (the same test, at "without the prewarmed audio"), the
release before the report
(`the_worker_releases_the_permit_before_it_reports_finished`), and in the
hook: asking while the live chain is busy (3 tests failed), forgetting an
answered question (1), not stopping a superseded request (2), stopping the
request when the live chain takes over (1).

## Step 3 (`perf-4`)

### `export-686df60.json`

The same harness at `686df60` (build stamp `686df60`, no `+`): the merge of
the 0.9.5 line's `37fcbae`, the step 3 code (`807e17b`), the rebuilt demo
engine (`edb3ea5`) and the bench. Same PC, toolchain and fixtures. 1 passed,
542 seconds. `compared 987 fields; 0 differences` against
`export-2537066.json`, `export-dfca0a8.json`,
`../2026-12-08-rebounce-fix/export-c64292c.json`,
`../2026-12-08-speed-hunt/export-fe4a076.json` and
`../2026-12-01-beta-fixes/export-baseline.json`; `check_comparator.py`
passed its controls.

Fixture lanes at `686df60`: 56 test binaries, 943 passed, 0 failed, 61
ignored, in each. The library suite as a 2-, 3- and 4-core machine
(`YES_MASTER_LOGICAL_CORES`): 621 passed each. `cargo fmt --check` and
strict clippy, with and without `gain-staging-research`: clean. `npm test`:
105 files, 1282 passed. `npm run verify:headless` at `686df60`: passed
(landing suite; 100 app scenario and viewport checks).

### Timings

`speed_gain_staging_waits`, release build, `YES_SPEED_RUNS=3`,
`YES_SPEED_PRIORITIES="clean;reach"`, on "It's a coat-original-test.wav",
"Doors Open.wav" and `funk.wav`; offline budget 16. Two fixed copies of the
bench binary, one built at `b69c7df` (before) and one at `edb3ea5` (after),
run back to back: round 1 before then after, round 2 after then before.
Medians in seconds (range). "Off" is the export with the switch off, which
step 3 does not change: the control for the machine's speed in that run.

| | before 1 | after 1 | after 2 | before 2 |
| --- | --- | --- | --- | --- |
| **Coat, Clean** off | 3.36 (3.35-3.40) | 4.08 (3.77-4.11) | 3.17 (2.84-3.22) | 3.30 (3.29-3.37) |
| exact search alone | 4.28 (4.22-4.60) | 4.56 (4.10-5.00) | 3.56 (3.22-3.95) | 4.17 (4.12-4.38) |
| export, on, nothing resolved | 4.75 (4.73-4.83) | 4.87 (4.65-5.16) | 3.73 (3.72-4.08) | 4.65 (4.61-4.68) |
| **Coat, Reach** off | 2.96 (2.93-2.98) | 3.42 (3.34-3.57) | 3.18 (2.98-3.21) | 3.28 (3.24-3.33) |
| exact search alone | 4.28 (4.25-4.28) | 3.83 (3.80-3.90) | 3.58 (3.27-3.65) | 4.10 (4.06-4.20) |
| export, on, nothing resolved | 4.79 (4.72-4.84) | 4.34 (4.33-4.59) | 4.09 (3.85-4.14) | 4.65 (4.63-4.70) |
| **Doors, Clean** off | 2.70 (2.68-2.71) | 3.02 (2.99-3.12) | 2.66 (2.63-2.66) | 3.03 (2.95-3.06) |
| exact search alone | 4.11 (3.94-4.40) | 3.58 (3.50-3.81) | 3.08 (3.07-3.33) | 4.02 (3.83-4.12) |
| export, on, nothing resolved | 4.50 (4.48-4.59) | 4.03 (4.02-4.09) | 3.54 (3.52-3.56) | 4.31 (4.31-4.53) |
| **Doors, Reach** off | 3.05 (3.01-3.08) | 3.07 (2.98-3.16) | 2.67 (2.65-2.71) | 2.99 (2.98-3.07) |
| exact search alone | 4.09 (4.01-4.16) | 3.45 (3.43-3.50) | 3.09 (3.09-3.15) | 3.93 (3.92-3.96) |
| export, on, nothing resolved | 4.54 (4.53-4.58) | 3.99 (3.92-4.07) | 3.58 (3.58-3.59) | 4.38 (4.32-4.42) |
| **Funk, Clean** off | 2.98 (2.96-3.01) | 2.90 (2.89-2.93) | 2.59 (2.55-2.62) | 2.92 (2.87-2.92) |
| exact search alone | 5.74 (5.72-6.01) | 5.24 (5.17-5.41) | 4.84 (4.84-5.05) | 5.65 (5.53-5.75) |
| export, on, nothing resolved | 6.15 (6.14-6.20) | 5.71 (5.67-5.79) | 5.16 (5.14-5.28) | 5.94 (5.87-6.00) |
| **Funk, Reach** off | 2.98 (2.98-4.62) | 2.91 (2.90-2.91) | 2.62 (2.59-2.62) | 2.94 (2.92-2.97) |
| exact search alone | 12.79 (10.10-22.40) | 9.54 (9.34-9.71) | 9.05 (9.05-9.10) | 9.81 (9.75-9.92) |
| export, on, nothing resolved | 13.10 (12.55-22.64) | 10.07 (9.85-10.10) | 9.46 (9.40-9.52) | 12.53 (12.30-12.83) |

The PC was shared with other sessions throughout (builds, a disk clean-up,
a video encode), and the control rows show the machine's speed moving by
about 0.3 s between runs, more in "after 1" for the first song. An export
with the switch on after audition (not shown) tracked the control in every
run and reused audition's answer 3 of 3 times in all six cases.

`speed_reach_target_delivered_pass`, release build at `686df60`, 3 runs,
`funk.wav`. Both ways in one process, back to back; the delivered files
are compared and equal.

| | passes | rendered twice | kept |
| --- | --- | --- | --- |
| target -9 | 4, the 3rd delivered (drives +3.02, +6.58, +12.58, +18.58 dB; -12.563, -11.766, -11.648, -11.787 LUFS) | 11.651 (11.484-11.817) | 9.474 (9.381-9.516) |
| target -11 | 5, the 4th delivered (+1.02, +3.32, +7.33, +10.27, +14.75 dB; -13.298, -12.497, -11.691, -11.548, -11.815 LUFS) | 13.396 (13.276-13.663) | 12.483 (11.229-12.671) |

The -11 row's "kept" runs spread widely; a repeat was taken while another
session compiled at full load (15 to 29 s per export) and is discarded. To
be re-taken on a quiet machine. On "It's a coat" and "Doors Open" the
search reached the target in one pass at both targets: nothing to save.

`v2_worker_timeline` from the same two bench copies, `Preview LUFS` on,
Volume Match off, seconds after the switch-on (estimate playing, real level
applied, exact numbers, settled): "It's a coat" before 1.22, 5.49, 10.10,
10.10 and after 1.24, 5.58, 9.26, 9.26; "Doors Open" before 1.18, 3.95,
8.19, 8.19 and after 1.19, 3.95, 7.64, 7.64. With `Preview LUFS` off
(estimate playing, settled): "It's a coat" 1.20, 5.74 and 1.26, 4.93;
"Doors Open" 1.18, 5.37 and 1.07, 4.65.

These timelines agree with step 2's run (estimate playing after 1.1 to
1.4 s) and not with step 1's record (2.3 to 2.5 s), on two more runs. That
supports the reading that step 1's timeline runs were taken on a busy
machine; step 4 re-times the waits for the record.

### Fault checks

Removed or broken in turn, with the test that then failed: a chunk of the
detector scan loses its history (`detector_level_of_ranges_is_the_whole_scans_level`);
the helper thread skips a frame of the dynamics stages
(`offline_stage_capture_matches_the_frame_by_frame_capture_exactly`,
`the_stage_capture_and_its_readings_are_exact_on_any_budget`); the search
keeps nothing (`a_peak_check_stop_delivers_its_best_pass`); hands back
whatever it kept, always replaces the kept pass, ignores the size limit
(`the_search_keeps_the_pass_a_peak_check_stop_would_deliver`). The first
form of "hands back whatever it kept" was not caught by
`a_peak_check_stop_delivers_its_best_pass`, because on that test's signal
the kept pass is the delivered one; the keeping rule was then made a unit
(`KeptDelivery`) with its own test.

## Step 5 (F11, F09, the Reach target settle)

### `export-eb75e24.json`

The same harness at `eb75e24` (build stamp `eb75e24`, no `+`), same PC,
toolchain and fixtures. 1 passed. `compared 987 fields; 0 differences`
against `export-686df60.json`, `export-2537066.json`, `export-dfca0a8.json`,
`../2026-12-08-rebounce-fix/export-c64292c.json`,
`../2026-12-08-speed-hunt/export-fe4a076.json` and
`../2026-12-01-beta-fixes/export-baseline.json`; `check_comparator.py`
passed its controls.

Fixture lanes at `eb75e24`: 56 test binaries, 948 passed, 0 failed, 62
ignored, in each. The library suite: 626 passed, also as a 2-, 3- and
4-core machine. `cargo fmt --check` and strict clippy, with and without
`gain-staging-research`: clean. `npm test`: 105 files, 1282 passed.

### F09: the Clean estimate at every worker budget

`speed_bench::estimate_against_the_worker_budget`, release build, the
worker budget pinned to each value from 1 to 16
(`peak_meter::PinnedRangeBudget`), Universal at 50%, Custom delivery,
ceiling -1, WAV. Before: `f66fb16`. After: `eb75e24`. dB and LUFS.

| Song, target | Exact drive | Before: estimate's drive across budgets (range) | Before: predicted landing | Before: predicted loudness | After: drive, landing, loudness at every budget |
| --- | --- | --- | --- | --- | --- |
| Coat, -9 | -1.674 | -1.674 to -1.674 (0.000) | -0.059 to -0.059 | -9.079 to -9.061 | -1.674, -0.059, -9.068 |
| Coat, -11 | -3.674 | -3.674 to -3.674 (0.000) | -0.009 to +0.000 | -11.000 to -11.000 | -3.674, -0.001, -11.000 |
| Coat, -14 | -6.674 | -6.674 to -6.674 (0.000) | -0.009 to +0.000 | -14.000 to -14.000 | -6.674, -0.001, -14.000 |
| Doors, -9 | -1.634 | -1.634 to -1.634 (0.000) | +0.000 to +0.000 | -9.000 to -9.000 | -1.634, +0.000, -9.000 |
| Doors, -11 | -3.634 | -3.634 to -3.634 (0.000) | -0.009 to +0.000 | -11.000 to -11.000 | -3.634, +0.000, -11.000 |
| Doors, -14 | -6.634 | -6.634 to -6.634 (0.000) | -0.009 to +0.000 | -14.000 to -14.000 | -6.634, +0.000, -14.000 |
| Funk, -9 | +4.231 | +4.231 to +4.231 (0.000) | -0.864 to -0.864 | -10.696 to -10.677 | +4.231, -0.864, -10.682 |
| Funk, -11 | +4.231 | +2.853 to +3.080 (0.227) | -0.847 to -0.846 | -11.200 to -11.110 | +2.866, -0.847, -11.197 |
| Funk, -14 | -1.982 | -1.982 to -1.982 (0.000) | -0.012 to +0.000 | -14.000 to -14.000 | -1.982, -0.012, -14.000 |

After the fix the sixteen readings are identical in all nine cases, and in
all nine they equal the "before" reading at a budget of 16, which is this
PC's own budget with nothing else borrowing from it.

Before, on `funk.wav` at -11, the sixteen drives were +2.890, +2.893,
+2.875, +2.889, +2.885, +2.860, +2.884, +2.877, +2.865, +2.872, +2.886,
+2.855, +2.878, +3.080, +2.853 and +2.866 dB (budgets 1 to 16).

### Fault checks

F11: the second decision removed, the MP3's receipt has no target (`left:
None, right: Some(-24.0)`). The settle: the hold removed, the worker sends
two messages where the test wants one. F09: with one of the estimate's
five uses of the fixed layout put back to the budget-dependent split, in
turn: stage capture, `the_estimates_chunked_work_does_not_depend_on_the_budget`
fails ("the stage capture differs"); loudness, that test,
`the_estimate_is_the_same_at_every_worker_budget` and
`reach_target_on_bright_material_has_no_estimate` fail; limiter pass,
detector scan and the research-only 4x true peak, no test fails (their
output is the same either way on the test signals).

## Step 6 (the six wording items)

### `export-5b8afad.json`

The export-identity harness on `claude/loving-raman-8a1bf0` at `5b8afad`
(build stamp `5b8afad`, no `+`; the code under test is `2a1137b`, the two
commits after it are documents). Same PC, toolchain, encoder and fixtures
as the records above. 1 passed, 547 seconds.

`compare_baseline.py` against `export-eb75e24.json` (step 5),
`export-dfca0a8.json` (step 1),
`../2026-12-08-rebounce-fix/export-c64292c.json`,
`../2026-12-08-speed-hunt/export-fe4a076.json` and
`../2026-12-01-beta-fixes/export-baseline.json`: `compared 987 fields; 0
differences`, exit 0, for all five; `check_comparator.py` passed its
control.

Step 6 changes what is reported, never what is rendered: the harness
shows that no exported file moved.

### Lanes

On the same committed tree (`git status` empty before and after):

- the private-fixture lane, twice (coat with funk, then Doors Open with
  funk): 56 test programs, 952 passed, 0 failed, each;
- the iPhone bridge: `cargo check --all-targets` clean, `cargo test` 46
  passed, 0 failed;
- the Android bridge: `cargo test` 26 passed, 0 failed; `cargo ndk -t
  arm64-v8a --platform 29 check` clean.

The bridges are run because the Smart Match readout record gained a field
(`withheld`) and both bridge crates compile the whole engine.

### Fault checks

Seventeen, each run by taking one fix out, running its tests, and putting
it back (the working tree's diff was hashed before and after: equal).

| Fix taken out | Test that fails |
| --- | --- |
| the heading's text | `AutoGainStagingRow.test.tsx` |
| a tab's new name | `AutoGainStagingRow.test.tsx` |
| the heading as visible text | `AutoGainStagingRow.test.tsx` |
| the partial notice's wording | `smart-match.test.ts`, `SmartMatchRow.test.tsx` |
| the "Not boosted" note | `SmartMatchRow.test.tsx` |
| the mark on the band | `SmartMatchRow.test.tsx` |
| "at half strength" | `smart-match.test.ts` |
| Standard using that sentence | `StandardView.test.tsx` (added for this: nothing failed at first) |
| the stop-short line | `auto-gain-staging.test.ts` |
| the receipt's reason | `auto-gain-staging.test.ts`, `ExportReceiptCard.test.tsx` |
| the 0.25 LU allowance, changed to 0.3 | `smart-feature-parity.test.ts` |
| the delivered move replacing the decided one | `the_line_and_the_receipt_report_the_move_the_eq_made` |
| the line and strip reading the reported move | the same test |
| the receipt reading the reported move | the same test |
| the withheld flag | `a_withheld_boost_is_marked_in_the_readout` |
| the export note's threshold | `reach_target_heavy_limiting_is_noted_on_the_export` |
| reading the limiting figure back | `the_receipt_lines_limiting_figure_reads_back` |

The heading giving way in short wide windows has no unit test (it depends
on measured layout). The headless lane is its check: with the heading
always drawn, the lane's first run failed at 1760x820 and 1920x820 with
"the gain staging line shows no whole line while on".

## Step 7a (the reference's loudness)

### `export-d66e526.json`

The export-identity harness at `d66e526` (build stamp `d66e526`, no `+`;
the code under test is `03fea42`), run 2026-12-11. 1 passed, 442 seconds.
`compare_baseline.py` against `export-5b8afad.json` (step 6),
`export-eb75e24.json`, `../2026-12-08-rebounce-fix/export-c64292c.json`,
`../2026-12-08-speed-hunt/export-fe4a076.json` and
`../2026-12-01-beta-fixes/export-baseline.json`: `compared 987 fields; 0
differences` for all five.

The first private-fixture lane ran on that clean tree: 56 test programs,
958 passed, 0 failed. The app then restarted and cut off the second lane
and the phone bridges. They are covered by the run on the merged tree
below, which contains this step.

### Fault checks

Nineteen, all caught: sixteen in the app (the view's three loudness
states, none in Album, the target already at the reference, the offered
target's range, "Measure again" keeping the switch as a rule and in the
hook, the tie rule, the row's line, the button's disabled state, both
buttons' wiring, the card and the popover passing the actions on,
Standard's mark, Standard's "Measure again", the hook setting the target)
and three in the engine (the loudness measured at the pick; a reading the
meter cannot give being no loudness; a reference without a loudness
written as before).

The headless checks were also run once against a deliberately broken
build (the Advanced button not wired, the mark not drawn): the lane failed
at every size with "0 Loudness steps are marked, expected 1" and "after
"Use reference loudness" the Loudness Target block reads…".

## The merge of `main` at 0.9.5 (`a9c80c5`), 2026-12-14

### `export-07d493c.json`

The export-identity harness at `07d493c` (build stamp `07d493c`, no `+`):
the merge commit `a822c36` plus one test. 1 passed, 544 seconds.
`compare_baseline.py` against `export-5b8afad.json`, `export-eb75e24.json`,
`../2026-12-08-speed-hunt/export-fe4a076.json`,
`../2026-12-01-beta-fixes/export-baseline.json` and `main`'s own 0.9.5
record `../2026-12-11-release-095/export-a471d5b.json`: `compared 987
fields; 0 differences` for all five.

### Lanes

- The private-fixture lane, first run, on the clean committed tree: 56
  test programs, 962 passed, 0 failed.
- The private-fixture lane, second run (Doors Open with funk): 56 test
  programs, 962 passed, 0 failed.
- The iPhone bridge: `cargo check --all-targets` clean, `cargo test` 46
  passed, 0 failed. The Android bridge: `cargo test` 26 passed, 0 failed;
  `cargo ndk -t arm64-v8a --platform 29 check` clean.

The second lane and the bridges ran while app (TypeScript) and document
files for step 7b were being edited in the same folder. No engine file
was touched: `git status -- src-tauri apps web` was empty before and
after. The engine's build script stamps the build from the whole tree, so
those builds carry a `+`; the engine sources they tested are the
committed ones.

### How `dsp.rs` merged

No conflict. `git diff --numstat` both ways shows the plain sum: the
merged file differs from `main`'s by this branch's 258 added and 1 removed
lines, and from this branch's by `main`'s 264 added and 3 removed.

## After the release session's check (2026-12-14): one fix and two changes

### `export-c8c9fbf.json`

The export-identity harness at `c8c9fbf` (build stamp `c8c9fbf`, no `+`):
the merge of `main` at `73a6b73` (`5c1e616`), the content check
(`48e48f5`), the export note (`7f39aef`), the pop-up (`9a9f017`) and their
documents. 1 passed, 969 seconds (the phone bridge lanes were compiling
beside it). `compare_baseline.py` against `export-07d493c.json`,
`export-5b8afad.json`, `../2026-12-08-speed-hunt/export-fe4a076.json`,
`../2026-12-08-rebounce-fix/export-c64292c.json`,
`../2026-12-01-beta-fixes/export-baseline.json` and the published 0.9.5's
`../2026-12-11-release-095/export-a471d5b.json`: `compared 987 fields; 0
differences`, exit 0, for all six. `check_comparator.py` passed its four
controls.

The harness has both features off, so it shows that nothing else moved.
The content check itself is pinned by the three tests below.

### Lanes

On the committed tree at `c8c9fbf`:

- The private-fixture lane ("It's a coat" with funk), tree clean: 56 test
  programs, 965 passed, 0 failed, 62 ignored.
- The private-fixture lane ("Doors Open" with funk): 56 test programs, 965
  passed, 0 failed. This record was copied into `docs/` while it ran (one
  untracked file; no source touched).
- The iPhone bridge: `cargo check --all-targets` clean, `cargo test` 46
  passed, 0 failed, 1 ignored. The Android bridge: `cargo test` 26 passed,
  0 failed; `cargo ndk -t arm64-v8a --platform 29 check` clean.
- `cargo fmt --check` clean; `cargo clippy --all-targets -- -D warnings`
  clean, and again with `--features gain-staging-research` (run on the
  working tree just before the commits).
- `npm test`: 108 files, 1,359 passed. `npm run verify:headless`: passed,
  the landing suite and 103 app checks. `npm run verify:landing-assets`:
  passed.

### Seen failing first

Every new test and check was run against the code before its change:

| what | the test or check | how it failed |
| --- | --- | --- |
| the export took gains for other audio | `an_export_resolves_for_itself_when_a_replacement_keeps_the_timestamp` | "the export took gains resolved on other audio" (the plain render's stages ran) |
| audition used the old mix's level | `auditions_resolution_of_a_replacement_uses_the_replacements_own_level` | delivered -11.80 LUFS, level in -7.6 dB; the cold export -11.12 LUFS, level in +4.5 dB |
| the fingerprint, with the hash stubbed to zero | `the_audio_fingerprint_tells_decoded_audio_apart_bit_for_bit` | "one bit of sample 0" compared equal |
| the note's wording | `reach_target_heavy_limiting_is_noted_on_the_export`, and the parity test in `smart-feature-parity.test.ts` | the old names |
| the pop-up after a mouse click | headless, `auto-gain-staging-advanced-stopped` | "stays up after a mouse click, with the pointer moved away", at all three sizes |
| keyboard focus on the switch (rule branch removed) | the same scenario | "does not show on keyboard focus" |
| keyboard focus on the head row in Album (rule branch removed) | headless, `advanced-layout-album` | "does not show on keyboard focus in Album", at all six sizes |

The parity test first passed against the old wording: it matched the Rust
test's expected text in the same file. It now matches the message's own
template, with its `{…}` placeholders, and failed before the wording
changed.

### The landing captures

`App.css` is a capture input, so `npm run capture:landing` was run.
Compared pixel by pixel with `main`'s captures at `73a6b73`:

| capture | against `main`'s |
| --- | --- |
| `desktop-standard-ui.png` | identical (0 pixels differ; the file is byte-identical) |
| `desktop-advanced-ui.png` | identical (0 pixels differ; the file is byte-identical) |
| `desktop-album-ui.png` | differs in the track list only |

The Album capture depends on timing, not on this change. Three runs gave
three track lists: "1 track left to analyze" with "analyzing…" on the
fourth song (the capture `main` has published; also the first run here,
taken while a compile was running), no such line (this branch's previous
capture), and each song with "±0.0 LU" and its role (the second run here,
with nothing else running; committed). The script's settle rule for Album
waits for the track count and one second.

### What the content check costs

`speed_bench::speed_gain_staging_waits` at `e064d36` (the code is that of
`c8c9fbf`), release build, run from a copy, `YES_SPEED_RUNS=3`,
`YES_SPEED_PRIORITIES="clean;reach"`, on "It's a coat-original-test.wav"
(4:05) only; `available_parallelism` 24, offline budget 16. The process ran
at below-normal priority: the PC was in use (processor load 51, 51, 97 %
sampled just before, 25, 27, 40 % just after; no compiler running). Single
runs were disturbed; the comparison that matters is within the run.
Medians in seconds (range).

| | Clean | Reach target |
| --- | --- | --- |
| export, switch off | 5.52 (5.52-14.05) | 5.73 (3.80-9.56) |
| export, on, nothing resolved | 7.33 (6.64-8.51) | 9.95 (5.15-10.36) |
| export, on, after audition | 5.41 (3.92-6.69) | 5.84 (4.65-6.98) |
| its content check alone | 0.056 (0.030-0.087) | 0.046 (0.044-0.070) |
| reused (1 = yes) | 1, all three | 1, all three |

The check is one pass over the decoded samples (about 23.5 million for a
4:05 stereo song at 48 kHz) on one thread, taken only when there is an
answer to check.

## Hide on click, and a thrown scenario that explains itself (2026-12-14)

App and lane only; no engine file changed, so no engine lanes and no
export identity this round.

### Seen failing first

| what | the test or check | how it failed |
| --- | --- | --- |
| the marks a click sets and the arrivals that clear them | six tests in `AutoGainStagingRow.test.tsx` | all six: no marks |
| the pop-up straight after a mouse click, pointer still on the switch | headless, `auto-gain-staging-advanced-stopped` | "is up straight after a mouse click on the switch, with the pointer still on it", at all three sizes |
| the pop-up after Enter flips the switch | the same scenario | "is up after Enter flipped the switch back off" at all three sizes, and "… on" at 1440x900 and 1360x740, where the line is cut short |
| a click on the disabled switch in Album | headless, `advanced-layout-album` | "is up straight after a click on the disabled switch in Album", at all six sizes |
| a thrown scenario's report | `--force-blank auto-gain-staging-advanced-stopped` | three failures reading only "never reached the "ready" state within 20000ms; last text began:" |

With the change, `--force-blank` gives three failures that each list the
three aborted script requests (`@vite/client`, `src/main.tsx`,
`@react-refresh`, `net::ERR_FAILED`), the three console errors they caused,
no page errors and no crash, and the page at the throw: loaded
(`readyState` complete), no text, two elements, nothing in the app's root.

### By hand, browser preview, 1440x900

A mouse click on the switch (on to off): the pointer still on the switch,
both marks set, the pop-up hidden, "−9.0 LUFS" and "Hot master (−9)"
visible. Keyboard focus on the switch (Shift+Tab, Tab): the pop-up shown.
Space there: playback started (the button read Pause), the switch stayed
off, the pop-up stayed up.

### The landing captures

Three runs of `npm run capture:landing` on this PC, compared pixel by pixel
with `main`'s captures at `73a6b73` and this branch's at `4d15afe`:

| run | Standard | Advanced | Album |
| --- | --- | --- | --- |
| first (committed) | 575 pixels differ from `main`'s, the "Mastered" button only | identical to `main`'s | differs from `main`'s in the track list: no "1 track left to analyze", every song analyzed |
| second | 565 pixels differ, the same button | 22 pixels differ | identical to `main`'s (with "1 track left to analyze") |

So the captures are not repeatable here, apart from this change. The
committed set passes `npm run verify:landing-assets`.

### The one failure in the full lane

The first full `npm run verify:headless` of this round, on the working
tree that became `1ed8615`, failed one check: `advanced-layout-smart-match-off`
at 1760x1125, "header control (fit 1): hovering shows no tooltip" (the
Smart Match header control's tooltip did not appear within 3 s of the
hover). That tooltip is `SmartMatchPill`'s, shown from its own mouse-enter
state; nothing in this round touches it. The screenshot at the end of the
scenario looks normal. The scenario alone, four times in a row at all six
sizes (24 checks): passed. The full lane again on the committed tree at
`1ed8615` (processor load 38, 20, 29 % at the start): passed, 103 checks.
Not reproduced; cause unknown. A check that waits 3 s for a hover is
exposed to a busy machine; that is a guess, not a finding.

## Step 7b (reuse a reference)

App only. Twenty-one fault checks, all caught: four on the list (five at
most, no duplicates, a loudness never lost, bad entries dropped), seven on
the menu and the question (a plain button when nothing is offered, a
choice running once, focus back on the button, keys stopped before the
window, Down on the closed button, the question's Escape handled once, the
singular wording), one on the popover (the menu counts as inside), four on
the row (asking before replacing, needing a reference, nothing in Album, a
recent reference used and not re-picked) and five on the hook (a pick
remembered, a song not offered its own reference, every other song
getting the copy, the song's own settings left alone, nothing in Album).

The two new headless scenarios failed on their first run for a reason in
the check itself (it counted the popover, which is a dialog too, as the
question). With the selector fixed they pass.
