# Smart features brought up to date with `main` (2026-12-08)

Owner request, 2026-12-08: one branch that holds Smart Match, auto gain
staging and the Advanced layout **and** everything on today's `main`, proven,
for his hand test. Branch `claude/loving-raman-8a1bf0`, started at the top of
the feature stack (`6bdec2f`, `claude/advanced-layout-06d0cc`). `main` was
merged into it twice: `8c8945b` (merge commit `1cb6856`) and, when one docs
commit landed during the work, `5acd828` (merge commit `f27cdd6`). Nothing
is merged to `main`; no version change, release or deployment. The three
original feature branches are untouched.

## Bottom line

- **One build now has both.** The three smart features and the 111 commits
  `main` gained without them (the 0.9.3 fixes, the app basics, the 0.9.4
  Preview LUFS speed-up and the speed hunt) are on one branch.
- **With both features off, exports are the same as `main`'s**, checksum for
  checksum: the export-identity run compared 987 fields with 0 differences
  against `main`'s recorded run, and against the original baseline.
- **Speed is `main`'s.** With the features off, on the speed hunt's bench,
  old and new alternating: a four-song session analysed in 2.27 s against
  `main`'s 2.32 s; a WAV export of a 4-minute song 4.14 s against 4.29 s.
- **One defect was closed at the merge, as planned:** a Smart Match
  reference pick started in one project can no longer land in another
  project that shares the song ID.
- **Every lane passed on the merged result.** See "What was run".

## What the merge had to reconcile

17 files conflicted. Each was resolved so both sides survive; generated
files were rebuilt from the merged source, never hand-merged.

| File | What each side had done | Resolution |
| --- | --- | --- |
| `src-tauri/src/analysis.rs` | Both sides had lifted the same loudness and true-peak block into a helper. `main` also made analysis one FFT pass on helper threads. | `main`'s threaded analysis, calling the stack's `measure_source_level` (public: auto gain staging's level in reads the same numbers). `main`'s private twin of that helper is gone. |
| `src-tauri/src/dsp.rs` | Both sides had split `process_frame_inplace`. `main`: EQ, dynamics and limiter stages with separate state, so an offline render can run them on three threads, plus the exact dynamics shortcuts. Stack: stages, limiter drive, limiter and post gains as separate steps, so the gain staging resolver can re-run the limiter alone; and Smart Match's own corrective stage. | `main`'s structure. Smart Match's stage is the last step of the EQ stage and its state sits in the EQ part of the channel state. The limiter drive runs with the limiter (`BackHalf`), so the one-thread render, the two- and three-lane renders and live playback apply it at the same point. The stack's `process_stages_inplace`, `apply_limiter_drive`, `apply_post_limiter` and `fresh_limiter` remain for the resolver, built on `main`'s halves. |
| `src-tauri/src/engine.rs` | `main`: the job is published before the decode, every stage honours Cancel, the chain renders on `render_chain_offline`. Stack: the export takes the gain staging render when the switch is active. | Publish and decode as on `main`; then the gain staging render when active, otherwise `main`'s three-lane render with its cancellable tail, sample-rate conversion and verification. Both paths then share `main`'s cancel checks before and during the write. |
| `src-tauri/tests/wire_shape.rs` | Both added sample types. | Both. |
| `src/App.tsx` | `main` passes the track's sample rate to the EQ panel; the stack moved Smart Match and gain staging into the deck. | Both sets of props. |
| `src/components/VisualEqPanel.tsx` | `main` replaced the approximate EQ curve with the engine's own filters; the stack added Smart Match's bars. | `main`'s curve and the stack's bars. The stack's copy of the approximate curve helpers goes, as on `main`. |
| `src/components/ExportReceiptCard.tsx` | `main`: the receipt describes the rendered file. Stack: the Smart Match and gain staging lines. | Both. The stack's receipt tests now pass the receipt alone, as `main`'s card expects. |
| `src/hooks/useTrackMaster.integration.test.tsx` | Both appended test suites. | Both. |
| `vercel.json` | Both added branches with previews off. | All of them, plus `false` for this branch. |
| `docs/CHANGELOG.md`, `docs/OPEN_THREADS_AND_DECISIONS.md` | Both added entries at the top. | `main`'s entries (newer) above the stack's. |
| Web demo engine (`src/tryit/engine/`) | Two different builds. | Rebuilt with `npm run build:tryit-wasm` (stamp `a18f23a50167`). |
| Landing captures and `manifest.json` | Two different captures. | Recaptured with `npm run capture:landing` from the merged interface. |

Two files merged without a conflict but were still wrong afterwards, and
each was caught by an existing check:

- `src/wire-samples.json` (generated). `main`'s new session sample embeds
  mastering settings, which now include the stack's two settings.
  Regenerated with the test's own switch (`YES_MASTER_UPDATE_GOLDEN=1`):
  38 added lines.
- The release line's wait-guard pin (`useTrackMaster.wait-guards.test.ts`)
  counted 55 waits in the hook and found 57. The two new ones are the Smart
  Match reference pick's, which is the defect below. The release line's
  notes predicted exactly this.

## The Smart Match pick and project identity

A reference pick checked a per-song request number and that the song ID
still existed. Two saved copies of one project share their song IDs, so a
pick started in one could finish in the other. Now:

- `chooseSmartMatchReference` takes the release line's `captureProject()`
  when the pick starts and checks it after the file dialog and after the
  measurement. A pick whose project was replaced measures nothing and
  writes nothing.
- `adoptProject` also drops the old project's per-song Smart Match and gain
  staging presentation state (the "measuring" mark, a refusal line, the last
  readouts), which is kept by song ID.

Tests, in `useTrackMaster.integration.test.tsx` ("a pick stays in the project
it started in"): a measured pick is dropped; a refusal from the old project
is not shown; nothing is measured when the project changed while the file
dialog was open; a pick made in the open project still lands. The first
three failed before the change. The wait-guard pin is now 57, with rows 56
and 57 in the sweep table of `2026-12-01-beta-fixes.md`.

## Cancel on the gain staging export path

`main`'s cancel tests run with default settings, so they never take the gain
staging render. New test
`export_cancellation.rs::cancel_with_auto_gain_staging_on_leaves_the_folder_untouched`:
with the switch on, a control export finishes on the gain staging path; a
cancel before the decode, before the render, in the middle of the render
and before the write each return the cancelled status with the folder and
the source exactly as before; a mid-render cancel stops the render by its
own checks. The test fails when the cancel flag is withheld from the render
(tried, then restored).

The audit's parked item "cancellation inside the auto gain staging exact
pass" is a narrower case than this test and stays parked.

## What was run

Office PC (Windows, i9-12900K, 24 logical cores), Rust 1.100.0
(`0ef1bc386`). Engine tests build into `src-tauri\target\codex-rc`.

| Check | Result |
| --- | --- |
| `cargo fmt --check` | Clean |
| Strict clippy (`--all-targets -- -D warnings`), and again with `--features gain-staging-research` | Clean, both |
| Rust fixture lane, `AMS_RUN_REAL_FIXTURE=1`, `AMS_REAL_FIXTURE_PATH` = `Doors Open.wav` (the song `main`'s lanes used), `AMS_BRIGHT_FIXTURE_PATH` = `funk.wav`, on the final engine | 922 passed, 0 failed, 58 ignored, 55 test binaries. Run again with the output shown: the four real-fixture contract tests and the speed hunt's two real-fixture exactness tests name `Doors Open.wav`; the two reference-song tests skip by design ("the fixture is not the reference song") |
| The same lane with `AMS_REAL_FIXTURE_PATH` = "It's a coat-original-test.wav" (the reference song the stack's gain staging tests need), the first run on the merged tree | 921 passed, 1 failed, 58 ignored, 55 test binaries. The one failure was the stale `wire-samples.json` described above; with it regenerated the lane above is green. Run again on the final engine with the output shown: the same six fixture tests name the reference song, and the two reference-song tests (`the_reference_song_measures_to_exactly_zero_level_in`, `the_reference_song_switches_on_without_a_level_step`) run and pass. The bright-song test (`reach_target_delivers_its_best_pass_on_the_bright_song`) runs in both lanes |
| Export-identity harness (`export_baseline.rs`, encoder `9a473b40…`, "It's a coat" and `funk.wav`) at `f27cdd6` | 987 fields, 0 differences against `main`'s run (`export-fe4a076.json`) and against the original baseline; the comparator's four controls pass. [Evidence](evidence/2026-12-08-smart-features-on-main/README.md) |
| iPhone bridge | `cargo check --all-targets` clean; `cargo test` 46 passed (1 ignored) |
| Android bridge | `cargo test` 26 passed; `cargo ndk -t arm64-v8a --platform 29 check` clean |
| `npm test` | 105 files, 1,264 tests passed |
| `npm run build` | Passed (type check and bundle) |
| `npm run verify:headless` | Passed: the landing suite and 100 app scenario checks |
| Web demo engine | Rebuilt (`npm run build:tryit-wasm`, stamp `a18f23a50167`); its 54 tests pass |
| Landing captures | Recaptured at `f27cdd6`; `npm run verify:landing-assets` passes |

**The feature tests, the release line's tests and the speed hunt's exactness
tests are all in those lanes** and passed on the merged result: the stack's
`auto_gain_staging`, `smart_match_readout`, gain staging live and hook
suites; the release line's Standard audition (`standard-export` and hook
tests), export report (`ExportReceiptCard`, `export-receipt`) and cancel
(`export_cancellation.rs`, the hook's Cancel suites) tests; and the speed
hunt's `welch_pass_matches_the_original_band_loops_exactly`,
`analysis_matches_the_original_one_thread_analysis_exactly` (both with
their real-fixture twins), `export_chain_render_matches_the_one_thread_export_loop_exactly`,
`offline_threaded_render_matches_process_interleaved_exactly`,
`dynamics_stage_matches_the_original_stage_exactly` and
`compressor_quiet_envelope_is_below_the_knee_for_every_f32`.

**Unchanged by the merge, checked against both parents:** the golden
references under `src-tauri/tests/golden/` are identical to `main`'s and to
the stack's; no `TBD-CALIBRATION` line differs from either; the Adaptive
Compressor, Phase-B confidence and album character gates are off;
`AGENTS.md` and `CLAUDE.md` are byte-identical. `YES_MASTER_UPDATE_GOLDEN`
was set for the one `wire_shape` test only, which rewrote only
`wire-samples.json`.

**Speed, features off.** The speed hunt's bench (`speed_bench.rs`), release
test binaries of `main` (`8c8945b`) and of this branch, run alternately in
three rounds with the order swapped each round, nothing else building.
Median of the rounds' medians, lowest and highest single run in brackets:

| Wait | `main` | This branch |
| --- | ---: | ---: |
| Four songs (about 15 minutes of audio) all analysed | 2.32 s (2.01–2.52) | 2.27 s (2.04–2.44) |
| … first song ready | 0.55 s (0.53–0.67) | 0.55 s (0.52–0.68) |
| WAV export, "It's a coat" (4:05) | 4.29 s (3.42–5.15) | 4.14 s (3.68–4.40) |
| WAV export, Doors Open (3:30) | 3.67 s (3.52–3.84) | 3.45 s (3.15–3.69) |

Not slower. The branch read 3 to 6% faster on export; nothing in the merge
explains a gain, so I treat it as run-to-run spread.

## Not checked

- **Nothing by ear, and nothing clicked in the real window.** The build was
  not started as an app in this session. The interface was exercised in the
  browser lanes only.
- **No Mac build, no installed build.** The Swift receipt change on the
  stack is still uncompiled.
- **With the features on, speed and audio callbacks were not re-measured.**
  The callback bench and the native audio probes were not run. The stack's
  recorded gain staging timings (for example the 13 s to exact numbers with
  `Preview LUFS` on) were taken before `main`'s speed work and were not
  re-taken.
- **Small machines.** Only this PC.
- **The encoder-format matrices** (`export_formats`, `album_export_formats`,
  opt-in) were not run; the export-identity run covers every format's
  output.

## Open feature items, carried unchanged

None of these was touched by the merge. My recommendation for each, by the
rule agreed with the owner on 2026-12-01 (an item blocks only if it loses
work, makes a wrong master, or is hit in ordinary use). F09 and F11 are
described from the beta-fixes plan's parking lot; the audit file itself is
not in the repository and was not re-read here.

| Item | Where it bites | Recommendation |
| --- | --- | --- |
| The owner's hand tests of Smart Match and auto gain staging | Whether they sound better is his call | The gate before the merge to `main`, which is his word |
| V4: two EQ bands dragged together, Smart Match reports more than the EQ delivers | Moved bands only; direction always right | List (a wording decision) |
| V7: no reason sentence when the drive search stops short | Short clips and a -6 target; the receipt already shows the target | List (wording) |
| V12: "never boost what the track lacks" fails on bass-only stems | Four or more empty bands | List |
| V13: heavy `Reach target` limiting warns only above -8 LUFS | `Reach target` is the opt-in mode | List (needs new copy) |
| V6's label at the -24 dB drive bound | Hand-made settings only | List |
| F09: the fast estimate's loudness depends on the thread budget (audit: overstated) | Audition with `Clean`, until the exact result lands; never an export | List, but re-check when it is taken up: `main` now gives analysis and export helper threads from the same budget |
| F11: the receipt's target on lossy exports | The receipt of an MP3, M4A or Ogg export with the switch on | List |
| Cancel inside the gain staging exact pass | How quickly a late cancel is noticed; the outcome (cancelled, no file) holds | List |
| A mix bounced over the same file keeps its old analysis | Audition stages gain from the old level until the song is re-analysed; export measures the new file. The stale analysis itself is in 0.9.4 too | Its own plan, as recorded; not a block |
| F08: the tone scan skips a song's ending | Small on full songs | Its own evaluation plan, as recorded |
| F12, F14, F15 | Owner wording and behaviour decisions | Owner |
| `Reach target` has no fast estimate; limiter versus final peak check | Known, parked together | List |

## How to try it

The branch lives in the folder
`C:\Users\SM - Dan\Documents\GitHub\yes-master\.claude\worktrees\loving-raman-8a1bf0`.
The main folder is on `main` and has none of the features.

1. Close the installed YES Master first: both use the same autosave file.
2. In PowerShell:

   ```powershell
   cd "C:\Users\SM - Dan\Documents\GitHub\yes-master\.claude\worktrees\loving-raman-8a1bf0"
   npm.cmd run tauri dev -- --release
   ```

   Leave `CARGO_TARGET_DIR` unset: the app then builds into this folder's own
   `src-tauri\target`. If a terminal already has it set, set it to
   `C:\Users\SM - Dan\Documents\GitHub\yes-master\.claude\worktrees\loving-raman-8a1bf0\src-tauri\target`,
   never to `target\codex-rc` (the test builds). The first start compiles
   for several minutes. `-- --release` makes the waits comparable with an
   installed app; plain `npm.cmd run tauri dev` starts sooner and runs
   slower.
3. The app still calls itself 0.9.4 (no version change on this branch). The
   build line in Help shows this branch's commit.

What to click, short version. The full hand tests are unchanged and still
apply: Smart Match in
[its plan](../plans/2026-11-24-smart-match-execution-plan.md#hand-test-for-the-owner),
auto gain staging in
[the Phase C note](2026-11-25-auto-gain-staging-phase-c.md#hand-test-for-the-owner).

1. **Smart Match.** Load "It’s a coat-original-test.wav" from
   `tests for presets`. In Standard, under Loudness, find **Smart Match**
   with its Beta tag and click `Choose reference…`; pick
   "LANDR-It’s a coat-original-test-Warm-High.wav" from the same folder.
   Expect "Listening to your reference…" briefly, then a line starting
   `Matching "LANDR-It’s a coat-original-test-Warm-High":`. In Advanced the
   same control is in the Equalizer header (`SMART MATCH`, Beta); clicking
   it opens a panel with the six bands and the Match amount (50%), and the
   Equalizer graph shows a bar per band (outline: the gap; solid: what was
   closed).
2. **Auto gain staging.** In Advanced, tick `Preview LUFS` first (the
   checkbox in the track header, beside Original / Mastered and
   `Volume Match`; without it the off version simply plays louder). In the
   Loudness Target block choose a target, then switch **Auto gain staging**
   (Beta) on. Expect "Measuring this song…", then a line with level in,
   limiter drive and limiting, ending ` · refining…` until the exact
   numbers arrive, and the `Clean` / `Reach target` choice. Export a
   master: the receipt shows the `Auto gain staging:` line.

The project guard has no practical hand test: the file dialog blocks the
window while it is open, and a reference is measured in well under a
second. It is proved by the four hook tests above.
