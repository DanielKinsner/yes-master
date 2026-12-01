# Beta fixes on the release line (2026-12-01)

Branch `claude/beta-fixes-90f815`, cut from local `main` at `5a18eaf` (release
line `ebee875` plus one docs commit). Plan:
[2026-12-01-beta-fixes-execution-plan.md](../plans/2026-12-01-beta-fixes-execution-plan.md).
Evidence: [evidence/2026-12-01-beta-fixes/](evidence/2026-12-01-beta-fixes/).
Nothing merged to `main`, no tag, no release, no version change, no deploy.

**Status: Checkpoint 1 passed the planning session's grade. Tier 2 (S5 to S9)
is done (Checkpoint 2 below). Tier 3 and the website demo slices are in
progress.**

## Bottom line

The four Tier 1 defects were real on this branch and are fixed:

- **S1.** A last session the app could not read used to be silently replaced
  by an empty one 1.5 seconds after startup. Now it is moved aside to a
  `session.unreadable-<time>.json` copy first, and the user is told once.
- **S2.** Opening a project used to keep the previous project's Undo history,
  its audio playing, its receipt and, for a reused track id, its old analysis.
  Opening is now one clean replacement that cannot be undone.
- **S3.** Standard used to audition the stored settings while exporting its own
  recipe. After picking Broadcast US in Advanced you heard -24 LUFS / -2 dBTP in
  Standard but got a -14 LUFS / -1 dBTP file. Audition, the lit loudness button
  and the export now agree.
- **S4.** The export report used to describe whatever the controls said now,
  not the file that was written. It now keeps a copy of what was rendered.

No engine code changed in Tier 1, and the export baseline proves ordinary mono
and stereo exports are unchanged.

## Commits

| Commit | What |
| --- | --- |
| `dbdcd1a` | Vercel: this branch never starts a preview deploy |
| `1d15875` | The plan, copied in unchanged |
| `2cbb9a1` | Opt-in export-identity harness `src-tauri/tests/export_baseline.rs` |
| `0829c4c` | S1: an autosave that cannot be reopened is kept, not overwritten |
| `f348e8b` | D4 export baseline (hashes and measurements, no audio) |
| `74a1acb` | S2: opening a project is one clean, non-undoable replacement |
| `693a0d4` | S3: Standard auditions the recipe it exports |
| `3bff63e` | S4: the receipt describes the file that was rendered |
| `445e880`, `5b77afe` | Checkpoint 1 note and ledger; the grade recorded |
| `57d21ae` | S5: Escape discards a typed number; Enter commits once |
| `dafba9a` | S6: the Back to Standard confirmation behaves like a dialog |
| `b24c7bc` | S7: Cancel works until the export has truly finished |
| `d0ed883` | S8: a chained Ogg imports whole or fails clearly |
| `a0bfdc9` | S9: multichannel files fold to stereo by tagged speaker |

Each fix commit body has the plain-English root cause.

## Checkpoint 1 grade (planning session, 2026-12-01)

**Passed.** What the grade rests on: the planning session read the S1 to S4
source changes (`project.rs`, `lib.rs`, `useTrackMaster.ts`,
`standard-export.ts`, `StandardView.tsx`, `ExportReceiptCard.tsx`, `App.tsx`,
`recent-session.ts`) against the plan's decisions. At `445e880` on the office
PC it ran `npm test` itself (90 files, 943 passed) and `cargo test
--target-dir target\codex-rc` with the slow lane (44 suites, 731 passed,
0 failed, 36 ignored; the four real-fixture tests ran). It confirmed the
Vercel entry is the first commit, that origin has `445e880`, and that GitHub
shows no workflow run for the branch and no deployment since 2026-11-24.
**Not re-run by the planning session** (these stand on this note): the build,
`verify:headless`, the landing gate, fmt, clippy, the mobile bridges, the
export baseline and the fail-before runs.

All six judgment calls were accepted: S3 keeps the stored sample rate and bit
depth for audition; S1's gate stays closed until the startup load decides and
the new types live in `project.rs`; S1's no-copy sentence; S4's "Custom · …"
chip; S2's late export writes its file without a receipt; the landing
recaptures.

## Merge notes (for whoever merges this into the feature stack)

Kept current through every tier. Every changed command shape, component prop,
shared helper and recaptured file:

- **`load_recent_session`** returns `RecentSessionLoad` (`status`, `state`,
  `kept_as`, `autosave_enabled`) instead of `Option<ProjectState>`. Types in
  `src-tauri/src/project.rs`; TS mirror in `src/bindings.ts`; wire sample
  `recent_session_load` in `src/wire-samples.json` plus its drift check.
  `api.loadRecentSession()` returns it. Test mocks use `NO_RECENT_SESSION` /
  `restoredSession(state)` from `src/lib/recent-session.ts`; the browser
  preview mock returns the new shape.
- **`autosave_session`** now takes managed state `project::AutosaveGate`
  (registered in `lib.rs` with `.manage(...)`) and refuses until the startup
  load has decided.
- **Hook (`useTrackMaster.ts`):** new `autosaveEnabled` state gates both
  autosave paths; new `adoptProject` routine and `projectGeneration` ref (every
  late writer checks it); new `auditionSettingsFor`, applied inside
  `withSourceLufs` so every live-chain dispatch carries the Standard recipe in
  Standard, plus preview preparation and the offline preview render. Any new
  writer that can outlive a project replacement should capture
  `projectGeneration` too.
- **`ExportReceipt`** gains `settings`, `track`, `analysis` (captured in
  `runExport`). **`ExportReceiptCard`** no longer takes `track`, `settings` or
  `analysis` props: only `receipt`, `onClose`, `returnFocusRef`. Feature-stack
  receipt lines (Smart Match, gain staging) that read live settings should read
  `receipt.settings`. `masteringTargetLabel` now takes the settings and shows a
  Custom render's own target.
- **`src/lib/standard-export.ts`:** new `standardLoudnessTarget` and
  `standardAuditionSettings`; `standardExportSettings` output unchanged.
  StandardView reads `standardLoudnessTarget`.
- **Landing captures re-taken** at S1, S3 and S4 (`src/assets/landing/*.png`,
  `manifest.json`); take the feature stack's own capture after merging rather
  than either side's.
- **New opt-in test** `src-tauri/tests/export_baseline.rs` and evidence under
  `docs/reviews/evidence/2026-12-01-beta-fixes/`.
- **S5:** `NumberField` (`fields.tsx`) settles Enter/Escape itself
  (`blurSettledByKey`); a feature-stack field copying the old
  `setDraft(null); blur()` pattern would bring the bug back.
- **S6:** new hook `src/hooks/useModalDialogFocus.ts`; `ChromeDialog` and
  `BackToStandardConfirm` use it. New headless scenario
  `back-to-standard-dialog` in `scripts/verify-app-headless.mjs` (it clicks
  the Advanced "Spatial" tile and the "‹ Back to Standard" button by text).
- **S7:** hook gains `pendingRenderCommands` / `beginRenderCommand` /
  `settleRenderCommand`; every render command must begin and settle (the
  album, preview and track export paths do). New `src/lib/render-progress.ts`
  ("Finishing…"), used by RightRail, StandardView and the header status.
  Engine: new `#[doc(hidden)]` `engine::RenderStage`,
  `mastering_render_format_staged`, `album_render::render_album_plan_staged`
  (stage observer for tests; production passes a no-op). The track WAV write
  now uses `write_wav_with_cancel`. New test `tests/export_cancellation.rs`.
- **S8:** `decode.rs` gains `SectionShape`, `check_chained_section`,
  `continue_after_reset`, `ogg_chained_frames`; `probe_audio_metadata` and
  `decode_to_peaks` use the chained length for Ogg. New test
  `tests/chained_ogg.rs` (opt-in, staged encoder).
- **S9:** `fold_interleaved_above_stereo_to_stereo` takes a declared layout;
  new `declared_wav_channel_mask`, `layout_fold_weights`,
  `downmix_frame_by_layout`. `downmix_frame_to_stereo` (direct PCM) is
  unchanged.
- **Landing captures** re-taken again at S5, S6 and S7.

## Owner wording (kept on the planning session's ruling, open to the owner)

- S1, no copy could be made: "Your last session could not be reopened, and a
  copy could not be made. Autosave is off until you restart the app, so the
  file is not overwritten."
- S4, reports of Standard exports show the Mastering target as
  "Custom · -14.0 LUFS" (Standard renders as Custom at its snapped target).
- S7, the progress line at 100% while the export is still writing:
  "Master render · Finishing…" (header: "Rendering master · Finishing…").
- S8, a chained Ogg whose sections differ: "This file joins audio sections in
  different formats (44100 Hz stereo then 48000 Hz stereo), so it can't be
  imported as one track. Convert it to a single format and import it again."

## Known limits

- Standard's audition is measured and landed at the stored delivery format
  (for default settings 48 kHz / 24-bit), while Standard's export renders
  44.1 kHz / 24-bit. This gap existed before S3; S3 aligned target, profile and
  ceiling only.

## Slice 0: baseline

**Ran:**

- `npm test` 90 files / 917 tests passed; `npm run build` passed.
- Rust 1.100.0 (`rustc 1.100.0`, the CI pin): `cargo fmt --check` passed;
  `cargo clippy --target-dir target\codex-rc --all-targets -- -D warnings`
  passed; full `cargo test --target-dir target\codex-rc` with
  `AMS_RUN_REAL_FIXTURE=1` and both fixture paths: 44 test binaries,
  722 passed, 0 failed, 36 ignored. The four real-fixture contract tests ran
  against `It's a coat-original-test.wav` and passed.
- D4 export baseline: 72 track exports (three synthetic sources and both
  private fixtures, nine export shapes, two settings variants on the synthetic
  sources) and a synthetic three-song album in WAV, FLAC and Ogg. Stored in
  `evidence/2026-12-01-beta-fixes/export-baseline.json` (its README explains
  the fields). Every export was rendered twice; all file hashes repeat within
  a run except Ogg's (the container's stream serial number is random per
  encode), so Ogg is compared by decoded PCM and measurements.
- A second full baseline run on the S1 commit `0829c4c`: 987 fields compared
  against the first, **0 differences**. The baseline is reproducible and S1
  changed no export.
- Push check: after pushing, the branch and its head commit had no workflow
  runs, 0 check runs, 0 commit statuses and 0 deployments. (CI runs only on
  pushes to `main` and pull requests; Vercel is off for this branch.)

## S1: an autosave that cannot be reopened is kept

**Reproduced.** Code: `load_recent_session` returned `Ok(None)` for no file,
a parse failure and an unsupported schema alike. Behaviour: four of the five
new hook tests fail on the old hook (the fifth is a no-notice control).

**Changed.** Native `load_recent_session` now returns `RecentSessionLoad`
(status none / restored / unreadable / unsupported schema, the restored state,
the copy's name, whether autosave may run). A file that cannot be reopened is
renamed beside itself to `session.unreadable-<UTC yyyymmddThhmmssZ>.json`
(a second one in the same second gets `-1`; a copy, read back and compared, if
the rename is refused); only the newest three such copies are kept and no other
file is touched. A native `AutosaveGate` refuses autosave writes until the
startup load has decided, and for the whole run if no copy could be made. The
hook shows the notice once in the existing project-feedback toast and turns
both autosave paths off when no copy could be made. Session file format and
schema version: unchanged.

**Tests (ran):** 9 native tests in `project.rs`: none / restored / unreadable /
unsupported schema; the copy is byte-identical and survives the next autosave;
pruning to three while a foreign `session.unreadable-notes.json` is untouched;
same-second counter; cannot-copy keeps autosave off and the original
untouched; gate closed until decided; strict name parsing. 5 hook tests
including StrictMode's double start. Wire-shape sample and drift check added
for the new type.

**Hand test** (needs a build of this branch; your installed app is not it):

1. Quit YES Master. Open `%APPDATA%\com.yesmaster.desktop\` in Explorer.
2. Copy `session.json` somewhere safe, then open it in Notepad, delete the
   last few characters, save.
3. Start the app. **Expect:** a toast with an amber edge, "Your last session
   could not be reopened. A copy was kept so it is not lost." The app opens
   empty.
4. In the folder: `session.json` is gone and `session.unreadable-<date>.json`
   holds your edited text exactly.
5. Import any track, wait two seconds, quit. **Expect:** a new `session.json`
   exists and the `session.unreadable-…` copy is unchanged.

## S2: opening a project is one clean operation

**Reproduced.** Six of the seven new hook tests fail on the old hook: Undo was
still available after opening B and restored A's settings; opening during
playback sent no stop; a reused track id kept its old analysis and waveform
after a failed re-analysis; the old receipt and loop region stayed; a late
import from the old project landed in the new one; two overlapping opens mixed
their analyses. (The seventh, startup restore, is the control.)

**Changed.** One routine, `adoptProject`, used by Open Project and the startup
restore (no other entry point replaces the track list and settings wholesale;
"new" and "clear all" do not exist). It stops native playback and disarms the
loop, empties undo/redo and resets the coalescing window, clears every piece of
derived state, evicts the old tracks' backend source profiles through the
existing `evict_source_profile` command (awaited so it lands before the new
analysis), then adopts and re-analyses. A project-generation counter makes late
work from the old project drop its result: import, waveform rebuild,
re-analysis errors, track and album export receipts, preview render, and
playback start (which stops again).

**Tests (ran):** the seven hook tests above.

**Hand test:**

1. Import a track, set Intensity to about 30%, then **Save project** (floppy
   icon, top right) as `A.ams.json`. Remove that track, import a different
   one, set Intensity to about 60%, and save as `B.ams.json`.
2. Open A (folder icon). Press Play.
3. While it plays, open B. **Expect:** playback stops; B's track is shown.
4. Press Ctrl+Z. **Expect:** nothing changes (Undo is empty until your next
   edit).
5. Change Intensity on B, press Ctrl+Z. **Expect:** it returns to about 60%
   (B's value), never to A's 30%.

## S3: Standard auditions the recipe it exports

**Reproduced.** Both new hook tests fail on the old hook: in Standard, the
preparation and playback payloads carried `broadcast-us` (or `apple-music`)
while the export carried Custom at -14 LUFS / -1 dBTP. Four new StandardView
tests fail on the old view: no loudness button was lit.

**Changed.** One resolver in `src/lib/standard-export.ts`:
`standardLoudnessTarget` (the snapped target), `standardExportSettings`
(unchanged output) and `standardAuditionSettings` (the export's target, profile
and ceiling, with the stored delivery format kept). In Standard the hook applies
it to every live-chain dispatch (through the one glue they all share), to
preview preparation and to the offline preview render. StandardView lights the
button, disables the Low reset and words the source comparison from the same
target. Stored settings are not rewritten. The iPhone parity file is unchanged.

**Tests (ran):** resolver tests (Broadcast US, Apple Music, CD, Custom format
kept, unset format left unset); StandardView lights exactly one button for
three non-Custom profiles and snaps an off-grid target; hook test per profile
that preparation, playback, a live edit and the export carry the same target,
profile and ceiling, and that Advanced afterwards still sends the stored
profile.

**Hand test:**

1. Import a track, open **Advanced**, set **Delivery Profile** to Broadcast US.
2. Click **‹ Back to Standard**. (No question appears: the delivery profile
   is one of the settings Standard keeps.) **Expect:** under Loudness,
   exactly one button, **Low**, is highlighted. Before the fix none was.
3. Press Play on Mastered and watch the integrated loudness readout settle.
   **Expect:** around -14 LUFS, not -24.
4. Go back to Advanced. **Expect:** Delivery Profile still says Broadcast US.

## S4: the receipt describes the rendered file

**Reproduced.** The new App-level test fails on the old code: after exporting
Universal and then picking Oomph, the reopened report said Oomph.

**Changed.** The track receipt stores the exact settings submitted to the
render and the track and source analysis it came from, captured at submission.
The report card takes only the receipt, so it cannot be handed live values. The
Mastering target chip names the target the render used (for a Custom render,
its own target: "Custom · -14.0 LUFS"). Checked and already render-only:
Standard's success panel, the rail's export checks, both album receipts.

**Tests (ran):** App-level export, change style, loudness and selected track,
reopen: still Universal and Custom · -14.0 LUFS for the exported track. Card
test for a Custom target.

**Hand test:**

1. In Standard pick **Universal**, **Low**, click **Create Master**, save.
2. Pick **Oomph** and **High**. Click another track in the list, then click
   back.
3. Click **View full report**. **Expect:** Mastering style **Universal**,
   Mastering target **Custom · -14.0 LUFS**, and the Track section names the
   track you exported.

## Checkpoint 1 verification

**Ran** (on `3bff63e` unless noted):

- `npm test` at every commit; final 90 files / 943 tests passed.
- `npm run build` at every commit: passed.
- `npm run verify:landing-assets`: passed after each recapture.
- `npm run verify:headless`: PASSED. Landing responsive suite passed; app suite
  passed 40 scenario/viewport checks (evidence, git-ignored:
  `test-output/headless/2026-12-01T17-32-57-240Z/`).
- Rust 1.100.0: `cargo fmt --check` passed; strict clippy
  (`--all-targets -- -D warnings`) passed. Full `cargo test` with
  `AMS_RUN_REAL_FIXTURE=1` and both fixture paths: 44 binaries, **731 passed**
  (the baseline's 722 plus S1's 9), 0 failed, 36 ignored; the four
  real-fixture contract tests ran on `It's a coat-original-test.wav` and passed.
- iPhone bridge lane: `cargo check --all-targets` passed; `cargo test` 46
  passed, 1 ignored.
- Android bridge lane: `cargo test` 26 passed; `cargo ndk -t arm64-v8a
  --platform 29 check` passed (NDK 27.2, this PC's SDK).

**Reasoned, not run:**

- S2 to S4 changed no Rust, so they cannot change an export; the baseline
  comparison was run on S1 (the only engine-crate change), not repeated after.
- S1 touches the session command only; nothing in decode, export or audition
  changed, so the slow fixture lane is run as the ordinary Rust suite, not as
  new audio evidence.

## S5: Escape cancels a typed number

**Reproduced.** Four of six new tests fail on the old field: Escape committed
the typed value (to a stored value and to an Auto field), and Enter committed
twice. Cause: the key handler cleared the draft and called `blur()`, whose
handler runs synchronously while the input still shows the typed text.

**Changed.** `NumberField` (`src/components/fields.tsx`): Enter and Escape
settle the edit themselves and mark the blur they cause as handled; Tab and a
pointer blur commit once through the blur handler. The Knob's typed field
does not share the pattern (its Escape unmounts the input; no `blur()`).

**Tests (ran):** new `fields.test.tsx`: Escape discards (stored and Auto),
Enter once, Tab once, pointer blur once and clamped, an edit after Escape
still commits.

**Hand test:** Advanced, any number box beside a slider (for example Width).
Type a different number, press **Escape**. **Expect:** the box shows the old
value and the slider has not moved. Type a number and press **Enter**:
**expect** it applies once (one Undo step undoes it).

## S6: the Back to Standard confirmation behaves like a dialog

**Reproduced** on this branch (the audit saw it on the feature stack): the App
test failed because focus never entered the dialog; Tab reached the controls
behind it and Escape did nothing.

**Changed.** ChromeDialog's focus behaviour moved into one shared hook,
`useModalDialogFocus` (`src/hooks/`), used by ChromeDialog (unchanged
behaviour, its tests pass) and by the confirmation in `App.tsx`. Focus moves
in, Tab and Shift+Tab stay inside, Escape takes the safe choice (Cancel: stay in
Advanced with the edits; ignored while a preset save is in flight, like the
Cancel button), and focus returns to the button that opened it.

**Tests (ran):** App test for Escape and for Cancel (focus in, eight Tab and
Shift+Tab presses stay inside, still Advanced, opener focused). New headless
scenario `back-to-standard-dialog` at 1360x740 and 1440x900: the headless lane
on `dafba9a` passed with 42 checks (40 before + these 2).

**Hand test:** Advanced, pick **Spatial** (a style Standard does not have).
Click **‹ Back to Standard**. **Expect:** the dialog appears and keyboard focus
is inside it; pressing **Tab** repeatedly cycles only its buttons and the name
box; **Escape** closes it, you are still in Advanced with Spatial, and the
**‹ Back to Standard** button has focus again.

## S7: Cancel works until the export is truly finished

**Reproduced.** Interface: four hook tests fail on the old hook (the job id was
cleared 600 ms after 100%, so Cancel had nothing to send while the export was
still converting, verifying and writing; the bar also outlived the command).
Engine: the stage trace of a real render shows `progress 1` reported before
`Tail, SampleRate, Verify, Write`, and the first progress event (which carries
the job id) came only after the source decode; the publish-before-decode test
failed with the old order.

**Changed.** Interface (`useTrackMaster.ts`): each render command is counted
while pending; the 100% timer never clears a pending command's bar; the
command's settle clears bar, job and Cancel exactly then. At 100% while pending
the bar reads "Master render · Finishing…" (header: "Rendering master ·
Finishing…"), via `src/lib/render-progress.ts`, in the rail and Standard.
Engine (`engine.rs`, `album_render.rs`): the job is published before the decode
and checked after it; cancel is checked after the tail and the SRC; SRC uses the
existing cancellable entry (identical output); the track WAV write uses the
existing `write_wav_with_cancel`; album per-track SRC is cancellable. Album
final assembly already checked cancel throughout; it is now pinned by a test.

**Tests (ran):** `tests/export_cancellation.rs`: cancel at decode, DSP, tail,
SRC, verification and write for WAV and MP3, with and without a file already at
the chosen name, comparing the whole folder and the source afterwards; the same
for FLAC, M4A and Ogg with the staged encoder (opt-in; passed here); Album
cancelled at assembly leaves the folder as it was; the job is published before
the decode. Hook: Cancel survives 100% past 600 ms until settle; the bar clears
the moment an export settles; **a project opened while an export runs leaves no
stuck bar or Cancel once it settles** (the planning session's point D, S2
interaction); the Album bar through assembly. Rail test for "Finishing…".
Honest scope: the old engine already reached the right folder state for most
stages (its verification step and an after-write delete caught a late cancel),
so those stage tests mainly pin the outcome; the engine change makes the stop
happen at the stage instead of at the next check.

**Hand test:** export a long track (a few minutes). Watch the bar reach 100%:
**expect** it to read "Master render · Finishing…" with **Cancel** still
clickable. Click **Cancel** there. **Expect:** "Export cancelled. No file was
written." and no new file in the folder you chose.

## S8: a chained Ogg imports whole or fails clearly

**Reproduced.** All three chained-file tests fail on the old decoder: only the
first section decoded (and drew), and files whose second section changes rate
or channel count imported silently. Measured: import showed 0.62 s for a
1.24 s file, and the waveform came out at about twice the requested resolution.

**Changed** (`decode.rs`). On `ResetRequired` both packet loops re-read the
track list, rebuild the decoder (and its sample buffer) and continue when the
next section has the same rate and channel count; otherwise the import fails
with: "This file joins audio sections in different formats (44100 Hz stereo
then 48000 Hz stereo), so it can't be imported as one track. Convert it to a
single format and import it again." No loop treats the reset as a clean end any
more (the only other loop, the MP3 read-back, already failed on every error).
For Ogg files only, the import duration and waveform resolution add up each
section's declared length from page headers (no decoding); an unchained Ogg
gets exactly its header's count, as before. Symphonia 0.5.5 does continue past
the reset, so the fallback "fail if it cannot" was not needed.

**Tests (ran):** `tests/chained_ogg.rs` builds the chained file in the test from
two different Vorbis tones made with the crate's own encoder: full length,
second tone at the end, waveform covers every frame at the requested
resolution, import shows the whole duration; rate and channel changes fail
clearly in decode and waveform. Opt-in (needs the staged encoder, like the
other encoder matrices): 3 passed here. Unit tests for the section rule run
everywhere.

**Hand test:** needs a chained Ogg file (for example two `.ogg` files joined
with `copy /b first.ogg + second.ogg chained.ogg` in a Command Prompt). Import
it. **Expect:** the duration shown is the two files together, and playing to
the end reaches the second file's audio.

## S9: multichannel files fold to stereo by speaker

**Reproduced** with the audit's own synthetic probe files (git-ignored, not
committed), mean level left / right after decode:

| File | Before | After |
| --- | --- | --- |
| 2.1, LFE only | 0.207 / 0.207 (LFE treated as centre) | 0 / 0 |
| 4.0 (FL FR FC BC), centre only | 0.207 / 0 (left only) | 0.160 / 0.160 |
| 4.0, back centre only | 0 / 0.207 (right only) | 0.113 / 0.113 |

**Changed** (`decode.rs`). Fold by the file's declared speaker positions using
the plan's table and the existing weight normalization, accumulating in data
order. The declared mask is read from the WAV header's
WAVE_FORMAT_EXTENSIBLE `dwChannelMask` (when it matches the channel count), not
from Symphonia's `codec_params.channels`, because Symphonia invents a layout
from the count for untagged files. Untagged files, other containers, and layouts
with an uncovered position keep the count-based fold (uncovered logs a note).

**Tests (ran):** every named speaker alone in 2.1, 3.0, 3.1, 4.0 with back
centre, quad, 5.0, 5.1 and 7.1 from WAVs synthesized in the test; the audit
cases; 5.1 bit-identical to the count fold over 2,000 random frames; mono and
stereo untouched (and the export baseline); undeclared and uncovered layouts
keep the count fold.

**Hand test:** needs a tagged multichannel WAV (a 5.1 or 3.1 export from a DAW).
Import it and play Original. **Expect:** dialogue or a centre-panned
instrument sits in the middle, not the left.

## Checkpoint 2 verification (Tier 2, on `a0bfdc9`)

**Ran:**

- `npm test` at every commit; last full run 91 files / 955 tests passed (at
  S7); `npm run build` passed; landing gate passed after each recapture (S5,
  S6, S7: noise-only differences; Album flake re-taken until pixel-identical).
- `npm run verify:headless` on `dafba9a` (S6): PASSED, 42 checks.
- Rust 1.100.0 fmt and strict clippy passed at S7, S8 and S9. Full `cargo test`
  with the slow fixture lane at S9: 46 binaries, 742 passed, 0 failed, 40
  ignored; the four real-fixture tests ran.
- Opt-in with the staged encoder: S7's encoded-format cancel test, S8's three
  chained-file tests, `album_export_formats` (2 passed) and four of five
  `export_formats` tests passed.
- **D4 after each engine change:** export baseline re-run after S7, S8 and S9;
  each run against the Slice 0 baseline: 987 fields, **0 differences**.

**Not run:** `export_formats::m4a_preserves_every_frame_in_an_independent_gapless_decoder`
needs an independent FFmpeg 9+ (`YES_MASTER_INDEPENDENT_FFMPEG`), not set up
here; it checks M4A encoder frame counts, which no slice touched.
`verify:headless` was not re-run after S7's progress text (it runs again at the
final checkpoint).

## Not verified

- No native run of this branch's app. All Tier 1 behaviour is proved in hook,
  component and native unit tests; the hand tests above are the native check.
- S1's copy fallback (used only when the operating system refuses the rename)
  is not exercised by a test: a refused rename cannot be forced portably.
- S2 in the running app with real audio devices (not allowed on this PC while
  the owner's app runs).
- Screenshots of the Tier 1 changes were not taken beyond the landing
  captures.
- S8 and S9 in the running app with a real chained Ogg or tagged surround
  file (tests use synthesized files; S9 also used the audit's probe files).
- The independent-FFmpeg M4A frame test (not set up on this PC).

## Deviation log

1. **Baseline harness (Slice 0).** Neither the preset fingerprint harness nor
   the fixture lane hashes exported files across formats, so a new opt-in test
   `tests/export_baseline.rs` does it. It renders each export twice to tell a
   real change from per-encode container data.
2. **Ogg identity.** Ogg files carry a random stream serial number, so their
   file hashes differ on every encode. Ogg is compared by decoded PCM and
   measurements. Every other format is compared by file hash too.
3. **Encoder staging.** The lossy formats need the hash-bound encoder. It was
   copied from the main checkout's git-ignored `src-tauri/binaries/` into this
   worktree's ignored folder and verified (`9a473b40…`) by
   `scripts/check-staged-encoder.mjs`.
4. **First Rust baseline attempt.** My shell glob did not match the curly
   apostrophe in the fixture name, so the fixture variable was empty and the
   four real-fixture tests failed as designed. Re-run with a matching glob; the
   recorded numbers are from that run.
5. **S1: the gate is closed by default.** Beyond the plan, autosave is refused
   until the startup load has decided. This also protects a valid session if
   the load call itself fails for some other reason.
6. **S1: where the new types live.** In `project.rs`, not `types.rs`. The
   website demo's engine stamp hashes `types.rs`; putting them there would
   have forced a demo engine rebuild for a desktop-only type.
7. **S1 wording not given by the plan** (cannot-copy case): "Your last session
   could not be reopened, and a copy could not be made. Autosave is off until
   you restart the app, so the file is not overwritten." Toast tone: the
   existing amber "warn".
8. **S1 fail-before evidence** is the hook tests and the old code; the old
   native command needed a running app handle and could not be called from a
   test. The native tests pin the new contract.
9. **S1 ripple.** 27 `loadRecentSession` test mocks moved to the new shape; the
   browser preview mock returns the new shape.
10. **S2: the startup restore uses the same routine.** At startup it now also
    sends a stop and a loop clear (no-ops on an idle player), and a project
    with no album intent now resets it to defaults instead of keeping the
    previous project's.
11. **S2: late exports.** An export that finishes after a replacement still
    writes its file (that is the user's action); only its receipt is not shown.
    An error from it is still shown.
12. **S2: native stores.** The per-track source profile store has an evict
    command and is cleared. The decode cache and preview preparation cache are
    keyed by file and settings, not by project, so a stale entry cannot be
    shown as another project's; they were left alone (no new plumbing).
13. **S3: delivery format kept for audition.** The native audition renders the
    mastered path at the settings' file rate and bit depth
    (`output_route::preview_settings`, `effective_sample_rate` in the play
    path). Sending the export's 44.1 kHz / 24-bit would change audition itself,
    so the resolver keeps the stored format and only aligns target, profile and
    ceiling, as the plan's "must not alter how audition behaves" asks.
14. **S3: scope of "in Standard".** The internal forced-WYSIWYG flag (set
    exactly when Standard is shown) and Track mode; Album forces Advanced.
15. **S4: target chip wording.** For a Custom render the chip now shows its
    target ("Custom · -14.0 LUFS"); before, it showed the profile name only.
    Standard exports render as Custom, so their reports now say so instead of
    naming the stored profile they were not rendered with.
16. **Landing captures.** Re-taken at S1, S3 and S4 because their inputs
    changed. Standard and Advanced differ only by anti-aliasing noise in the
    same small regions (at most 593 pixels, max 21/255). The Album capture is
    timing-sensitive: the S1 capture caught track 4 finished, the release line
    and S3 captured it still analysing; the S3 and S4 Album captures are
    pixel-identical to the release line's.
17. **Line endings.** Some edits wrote LF into the CRLF working copy; git
    normalizes on commit, so diffs are unaffected.

18. **S5 scope.** Only `NumberField` had the `blur()` pattern; the Knob's typed
    field abandons on Escape by unmounting, so it was left alone.
19. **S6: shared hook instead of a copy.** ChromeDialog's focus code moved into
    `useModalDialogFocus` and both dialogs use it, so they cannot drift. Escape
    in the confirmation is ignored while a preset save is in flight (same rule
    as its Cancel button). No backdrop-click close was added (the plan did not
    ask for one).
20. **S7 wording** (not given by the plan beyond "Finishing…"): the bar reads
    "Master render · Finishing…" and the header "Rendering master ·
    Finishing…".
21. **S7 test hook.** To cancel at an exact stage in tests, the track and album
    renderers gained internal `#[doc(hidden)]` staged variants with a stage
    observer; production passes a no-op. Public signatures are unchanged.
22. **S7 honest scope.** The old engine already ended with the right folder
    state for most stages, so those stage tests pin the outcome; the defects a
    test shows failing are the interface timer and the job published after the
    decode.
23. **S8 beyond the decode.** The plan asked to check the import duration; it
    was wrong (first section only), and the waveform resolution was wrong for
    the same reason. Both now sum each section's declared length for Ogg files
    only, by reading page headers (no decode). This reads an Ogg file once more
    at import and at waveform time.
24. **S8 test needs the encoder.** The plan's in-test chained file needs the
    crate's own (sidecar) Vorbis encoder, which CI does not stage, so those
    three tests are opt-in like the existing encoder matrices; unit tests of
    the section rule run everywhere.
25. **S8 wording** (not given by the plan): "This file joins audio sections in
    different formats (A then B), so it can't be imported as one track. Convert
    it to a single format and import it again."
26. **S9: where the layout comes from.** The plan pointed at
    `codec_params.channels`. Reality: Symphonia synthesizes a mask from the
    channel count when a WAV declares none, so it cannot tell "untagged" from
    "tagged". The fold reads the WAV header's extensible channel mask instead
    (the file's real tag) and treats every other case as untagged. Files from
    other containers (FLAC, Vorbis) keep the count fold; for 3 to 6 and 8
    channels their spec order already matches it.
27. **S9 ripple.** The `hound` crate (used in some tests) writes a contiguous
    mask (4 channels = FL FR FC LFE, i.e. 3.1); S9 honours it. The full Rust
    suite still passes; no test asserted the old quad reading of such a file.
28. **D4 reruns.** The export baseline was re-run after S7, S8 and S9 (each
    about 11 minutes); every run matched the Slice 0 baseline on all 987
    compared fields. The JSONs are in the evidence folder (their build stamps
    show the parent commit plus the slice's uncommitted change).
29. **A docs commit ran ahead of its edits.** `aa03160` was committed and
    pushed after an editing script failed, so it carried the Tier 2 sections
    and merge notes but not these deviation entries, the owner-wording items
    or the ledger entries its message lists; the next docs commit adds them.

