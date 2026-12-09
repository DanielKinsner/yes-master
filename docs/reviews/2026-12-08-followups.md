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
