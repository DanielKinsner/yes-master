# Follow-ups after the 0.9.5 line (started 2026-12-08)

Owner, 2026-12-08, after reading the smart-features review: **"go with A but
lets follow up immediately with everything else."** Option A became the
0.9.5 fix set ([note](2026-12-08-smart-features-fix-set.md)), frozen at
`f71292e`. This note records "everything else", one step at a time, in the
order recommended there. Each step is its own commits on
`claude/loving-raman-8a1bf0`, after the frozen line. Nothing here is merged
to `main` or released.

Steps 1 to 5 change no sound and no wording. Steps 6 to 8 wait for owner
decisions.

## Step 1: speed, part 1 (`perf-1`, `perf-2`). Done.

**Bottom line.** With Auto gain staging on, an export no longer repeats the
measuring the app has just done while you listened, and an edit no longer
makes the app measure the same level two or three times. The exported files
and every number on screen are exactly as before.

Think of it as a render cache that was being ignored: the answer was
already on disk, and the app rendered it again anyway.

**What changed** (`dfca0a8`; the bench and a behaviour-neutral split of the
prepare job are in `d3c188c`).

- **Export (`perf-1`).** When the Advanced line already shows its numbers
  for the song, the export takes those gains and the normal fast renderer.
  It does so only for the same file (same path and "date modified", read
  before and after the file is decoded), the same settings and the same
  export format. Anything else, and it measures for itself as before.
- **After an edit (`perf-2`).** Two repeats are gone: the background
  "prepare" job re-measured the level the audition worker had just
  measured, on every edit, because its "already done?" check compared
  settings that could never be equal while the switch was on; and the
  worker itself measured the settled chain again when it was the very chain
  it had measured a moment before.

**Measured** (office PC, release build, 16 worker threads, medians of 3,
seconds; the same bench before and after, `speed_gain_staging_waits`):

| Track export, WAV | "It's a coat", Clean | "It's a coat", Reach target | "Doors Open", Clean | "Doors Open", Reach target |
| --- | --- | --- | --- | --- |
| Switch off | 2.96 | 2.92 | 2.69 | 3.93 |
| Switch on, nothing resolved yet | 4.72 | 4.64 | 4.29 | 4.76 |
| Switch on, after audition, **before** | 4.98 | 5.36 | 4.47 | 9.14 |
| Switch on, after audition, **now** | **2.95** | **2.83** | **2.69** | **3.07** |

| After an edit | Before | Now |
| --- | --- | --- |
| Prepare job, once the worker has settled the edit | 0.42 to 0.99 | 0.00 |
| Worker, from "exact numbers" to "settled" (`Preview LUFS` on, estimate kept) | 0.76 to 0.86 | 0.00 |

So an export with the switch on is as fast as with it off whenever the line
already shows its numbers (about 1.7 s saved on a 4-minute song here), and
each edit saves about 1.2 to 1.8 s of whole-song measuring. The "before"
row for "Doors Open" on Reach target was taken while the PC was busy; its
"nothing resolved" figure of the same run was 7.35 s.

**Proof that nothing else moved.**

- New tests: an export that reuses audition's answer writes the same bytes,
  the same measurements and the same receipt line as one that measures for
  itself (Clean, Reach target, and a delivery at another sample rate); it
  measures for itself for another file version, target or priority; the
  prepare job's check matches only the same file version, settings and
  resolved chain; the worker reuses its measurement only for the same
  chain.
- `cargo fmt`, strict clippy (with and without `gain-staging-research`).
- Both fixture lanes: 56 test binaries, 935 passed, 0 failed, in each.
- Export identity, both features off, at `dfca0a8` (clean stamp): 987
  fields, 0 differences against the fix set's record, `main`'s and the
  beta-fixes baseline; the comparator's controls pass
  ([evidence](evidence/2026-12-08-followups/README.md)).

**Not run:** `npm test`, the headless lane and the phone bridges (no app
code, wire type or screen changed); Mac; anything by ear (nothing audible
changed). The export's reuse is not exercised by the export-identity
harness, which runs with the features off; the new byte-for-byte tests
cover it.

**Left as it is.** An export of settings audition has not resolved (for
example straight after import, or from Standard, where the stored format
can differ) still measures for itself, and the known one-second Cancel
delay remains on that path only.

## Step 2: speed, part 2 (`perf-5`, `perf-3`, `rob-1`). Done.

**Bottom line.** The app has one "render slot" for heavy background jobs
(measuring a level, searching for the gain staging numbers). Three things
were queueing for it or fighting over it without need. All three are fixed.
Nothing you hear and no exported file changes.

Think of one render queue: the Advanced line was standing in that queue
just to read the file size of a render that had already finished.

**What changed** (`28b6427`, `2537066` engine; `e7a0456` app; the benches
and a behaviour-neutral split of the line's command are in `9eaed21` and
`b4aa5a8`).

- **Reading an answer that already exists (`perf-5`).** The Advanced line's
  request waited for the slot even when its numbers were already worked
  out. It now reads them straight away, without the slot. This also holds
  just after you select a song, while its audio is still being loaded ahead
  of play: there the request used to wait for the slot and then decode the
  whole file itself, only to read the same answer. (The shared cache now
  remembers each resolved file version's sample rate, which is what it
  needs to find the answer; it is recorded from the decoded audio, never
  read from a file header.)
- **Not asking twice (`perf-3`).** While a song plays in Mastered and the
  app is working out new numbers for an edit, the Advanced line no longer
  sends its own request for the same numbers. The two used to race for the
  slot. When the line's request won, what you heard stayed at the old level
  for the whole exact search instead of getting the quick estimate first.
  The line itself shows the same thing at the same time as before: while
  the song plays it shows the live chain's own line. Once that has settled
  the line is asked for (now a plain read), so the numbers are there at
  once when you switch to Original.
- **Handing the slot back first (`rob-1`).** The audition worker reported
  "finished" while it still held the slot. The next waiting job is started
  by that report, could find the slot still taken, and then waited for the
  next 50 ms tick. The worker now releases the slot, then reports.

**Measured** (office PC, release build, 16 worker threads, medians of 3,
seconds, `speed_ticket_waits`; "slot held" means another job is measuring a
level in it while the line asks):

| The Advanced line asks for numbers that are already worked out | Before | Now |
| --- | --- | --- |
| Slot free, song's audio loaded | 0.00 | 0.00 |
| Slot held by another job | 1.31 ("It's a coat"), 0.81 ("Doors Open") | **0.00** |
| Just after selecting the song, slot free | 0.08, 0.06 | **0.00** |
| Just after selecting the song, slot held | 0.78, 0.51 | **0.00** |

The first two "before" rows are at `9eaed21`, before any change. The two
"just after selecting" rows were added to the bench at `b4aa5a8`, after the
first half of the change, so their "before" is that half-way state; with
nothing changed the last row was at least the wait of the second row. One
"slot held" run before the change took 10.7 s, because other work on the PC
slowed the job in the slot. In the final run the PC was busy again and that
job took 1.7 to 20 s; the line still answered in 0.000 s every time.

In the bench the job in the slot is one level measurement. In the app the
slot can be held for a whole search plus its measurements, several seconds
on a 4-minute song, and the wait removed is as long as that job.

`perf-3` and `rob-1` are not timed. `perf-3` is app logic. From the parts
that are measured: an exact search takes about 4.0 to 4.6 s on these songs,
and the quick estimate plays 1.1 to 2.5 s after an edit (the two records
of that differ, see the note below). So a lost race delayed the first
correction of what you hear by roughly 2 to 3 s. That is worked out from
the parts, not timed end to end in the running app. `rob-1` is at most one
50 ms tick per job.

A note on the estimate's time. The worker timeline in this run was about
twice as fast as in step 1's record: the estimate playing after 1.1 to
1.4 s (2.3 to 2.5 s there), settled after 5.6 to 6.2 s with `Preview LUFS`
off (10 to 12 s there). Step 2 changes no measuring code, so my reading is
that step 1's timeline runs overlapped other work on the PC. That reading
is not verified; step 4 re-times it.

**Proof that nothing else moved.**

- Engine tests: the line's request answers while another job holds the
  slot, with the song's audio prewarmed and without it, and a request that
  needs a search still waits for the slot
  (`the_advanced_line_reads_a_resolved_answer_while_the_permit_is_held`);
  the slot is free when the worker reports, on each way a job can end
  (`the_worker_releases_the_permit_before_it_reports_finished`).
- App tests (the hook): no request while the live chain is busy and one
  read once it has settled; a request already running for the same
  settings is kept and its answer used; one whose settings changed is
  stopped and its late answer ignored; the line reads "Measuring this
  song…" and is asked for when the live line goes away mid-measurement.
- Every rule was taken out in turn and its test failed (seven checks).
- `cargo fmt`, strict clippy (with and without `gain-staging-research`).
- Both fixture lanes: 56 test binaries, 937 passed, 0 failed, in each.
- Export identity, both features off, at `2537066` (clean stamp):
  987 fields, 0 differences against step 1's record, the fix set's,
  `main`'s and the beta-fixes baseline; the comparator's controls pass
  ([evidence](evidence/2026-12-08-followups/README.md)).
- `npm test`: 105 files, 1282 passed. `npm run verify:headless`: passed,
  100 scenario and viewport checks. The landing captures did not need
  re-making (their source digest did not change).
- The step 1 bench again at `2537066`: an export with the switch on still
  reuses audition's answer (12 of 12 runs) and the prepare job's repeat is
  still 0.00 s. Its absolute times were taken while other sessions were
  building on the PC and a disk clean-up was running, so they are not
  quoted here; step 4 re-takes them on a quiet machine.

**Not run:** the phone bridges (no wire type or shared behaviour changed);
Mac; anything by ear (nothing audible changed); a hand check of the line's
timing in the installed app.

**Left as it is.**

- A request that needs a real search still waits for the slot. That is the
  slot's job: one heavy background job at a time.
- A request already running for the same settings when playback starts is
  left to finish, as before. Press play straight after selecting a song
  whose numbers are not worked out yet, and what you hear waits for that
  search (up to about 4.4 s on a 4-minute song), then gets the exact
  numbers at once.
- After an edit the engine normally reports "measuring" within about a
  tenth of a second; the line waits 180 ms before it asks. If the engine
  were ever slower than that, the line's request would go out and compete
  as it did before.
- The background level measurement for `Preview LUFS` also uses the slot,
  and a song started meanwhile waits for it. That job already checked for
  finished work before queueing (step 1). A waiting song does look in the
  shared cache every 50 ms, so it takes an answer as soon as any job
  stores one.
