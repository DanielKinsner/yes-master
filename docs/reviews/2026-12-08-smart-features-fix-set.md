# The 0.9.5 fix set on the smart features (2026-12-08)

Owner decisions, both 2026-12-08:

- Asked "Fix the re-bounce level mismatch before 0.9.5 goes public?":
  **"Yes, fix it first"**.
- After reading the read-only review, on the scope of 0.9.5: **"go with A
  but lets follow up immediately with everything else."** Option A: the
  merge, the re-bounce fix including the Smart Match side, the level-jump
  fix, and the two wording lines.

Branch `claude/loving-raman-8a1bf0`. Not merged to `main`; no version
change, release or deployment.

## Bottom line

- **All three parts of the fix set are on the branch and pass every lane.**
  1. A mix bounced over the same file is noticed by itself
     ([its own note](2026-12-08-rebounce-fix.md)).
  2. Switching Auto gain staging on for a song no longer makes the level
     jump before anything is measured (`dsp-2`).
  3. The two approved copy lines are in.
- **One thing for you to decide** (section 3): in a short window the gain
  staging block has no free line, so the hint "To compare by ear, turn on
  Preview LUFS." shows in the row's tooltip there instead of as a line.
- **With both features off, exports are still identical to `main`'s.**

## 1. The re-bounce fix: which paths, and which test proves each

| Path | Before | Now | Proof |
| --- | --- | --- | --- |
| Auto gain staging's level, when a song is played | The old mix's "level in" | The analysed level counts only for the file version that is loaded; for any other the loaded audio is measured | `the_analysed_level_is_not_applied_to_a_new_bounce_of_the_file`, `a_bounce_over_the_same_file_is_found_and_its_old_level_is_not_applied` |
| The same on a live edit | The same | The same function (`analysed_level`), given the loaded file's version | The same unit test covers the function. The audio thread's own call of it runs only with a sound device, so it is read, not executed, in tests |
| The Advanced line ("Not enough audio…" after a silent file was bounced over) | The silent file's verdict vetoed the new one | The verdict counts only for the file version it measured | `a_song_analysed_while_silent_is_usable_after_an_audible_bounce`; the command itself needs the app running, so its one changed line is read, not executed |
| Export, the tone profile (Adapt) | The old mix's | A render of a changed file analyses it again for that render | `a_render_never_applies_the_old_mix_tone_profile` |
| Export, Smart Match (`dsp-1`) | Moves computed for the old mix | The moves the export applies are exactly the new mix's | `an_export_with_smart_match_matches_the_new_mix_not_the_old_one` |
| The numbers, waveform and `REVIEW` badge on screen; Volume Match's source level | The old mix's | Re-analysed when the window becomes active, before a play and before an export | The app's "a new bounce over the same file is noticed" tests (focus, play, Mastered start, export, Album) |
| Play on a paused song | Resumed the old mix's audio | Loads the new file at the playhead | "loads the new file on Play and does not resume the old mix", "a paused song found changed on focus is loaded again by the next Play" |
| A bounce still being written | (n/a) | Not exported or played as Mastered; tried again when the file next changes | `a_failed_analysis_is_tried_again_when_the_file_next_changes`, "a file that cannot be analysed…" |

## 2. The first switch-on no longer steps the level (`dsp-2`)

**What you would have heard.** The first time you switched Auto gain staging
on for a song, the level moved at once, then moved again when the
measurement arrived about a second later (many seconds on `Reach target`).

**Why.** Two things happened before anything was measured:

- The app applied the song's "level in" immediately but left the limiter
  drive at zero. In mixing terms: it moved the input trim and waited to set
  the make-up. Level in alone moves the level by about its own size.
- The app keeps a small cache of what it has measured for the chain that is
  playing (its preview level, its Volume Match). Flipping the switch looked
  like "new settings" to that cache, so it threw away a preview-level boost
  that was still correct.

The reference song, "It's a coat", has a level in of exactly 0 by design, so
every earlier test and the hand test could not show it.

**Now.** While the app is measuring, nothing changes at all: the chain that
plays is, to the last coefficient, the chain that was playing. When the
measurement arrives, level in and the drive change together.

**Measured** (Universal, Intensity 0.75, ceiling −1; the level step at the
moment of switching on, old rule against now):

| Song | Its level in | Old rule | Now |
| --- | --- | --- | --- |
| "Doors Open" | +2.16 dB | +1.23 dB | 0.00 dB |
| `funk.wav` | −1.96 dB | −1.27 dB | 0.00 dB |
| "It's a coat" (the reference) | 0.00 dB | 0.00 dB | 0.00 dB |
| A quiet synthetic song, `Preview LUFS` on | +4.47 dB | +2.70 dB | 0.00 dB |
| The same, `Preview LUFS` off | +4.47 dB | +3.60 dB | 0.00 dB |

The review had estimated 1.5 to 4 dB; on the two real songs it measured
about 1.2 to 1.3 dB.

**What is left, unchanged by this fix.** With `Preview LUFS` off, the level
still changes once, when the measurement arrives: that is the feature
working (the switch-on version is a different level by design, which is
what the new hint is about). On `Reach target` with `Preview LUFS` on, the
exact result plays for a few seconds before its own preview level is
measured, as documented since 2026-11-30. (Changed the same day in the
follow-ups, step 5: that result is now held until its level is measured,
and the two arrive together.) Exports never used a pending value and are
untouched.

## 3. The two copy lines

- **Standard, Smart Match:** under "Pick a song you want this track to sit
  next to." a second line reads **"Matches tone. Loudness stays at your
  Loudness choice."** It shows before a reference is chosen. After a pick
  the line names the tone moves itself ("cleared 1.2 dB of mud…"), and the
  row has room for two lines at the smallest window, so the note is not
  repeated there. Checked at 1360×740: both lines show, nothing is clipped.
- **Advanced, Auto gain staging:** **"To compare by ear, turn on Preview
  LUFS."** under the numbers line, while the switch is on and `Preview
  LUFS` is off. It disappears when you turn `Preview LUFS` on.

**The open choice.** That block has a fixed height (the rule from the
layout work: the deck never grows, and the numbers keep their lines). In a
short window the numbers use every line it has. So the hint is drawn where
a whole line is free, and otherwise sits in the row's tooltip, which then
opens when you point at the switch.

| Window (inside size) | Hint drawn as a line? |
| --- | --- |
| 1440×900, 1680×971, 1920×1020 and taller, 2560×1361 | Yes |
| 1360×740, 1600×860, 1760×990, 1920×1001 and shorter | No: in the tooltip |

A 1080p screen with the window maximised is about 1920×1000 inside, just
under the line. Options:

- **A (as built, my recommendation):** keep the numbers whole; the hint
  shows where there is room and in the tooltip elsewhere.
- **B:** always draw the hint and let the numbers shorten to one line with
  an ellipsis in short windows ("Level in −2.4 dB · limiter drive +2.6 dB ·
  limiting…"). A two-line change.
- **C:** move the hint next to the `Preview LUFS` checkbox in the track
  header. It needs its own small layout pass; that header is tight at
  1440 wide.

## What was run

Office Windows PC, Rust 1.100.0. Engine source unchanged after `7d74032`,
app source unchanged after `c64292c`.

| Check | Result |
| --- | --- |
| New engine tests for the first switch-on (one in the normal suite, one in the fixture lane) | pass; each half of the fix removed in turn fails the first |
| New engine test for the Smart Match export side | passes; fails with the export's lock removed |
| New app tests for the two copy lines (view, row, Standard) | pass |
| `cargo fmt --check`; strict clippy, all targets, with and without `gain-staging-research` | clean |
| Fixture lane (`AMS_RUN_REAL_FIXTURE=1`), "It's a coat" and `funk.wav` | 56 test binaries, 930 passed, 0 failed, 58 opt-in tests not run |
| Fixture lane, "Doors Open" and `funk.wav` | 56 test binaries, 930 passed, 0 failed, 58 opt-in tests not run |
| `npm test` | 105 files, 1,279 tests, all pass |
| `npm run build` | passes |
| `npm run verify:headless`, taught the two new lines (the Standard pick scenario expects the note; the gain staging deck check holds the hint to its rules at every console size) | passes: the landing suite and 100 app checks |
| Landing asset gate (captures re-made; Standard is a captured surface) | passes |
| The gain staging hint, looked at in the page at seventeen window sizes; Standard's note at the 1360×740 minimum | as in section 3 |
| Export identity, both features off, at `c64292c` (clean stamp), against this branch's two earlier records, `main`'s and the beta-fixes baseline | 987 fields, 0 differences, for all four; the comparator's four controls pass ([evidence](evidence/2026-12-08-rebounce-fix/README.md)) |

The Smart Match export test was written after the two fixture lanes had
run, so it is not in their count; it was run on its own, with the other six
tests of its file. Bridges (iPhone, Android) were not re-run: no shared type
changed.

## Not checked

- **By ear.** Nothing was listened to. The step is a measured loudness
  figure, not a listening result.
- **The installed window.** The copy lines were looked at in the browser
  preview of the same page, not in the installed app. That the installed
  app hears "the window is active again" is read from Tauri's source.
- **Mac.** CI has not run on this fix set.
- **The audio thread's own glue** (two call sites) runs only with a sound
  device; the functions it calls are tested, the calls are read.

## Hand test, on the installed app

First click `?`: the last line names the build the release session gave you
for this test build (it still says 0.9.4).

**A. The first switch-on, on an ordinary mix (not "It's a coat")**

1. New project, import an ordinary mix, for example "Doors Open". Go to
   Advanced. Leave `Preview LUFS` off.
2. Click Mastered and press Play. Let it play.
3. Switch **Auto gain staging** on. For the first second the sound should
   not change at all while the line says "Measuring this song…". Then the
   level moves **once**, as the line shows its numbers. (Before: it moved
   straight away, then again.) A small further settle when ` · refining…`
   clears is normal.
4. Switch it off and on again. That flip is from memory and immediate.
5. Tick `Preview LUFS`, wait for it to settle, and flip the switch again.
   Both versions should now sit at the same loudness.

**B. Where the two lines show**

6. With the switch on and `Preview LUFS` off, look under the numbers line:
   "To compare by ear, turn on Preview LUFS." If your window is short and
   you do not see it, point at the switch: it is in the tooltip. Tick
   `Preview LUFS`: it goes away.
7. Click `Back to Standard`. Under **Smart Match**, before choosing a
   reference, you should read two lines: "Pick a song you want this track
   to sit next to." and "Matches tone. Loudness stays at your Loudness
   choice."

**C. A mix bounced over the same file**

8. The eight steps in [the re-bounce note](2026-12-08-rebounce-fix.md)
   ("Hand test"): replace the file, click back on the app, and watch it
   re-read the file by itself.

## What comes next: my recommended order for the rest of the review

Each item is its own change, one after another on this line, because they
touch the same engine files. Nothing here starts before your go.

1. **Speed, part 1 (files stay bit-identical): `perf-1` and `perf-2`.** An
   export with the switch on reuses the answer audition already has and
   takes `main`'s faster renderer; the "already done?" check stops
   measuring the same thing two or three times. Proof: the export-identity
   harness, plus the speed bench before and after. This also removes the
   known one-second Cancel delay on that path.
2. **Speed, part 2: `perf-5`, `perf-3`, `rob-1`** (the one "worker
   ticket"). The song you just selected stops waiting behind a background
   job; the Advanced line reads a cached answer without queueing.
3. **Speed, part 3: `perf-4`.** The exact search's set-up across cores, and
   `Reach target`'s second render.
4. **Re-time (`perf-6`)** with the features on, pinned to 4 and 8 cores, so
   the waits are measured numbers for a laptop too.
5. **Three small truth fixes from the release-readiness list**, after the
   speed set because they sit in the same code: the receipt judged twice on
   lossy formats (F11), the fast estimate depending on the core count
   (F09), and the few seconds on `Reach target` named in section 2.
6. **Wording and small product items, one screen change:** clearer cap
   warnings (`product-5`), the gain staging explanation and a heading for
   its two tabs (`product-4`), strength in Standard (`product-7`), and the
   parked wording calls (V4, V7, V13). I would bring you the whole list of
   sentences once, with a recommendation for each. The lesson from the
   hint above applies: each new line needs its room checked first.
7. **Two features, each with its own short plan:** measure the reference's
   loudness and offer it (`product-2`, the review's most valuable next
   feature), then "use this reference for every song" with a recent list
   (`product-6`). Both store something new in a project, so the plan
   covers opening such a project in 0.9.5.
8. **The sound questions** (`product-1`, `dsp-3`, `dsp-4`, `dsp-5`):
   measured evidence first, on your unmastered mixes for `dsp-3`. I bring
   numbers and options; nothing that changes the sound ships without your
   decision.
9. **Housekeeping** (`bloat-1`, `arch-2`, then `arch-1` and `arch-3`) last,
   when the features have stopped moving.

Also listed, small: a bounce of a different length keeps the old length on
the time ruler; a Linux baseline for the headless layout gate.
