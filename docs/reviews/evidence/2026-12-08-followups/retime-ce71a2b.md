# The re-time (follow-ups step 4, `perf-6`), 2026-12-14

Taken on `claude/loving-raman-8a1bf0` at `ce71a2b` (build stamp clean),
which contains `main` at 0.9.5. Office Windows PC (i9-12900K, 24 logical
processors), release build of the engine's own test binary, built once and
run from a copy so nothing rebuilt under it. 10:07:14 to 11:12:47 local.

**Conditions, and what they mean for the numbers.** No compiler ran
during any of the 31 bench runs, and nothing else ran from the follow-up
session. But the PC was in use: Adobe Premiere Pro was open, and a sample
of the processor load right after the run read 67, 63, 15, 23 and 8
percent. So single runs were disturbed, visibly in several cells (a wide
range, or two runs that disagree). Read every figure as "about". Where a
range is wide, the low end is the less disturbed reading.

**Method.** As in the 2026-12-08 speed hunt: the bench process is pinned
with a processor-affinity mask to logical processors 0 to 7 or 0 to 3, and
the test-only `YES_MASTER_LOGICAL_CORES` is set to 8 or 4, so the engine
gives itself the worker budget it would on such a machine (6 or 2; this PC:
16). `speed_bench::speed_gain_staging_waits` with `YES_SPEED_RUNS=3`,
`YES_SPEED_PRIORITIES="clean;reach"`, on three private songs ("It's a
coat", 4:05; "Doors Open"; `funk.wav`, the bright one);
`audio::gain_transition`'s `v2_worker_timeline`, twice per song and
machine, and alone at 3 and 2 cores (both give a budget of one).

Seconds; median of three, with the range.

### Waits as this PC  (available_parallelism=Ok(24) YES_MASTER_LOGICAL_CORES=None offline_budget=16)

| song, priority | export, switch off | export, on, nothing resolved | export, on, after audition | an edit settles |
| --- | --- | --- | --- | --- |
| coat, Clean | 4.09 (3.37-4.69) | 5.07 (4.98-6.11) | 4.44 (3.52-4.97) | 10.21 (10.04-11.83) |
| coat, Reach | 3.78 (3.73-3.96) | 4.94 (4.81-5.15) | 3.61 (3.60-4.05) | 10.14 (9.24-10.23) |
| doors, Clean | 3.56 (3.46-3.90) | 5.15 (4.76-5.62) | 3.75 (3.58-4.34) | 7.99 (7.88-10.97) |
| doors, Reach | 4.29 (4.18-4.46) | 6.12 (5.79-6.34) | 4.56 (4.22-4.68) | 9.61 (9.61-10.08) |
| funk, Clean | 3.94 (3.82-4.51) | 7.67 (7.39-8.92) | 4.01 (3.60-4.03) | 7.50 (7.26-11.72) |
| funk, Reach | 4.62 (3.99-4.65) | 16.31 (14.03-16.35) | 4.42 (3.94-4.55) | 21.08 (21.01-22.63) |

### Waits as an 8-core machine  (available_parallelism=Ok(24) YES_MASTER_LOGICAL_CORES=Some("8") offline_budget=6)

| song, priority | export, switch off | export, on, nothing resolved | export, on, after audition | an edit settles |
| --- | --- | --- | --- | --- |
| coat, Clean | 4.03 (3.96-4.13) | 4.96 (4.83-5.05) | 3.97 (3.75-3.99) | 10.54 (10.47-10.81) |
| coat, Reach | 4.30 (4.07-4.70) | 5.64 (4.98-25.55) | 4.94 (4.46-5.04) | 13.04 (11.45-13.49) |
| doors, Clean | 4.55 (4.34-5.24) | 5.60 (5.44-6.14) | 4.49 (4.28-4.53) | 9.08 (9.06-24.32) |
| doors, Reach | 4.13 (3.94-4.69) | 4.97 (4.75-5.66) | 4.26 (3.92-4.49) | 8.78 (8.37-9.13) |
| funk, Clean | 3.72 (3.64-3.94) | 7.31 (7.20-7.92) | 3.67 (3.62-3.74) | 7.60 (7.31-12.52) |
| funk, Reach | 3.78 (3.67-3.78) | 13.16 (12.85-13.21) | 3.85 (3.66-16.83) | 18.63 (17.94-18.77) |

### Waits as a 4-core machine  (available_parallelism=Ok(24) YES_MASTER_LOGICAL_CORES=Some("4") offline_budget=2)

| song, priority | export, switch off | export, on, nothing resolved | export, on, after audition | an edit settles |
| --- | --- | --- | --- | --- |
| coat, Clean | 6.97 (6.82-7.51) | 8.23 (7.94-8.88) | 6.69 (6.63-7.79) | 21.68 (18.57-33.01) |
| coat, Reach | 9.71 (6.67-20.15) | 8.18 (7.64-15.85) | 6.84 (6.24-6.85) | 18.61 (17.06-18.72) |
| doors, Clean | 6.15 (6.08-6.35) | 7.20 (7.08-7.23) | 6.34 (6.23-6.35) | 12.77 (12.55-12.95) |
| doors, Reach | 6.27 (6.13-6.31) | 7.14 (6.79-7.35) | 6.44 (5.67-6.48) | 12.71 (11.71-12.97) |
| funk, Clean | 12.03 (5.22-19.54) | 16.35 (10.44-21.70) | 6.31 (5.46-7.70) | 24.30 (18.36-25.86) |
| funk, Reach | 7.25 (5.87-7.39) | 28.88 (26.63-29.52) | 8.04 (5.72-9.52) | 42.20 (35.94-57.31) |

### After an edit, while the song plays (`v2_worker_timeline`)

Seconds from the edit, with `Preview LUFS` on unless the column says
otherwise; the two runs of each case.

| machine | song | estimate playing | real level applied | exact numbers | settled, Preview LUFS off |
| --- | --- | --- | --- | --- | --- |
| pc | coat | 1.6, 1.2 | 8.9, 5.9 | 15.3, 10.5 | 7.6, 5.2 |
| pc | doors | 1.1, 1.1 | 4.1, 4.2 | 7.8, 7.9 | 4.8, 4.8 |
| pc | funk | 1.2, 1.2 | 5.0, 5.1 | 10.1, 10.2 | 6.6, 6.5 |
| 8core | coat | 1.9, 1.9 | 8.8, 8.8 | 13.6, 14.1 | 7.0, 7.4 |
| 8core | doors | 1.7, 1.8 | 5.7, 6.0 | 10.0, 10.8 | 6.8, 6.4 |
| 8core | funk | 2.1, 2.2 | 7.6, 7.9 | 14.4, 15.2 | 9.0, 9.2 |
| 4core | coat | 3.9, 5.5 | 18.8, 29.9 | 26.6, 43.1 | 10.5, 17.6 |
| 4core | doors | 3.2, 10.6 | 9.4, 29.1 | 16.4, 46.1 | 10.4, 11.9 |
| 4core | funk | 3.7, 3.9 | 13.2, 13.5 | 23.9, 24.7 | 14.9, 16.2 |
| 3core | coat | 7.1, 5.9 | 28.9, 34.9 | 43.2, 46.3 | 19.1, 24.7 |
| 3core | doors | 6.4, 5.2 | 18.1, 14.2 | 32.7, 24.1 | 21.4, 17.1 |
| 2core | coat | 5.8, 5.0 | 28.9, 25.1 | 39.0, 37.5 | 15.0, 18.6 |
| 2core | doors | 4.7, 5.3 | 13.8, 15.2 | 23.2, 25.0 | 14.0, 14.2 |

"Estimate playing" is when the fast estimate is heard (priority `Clean`).
"Real level applied" is when the measured level replaces the held one.
"Exact numbers" is when the line stops reading `refining…`.

Visibly disturbed: 4-core coat and doors, second run (43 and 46 s where
the first run read 27 and 16).

### A `Reach target` export keeping the pass it delivers (step 3)

`speed_reach_target_delivered_pass`, `funk.wav`, three runs each way:

```
== Reach target at -9: funk.wav (PeakCheck, 4 passes, pass 3 delivered)
   delivered pass rendered twice median   11.934 s  range 11.867-17.582  n=3
   delivered pass kept          median   13.742 s  range 9.792-14.187  n=3
== Reach target at -11: funk.wav (PeakCheck, 5 passes, pass 4 delivered)
   delivered pass rendered twice median   13.867 s  range 13.302-21.662  n=3
   delivered pass kept          median   16.041 s  range 11.186-17.684  n=3
```

The medians do not show the gain and the ranges overlap: this bench was
disturbed. Its least disturbed readings (the low end of each range) are
9.8 against 11.9 seconds at -9 and 11.2 against 13.3 at -11, about 2
seconds for keeping the pass, which is what step 3 recorded. Not settled
by this run; worth repeating on an idle machine with more runs.
