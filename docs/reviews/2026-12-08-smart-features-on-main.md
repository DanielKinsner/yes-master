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
- **Not installed, not on a Mac.** The installer was built but neither
  installed nor started; no Mac build exists. CI has not run on this
  branch (see "Release readiness").
- **With the features on, speed and audio callbacks were not re-measured.**
  The callback bench and the native audio probes were not run. The stack's
  recorded gain staging timings (for example the 13 s to exact numbers with
  `Preview LUFS` on) were taken before `main`'s speed work and were not
  re-taken.
- **Small machines.** Only this PC.
- **The encoder-format matrices** (`export_formats`, `album_export_formats`,
  opt-in) were not run; the export-identity run covers every format's
  output.

## Release readiness: every known open item on the three features

Asked for by the release session on 2026-12-08, after the owner decided the
features go in the next release. The rule is the owner's (2026-12-01): an
item blocks only if it loses work, makes a wrong master, or is hit in
ordinary use; everything else goes on a list. The two audit files are
git-ignored and on the office PC only
(`test-output/audit-4fef970-20261201/`,
`test-output/audit-feature-branches-20261201/`); they were read for this
list. Nothing below was fixed in this pass except the two items marked
closed.

**My recommendation: nothing here blocks by that rule.** One item is close
to the line (the first row), and I say why.

### Gates that are not defects

| Gate | Where it stands |
| --- | --- |
| The owner's hand test by ear | His call whether the features sound better. Steps below |
| CI on this branch | Never run: CI runs on a pull request or on `main`, and this session was told to open neither. So the Mac lanes have not compiled or tested the merged engine. Run it before the merge to `main` |

### From the three features

| Item | What you would see | Recommendation |
| --- | --- | --- |
| A mix bounced over the same file while the project is open (second audit, finding 4) | With Auto gain staging on, Mastered playback keeps staging gain from the old mix's level (in the audit's extreme case the line says "Not enough audio to measure this track"), while the export measures the new file. What you hear and what you export differ until you re-analyse the song (in Insight) or reopen the project. | **Fixed 2026-12-08** on this branch, owner-approved for 0.9.5 ([note](2026-12-08-rebounce-fix.md)). The fix also covers the export side the later review found (`dsp-1`: Smart Match and Adapt read the same stale analysis at export). Before the fix this row read: **List, and the closest to the line.** The exported file is measured from the new audio; the mismatch is playback only, behind a Beta switch that is off by default, and re-analysing clears it. The stale analysis underneath already ships in 0.9.4, where Adapt's trims read it in playback and export alike. If bouncing over the same file is your habit, tell me and I move this to block. What I would do: stamp the stored analysis with the file's version (path and modified time, which decoded audio already uses) and re-analyse when it changes, with an in-place rebounce test. |
| F09: the fast estimate depends on the thread budget | With priority `Clean`, for the seconds between switching on and ` · refining…` clearing, the level can differ slightly between computers with different core counts. The audit's stress signal showed 3.6 LU; real music is unmeasured. Exports never use the estimate. | **Fixed 2026-12-08** in the follow-ups (step 5): the estimate cuts a song the same way on every machine. Measured on three real songs before the fix: at most 0.23 dB of drive across worker budgets, 0.00 in eight cases of nine. See [the running note](2026-12-08-followups.md). |
| F11: a lossy export judged twice | On an MP3, M4A or Ogg export with the switch on that lands within a hair of the target, the receipt's "Reached … LUFS of …" line and the "target not reached" note can disagree: one is judged before encoding, the other after. | **Fixed 2026-12-08** in the follow-ups (step 5): both come from the delivered file's measurement. |
| Cancel inside the gain staging exact pass | Cancel during an export with the switch on can take about a second longer to respond on a 4-minute song: one limiter pass and its sample-rate conversion run to their end first. It then cancels cleanly and leaves no file (the new test). The delay is read from the code and the bench's stage times, not timed. | List. What I would do: check the cancel flag inside `limiter_pass` and use `main`'s cancellable sample-rate conversion there; extend the new cancel test to more points. Small, but it is a parked item, so I left it. |
| V4: two EQ bands dragged together | With Mid dragged to 3 kHz or High-mid to 2 kHz and a gap of about 6 dB or more, the Smart Match line and receipt say for example 4.0 dB while the EQ delivers about 2.2 dB. The direction is always right; default band positions are exact. | **Done 2026-12-11** (owner: option A): the line, the strip and the receipt report the move the EQ made. No audio change. |
| V7: no reason sentence | When the drive search runs out short of the target (seen on 60 s clips and at -6 only), nothing says why. The receipt does show "Reached … LUFS of …". | **Done 2026-12-11** (owner: option A): the line and the receipt add "This is as close as auto gain staging gets on this song." |
| V12: bass-only material | On stems with four or more of the six bands empty, "never boost what the track lacks" fails and a boost lands on content 80 dB down. | List. |
| V13: heavy `Reach target` limiting | `Reach target` can limit heavily (the line shows the dB) and the export warns only when the result is louder than -8 LUFS. | **Done 2026-12-11** (owner: option A): an advisory export note when `Reach target` limited by more than 6 dB. |
| V6's label at the drive bound | With hand-made settings the interface cannot create, the line can say "stopped at the clean limit" while showing more than 6 dB of limiting. | List. |
| `Reach target` has no fast estimate | After a change with `Reach target`, the new sound waits for the exact result (about 7 s on the reference song before `main`'s speed work). | List (parked with the limiter versus final-peak-check item). |
| Waits with the switch on were not re-timed | The recorded waits (exact numbers about 13 s after a change on a 4-minute song with `Preview LUFS` on) predate `main`'s speed work. An export with the switch on makes several passes and does not use the new three-lane render, so it is slower than one with it off. | List. Note what you feel in the hand test. |
| Small notes from the 2026-11-30 verification | A reference with sound only above 16 kHz, or only DC, is accepted with meaningless numbers; a pick cannot be cancelled while it measures (under a second); the bindings drift gate does not cover the gain staging readout types (they match today, by reading). | List. |

### Already in 0.9.4, not caused by the features

| Item | What you would see | Recommendation |
| --- | --- | --- |
| F08: the tone scan skips the ending | The tone reading ignores the end of a song that does not fill a whole analysis window: up to about 3 seconds (2.3 s in the audit's example). Adapt and Smart Match both read it; a reference whose only sound is in that last stretch is refused. Small on full songs. | List. Its own evaluation plan, as recorded: fixing it shifts the measurements both were tuned on. |
| F12: a moderate peak note in Standard | In Standard, an MP3 or AAC export whose decoded peak lands a little over the ceiling (for example -0.6 against -1.0 dBTP) says "Master created" with no note. Advanced shows the detail. | Owner decision; list. |
| F14: Album audition and the sequence offset | In Album, Mastered playback with `Preview LUFS` uses the album's base loudness while the export adds each song's position offset (+1.6 LU for one song in the audit's six-song example). The smart features are inert in Album. | Owner decision; list. |
| F15: Flow Off and single-song Albums | Flow Off and a one-song Album still get small loudness offsets (about 0.14 LU; -0.58 or +0.90 LU) that the interface text says are not there. | Owner decision; list. |

### New from this session

| Item | What you would see | Recommendation |
| --- | --- | --- |
| The website's screenshots | The site's Standard and Advanced pictures are your own plates from before these features, so the page would show the old Advanced layout. The scripted captures are current, but the page does not use them. | List. Re-shoot the two plates when the features ship. |
| The test build's version | The test build calls itself 0.9.4, the public version's number. Only the build line in Help tells them apart. | Not a defect. The version change belongs to the release. |
| The iPhone app's receipt model | The stack's change to the Swift receipt model has never been compiled. Mobile is parked. | List. |
| MP3 quality 2 | It is on its own branch, not on `main`. When it reaches this branch, MP3 checksums change and the export comparison needs a fresh run on that `main`. | For the release session. |

### Closed

- **A Smart Match pick landing in another project** (second audit, finding
  1, rated high): closed in this pass, with tests.
- **F13, a song switch carrying the last song's limiter drive:** fixed on
  the stack on 2026-12-01, and its tests pass on the merged result.

## How to try it

The owner tests the **installed** build. The release session installs it
(it tracks what is installed on this PC and the saved session file); this
session only built the installer.

### The installer

Built with `npm run build:windows` from the branch head, on a clean tree,
unsigned and local only: no key, no updater artifacts, no upload, tag,
release or deployment, and it was neither installed nor started. Windows
may show a SmartScreen prompt for an unsigned installer. Its exact commit,
checksum and build stamp are in the session's report and in the shared
session notes, because a commit cannot name itself.

- NSIS: `src-tauri\target\release\bundle\nsis\YES Master_0.9.4_x64-setup.exe`
- MSI: `src-tauri\target\release\bundle\msi\YES Master_0.9.4_x64_en-US.msi`

Both are in the branch folder,
`C:\Users\SM - Dan\Documents\GitHub\yes-master\.claude\worktrees\loving-raman-8a1bf0`.

### Hand test, installed app

The full hand tests are unchanged and still apply: Smart Match in
[its plan](../plans/2026-11-24-smart-match-execution-plan.md#hand-test-for-the-owner),
auto gain staging in
[the Phase C note](2026-11-25-auto-gain-staging-phase-c.md#hand-test-for-the-owner).
This is the short version, click by click.

1. **Check which build is running.** Start YES Master from the Start menu.
   Click `?` (top right). The last line of the Help panel reads
   `YES Master 0.9.4 · build <commit> · <date and time>`. The commit should
   be the one the release session gave you, with no `+` after it.
2. **Check it has the 0.9.3 and 0.9.4 work.** The toolbar has New project,
   Open and Save buttons, and the window title shows the project name.
3. **Smart Match, Standard.** Import "It’s a coat-original-test.wav" from
   `tests for presets`. If the app shows Advanced, click `‹ Back to
   Standard` (top right). Under Loudness, find **Smart Match** with its Beta
   tag and the line "Pick a song you want this track to sit next to." Press
   Play and switch to Mastered. Click `Choose reference…` and pick
   "LANDR-It’s a coat-original-test-Warm-High.wav" from the same folder.
   **Expect:** "Listening to your reference…" briefly, then a line starting
   `Matching "LANDR-It’s a coat-original-test-Warm-High":`, with no click in
   the sound and the playhead still moving. Flip the Smart Match switch off
   and on: the sound changes, and the line reads `Match to "…" is off.`
   while it is off.
4. **Smart Match, Advanced.** Click `Advanced` (top right). In the
   Equalizer header, click `SMART MATCH`. **Expect:** a panel with the six
   bands and Match amount at 50%, and on the Equalizer graph a bar per band
   (outline: the gap; solid: what was closed). Drag Match amount to 100%:
   the numbers grow, and no band passes a 4 dB cut or a 3 dB boost.
5. **Auto gain staging.** Still in Advanced, tick `Preview LUFS` (track
   header, beside `Volume Match`; it is off each time the app starts, and
   without it the off version simply plays louder). In the Loudness Target
   block choose `Hot master (-9)`, then switch **Auto gain staging** (Beta)
   on. **Expect:** "Measuring this song…", then a line with level in,
   limiter drive and limiting, ending ` · refining…` until the exact
   numbers arrive, and the `Clean` / `Reach target` choice. Play Mastered
   and flip the switch a few times: the loudness should stay the same.
   Whether the on version sounds better is the part only you can judge.
6. **Export.** Click `EXPORT MASTER` and choose where to save. **Expect:**
   the receipt carries a `Smart Match: "…" at …` line and an
   `Auto gain staging:` line.
7. **Two songs.** With the switch on, import a second song. Play Mastered
   on the first, select the second, play it as Original, then flip to
   Mastered. **Expect:** the second song starts clean and settles on its
   own numbers.
8. **Save and reopen.** Press Ctrl+S, save the project, choose New project,
   then open the saved project (Ctrl+O). **Expect:** the reference, the
   switches and the amount are all still there.

The project guard has no practical hand test: the file dialog blocks the
window while it is open, and a reference is measured in well under a
second. It is proved by the four hook tests above.

### From the source folder instead (fallback)

Close the installed YES Master first: both use the same autosave file. In
PowerShell:

```powershell
cd "C:\Users\SM - Dan\Documents\GitHub\yes-master\.claude\worktrees\loving-raman-8a1bf0"
npm.cmd run tauri dev -- --release
```

Leave `CARGO_TARGET_DIR` unset: the app then builds into this folder's own
`src-tauri\target`. Never point it at `target\codex-rc` (the test builds).
The first start compiles for several minutes.
