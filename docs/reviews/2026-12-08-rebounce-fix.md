# A mix bounced over the same file is now noticed (2026-12-08)

Owner decision, 2026-12-08, asked "Fix the re-bounce level mismatch before
0.9.5 goes public?": **"Yes, fix it first"**.

Branch `claude/loving-raman-8a1bf0`. Not merged to `main`; no version
change, release or deployment.

## Bottom line

- **Fixed.** When you bounce a fixed mix over the same file while its
  project is open, the app now re-reads the file by itself: the next time
  the window is active, the next time you press Play, or the next time you
  export, whichever comes first. Nothing to click.
- **It was wider than the level.** The same stale reading also reached the
  exported file through Smart Match and Adapt (the review's `dsp-1`), and a
  paused song resumed the *old* mix's audio. All three are closed by the one
  fix.
- **The review bot's lead on the pull request was real** and is covered: a
  song first analysed while silent stayed "not enough audio to measure" for
  Auto gain staging after an audible bounce replaced it.
- **Nothing changes for a file you did not replace.** With both features
  off, exports are still identical to `main`'s (see "What was run").

## What was wrong

In video terms: the app kept a render cache of each song (its loudness, its
loudest peak, its tone profile) and never checked whether the source clip
had been replaced. The cache was filed under the song's ID only. Nothing
recorded *which version of the file* it had measured.

Playback and export already notice a replaced file, by its "date modified".
The analysis never did. So after a bounce over the same name:

| What read the old analysis | What you got |
| --- | --- |
| Auto gain staging, in playback | "Level in" from the old mix until the exact measurement arrived, and for a song first analysed while silent, no gain staging at all |
| Smart Match and Adapt, in playback **and in the export** | Tone moves computed for the old mix, applied to the new one |
| The numbers and the waveform on screen | The old mix's |
| A paused song | Play resumed the old mix's audio; only an Original/Mastered flip loaded the new file |

The stale analysis itself already ships in 0.9.4 (Adapt reads it there).
The smart features made it matter more.

## What changed

**Engine (`440efdb`).**

- Each analysis is stamped with the version of the file it measured: its
  full path and "date modified", the same identity the decode cache uses.
- One new question the app can ask the engine: "which of these songs'
  files are no longer the version you analysed?" (`changed_sources`).
- Auto gain staging uses the analysed level only for the file version that
  is loaded. For any other version it measures the loaded audio itself,
  which is what it already does while an analysis has not arrived.
- A second lock on the export: a Track Master render of a file that
  changed since its analysis analyses it again for that render. The app
  normally gets there first (next list); this covers the gap between the
  app's check and the render.
- A bounce that is still being written cannot be read. The attempt is
  remembered, so the file is tried again when it next changes, not on
  every check.

**App (`b0c19e5`, with `987160f` and `bbf2d82`).** The app asks that
question, and re-analyses what changed exactly as the Re-analyze button
does:

- **when the window becomes active again** (you come back from the DAW):
  every song in the project;
- **before a play:** Play on a paused song loads the new file at the
  playhead and does not resume the old audio. An Original/Mastered flip
  and every other load go through the same check;
- **before a Track export, a preview render and an Album export**, after
  the save dialog, so the master and its report describe the file on disk.

A song that is *playing* its old file when the window becomes active
switches to the new file at the same spot, with the same short crossfade as
an Original/Mastered flip. A file that cannot be analysed is not exported
or played as Mastered; the analysis error is shown. For an unchanged file
the cost is one quick question to the engine: a paused song still resumes.

No saved-project format changed: the stamp lives in memory only, and old
projects open as before.

## What was run

Added with the fix set (`2026-12-08-smart-features-fix-set.md`, which lists
the proof path by path): a seventh engine test,
`an_export_with_smart_match_matches_the_new_mix_not_the_old_one`, for the
export's side of Smart Match. The table below is the run made for the
re-bounce fix alone.

Office Windows PC, Rust 1.100.0. Engine source unchanged after `440efdb`,
app source unchanged after `bbf2d82`.

| Check | Result |
| --- | --- |
| New engine tests, `tests/source_rebounce.rs` (real files written over on disk) and one audition test | 6 of 6 pass |
| The same six with the version check switched off | 5 fail, 1 passes (the one that pins "no recorded version behaves as before") |
| New app tests, "a new bounce over the same file is noticed" | 11 of 11 pass |
| The same eleven with the app's check switched off | 10 fail, 1 passes (the one that pins "an unchanged file still resumes") |
| `cargo fmt --check` | clean |
| Strict clippy, all targets, with and without `gain-staging-research` | clean |
| Fixture lane (`AMS_RUN_REAL_FIXTURE=1`), "It's a coat" and `funk.wav` | 56 test binaries, 928 passed, 0 failed, 58 opt-in tests not run |
| Fixture lane, "Doors Open" and `funk.wav` | 56 test binaries, 928 passed, 0 failed, 58 opt-in tests not run |
| `npm test` | 105 files, 1,275 tests, all pass |
| `npm run build` | passes |
| `npm run verify:headless` | passes: the landing suite and 100 app checks |
| Landing asset gate (captures re-made with `npm run capture:landing`) | passes |
| Export identity, both features off, at `bbf2d82` (clean stamp), against this branch's `export-f27cdd6.json`, `main`'s `export-fe4a076.json` and the beta-fixes baseline | 987 fields, 0 differences, for all three; the comparator's controls pass ([evidence](evidence/2026-12-08-rebounce-fix/README.md)) |

Bridges (iPhone, Android) were not re-run: no shared type changed, and the
bridges do not call the new code.

## Not checked

- **The real window.** That the installed app hears "the window is active
  again" was read from Tauri's source (it sends `tauri://focus` to the
  page) and tested with the page's own focus event, not watched in the
  installed app. Play and Export do their own check and do not depend on
  it. Step 4 of the hand test shows it.
- **By ear.** Nothing was listened to.
- **A real DAW bounce.** The tests write files the way a bounce does; no
  DAW was used.
- **Mac.** CI has not run on this change.

## Limits, and what is left

- **A bounce with a different length.** The song's length in the list and
  on the time ruler is read at import and is not re-read (it is not after
  reopening a project either, in 0.9.4 as well). The audio, the waveform
  and every measurement are the new file's. Small; listed, not fixed here.
- **Album.** Album playback takes the same checks as Track, and an Album
  export is planned from fresh analyses.
- **A sleeping disk.** Play on a paused song now asks the disk one question
  first. On a drive that has spun down, that Play waits for the drive, as
  an Original/Mastered flip and an export already did.
- **Phones.** The iPhone and Android bridges keep no file version. They
  have no "bounce over the same file" workflow today.
- **Still open from the review, not part of this fix:** `dsp-2`, the level
  step on the *first* switch-on of Auto gain staging for a song.

## Hand test, on the installed app

This is part C of the fix set's hand test
([2026-12-08-smart-features-fix-set.md](2026-12-08-smart-features-fix-set.md)),
which also covers the first switch-on and the two copy lines.

You need one song and a second, clearly different file to put in its
place. A real bounce from your DAW over the same file is the best test.
Without a DAW, use two files you already have, for example "It's a
coat-original-test.wav" and its LANDR Warm-High master:

0. **Which build.** Start YES Master and click `?`. The last line names the
   build: `YES Master 0.9.4 · build …`, with the commit and time the
   release session gave you for this test build. (It still calls itself
   0.9.4; only this line tells it from the public one.)
1. **Set up.** Make a folder on the Desktop. Copy the original mix into it
   and name the copy `song.wav`. Copy the LANDR master in as `new.wav`.
2. **Open it.** In YES Master: New project, import `song.wav`. Go to
   Advanced and switch **Auto gain staging** on. Wait until its line stops
   saying ` · refining…`. Note three things: the `Level in` number on that
   line, the `Source … LUFS` text in the INSIGHT row under the title, and
   the shape of the waveform.
3. **Play, then pause.** Click Mastered, press Play for a few seconds,
   press pause somewhere in the middle.
4. **Replace the file.** In Explorer: delete `song.wav`, then rename
   `new.wav` to `song.wav`. (Or bounce over it from the DAW.) Click back on
   YES Master and click nothing else. Within a second or two you should
   see, by themselves:
   - the INSIGHT row shows `REVIEW` and a different `Source … LUFS`;
   - the waveform redraws as the new file;
   - the Auto gain staging line says "Measuring this song…", then settles
     on a different `Level in`.
5. **Play.** Press Play. You should hear the **new** file, from where the
   playhead was, at a sensible level.
6. **Export.** Create the master. On the receipt, the `Auto gain staging:`
   line should show the same `Level in` and limiter drive as the line on
   screen.
7. **While it plays (optional).** Start playback, replace the file again
   with a third one, click back on YES Master. The sound should switch to
   the new file at the same spot, with no click.

If step 4 shows nothing until you press Play, the window signal is not
arriving. Tell me; steps 5 and 6 should still pass, because Play and Export
check for themselves.
