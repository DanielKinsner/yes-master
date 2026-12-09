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
