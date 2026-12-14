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

## Step 3: speed, part 3 (`perf-4`). Done.

**Bottom line.** The slow, exact measurement behind ` · refining…` (the same
one an export runs when nothing is worked out yet) now uses more than one
core for its set-up, and a `Reach target` export no longer renders the same
pass twice. On a 4-minute song the exact measurement is about half a second
quicker (about 4.1 s down to about 3.5 s); the one bright test song on
`Reach target` exports in about 9.5 to 10 s where it took about 12.5 s.
The half second is less than the review guessed (about 1 s). Every sample, every number and every exported file is
exactly as before.

In editing terms: the set-up was three jobs queued on one render node that
never needed to wait for each other. Now two run side by side, and one of
them is split into strips.

**What changed** (`807e17b`; the website demo engine rebuilt in `edb3ea5`,
because it shares the DSP file).

- **The capture ahead of the limiter.** The search first runs the song
  through everything before the limiter. That now uses two threads as an
  assembly line: EQ on one, compressor and the rest one block behind on the
  other. Each stage keeps its own memory and sees the same samples in the
  same order, which is how `main`'s export renderer already works, so the
  result is bit-identical to one thread.
- **The two readings it starts from.** The loudness and the limiter's input
  level were read one after the other. They only read the capture, so they
  now run side by side, and the level scan is split across the cores. Each
  sample of that scan still looks back at its true history, so the split
  changes the order a maximum is taken in and nothing else.
- **`Reach target`'s delivered pass.** On bright material this search can
  stop at its final peak check and deliver an earlier, better pass. It used
  to render that pass a second time to deliver it. It now keeps the one
  pass it would deliver, while it goes on, and hands that over. One pass is
  kept at most, up to 256 MB (about 11 minutes of 48 kHz stereo); a longer
  song renders the pass again as before. The progress bar then jumps to the
  end instead of moving through that extra render.

**Measured** (office PC, release build, 16 worker threads, medians of 3,
seconds; the same bench from a copy built before and one built after, run
back to back, `speed_gain_staging_waits`):

| Exact search alone | Before | After |
| --- | --- | --- |
| "It's a coat", Clean | 4.28, 4.17 | 3.56 (one disturbed run: 4.56) |
| "It's a coat", Reach target | 4.28, 4.10 | 3.83, 3.58 |
| "Doors Open", Clean | 4.11, 4.02 | 3.58, 3.08 |
| "Doors Open", Reach target | 4.09, 3.93 | 3.45, 3.09 |
| `funk.wav` (bright), Clean | 5.74, 5.65 | 5.24, 4.84 |
| `funk.wav`, Reach target | 9.81 (one disturbed run: 12.79) | 9.54, 9.05 |

| Track export, WAV, switch on, nothing resolved yet | Before | After |
| --- | --- | --- |
| "It's a coat", Clean | 4.75, 4.65 | 3.73 (one disturbed run: 4.87) |
| "It's a coat", Reach target | 4.79, 4.65 | 4.34, 4.09 |
| "Doors Open", Clean | 4.50, 4.31 | 4.03, 3.54 |
| "Doors Open", Reach target | 4.54, 4.38 | 3.99, 3.58 |
| `funk.wav`, Clean | 6.15, 5.94 | 5.71, 5.16 |
| `funk.wav`, Reach target (delivers an earlier pass) | 12.53 (one disturbed run: 13.10) | 10.07, 9.46 |

Two figures per cell are the medians of the two rounds (before, after;
then after, before). The PC was shared with other sessions all evening and
its speed drifted by about 0.3 s between rounds: an export with the switch
off, which this step does not touch, read 2.66 to 3.03 s for "Doors Open"
across the four runs. So read these as "about half a second, sometimes
more", not as exact figures. A "disturbed run" is one where that unchanged
control was itself 0.4 to 0.7 s slow.

`Reach target`'s delivered pass, both ways in one process and back to back
(`speed_reach_target_delivered_pass`, `funk.wav`, target -9, four passes,
the third delivered): rendered twice 11.65 s (11.48 to 11.82), kept
9.47 s (9.38 to 9.52), and the two files are identical. At -11 (five
passes, the fourth delivered) the first run read 13.40 s against 12.48 s
with a wide spread, and a second run was taken while another session was
compiling and is not usable; that case is re-taken on a quiet machine in
step 4. On "It's a coat" and "Doors Open" a `Reach target` search reaches
the target in one pass at these settings, so there is nothing to save.

The worker timeline (settings that also convert the sample rate), before
and after: the exact numbers arrive 0.55 to 0.84 s sooner (10.10 to 9.26 s
on "It's a coat" and 8.19 to 7.64 s on "Doors Open" with `Preview LUFS` on;
settled 5.74 to 4.93 s and 5.37 to 4.65 s with it off).

**Proof that nothing else moved.**

- New tests, each comparing bit for bit: the two-thread capture against the
  frame-by-frame one (six settings, two rates, mono and stereo, block
  edges, 0 to 3 spare threads) with the chain's state afterwards; the level
  scan split anywhere against the whole scan; the capture and both readings
  on budgets of 1, 2, 3, 4 and 9 workers; what the search keeps and hands
  back. The existing peak-check test now also compares the kept pass with
  the pass rendered twice and with a chain rebuilt from the reported gains:
  same samples, measurements, history and gains.
- Every piece was broken on purpose and its test failed (seven checks). One
  check first passed when it should not have: "hand back whatever pass was
  kept" went unnoticed, because in the test's song the kept pass is the
  right one. The keeping rule became a small unit of its own with a test
  that pins it.
- `cargo fmt`, strict clippy (with and without `gain-staging-research`).
- Both fixture lanes: 56 test binaries, 943 passed, 0 failed, in each. The unit suite also as a 2-, 3- and 4-core machine: 621 passed each.
- Export identity, both features off, at `686df60` (clean stamp; the code
  commits plus the bench):
  987 fields, 0 differences against step 2's and step 1's records, the fix
  set's, `main`'s and the beta-fixes baseline; the comparator's controls
  pass
  ([evidence](evidence/2026-12-08-followups/README.md)).
- `npm test`: 105 files, 1282 passed (the demo engine's drift test is green again after
  the rebuild). `npm run verify:headless`: passed, landing suite and 100 app
scenario and viewport checks.

**Not run:** the phone bridges (no wire type or shared behaviour changed);
Mac; anything by ear (nothing audible changed).

**Left as it is.**

- Each trial pass itself (limiter, sample-rate conversion, final check) is
  as before. The limiter cannot be split without changing its output.
- The fast estimate has its own, older way of splitting work, which is not
  exact (that is F09, step 5). It is untouched here.
- A `Reach target` search can in rare sequences end on a pass it did not
  keep; it then renders that pass again, as before.

## Step 5: three small truth fixes (F11, F09, the Reach target settle). Done.

**Bottom line.** Three places where the app said or played something
slightly different from what was true. None changes an exported file. Two
change what you hear for a few seconds while the app is still measuring.

### F11: a lossy export's receipt, judged twice (`c601b45`)

With Auto gain staging on, the receipt adds "Reached -9.6 LUFS of -9.0"
when the render fell short of the target. That was decided from the
loudness *before* encoding, while the loudness printed on the receipt, and
the export's "target not reached" note, come from the *delivered* file. On
an MP3, M4A or Ogg that lands near the line, the two could disagree. Both
now come from the delivered file. For a WAV nothing changes.

Test: a song whose loud band an MP3 at 128 kbps removes. The WAV reaches
the target and its receipt has no "Reached … of …" line; the MP3 of the
same render is short of it and its receipt says so. Without the fix the
MP3's receipt had no such line.

### F09: the fast estimate depended on the core count (`a706508`)

The fast estimate is the level that plays, on `Clean`, until the exact
result lands. It does its work in chunks, and the number of chunks was
however many worker threads it could get at that moment. So it followed the
machine's core count, and also whatever else was using the cores right
then (an export, an analysis). Where the chunks are cut changes the answer
slightly: each chunk's loudness meter starts without the history of the
one before.

**How much, on real songs** (measured before the fix, the worker budget
pinned to each value from 1 to 16; "It's a coat", "Doors Open" and
`funk.wav`, each at -9, -11 and -14):

- In eight of the nine cases the limiter drive was identical at every
  budget, and the predicted level moved by at most 0.01 dB.
- In the ninth, the bright song at -11, the drive ranged over 0.23 dB
  (+2.85 to +3.08 dB): fifteen of the sixteen budgets within 0.04 dB of
  each other, one 0.2 dB away.

So on these songs the estimate could not move by an audible amount with
the core count, or with another job holding part of the budget. The
audit's 3.6 LU was a synthetic stress signal, and the 12.4 dB case from
the Mac run was a research reading that never ships (`Reach target` has no
estimate). Three songs are not every song, which is why it is fixed and
not only measured.

**The fix.** The estimate now always cuts a song the same way: the way a
machine with the full budget does (16 chunks, fewer for a short song). The
core count only decides how many chunks run at once. Measured after: one
reading at every budget in all nine cases, and in all nine it equals what
this PC gave before. So nothing changes here; smaller or busier machines
now get this PC's answer. Exports never used the estimate.

The cost is on small machines: more warm-up work per pass (fifteen
two-second warm-ups where a 4-core laptop did one). Step 4's re-time below
is taken with this in, so its small-machine figures include it.

The test that recorded two outcomes by core count
(`reach_target_on_bright_material_has_no_estimate`, the one that failed on
the first Mac run and then on the Windows runner) is back to one outcome,
identical at three budgets.

### The Reach target settle (`eb75e24`)

With `Preview LUFS` on, an exact result went to the audio at once and its
own measured level a few seconds later. In between you heard the new gains
with only part of the previous level correction: the sound changed twice,
and the first change was to a level that was neither the old sound nor the
new one. On `Reach target`, which has no fast estimate, that was every
change.

Now such a result is held until its own level is measured, and both arrive
together. Until then you keep hearing what you were hearing, and the line
keeps saying "Measuring this song…". The settled sound arrives when it did
before; only the in-between state is gone.

Unchanged: on `Clean` the estimate still plays first and the exact result
follows as before (its level was predicted, then measured, for it). With
`Preview LUFS` off there is no level to wait for.

**Proof.**

- New tests: `a_lossy_exports_receipt_is_judged_on_the_delivered_loudness`
  (F11); `the_estimate_is_the_same_at_every_worker_budget`,
  `the_estimates_chunked_work_does_not_depend_on_the_budget` and
  `the_fixed_range_layout_does_not_depend_on_the_budget` (F09);
  `an_exact_result_nothing_played_arrives_with_its_level` (the settle).
- Each fix taken out in turn, and its test failed. For F09 each of the
  estimate's chunked pieces was made budget-dependent again, one at a time:
  the loudness reading fails three tests and the stage capture one; the
  limiter pass and the level scan give identical output either way on the
  test signals, so nothing distinguishes them there (they use the fixed
  layout too).
- `cargo fmt`, strict clippy (with and without `gain-staging-research`).
  The unit suite: 626 passed, also as a 2-, 3- and 4-core machine.
- Both fixture lanes at `eb75e24`: 56 test binaries, 948 passed, 0 failed,
  in each.
- Export identity, both features off, at `eb75e24` (clean stamp): 987
  fields, 0 differences against steps 3, 2 and 1, the fix set's, `main`'s
  and the beta-fixes baseline; the comparator's controls pass
  ([evidence](evidence/2026-12-08-followups/README.md)).
- `npm test`: 105 files, 1282 passed.

**Not run:** `npm run verify:headless` and the phone bridges (no screen,
wire type or shared behaviour changed); Mac; anything by ear.

**Left as it is.**

- F09's other ingredients are untouched: the estimate is still an
  estimate (on the bright song at -11 it sits 1.4 dB from the exact drive
  at every budget, as documented), and its chunked loudness reading still
  differs a little from a whole-song reading. It is now the same little on
  every machine.
- A result the audio thread takes straight from its cache (settings
  already worked out) still applies at once, like any other edit, with its
  level following when it is not known yet.

## Paused here (2026-12-08, evening), on the owner's word

Done and proven: steps 1, 2, 3 and 5. The 0.9.5 line's `37fcbae` is merged
in (`b69c7df`). The decision brief for steps 6 to 8 is written
([2026-12-08-followups-decisions.md](2026-12-08-followups-decisions.md));
nothing in it is built. A small parity test for the constants the smart
features keep in both Rust and TypeScript is in
(`src/lib/smart-feature-parity.test.ts`, the review's `arch-2`).

**Step 4, the re-time (`perf-6`), is not done.** How to take it on resume:
build the release test binary once at the commit under test, copy it, and
run the copy (so nothing rebuilds under it): `speed_gain_staging_waits`
(three songs, `clean;reach`, 3 runs) and `v2_worker_timeline` (twice per
song), as this PC, then with the process pinned to logical processors 0 to
7 and `YES_MASTER_LOGICAL_CORES=8`, then 0 to 3 and `=4`, then the timeline
alone at 3 and 2 cores for the estimate. Run nothing else from the session
meanwhile: the first pass was spoiled by compiling on the other cores. The
benches print their tables to stderr. About 75 minutes of machine time.

**Housekeeping not done:** remove `MasteringChain::apply_limiter_drive`
(no caller; `dsp.rs`, so the website demo engine is rebuilt and the lanes
and the export-identity harness run) and the unused `.ags-controls` CSS
selector (headless lane); put the two research tools behind a cargo
feature (needs the phone bridge lanes); one version-aware resolver for the
analysis read sites that still trust the app's own check. None has a user
effect.

## Resumed 2026-12-11 on the owner's word

Owner, 2026-12-11: "yes you can restart on it." Asked "go with option A on
steps 6 and 7, and hold the sound questions until Codex's review lands?", he
answered "Yes, go". So: step 6 and step 7 at option A on every item; step 8
is held, its A options included; step 4 (the re-time) waits for a quiet
machine. The 0.9.5 line (`37fcbae`) is on `main` since the same day; this
branch already contained it.

## Step 6: wording and small product items. Done.

**Bottom line.** Six places now say more plainly what the two features did.
No audio changes anywhere: the last item changes numbers on screen and in
the receipt in one unusual case, and nothing else.

Two things came out differently from what the decision brief said. Both
are yours to overrule (see "For you to check" below).

**What changed** (all at the option you approved).

- **6a. The gain staging tabs have a visible heading and plain names.**
  "If it can't get this loud cleanly:" above the tabs, which now read
  **Stay clean** and **Push to target**. The engine, the receipt and the
  docs keep the names Clean and Reach target.
- **6b. A clearer "partial" notice,** "Some bands moved as far as Smart
  Match allows. Check it by ear.", and a reason for a band that closed
  nothing: its Closed cell carries a `*`, and under the strip it says "Not
  boosted: this track has almost nothing there."
- **6c. Standard says it matches at half strength:** `Matching "Song" at
  half strength: cleared 1.2 dB of mud.`
- **6d. A reason when the search stops short:** "Reached -9.6 LUFS of -9.0.
  This is as close as auto gain staging gets on this song.", in the
  Advanced line and under the receipt's line.
- **6e. An advisory note on a heavily limited `Reach target` export:**
  "Reach target limited this song by up to 9.4 dB to get to -9.0 LUFS.
  Check it by ear. Clean stops at 6 dB." It appears when that mode limited
  by more than 6 dB. Advice only; nothing is blocked.
- **6f. The Smart Match numbers are what the EQ really did.** With two EQ
  bands dragged onto each other the EQ cannot deliver the whole move.
  Measured: with Mid dragged to 3 kHz, a decided 4.0 dB midrange cut is
  delivered as 2.24 dB, and the line, the strip and the receipt now say
  2.2. With the bands where the Style puts them the numbers are exactly
  what they were (the whole engine suite passed unchanged before any new
  test was written).

**For you to check.**

1. **The heading is not on the tabs' own line, and in short wide windows
   it is not drawn.** The brief said it "sits on the tabs' own line". It
   cannot: the block is 190 px wide at 1360x740 and the heading alone is
   136 px. It has its own small line above the tabs. At 1360x740 that
   costs nothing (measured: the status line keeps its two lines; I made the
   tabs a little tighter so "Push to target" does not wrap). In the deck's
   shortest wide sizes (1760x820 and 1920x820 in the checks) it would take
   the status line's only line, so there it gives way, like the "compare by
   ear" hint, and the tabs keep their new names.
   - **A (my recommendation):** keep it as built.
   - **B:** always draw the heading, and let the status line go to the
     tooltip at those sizes.
   - **C:** drop the heading, keep only the new tab names.
2. **Two approved sentences name the old tab names.** The export note (6e)
   says "Reach target limited… Clean stops at 6 dB", as approved, while the
   tabs now read "Push to target" and "Stay clean" (6a). I built both
   exactly as approved and did not write a sentence you have not seen.
   - **A (my recommendation):** change the note to the tab names: "Push to
     target limited this song by up to 9.4 dB to get to -9.0 LUFS. Check it
     by ear. Stay clean stops at 6 dB."
   - **B:** keep it as approved.
3. Smaller: the brief's example for 6c read "Matched to "Song" at half
   strength"; the app's sentence starts "Matching", so only the three
   approved words were added. The "Not boosted" sentence sits under the
   strip with a `*` on the band, because a sentence does not fit under one
   column of six.

**Proof.**

Commits: `7dd6b9e` (the reported move and the withheld flag, engine and
demo engine), `f62de90` (the export note), `2a1137b` (the wording, its
tests, the headless checks and the re-made landing screenshots).

- **Engine:** `cargo fmt --check` and `cargo clippy --all-targets -D
  warnings` clean, also with `--features gain-staging-research`; the whole
  suite 56 test programs, 952 passed, 0 failed. Before any new engine test
  was written the suite passed unchanged (949), which is the evidence that
  the default-position numbers did not move.
- **The delivered move, measured** (`the_line_and_the_receipt_report_the_
  move_the_eq_made`): with Mid dragged to 3 kHz, decided -4.00 dB in the
  mids, delivered -2.24 dB (spill into the neighbours -0.30, -0.38 and
  +0.19 dB); the other two dragged layouts deliver -3.99 dB and still
  report -4.0.
- **App:** `npx tsc --noEmit` clean; `npm test` 106 files, 1293 passed.
- **Screens:** `npm run verify:headless` passed, 100 scenario and size
  checks. Its first run failed, usefully: with the heading always drawn,
  1760x820 and 1920x820 reported "the gain staging line shows no whole
  line while on". That is what the give-way rule fixes, and the lane now
  requires the heading to give way at exactly those sizes and nowhere
  else.
- **Room at 1360x740**, measured in the browser preview: heading 11.5 px
  on one line (136 px of text in a 190 px block), tabs 14.7 px on one
  line, status line two lines (27.5 px), the same two lines it has
  without the heading.
- **Fault checks:** each fix taken out in turn, its test must fail, the
  fix put back: 17 of 17 caught (11 in the app, 6 in the engine). One was
  not caught at first (Standard's use of the "at half strength" sentence);
  a unit test was added for it and it is caught now.
- **Landing screenshots** re-made (`npm run capture:landing`), because the
  interface they are bound to changed; `npm run verify:landing-assets`
  passes. These are the branch's own captures, not the 0.9.5 release's.

- **No exported file moved:** the export-identity harness on the committed
  tree (build stamp `5b8afad`, clean): 987 fields, 0 differences against
  five earlier records. The private-fixture lane, twice: 56 test programs,
  952 passed, 0 failed, each.
- **Phone bridges** (the Smart Match readout record gained a field):
  iPhone check clean and 46 tests passed; Android 26 tests passed and the
  API-29 cross-check clean. Details in
  [the evidence note](evidence/2026-12-08-followups/README.md), step 6.

**Not run:** Mac; anything by ear (nothing audible changed); a hand check
in the installed app; no timing (none of this is on a timed path).

## Step 7a: the reference's loudness. Done.

**Bottom line.** When you pick a Smart Match reference, the app now also
reads how loud that song is and shows it: "Your reference: -8.3 LUFS". In
Advanced one button takes it as your song's loudness target. In Standard
the nearest Loudness choice is marked. Nothing changes until you press or
pick, and no audio path changed.

Think of it as the reference's level meter reading, printed next to the
reference. The match itself is still tone only.

The short plan came first, as asked:
[reference loudness](../plans/2026-12-11-reference-loudness-plan.md). Its
table says how a project saved by the new build opens elsewhere: in 0.9.5
everything is there and the loudness number is skipped; in 0.9.4 it is as
today for any smart-feature project.

**What changed.**

- **Engine** (`ca52e9f`): the pick measures the loudness from the audio it
  already decodes, and keeps one number with the reference.
- **App** (`03fea42`):
  - the row reads "Your reference: -8.3 LUFS" under its result line;
  - Advanced: **Use reference loudness** sets the song's target to it. Same
    as typing the number: the profile becomes Custom, one undo step. The
    button greys out once the target is there;
  - Standard: the line, and the nearest Loudness choice carries **closest
    to your reference**;
  - a reference picked before this build has no loudness: the line shows a
    dash and offers **Measure again**. Pick the file once more; the switch
    and the amount stay as they are.

**Small calls I made** (say if you want any changed).

- A reference louder than the loudest target the app allows (-6 LUFS) sets
  -6.0; the line still shows its real loudness.
- A reference exactly between two Standard choices marks the quieter one.
- "Measure again" does not switch the match on if you had it off.
- The older-reference line reads "Your reference: — LUFS" (the dash the
  strip already uses for "no number"), so no new sentence was written.

**Proof.**

- **Engine:** format and both lint passes clean; whole suite 56 test
  programs, 958 passed, 0 failed.
  - The loudness is the meter's own reading; audio 6 dB quieter reads 6.02
    LU lower; a 1 kHz tone at -23 dBFS reads -23.0 LUFS, as the standard
    says it must.
  - An active match renders the same samples with the number and without
    it, at every preset and three sample rates.
  - A project keeps the number; a reference without one is written exactly
    as 0.9.5 wrote it; a stand-in for 0.9.5's record reads the new one and
    writes it back without the number.
- **App:** type-check clean; `npm test` 106 files, 1319 passed.
- **Screens:** `npm run verify:headless` passed, 100 checks, with new ones
  for the line, the mark, "Measure again" (also switched on) and a press of
  the Advanced button. Run once against a deliberately broken build, the
  new checks failed as they should (mark missing; target not set).
- **In the browser, by hand:** pressed "Use reference loudness": the target
  went from -14.0 to -8.3 LUFS, the profile to Custom, undo lit up, and
  the button greyed out.
- **Room at 1360x740, measured:** Standard's loudness line ends 3 px inside
  the window under a two-line result, also with the "Measure again"
  button; the three Loudness choices keep their 39 px. The Advanced popover
  is 355 px tall and inside the window.
- **Fault checks:** 19 of 19 caught (16 in the app, 3 in the engine).
- **No exported file moved:** export identity on the committed tree
  (build stamp `d66e526`, clean): 987 fields, 0 differences against five
  earlier records. The first private-fixture lane: 958 passed, 0 failed.
  The second lane and the phone bridges were cut off when the app
  restarted on 2026-12-11; all of them were run again after the merge
  below, on a tree that contains this step.

**Not run:** Mac; anything by ear (nothing audible changed); a hand check
in the installed app with a real reference file; older builds themselves
were not launched (the claim rests on their source: neither 0.9.4's nor
0.9.5's records refuse unknown fields, and a test reads the new record
with 0.9.5's shape).

## Main at 0.9.5 merged in (2026-12-14)

The app restarted on 2026-12-11 and cut the work off. On 2026-12-14 `main`
was at `a9c80c5`: pull request 68 (four fixes from Codex's DSP review, two
display fixes from a hand test of the installed build, version 0.9.5).
Merged into this branch as `a822c36`, a merge and not a rebase.

**Conflicts, and how each was settled.**

- **The app's main hook** (`useTrackMaster.ts`). Both sides touched the
  Auto gain staging live line. Step 2 here had moved its definition up,
  where the readout request needs it. Main added a condition to it at the
  old place: the live line counts only while the loaded audio is the
  current version of the file. It is defined once, at the earlier place,
  with main's condition. So the readout request follows it as well: while
  the loaded audio is an old version, the line for the file on disk is
  asked for and shown, which is what main's fix is for.
- **The live queue doc:** both top entries kept.
- **Landing screenshots and the website demo engine:** generated from
  sources that differ on this branch, so neither side's copy was kept.
  Both were re-made from the merged tree.

The engine's `dsp.rs` merged with no conflict and is the plain sum of both
sides. Main's change is in the stage after the limiter of a chain that
inherits another's state; this branch's addition there
(`process_stages_offline`) runs only the stages ahead of the limiter.

**Proof on the merged tree** (`07d493c`).

- Format and both lint passes clean. Engine suite: 56 test programs, 962
  passed, 0 failed, main's three gain-transition tests included.
- Export identity (build stamp `07d493c`, clean): 987 fields, 0
  differences against five earlier records, main's own 0.9.5 record
  (`export-a471d5b.json`) among them.
- The private-fixture lane, twice: 56 test programs, 962 passed, 0 failed,
  each.
- Phone bridges: iPhone check clean and 46 tests passed; Android 26 tests
  passed and the API-29 cross-check clean.
- `npm test` 1327 passed; `npm run verify:headless` passed, 100 checks;
  the landing screenshot gate passes with the re-made captures.

**Codex's finding 4 and step 6f.** The review found that Smart Match "can
cut a band it reports as boosted" when two EQ bands are dragged almost onto
each other. Reproduced here: with Low Mid at 750 Hz and Mid at 800 Hz and a
reference that wants opposite moves in neighbouring bands, a decided 3.0
dB low-mid boost leaves the fitted EQ as a 0.2 dB cut. Step 6f already
reports the delivered value, so the line, the strip and the receipt no
longer claim the boost; `07d493c` pins that
(`a_move_the_fitted_eq_reverses_is_not_reported_as_made`). The other half
of the finding, whether to refuse or reduce a move the EQ reverses, changes
the sound in those layouts. It is an owner decision and belongs with the
held step 8.

## Step 7b: reuse a reference. Done.

**Bottom line.** A reference you measured once can be used again without
its file. "Choose reference…" and "Change…" now open a small menu with
your last five references and, in a project with several songs, **Use for
every song**. App only: no engine change, nothing new in a project file.

Like a saved grade you can drop on the next clip, instead of loading the
reference frame again for every clip.

The short plan came first, as asked:
[reuse a reference](../plans/2026-12-11-reuse-a-reference-plan.md).
Opening a project in other builds: nothing new is stored in a project, so
0.9.5 opens it with every song's reference in place, and 0.9.4 behaves as
it does today for any smart-feature project.

**What changed** (`fbe64c2`).

- **The menu.** With something to offer, the button opens a menu: "Choose a
  file…", then "Recent" with up to five names, then "Use for every song".
  With nothing to offer it opens the file dialog directly, as before.
- **Recent references.** Picked and measured on this computer, newest
  first, five at most: name, tone numbers, loudness. No path, no audio,
  never in a project. Using one is instant.
- **Use for every song.** Copies the song's reference to every other song,
  switched on, keeping each song's own Match amount. One Undo takes it all
  back. If another song already has a reference it asks first: "3 other
  songs already have a reference. Replace them with "Name"?"

**For you to check.** The decision named "Use for every song" and "Choose
reference…". The menu and the question needed a few more words, which I
wrote plainly: "Choose a file…", "Recent", the question above, "Cancel" and
"Replace". Say if you want any of them worded differently.

**Proof.**

- **App:** type-check clean; `npm test` 108 files, 1358 passed.
- **Screens:** `npm run verify:headless` passed, 103 checks, with two new
  scenarios: the menu in Standard at both sizes (whole inside the window,
  worked from the keyboard, Space choosing without starting playback), and
  "Use for every song" in Track Master with four songs (the copy, the
  question on a second song, Escape cancelling the question only).
- **In the browser, by hand,** before the tests were written: the same
  flows in Standard and in Advanced's popover, by mouse and by keyboard.
- **Fault checks:** 21 of 21 caught.
- **Landing screenshots** re-made for the changed interface; the gate
  passes.

**Not run:** Mac; a hand check in the installed app; anything by ear
(nothing audible changed). No engine file changed, so the fixture lanes,
the export-identity harness and the phone bridges were not run again for
this step.

## Step 4: the re-time (`perf-6`). Done, on a PC that was in use.

**Bottom line.** The waits are now measured for a laptop too. A 4-core
machine takes about 1.7 times as long as this PC for an export and about
three times as long to play the first estimate after an edit. The one bad
case is a bright, hard song on `Push to target`: about half a minute.
Step 1's gain holds on every machine: once you have listened, an export
with Auto gain staging on costs the same as with it off.

**One caveat up front:** Premiere was open on this PC during the hour, so
single runs were disturbed. Every figure is "about"; the tables in
[the evidence file](evidence/2026-12-08-followups/retime-ce71a2b.md) show
the ranges.

| A 4-minute song, Auto gain staging on | This PC | 8 cores | 4 cores |
| --- | --- | --- | --- |
| Export after you have listened | about 4 s | about 4 s | about 6.5 s |
| The same export with the switch off | about 4 s | about 4 s | about 6.5 s |
| Export with nothing worked out yet | about 5 to 6 s | about 5 to 5.5 s | about 7 to 8 s |
| After an edit: the estimate is heard | about 1 to 1.5 s | about 2 s | about 3 to 4 s |
| After an edit: the exact numbers | about 8 to 15 s | about 10 to 15 s | about 16 to 27 s |

- **The bright test song** (`funk.wav`) is the slow one everywhere. Cold
  export on `Stay clean`: 7 to 8 s here, about 16 s on 4 cores. On `Push
  to target`: 16 s here, 13 s on 8 cores, 29 s on 4 cores; an edit settles
  in 21, 19 and 42 s.
- **Two- and three-core machines** (the estimate alone, one worker): the
  estimate is heard after 5 to 7 s and the exact numbers after 23 to 46 s.
- **The review's guess was right** (`perf-6`: "likely worse on laptops"):
  the waits grow as the worker budget shrinks, 16 here, 6 on 8 cores, 2 on
  4.
- **Step 3's "about 2 seconds" for a `Push to target` export** was meant
  to be re-taken here. This run does not settle it: the medians were
  disturbed and the ranges overlap. The least disturbed readings agree
  with step 3 (9.8 against 11.9 s). Worth one more run on an idle PC.

**What was run:** the release bench built once at `ce71a2b` and run from a
copy; 31 bench runs over 65 minutes; no compiler running during any of
them. **Not run:** a real 4-core or 8-core computer (these are this PC
pinned to fewer processors, which keeps its fast cores and memory); Mac;
the installed app. Not repeated on an idle machine.

## After the release session's check (2026-12-14): one fix and two changes. Done.

The release session checked this branch at `04e6633` (every lane passed
there) and read every engine commit. It found one defect in step 1 and put
five items to the owner with a recommendation on each. His answer: **"Yes,
all five"** (the five are in the
[decision brief](2026-12-08-followups-decisions.md)). Three of them change
something, and all three are built. `main` at `73a6b73` (0.9.5 published)
was merged in first (`5c1e616`): both sides kept in the changelog and the
open threads, no code conflict.

### The fix: an export checks the audio before it takes audition's gains (`48e48f5`)

**Bottom line.** Step 1 let an export skip its own search when audition had
already worked out the gains for the same file and settings. "The same
file" meant the same path and the same "date modified". A new mix written
over the file can keep its date. The export then delivered the new mix with
the old mix's gains: peaks held, loudness off target. That is a wrong
master, and it could not happen before step 1. Now the export takes the
gains only when the audio it decoded is, bit for bit, the audio they were
worked out on. Anything else searches, as every export did before step 1.

In studio terms: the gains were filed under the tape's label, its name and
date. They are now filed with a fingerprint of what is on the tape, and the
export checks the fingerprint before it trusts the label.

- **How.** Every answer in the shared cache is kept with a fingerprint of
  the decoded audio: sample rate, channel count, number of samples and a
  64-bit hash of every sample's bits (the standard library's hasher, the
  one the settings key already uses; no new dependency). The export
  fingerprints its own decode, only when there is an answer to take, and
  compares. On a mismatch it searches and the log says so.
- **A second hole, found by the second test.** The source level audition
  remembers per file was filed under path and date too. After a
  replacement, once audition had decoded the new mix, it worked out the new
  mix's answer from the old mix's level; an export that took that answer
  delivered -11.80 LUFS where a cold export delivers -11.12 (the test's
  song). The remembered level is now bound to the same fingerprint.
- **What it costs.** About 0.05 s on a 4-minute song (the bench's own row
  for the check alone: median 0.046 to 0.056 s, 0.03 to 0.09 s over six
  runs; "It's a coat", 4:05, release build). Step 1's gain survives: an
  export after listening still costs what an export with the switch off
  costs (5.4 s against 5.5 s on `Stay clean`, 5.8 against 5.7 on `Push to
  target`), against 7.3 and 9.9 s with nothing worked out yet, and all six
  took audition's gains. The PC was busy during this run (load 51 to 97 %
  just before), so the export times are high and wide; the comparison is
  within one run. The fingerprint is taken only when there is an answer to
  check, so an export that searches pays nothing for it.
- **Not changed, because not asked:** audition's own reads. After such a
  replacement audition can keep the old mix's numbers, and its audio where
  it still holds the old decode: those are filed under the same path and
  date too. How long that lasts was not traced. The export is right either
  way. This is the rest of Codex's finding 6: the app as a whole does not
  notice a replacement that keeps its date.
- **Tests,** each seen failing before the change: other audio over the
  same file with the same date makes the export search and write what a
  cold export writes
  (`an_export_resolves_for_itself_when_a_replacement_keeps_the_timestamp`);
  a replacement audition has decoded and resolved is reused and equals a
  cold export
  (`auditions_resolution_of_a_replacement_uses_the_replacements_own_level`);
  the fingerprint tells audio apart by one bit of one sample anywhere, two
  samples changing places, the count, the rate, the channel count, and
  `-0.0` against `0.0`
  (`the_audio_fingerprint_tells_decoded_audio_apart_bit_for_bit`). The two
  tests that pin step 1's reuse still pass: same audio, same bytes.

No sound change: with the same audio the export takes the same gains as
before, and export identity is unchanged (below).

### The pop-up no longer stays up after a mouse click (`9a9f017`)

The owner's report on installed 0.9.5: he switched Auto gain staging off
and its pop-up stayed over the loudness number and the profile menu until
he clicked somewhere else. Cause, as the release session found: the rule
showed it for any focus inside the head row, and a mouse click leaves focus
on the switch. It now shows on hover and on keyboard focus only.

- **Still true, and reported as asked, with nothing added for it:**
  straight after the click the pointer is still over the switch, so the
  pop-up is still up and still covers the loudness number and the profile
  menu (measured in the browser: both covered). It goes the moment the
  pointer leaves the row. No click elsewhere is needed any more.
  (Answered the same day: "Yes, hide on click". A click now puts it away
  at once; see "Hide on click" below.)
- By keyboard nothing changed: Tab onto the switch shows it, and in Album
  Tab onto the head row shows it (the disabled switch cannot take focus).
- A web view too old for the selector this needs (`:has()`, missing on
  macOS 11) keeps the old rule, so the keyboard still reaches the pop-up
  there; the mouse fix does not apply on those. Not exercised: there is no
  such web view here.
- Headless, each check seen failing first: after a mouse click with the
  pointer moved away the pop-up is gone; Tab back shows it; leaving hides
  it; in Album, Tab onto the head row shows it.
- `App.css` is one of the landing captures' inputs, so the captures were
  re-made. Standard and Advanced came out byte-identical to `main`'s.
  **Album did not, and not because of this change:** that capture depends
  on timing. Its settle rule waits for the track count and one second, not
  for the album analysis, and three variants came out of three runs today:
  with "1 track left to analyze" (the one `main` has published), without
  it, and with each song's role ("Opener", "Album track", "Closer"). The
  committed one is the last, the settled list, taken with nothing else
  running. Making that capture wait for the analysis is on the list below.

### The export note uses the tab names (`7f39aef`)

"Push to target limited this song by up to 9.4 dB to get to -9.0 LUFS.
Check it by ear. Stay clean stops at 6 dB." A test reads the message's own
template in the engine and checks it against the tab names the interface
uses, so a rename on one side is noticed.

### Kept as built, on the owner's answer

The 6a heading (on its own line, giving way in the shortest wide windows)
and the 7b menu and question words.

### What was run

On the committed tree at `c8c9fbf`: export identity 987 values, 0
differences against six earlier records, the published 0.9.5's among them;
both private-fixture lanes 56 programs, 965 passed, 0 failed; the iPhone
bridge (check clean, 46 tests) and the Android bridge (26 tests, API-29
check clean); `npm test` 108 files, 1,359 passed; `npm run
verify:headless` passed, 103 app checks; the landing captures' gate
passed. `cargo fmt` and strict clippy (both ways) clean. The timing on
`e064d36`, release build, one song. No demo engine rebuild: none of its
files changed. Details: [evidence](evidence/2026-12-08-followups/README.md),
"After the release session's check".

**Not run:** Mac; anything by ear; a hand check in the installed app (the
pop-up was checked in the browser preview and by the headless lane, not in
an installed build); the fallback for web views without `:has()`.

## Hide on click, and a thrown scenario that explains itself (2026-12-14). Done.

**Bottom line.** Click the Auto gain staging switch and its pop-up is gone
at once, with the pointer still on the switch: the loudness number and the
profile menu behind it are in view straight away. It comes back the next
time you arrive. Separately, when the browser lane's scenario fails by
throwing, the failure now says what the page did, so a blank page explains
itself.

The owner's words: asked "Should the pop-up also drop away the moment you
click the switch?", he answered **"Yes, hide on click"**.

### Hide on click (`e1d81df`)

- **What happens.** A click in the head row (the switch, its label, or in
  Album the row itself) puts the pop-up away. It comes back on the next
  arrival, counted separately for the two ways in: for the mouse, once the
  pointer has left the row and come back; for the keyboard, once focus has
  left the head row and come back. So a keyboard user's next Tab onto the
  switch shows it even if the mouse is still resting on the row.
- **The keyboard, my call as asked.** Enter flips the switch and puts the
  pop-up away, the same as a click: you just acted, and want to see the
  result. Space on the switch is play/pause, as everywhere in the app except
  text fields, checkboxes and radios (the existing transport rule); it does
  not flip the switch and leaves the pop-up up. I did not change that rule.
  Tab away and back shows the pop-up again.
- **Album.** The switch is disabled there, and a browser sends no click for
  a disabled control. It now lets the pointer through to the head row, so a
  click there puts the pop-up away too. Nothing else changes: the head row
  had the same cursor.
- **How.** Two marks on the row (`data-tip-hover-off`, `data-tip-focus-off`)
  set by a click and cleared by the pointer entering or leaving the row, or
  by focus entering or leaving the head row. The CSS shows the pop-up for
  hover only without the first and for keyboard focus only without the
  second. The fallback for web views without `:has()` honours the focus
  mark too, so there a click now also puts it away until focus leaves.
- **Seen by hand** in the browser preview at 1440x900: right after the
  click, pointer still on the switch, the pop-up is hidden and "−9.0 LUFS"
  and "Hot master (−9)" are visible. Space with keyboard focus on the
  switch started playback and left the switch off and the pop-up up.
- **Tests, each seen failing first:** six component tests (the click marks
  both; the pointer leaving and returning clears the hover mark and moving
  inside the row does not; a key press with the pointer elsewhere leaves
  the next hover free; focus leaving and returning clears the focus mark; a
  click on the label clears on the next focus; Album). The headless lane:
  straight after the mouse click, with the pointer still on the switch, the
  pop-up is hidden; it comes back when the pointer returns; Enter flips the
  switch on and off and the pop-up stays away; Tab away and back shows it;
  in Album, a click on the disabled switch hides it and the next hover
  shows it.

### A thrown scenario explains itself (`1ed8615`)

The release session's first full headless run of `4d15afe` failed once:
`auto-gain-staging-advanced-stopped` at 1760x1125 stayed a blank page for
the whole 20-second settle and threw before any check ran. It passed on a
re-run and 70 reloads. The lane had kept nothing to explain it: on a throw
it reported only the thrown message.

- **Now** a thrown scenario's failure also carries: the page at the throw
  (address, load state, text length, element count, whether the app's root
  has anything in it), whether the renderer crashed, page errors, failed
  requests with their network error, responses of 400 and up, and every
  console message. The last twelve of each are in the failure; up to 200
  are in a `.diagnostics.json` beside the screenshot. Pass and fail are
  unchanged: nothing new fails a scenario.
- **Proved with a new standing control,** `--force-blank <scenario>`, which
  aborts every script request of one scenario. Before the change its three
  failures read exactly like the release session's: "never reached the
  "ready" state within 20000ms; last text began:" and nothing more. After
  it, each names the three aborted scripts (`net::ERR_FAILED`), shows the
  page loaded with no text and nothing in the app's root, and no crash.
- **Causes I would look at first** (not established): a script request
  failing at the network level, which leaves the page exactly this blank.
  On 2026-12-14 one of my own full runs failed in the landing suite with
  `net::ERR_NO_BUFFER_SPACE` on an image (Windows ran out of socket buffer
  space) while lanes, bridges and other checks ran at the same time; the
  same on a script would give this blank page. Or the renderer crashing
  under memory pressure, which the lane never recorded either. Both would
  now show in the failure.

### The landing captures

`App.css` and the row are capture inputs, so the captures were re-made.
They are not repeatable on this PC: two runs a few minutes apart gave
different Standard and Album shots, and neither change comes from this
round. Standard differs from `main`'s in the "Mastered" button's
background, caught partway through a transition (575 pixels). Album
alternates between its variants. Advanced came out byte-identical to
`main`'s in the committed run. The committed set is the first run's: its
Album shot shows every song analyzed, with no "analyzing…" left. Making
the capture wait for a settled page is on the list.

### What was run

`npm test`: 108 files, 1,365 passed (the six new tests among them), on
the code committed as `1ed8615`. `npm run verify:headless` on the
committed tree at `1ed8615`: passed, the landing suite and 103 app checks.
`npm run verify:landing-assets`: passed. Type check clean. The first full
headless run failed once on a check this round did not touch; see "The
one failure in the full lane" in the
[evidence](evidence/2026-12-08-followups/README.md).

**Not run:** Mac; the installed app; the fallback for web views without
`:has()`. No engine file changed, so no engine lanes this round.

## Added to the list on 2026-12-14, not started

From the 0.9.5 review and hand test, for this branch's list and not for
0.9.5:

- **Codex finding 6:** a replacement file that keeps its old timestamp is
  not noticed. Step 1's reuse of audition's result at export trusted the
  same identity (path and timestamp). **The export's part is fixed** (the
  section above). Still open: the app as a whole does not notice such a
  replacement, so audition can keep the old mix's numbers.
- **Codex finding 7:** the whole-track tone analysis drops the last
  partial window (up to 2.7 s at 48 kHz). Changing it moves every song's
  analysis a little: an owner decision, measured against the fixture
  corpus first.
- **The other half of finding 4** (above): with step 8.
- **Playback stuttered** for the owner while this PC was at 100% on all 24
  cores from builds. The audio thread's priority is worth a look.
- After a found bounce the engine prepares the old, still loaded audio
  once more before the new file.
- The INSIGHT badge read NEW where the hand-test note says REVIEW.
- **The landing page's Album screenshot depends on timing** (found
  2026-12-14 while re-making the captures): its settle rule in
  `scripts/capture-landing-assets.mjs` waits for the track count and one
  second, not for the album analysis. The one `main` has published shows
  "1 track left to analyze" and "analyzing…" on the fourth song. It should
  wait for the analysis, and the published one is worth re-taking. The
  Standard shot varies too (the "Mastered" button caught partway through a
  transition), so the whole capture should wait for a settled page.
- **A one-off in the headless lane** (2026-12-14): the Smart Match header
  control's tooltip did not appear within 3 s once, at 1760x1125, and never
  again in 24 runs of that check, nor in the full re-run. Not reproduced;
  recorded in the evidence file, "Hide on click".
