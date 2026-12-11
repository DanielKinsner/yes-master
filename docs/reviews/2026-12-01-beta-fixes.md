# Beta fixes on the release line (2026-12-01)

Branch `claude/beta-fixes-90f815`, cut from local `main` at `5a18eaf` (release
line `ebee875` plus one docs commit). Plan:
[2026-12-01-beta-fixes-execution-plan.md](../plans/2026-12-01-beta-fixes-execution-plan.md).
Evidence: [evidence/2026-12-01-beta-fixes/](evidence/2026-12-01-beta-fixes/).
Merged into `main` on the owner's word (`6b482fd`, after round 3); no tag,
no release, no version change, no deploy from this branch.

**Status: merged into `main` at `ad76e46` on the owner's word, after his hand
test of the `de8e325` installer. Since then one owner-requested change on this
branch: Ctrl+S saves the project (code final at `2052309`; see "Ctrl+S: save
over the current project file"), awaiting the planning session's grade. No
installer built for it; it goes to `main` after the grade.**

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

Tiers 2 and 3 and the website demo, all reproduced first and fixed:

- **S5 to S9 (Tier 2).** Escape discards a typed number; the Back to Standard
  confirmation is a real dialog; Cancel stays live until an export has truly
  finished ("Finishing…" at 100%); a chained Ogg imports whole or fails with a
  clear message; tagged multichannel files fold to stereo by speaker. Export
  baseline re-run after each engine change: 0 differences.
- **S10 to S12 (Tier 3, display only).** The waveform shows the louder channel
  (hard-right audio no longer draws as silence); the dB scale's labels sit
  where those levels really are; the EQ curve is the engine's real filter
  response, pinned to the engine by a parity file.
- **S13 to S16 (website demo, code only, nothing deployed).** Analytics never
  carries a file name or error text; an M4A with its metadata at the end is
  decoded at its real rate; the engine reports the loudness of the audio it
  returns; Volume Match plays both sides at one level both can reach (was up
  to 5.65 LU apart).
- **R1 to R7 (repair addendum, after a second independent audit).** A chained
  Ogg with short ffmpeg-muxed sections now delivers every section (it used to
  keep only the last while reporting the full length); autosave never prunes
  the backup it just made; the user's latest Open wins and old work never
  lands in a newly opened project; one export runs at a time across Track and
  Album, with its progress and Cancel visible in both and no Cancel once the
  file is written; the export comparator fails on any difference; Escape
  restores a cleared number field; Export With Review keeps keyboard focus
  inside. Each repair's test was run failing before and passing after, both
  runs kept in `evidence/2026-12-01-beta-fixes/repairs/`.
- **R8 to R11 (round 3, after an independent review of `c24746c`).** A failed
  Open no longer discards a pending restore or Open (which had left an empty
  project that autosave wrote over a healthy session); every wait in the hook
  and App was listed and every unguarded one fixed (the import picker, a late
  play failure, the demo import, transport and loop actions, preview, Cancel,
  the live chain, and App's Back to Standard preset save), with a structural
  pin; "Finishing" stays final when a late progress message arrives; the
  comparator treats an absent field as a difference.
- **Ctrl+S (owner request after the merge).** Ctrl+S had no effect and the
  app did not know which project file was open. Now it remembers the file a
  project was opened from or saved to (this run only); Ctrl+S saves over it
  with no dialog, or asks like the floppy button when there is none;
  Ctrl+Shift+S always asks. A number still being typed is committed first.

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
| `aa03160`, `60d8293` | Checkpoint 2 note, deviation entries and ledger |
| `5afbb7d` | S10: the waveform draws the louder channel |
| `fae4c5d` | S11: the dB scale's labels at their true positions |
| `7087ef5` | S12: the EQ curve is the engine's real filter response |
| `7341fb9` | Before/after screenshots for S11 and S12 |
| `884575e` | S13: the demo never sends a file name or free text to analytics |
| `d72876e` | S14: the demo reads an M4A's rate from its boxes |
| `9c99196` | S15: the demo reports the loudness of what it returns (WASM rebuilt) |
| `2149acc` | S16: the demo's Volume Match uses a level both sides can reach |
| `5ded177` | S15 test names the style the demo's worker sends |
| `d7ee5a3` | First FINAL STOP note and ledger |
| `4850376` | Plan addendum: repair slices R1 to R7 (owner-approved spec) |
| `9858afc` | R5: the export comparator fails when exports differ |
| `ff6c989` | R6: Escape restores a number field even after it was cleared |
| `1cdd631` | R2: autosave never prunes the copy it just made |
| `d875799` | R7: Export With Review keeps keyboard focus inside |
| `ad0e8cf` | R3: the user's latest open wins; old work never lands in the new project |
| `c964a55` | R1: a chained Ogg delivers every section, or fails clearly |
| `a7d00b4` | R4: one export at a time, owned from the click until it settles |
| `c24746c` | FINAL STOP note after R1 to R7 (graded passed) |
| `f188bd1` | The grade and the local installer recorded |
| `b1073d2` | Plan addendum: round 3 repair slices R8 to R11 |
| `aacdf97` | R11: the comparator treats an absent field as a difference |
| `31648d4` | R10: finishing is final for that export |
| `384d8e5` | R8: a failed Open supersedes nothing |
| `d05db60` | R9 (cases): the import picker and a late play failure stay with their project |
| `8584f35` | R9 (sweep): every wait is followed by a guarded write |
| `5e5bfb7`, `de8e325`, `292b77f` | Round 3 note, owner decisions, the grade and the rebuilt installer |
| `ad76e46` | `main` after the merge (`6b482fd` plus the planning session's docs); this branch fast-forwarded to it |
| `2270786` | Ctrl+S saves over the current project file; Ctrl+Shift+S asks |
| `cda6ed0` | The `?` list shows both save keys (landing captures re-taken) |
| `2052309` | Ctrl+S saves the number still being typed in a box |

Each fix commit body has the plain-English root cause.

## Round 3 grade (planning session, 2026-12-01)

Round 3 grade (planning session, 2026-12-01): passed at `de8e325` (code final at `8584f35`; the later commits are docs only).
- Read the R8 to R11 changes and the sweep's guards.
- The review's five tests are present unchanged (checked line by line against the patch) and pass.
- Re-ran in a clean copy of `5e5bfb7`: the sibling case (Open A slow, Open B fails) now loads A; the audit's six round-2 ordering probes and my two export-ownership probes still do not reproduce; `check_comparator.py` 4 of 4.
- Own runs in this worktree on `de8e325`: `npm test` 97 files, 1,063 passed. `npm run verify:headless` three times: two passed (44 checks each); the first failed one check, `transport-and-order` at 1440x900, "Album Master: keyboard reorder failed". This branch does not touch the reorder code, and the check reads the row order immediately after the key press, so it is recorded as a timing-sensitive check on a busy machine, not as a defect of this branch.
- No Rust or web-engine file changed since `c24746c`, so the engine run there stands (48 suites, 749 passed, 0 failed, 40 ignored, slow lane included).
- No workflow run, deployment or tag for the branch.
- Not re-run by the planning session: build, landing gate, fmt, clippy, the mobile bridges, the export baseline harness, and the hand tests. Nobody has run this branch as an app.

## Local installer (rebuilt)

Built at the planning session's request after its round-3 grade, from
exactly `de8e325` (`de8e325f74220be7353058fb32c391dbeb777428`, clean tree)
with `npm run build:windows`, 21:49 to 21:51 UTC on 2026-12-01. This is the
current build; it replaced the `c24746c` installers at the same paths.
Unsigned and local only: no key or secret was asked for or used, no updater
artifacts, no upload, tag, release or deploy, and nothing was installed or
launched.

- NSIS: `src-tauri/target/release/bundle/nsis/YES Master_0.9.2_x64-setup.exe`,
  14,565,206 bytes, SHA-256
  `282186ae5bee477063452b93d9f9328f2b7c172dc7647b59936bbc18c88f0384`.
- MSI: `src-tauri/target/release/bundle/msi/YES Master_0.9.2_x64_en-US.msi`,
  17,006,592 bytes, SHA-256
  `eecae2896cb1fef5b4dc4209e7659624f2d11b302551982ff51388e13bc7aafc`.
- Version 0.9.2; build stamp read from the built `yes-master.exe` without
  running it: `de8e325 · 2026-12-01 13:49` (local time, no "+" dirty mark;
  no `c24746c` stamp remains in the binary), so Help shows
  "0.9.2 · build de8e325 · 2026-12-01 13:49".
- The build rewrote `src-tauri/Cargo.toml`; its bytes were identical to HEAD,
  so git's modified flag was cleared with `git checkout --
  src-tauri/Cargo.toml`, leaving the tree clean. No code or configuration
  changed.
- Not a release: unsigned (Windows may show a SmartScreen prompt) and not an
  updater-capable artifact. Next, per the owner's decision: his short hand
  test, then his decision on a 0.9.3.

## Final grade (planning session, 2026-12-01)

Final grade (planning session, 2026-12-01): passed at `c24746c`.
- Read the R1 to R7 changes.
- Re-ran the old failures against the repaired code at `a7d00b4` in a clean copy: the audit's six project-ordering probes and my two export-ownership probes no longer reproduce; the repaired decoder returns every section of the audit's seven ffmpeg-made chained Ogg files (checked against ffmpeg frame counts and the tones in each half), and still refuses mismatched sections clearly; the autosave reproduction keeps the named copy with its original bytes through the next autosave; the comparator exits 0 on a known match and 1 on a known mismatch.
- Own runs on `c24746c` in this worktree: `npm test` 96 files, 1,037 passed; `cargo test --target-dir target\codex-rc` with the slow lane 48 suites, 749 passed, 0 failed, 40 ignored (the four real-fixture tests ran); `npm run verify:headless` passed (44 scenario/viewport checks).
- Confirmed: `a7d00b4..c24746c` is docs only; no workflow run, deployment or tag for the branch.
- Not re-run by the planning session: fmt, clippy, the mobile bridges, the export baseline harness (the recorded `export-r1.json` was checked with the repaired comparator: 987 fields, 0 differences), and the hand tests. Nobody has run this branch as an app.
- Owner decision the same day: the merge into the feature stack and any release stay parked until he says otherwise.

## Local installer (superseded by the rebuilt one above)

Local installer (2026-12-01), built at the planning session's request from
exactly `c24746c` (`c24746c691e4128714fad42cbc8f164d59dab038`, clean tree)
with `npm run build:windows`, 20:41 to 20:45 UTC. Unsigned and local only: no
key or secret was asked for or used, no updater artifacts, no upload, tag,
release or deploy, and nothing was installed or launched. The files stay in
the git-ignored build folder of this worktree:

- NSIS: `src-tauri/target/release/bundle/nsis/YES Master_0.9.2_x64-setup.exe`,
  14,571,341 bytes, SHA-256
  `b4494b195e83e3f2974906f1663338591c4255efb30899ffc21564174a008044`.
- MSI: `src-tauri/target/release/bundle/msi/YES Master_0.9.2_x64_en-US.msi`,
  16,998,400 bytes, SHA-256
  `8c9d2b8b7ed45b9a4c629626ccaca4cd1d8c8cb36ca79651966257e50b775fc7`.
- Version 0.9.2; build stamp read from the built `yes-master.exe` without
  running it: `c24746c · 2026-12-01 12:43` (local time, no "+" dirty mark),
  so Help shows "0.9.2 · build c24746c · 2026-12-01 12:43".
- The build rewrote `src-tauri/Cargo.toml` (the known Tauri rewrite noted in
  `build.rs`); its bytes were identical to HEAD, so git's modified flag was
  cleared with `git checkout -- src-tauri/Cargo.toml`, leaving the tree clean.
  No code or configuration changed.
- This is not a release: unsigned (Windows may show a SmartScreen prompt) and
  not an updater-capable artifact. The owner installs it himself.
- **Superseded (round 3):** this installer is built from `c24746c`, which still
  contains the five cases R8 to R11 fix. It is not the candidate. No new
  installer is built until the planning session asks, after its re-grade of
  the final commit (owner decision: the independent re-review no longer gates
  the build).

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
- **S10:** new `src/lib/waveform-envelope.ts` (`loudestChannelEnvelope`,
  cached per peaks object); `Waveform.tsx` draws it in the main view and the
  overview. A feature-stack view that reads `peaks.channels[0]` directly would
  bring the bug back.
- **S11:** new `src/lib/waveform-geometry.ts` (`MAIN_WAVEFORM_FILL`,
  `OVERVIEW_WAVEFORM_FILL`, `barTopFraction`, `DB_SCALE_LEVELS`,
  `dbScaleTicks`); the bars and the scale share it. `WaveformDbScale` takes a
  `fill` prop and measures its own height (ResizeObserver); in `App.css`
  `.wf-db-scale` is `position: relative` and `.wf-db-tick` is absolutely
  placed (new class `wf-db-tick-full`). Any feature-stack restyle of the scale
  must keep the ticks absolutely positioned.
- **S12:** new `src/lib/eq-response.ts` (`engineEqCascade`) replaces the
  panel's Gaussian/logistic `bandResponseDb`. `VisualEqPanel` gains an
  optional `sampleRate` prop; `Macros` in `App.tsx` passes
  `tm.selectedTrack?.sample_rate`. New `src-tauri/tests/eq_response_parity.rs`
  writes `src/eq-response-parity.json` (like the wire samples); a change to
  the engine's EQ filters must regenerate it, and `eq-response.ts` must follow.
- **Landing captures** re-taken at S10, S11 and S12.
- **S13 (website analytics):** the `load_error` event's property is now
  `reason` (`decode`, `channels`, `too_short`, `analysis`, `timeout`) instead
  of `message`; `format` is a supported extension or `unknown`. Any dashboard
  keyed on the old `message` property sees the new key. New
  `src/tryit/analytics-props.ts`; the timeout error has
  `name = "ProcessingTimeout"`.
- **S14:** `src/tryit/decode.ts` gains an MP4 box walker (`mp4Boxes`,
  `mp4Child`, `mp4`); an MP4 never falls through to the MP3 probe.
- **S15:** `web/tryit/wasm/src/lib.rs` re-measures after the landing gain; the
  committed engine in `src/tryit/engine/` was rebuilt (stamp `36b5dca9871a`).
  If the feature stack changed any tracked desktop source the engine is built
  from (`types.rs`, `dsp.rs`, …) or the crate itself, rebuild once after the
  merge with `npm run build:tryit-wasm` rather than picking either side's
  binary; `engine-stamp.test.ts` will say so.
- **S16:** the modal's exported `level` is gone; the gain math is
  `volumeMatchGains` in new `src/tryit/volume-match.ts`. The Volume Match (i)
  text changed (owner wording below).
- **R1 (`decode.rs`):** `continue_after_reset` is gone. New `ogg_sections`
  (page-header split), `FileRange` (a byte-range media source),
  `decode_packets` (the one shared packet loop for whole files and sections),
  `decode_ogg_sections`, `peaks_from_interleaved`, and two messages
  (`UNSPLIT_CHAIN_MESSAGE`, `PARTIAL_SECTION_MESSAGE`). `decode_to_peaks` no
  longer calls `ogg_chained_frames` (only the import metadata probe does). If
  the feature stack edited either packet loop, fold its change into
  `decode_packets`. New test `tests/chained_ogg_external.rs` and fixture
  `tests/fixtures/formats/chained-three-short.ogg` (added with `git add -f`;
  audio is ignored by `.gitignore`).
- **R2 (`project.rs`):** `prune_unreadable_copies(dir, just_kept)`;
  `keep_unreadable_session` confirms the copy exists before returning.
- **R3 (hook):** new `projectRequest` ref and `captureProject()` (returns a
  `stillCurrent()` check). `analyzeKnownTracks` and `rebuildWaveforms` take an
  optional `stillCurrent`. Every flow that awaits before dispatching native
  work captures `captureProject()` first; follow the same pattern in any
  feature-stack flow. For the Smart Match picker: capture `captureProject()`
  when the pick starts and check it before applying; adopting a project then
  invalidates the pick automatically (the check compares the same project
  counter `adoptProject` advances). A late play answer from a replaced
  project no longer calls `stopPlayback`.
- **R4:** hook `claimExport` / `releaseExport` (every export entry point must
  claim and release, including any feature-stack export path) and
  `markRenderFinishing`; `RenderProgressState.finishing`. `RightRail` gains
  `runningExport`; `App.tsx` passes `isExporting = tm.isExporting ||
  tm.albumRendering`; `StandardView` counts `albumRendering`; both hide Cancel
  while `finishing`.
- **R5:** `compare_baseline.py` exits non-zero on differences;
  `check_comparator.py` holds the controls.
- **R6 (`fields.tsx`):** `NumberField`'s input no longer publishes `null`
  while typing; `commitDraft("")` means Auto.
- **R7 (`RightRail.tsx`):** `ExportReviewDialog` uses `useModalDialogFocus`.
  New headless scenario `export-review-dialog`.
- **Landing captures** re-taken at R6, R7 and R4 (pixel-identical or noise).
- **R8 (hook):** `adoptedRequest` and `isSupersededRequest`; reads are
  compared with the last adopted request. A feature-stack flow that opens or
  restores a project must set `adoptedRequest` when it adopts.
- **R9:** `projectGeneration` and `captureProject` moved up the hook (next to
  the render bookkeeping) and `captureProject` is now returned by the hook
  (App's Back to Standard save uses it). New pin
  `src/hooks/useTrackMaster.wait-guards.test.ts`: every
  `useCallback(async …)` in the hook must call `captureProject()` or be a
  named exemption, and the wait counts are pinned (55 hook, 12 App). Merging
  the feature stack will change those counts and will make the pin name any
  new async action without the guard (`chooseSmartMatchReference`, for
  example): add each to the sweep table with its guard and update the pin;
  that is the pin doing its job.
- **R10 (hook):** `returnedRenderJobs` / `noteRenderReturned`; every render
  command's reply must be noted (track, album and preview already are).
- **R11:** `compare_baseline.py` compares field presence.
- **Landing captures** re-taken at R9 (App.tsx; noise only).
- **Ctrl+S (hook):** `adoptProject(state, isCurrent, file)` takes the project
  file as a third argument and sets the current file when adoption begins
  (Open passes the file it read; the startup restore passes none). A
  feature-stack flow that adopts a project from a file passes it. Save and
  Save As share `writeProject(chooseFile)`, which captures the project;
  `saveProjectAs` is now `writeProject(true)` and left the R9 pin's
  exemption list. The key handler lives in the hook next to Undo/Redo. The
  wait counts are unchanged (55 hook, 12 App).
- **Landing captures** re-taken for the `?` list note (App.tsx; noise only).
- **From the planning session's merge simulation** (information for the
  merge): merging this branch into `claude/advanced-layout-06d0cc` at
  `11ceeb9` conflicted in 10 files (`engine.rs`, `wire_shape.rs`, `App.tsx`,
  three landing PNGs, `manifest.json`, `ExportReceiptCard.tsx`,
  `VisualEqPanel.tsx`, `vercel.json`); `engine.rs` conflicts in two places
  where the gain-staging render meets this branch's cancel path, and both must
  survive. On the feature stack `chooseSmartMatchReference` checks only a
  per-song request number and that the song id exists, so a pick can land in
  another project sharing the id; at the merge it must use R3's identity (see
  R3 above).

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
- S16, the website demo's Volume Match (i) text. Was: "Both play at one fixed
  level, so changing the loudness target changes the sound, not the volume."
  Now: "Both play at one shared level, the loudest both can reach without
  clipping, so you hear the difference in sound, not volume." (When the
  master's headroom sets the level, the shared level can follow the loudness
  target, so "fixed" was no longer true.) The first sentence is unchanged.
- S13 has no visible wording; S10 to S12 change drawings, not words.
- R1, a chained file whose sections cannot all be read: "This file joins
  audio sections in a way that can't be read completely, so it can't be
  imported as one track. Convert it to a single file and import it again."
- R1, a section that decodes to less than it declares: "Part of this file's
  audio could not be read, so it can't be imported as one track. Convert it to
  a single file and import it again."
- R2 to R7 add no new sentences (R4 reuses "An export is already running…",
  "Finishing…" and "Rendering Album...").
- R9, when files picked (or the demo track prepared) for one project would
  land in another that was opened meanwhile: "Import canceled: a different
  project was opened." (info line; the sentence the planning session gave).
- Ctrl+S, the `?` list: "Save project" (Ctrl+S) and "Save project as"
  (Ctrl+Shift+S), the floppy button's own words. The list's note was
  "Shortcuts yield to text fields, and seek / A / L also yield while a knob,
  number field or select has focus." and is now "Shortcuts yield to text
  fields (except Save), and seek / A / L also yield while a knob, number
  field or select has focus." Saving reuses "Project saved to <file>.",
  "Save project canceled." and the error line.
- Project basics, the prompt: title "Unsaved changes"; body "\"<project>\"
  has unsaved changes. Save them before you open another project? If you
  don't, they will be lost." (or "...before you start a new project?");
  buttons, in order, "Cancel", "Don't Save", "Save" ("Saving…" while it
  writes).
- Project basics, the window title: "<project> — YES Master", "Untitled" for
  a project with no file, "• " in front when unsaved, plain "YES Master" for
  the empty app.
- Project basics, the new button: "New project — Ctrl+N". The `?` list gains
  "Open project" (Ctrl+O) and "New project" (Ctrl+N), and its note now reads
  "(except Save, Open and New)".

## Known limits

- Standard's audition is measured and landed at the stored delivery format
  (for default settings 48 kHz / 24-bit), while Standard's export renders
  44.1 kHz / 24-bit. This gap existed before S3; S3 aligned target, profile and
  ceiling only.
- S12 draws the user's EQ layer, as the panel always did. A preset's own
  built-in tone shaping is not part of the drawn curve.
- S16: when the master is the side with less headroom (a loud,
  already-mastered source at a Low target, for example), the shared level
  follows the master, so switching Low/Medium/High can move both sides'
  playback level together. The two sides still match each other.
- The website demo fixes (S13 to S16) are not live until an owner-approved
  site deploy (D15).
- R1: a chained Ogg that cannot be walked page by page (for example damaged
  bytes between pages) is no longer imported in part; it fails with the
  "can't be read completely" message.
- R8: when Open A finishes while a later Open B is still loading, A is shown
  until B finishes (then B replaces it; if B fails, A stays). A was the
  user's own request and had finished, so it is shown rather than held back.
- Ctrl+S: the current project file is remembered for this run only (not
  saved in the session), so after a restart the first Ctrl+S asks again.
- Ctrl+S: the file stays with the project until another project is opened;
  removing every track and importing others still saves over it, as
  clearing a document and typing does.
- Ctrl+S: a press while a save is still in its dialog or write does nothing
  (a write takes milliseconds); the "saved" message shows when it is done.
- Ctrl+S leaves the focused text or number box so what was typed is
  committed, then puts focus back in it (fixed 2026-12-02, `7db6a63`). A
  knob's typed-value box that closes when it is left does not get focus back.
- Project basics: there is no prompt on quit (the autosaved session comes
  back on the next launch) and none for importing audio; no recent-projects
  list, no file association, and the current file is not remembered across
  restarts (all out of scope by the spec).
- Project basics: the landing captures for this round were taken in a cloud
  container with Chromium 158, not the pinned 149 build on the office PC.
  They pass the gate and look the same by eye; re-take them on the office PC
  before the next site deploy if exact parity with earlier captures matters.
- Ctrl+S: if a slow Open finishes while the Save As dialog is up, the chosen
  file still receives the project from the key press, and nothing about it
  is shown in the newly opened project.
- Ctrl+S: nothing on screen shows the current file except the success
  message, which names it every time.
- Parked by the planning session (plan section 7): analysis is stored per
  track id with no check that the file changed on disk (a mix bounced over
  the same path keeps its old analysis until re-analysed); Cancel is checked
  only after the source decode returns.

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
`verify:headless` was not re-run after S7's progress text at Checkpoint 2; it
ran and passed at the final checkpoint.

## S10: the waveform shows both channels

**Reproduced.** The new view test with a silent left channel and a full-scale
right channel drew empty bars on the old `Waveform.tsx` (it read
`peaks.channels[0]` only, in the main view and the overview).

**Changed.** One envelope, the larger of the channels at each point (D13), in
`src/lib/waveform-envelope.ts`, used by both views. Mono peaks pass through
unchanged; the envelope is cached per peaks object, so the bar drawing keeps
its memoization (the 2026-09-22 render fix).

**Tests (ran):** silent left / full right and the reverse draw full bars in
both views; point-by-point maximum; mono unchanged; the same array for the
same peaks. Landing captures re-taken (the preview's two channels differ, so
about 3,000 pixels per capture changed).

**Hand test:** import a file whose audio is only in the right channel (for
example a stereo export with the track panned hard right). **Expect:** the
waveform shows full bars. Before, it was a flat line.

## S11: the waveform's dB scale tells the truth

**Reproduced.** The rendered-labels test on the old scale found nine evenly
spaced labels (0 to -24 spread down the column, then -6 to -24 again), with
"-24" on the silent centre line.

**Changed.** The bars and the scale share one amplitude-to-height transform
(`src/lib/waveform-geometry.ts`, including the bars' fill factor). Labels 0,
-6, -12 and -18 sit where a peak at that level reaches, mirrored below the
centre line; none at the centre. A label closer than its own height plus 2 px
to its neighbour or its mirror is left out at the current height (D14). The
scale measures its own height. Measured main-waveform heights: 234 px at
1360x740 (all four labels show), 205 px at 1440x900 (-18 is left out), CSS
floor 180 px.

**Tests (ran):** label positions equal the bar edges at ±1, ±0.5 and ±0.25
amplitude; the four levels mirrored and never the centre; -6 dB at half of
full scale; the collision rule from 120 to 400 px; the rendered labels. Before
and after screenshots at 1360x740 and 1440x900 are in
`evidence/2026-12-01-beta-fixes/screens/s11-*.png`.

**Hand test:** open a track and look at the dB labels on the waveform's left
edge. **Expect:** "0" at the top and bottom edges of the bars, "-6" about
halfway between the centre line and the top (and mirrored below), no label on
the centre line. In a shorter window "-18" may be missing; that is
intentional.

## S12: the EQ curve is the real filter

**Reproduced.** The panel test (+6 dB at 1.5 kHz) read about +0.44 dB at 1 kHz
from the old drawn path; the engine's filters give +4.11 dB there and +2.43 dB
at 3 kHz (asserted in the new Rust test against `ChainCoeffs`).

**Changed.** `src/lib/eq-response.ts` mirrors the engine's
`ChainCoeffs::from_settings` for the seven user bands: the same RBJ peaking
(Q 0.8 / 0.9) and shelf (slope 0.7) formulas, gain sanitizing, range clamps
and Nyquist guard, cascaded the way the engine applies them (dB responses
add), at the selected track's sample rate (48 kHz when unknown). Nodes,
dragging and hit-testing are unchanged; no sound changes (`dsp.rs` only read).

**Tests (ran):** `tests/eq_response_parity.rs` writes
`src/eq-response-parity.json` from the engine's own coefficients (27 cases over
44.1, 48 and 96 kHz, 24 anchor frequencies); `src/lib/eq-response.test.ts`
holds the drawn curve to it within 0.1 dB (worst measured 0.041 dB). Panel
test: ~4.1 dB at 1 kHz and ~2.4 dB at 3 kHz; an untouched EQ is flat.
Screenshots in `evidence/2026-12-01-beta-fixes/screens/s12-*.png` (Mid node
dragged to about +6 dB).

**Hand test:** Advanced, EQ panel. Drag the **Mid** node up to about +6 dB.
**Expect:** a broad hill reaching well past 1 kHz and 3 kHz (about +4 and
+2.4 dB there). Before, it was a narrow spike that looked flat at 1 kHz.

## Checkpoint 3 (Tier 3, on `7341fb9`)

Ledger entry, not a stop. `npm test` after each slice, `npm run build`, the
landing gate after each recapture, Rust fmt and strict clippy and the new
parity test. No engine code changed in Tier 3, so the export baseline stands
(its last run was after S9). The headless lane ran at the final checkpoint.

## S13: the demo never sends a file name or free text to analytics

**Reproduced.** Two new modal tests failed on the old modal: a file named
without an extension sent its whole lowercased name as `format`, and a decode
failure sent the first 80 characters of the error text.

**Changed** (`src/tryit/analytics-props.ts`, `TryItModal.tsx`). `format` is one
of the picker's extensions or `unknown`; `load_error` carries `reason`, which
loading step failed (`decode`, `channels`, `too_short`, `analysis`, `timeout`),
decided by where the failure happened, not by reading the message. Every other
analytics call was checked: fixed values or numbers only.

**Tests (ran):** helper tests (supported extensions, `unknown` otherwise, the
picker's accept string unchanged); the two modal tests above now pass.

**Hand test:** none visible. The change is in what analytics receives; the
tests are the evidence.

## S14: the demo decodes an M4A at its real rate

**Reproduced.** A synthetic 48 kHz M4A with its metadata after a 5 MiB media
block of MP3-like bytes: the old probe answered 44.1 kHz (3 of the new tests
failed on it).

**Changed** (`src/tryit/decode.ts`). Walk the MP4 boxes (32- and 64-bit sizes)
to the sound track, read its sample-entry rate, fall back to the media
header's timescale; an MP4 answers for itself (its rate or unknown, which
decodes at 48 kHz as before), never an MP3 guess.

**Tests (ran):** metadata first at 44.1 and 48 kHz; metadata last beyond 4 MiB;
a video track skipped; timescale fallback (v0 and v1 headers); a 64-bit size;
no sound track is unknown.

**Hand test** (in the local site, see "Running the demo locally" below): load a
48 kHz M4A exported without "fast start" (many DAW and phone exports put the
metadata at the end). Hover the (i) beside "Analyzed". **Expect:** 48 kHz.

## S15: the demo reports the loudness of what it returns

**Reproduced** on the compiled engine: a mono 1 kHz tone at -62 then -74 dBFS
(44.1 kHz, Universal 50%, Low) reported -14.00 LUFS and measured -16.49. The
plan's exact signal (-60 then -74 dBFS) lands correctly on this branch's
engine, with or without the analysis profile, so it does not reproduce here
(deviation 37).

**Changed** (`web/tryit/wasm/src/lib.rs`). When the landing stage applies
gain, the returned samples are measured again and that is reported. Engine
rebuilt with `npm run build:tryit-wasm` (stamp `36b5dca9871a`); the generated
`.js` and `.d.ts` changed only by a doc comment.

**Tests (ran):** `src/tryit/engine-wasm.test.ts` runs the committed WASM:
the reproducing tone (failed before by 2.49 LU), the plan's signal, and
ordinary material, each within 0.1 LU (true peak too).

**Hand test:** none on its own: the demo shows no loudness numbers. The value
feeds Volume Match, so S16's hand test covers it.

## S16: the demo's Volume Match uses a level both sides can reach

**Reproduced** on the compiled engine with the old rule: the audit's
two-level 1 kHz tone (-6 then -20 dBFS, stereo) with Oomph played the
original and the master 5.65 LU apart at every target; Universal 4.15 LU;
other two-level tones 1.3 to 4.1 LU.

**Changed** (`src/tryit/volume-match.ts`, used by `TryItModal.tsx`). Each side's
"reach" is its loudness plus how far it can be lifted before its true peak hits
-1 dBTP. The shared level is the lower reach: the side with less headroom sets
it, the other is turned down to meet it, nothing is lifted past -1 dBTP.
Whenever the master could already reach the original's lift, the gains are
exactly the old ones. Audition only.

**Tests (ran):** `src/tryit/volume-match.test.ts`: rule checks (off and
unmeasurable, the unchanged ordinary case, the master setting the level, a
grid proving one level and no lift past -1 dBTP), and through the compiled
engine: the audit's tone with Oomph at Low, Medium and High, and synthetic
music-like material at three style/target pairs, all within 0.1 LU. With the
old rule swapped in, 6 of 10 failed; with the fix, 10 of 10 pass.

**Hand test** (local site): drop a loud, already-mastered song into the demo.
Pick **Oomph** and **Low**, tick **Volume match**, press Play and flip
**Original** / **Mastered** (or press A). **Expect:** the two play at about the
same loudness. Before, the original was clearly louder.

### Running the demo locally (for the S14 and S16 hand tests)

Do not use `npm run dev` while the app is running (it needs port 1420). In this
branch's folder:

```powershell
npm run build
```

```powershell
npm run preview -- --port 4173 --strictPort
```

Open `http://localhost:4173/` and click **Try it on your mix**.

## Addendum: repair slices R1 to R7

Added after the second independent audit (owner-approved; spec in the
plan's "Addendum: repair slices"). Each repair keeps its regression test's
failing run on the pre-fix code and its passing run with the fix in
`evidence/2026-12-01-beta-fixes/repairs/` (commit, command, output).

### R5: the export comparator fails when exports differ

**Reproduced** (`repairs/R5-before.txt`): with one decoded PCM checksum
changed in a copy of `export-s9.json`, `compare_baseline.py` printed
"1 differences" and exited 0; with one output removed, also exit 0.

**Changed.** `compare_baseline.py` exits 1 on any difference, an output in one
run only, or nothing compared (2 on wrong usage). New `check_comparator.py`
keeps both controls: a known match (baseline against `export-s9.json`) must
exit 0; one changed checksum and one missing output must exit non-zero. The
evidence README now says what the Album evidence is: 12 outputs with file and
PCM hashes, rate, channel and frame counts, null report measurements, rendered
once per run (track exports, 72, are rendered twice with full measurements).

**Test (ran):** `python check_comparator.py`: before, 1 of 3 controls passed
(exit 1); after, 3 of 3 (exit 0). All four recorded runs (`0829c4c`, S7, S8,
S9) still compare clean against the baseline with exit 0.

### R6: Escape restores a number field even after it was cleared

**Reproduced** (`repairs/R6-before.txt`): Width 1.35, clear the field, type
0.4, Escape: the parent had already received Auto (`null`) at the moment the
field was cleared, so Escape "restored" Auto and the readout showed
"Auto · 1.11". 2 of the 10 field tests failed on the old field.

**Changed** (`src/components/fields.tsx`). Clearing the field is now an
ordinary local draft. Committing an empty field (Enter, Tab, clicking away)
still means Auto, exactly once; Escape discards the draft and shows the value
from before the edit.

**Tests (ran):** the owner's sequence with a parent that stores the value (back
to 1.35, nothing published); clearing alone publishes nothing; a cleared field
commits Auto once on Enter and once when focus moves on; the six S5 tests stay
green. Before 8 of 10, after 10 of 10. Landing captures re-taken (noise only;
`fields.tsx` is a capture input).

**Hand test:** Advanced, a number field with a typed box such as **Width**.
Type 1.35 and press Enter. Click in the box, delete everything, type 0.4,
press **Escape**. **Expect:** it shows 1.35 again. Then delete everything and
press **Enter**. **Expect:** Auto.

### R2: autosave never prunes the copy it just made

**Reproduced** (`repairs/R2-before.txt`): with three earlier copies stamped
later than the clock (December 2 to 4, recovery on December 1), the recovery
moved the damaged session aside, then pruning sorted by stamp and deleted the
new copy as "oldest"; the name was still returned as kept and autosave was
allowed, so neither the original nor the copy existed. Both new tests failed
on the old code.

**Changed** (`src-tauri/src/project.rs`). Pruning skips the copy this call made
and keeps the newest two of the others, so three remain in all, as before
(the existing "newest three" test is unchanged). Before the name is returned
and the gate opens, the copy is confirmed to exist; if it is not there, the
existing could-not-keep path runs (autosave off for the run, the no-copy
notice).

**Tests (ran):** later-dated copies: this call's copy survives with the original
bytes, three copies remain, autosave on; a keep step that leaves no file: not
reported as kept, autosave off and refused, original untouched. All S1 tests
stay green: before 15 of 17, after 17 of 17.

**Hand test:** not practical by hand (it needs a damaged autosave and backup
files dated in the future). The tests are the evidence.

### R7: Export With Review keeps keyboard focus inside

**Reproduced** (`repairs/R7-before.txt`): the review dialog moved focus in and
handled Escape, but Tab was left to the browser (focus walked out to Track
Master and Album Master behind it) and nothing returned focus to the opener
after Escape or Adjust Settings. All three new tests failed on the old dialog.

**Changed** (`src/components/RightRail.tsx`). `ExportReviewDialog` uses S6's
shared `useModalDialogFocus`: Tab and Shift+Tab cycle inside, Escape means
Adjust Settings (never Export Anyway), and Escape, Adjust Settings and a
backdrop click return focus to Export With Review. Export Anyway leaves focus
handling to the export and its receipt, as before.

**Tests (ran):** RightRail tests: Tab and Shift+Tab are taken by the dialog and
focus never reaches a control behind it; Escape closes without exporting and
focus returns to Export With Review; Adjust Settings does the same. Before 0 of
3, after 3 of 3. New headless scenario `export-review-dialog` (real Chromium,
both supported sizes) runs in the final lane. Landing captures re-taken
(pixel-identical; `RightRail.tsx` is a capture input).

**Hand test:** load a track that shows a REVIEW warning (a hot, loud file). Tab
to **Export With Review** and press Enter. Press Tab several times. **Expect:**
focus moves only between Adjust Settings and Export Anyway, never to the
Track/Album Master buttons behind. Press **Escape**. **Expect:** the dialog
closes, nothing is exported, and focus is back on Export With Review.

### R3: when projects are replaced, the user's latest action wins

**Reproduced.** The audit's six ordering probes (they assert the faulty
behaviour) all passed on this branch before the fix. As correct-behaviour
tests (`repairs/R3-before.txt`) 7 failed: the six, plus the owner's case
(open A, open B, A's read finishes last: A replaced B).

**Two causes.** (1) Nothing ordered the open requests: the project identity
advanced when a read FINISHED and adoption began, so a slow earlier read (or
a slow startup restore) replaced a project the user opened later. (2) Several
flows captured the identity only after their first await: the Track export
after its save dialog, the Album export after planning, the waveform rebuild
after the re-analysis; so old work passed the check and landed in the new
project. Separately, a late play answer from the old project sent a global
stop that stopped the new project's playback.

**Changed** (`src/hooks/useTrackMaster.ts`).
- `projectRequest`: Open Project claims a request once the user has chosen a
  file (a dismissed dialog claims nothing); the startup restore claims one
  when it starts. A read that finishes after a newer request was made is
  dropped, error included.
- `captureProject()`: returns a check that stays true until a project
  replacement. Track export, Album export, re-analysis (and its analysis and
  waveform steps), import, waveform rebuild and play capture it at the start
  of the action, check it before dispatching native work (no render is
  started for a replaced project) and before publishing. A render already
  dispatched still writes its file and shows no report (Checkpoint 1 ruling).
  It is a plain callback, reusable by the feature stack's reference picker.
- A late play answer from a replaced project now changes nothing.

**Tests (ran):** `useTrackMaster.integration.test.tsx`, describe "project
replacement: the user's latest action wins (repair R3)": the six probes as
correct behaviour; the owner's case (B stays selected with intensity 0.3,
Track mode, no album title, feedback naming `project-b.ams.json`, no trace of
A's track or analysis); a dismissed Open dialog leaves a running export's
receipt alone (a control: it passed before and after). Before 1 of 8, after 8
of 8. The Checkpoint 1 point D test (a project opened mid-export leaves no
stuck bar or Cancel) stays green; full frontend suite 1,031 passed.

**Hand test:** open a large project, and while it is still loading, open a
small one. **Expect:** the small one stays open when the large one finishes
loading, and the message names the small one.

### R1: a chained Ogg delivers every section (S8's contract, now true)

**Reproduced** (`repairs/R1-before.txt`, `repairs/R1-probe-audit-files.txt`).
On a committed ffmpeg-muxed fixture (three 0.2 s sections at 330, 363 and
400 Hz) the decoder returned 9,792 frames, the last section only, while the
import reported 0.612 s; all three new tests failed. The audit's own files
gave its numbers exactly: `short-two` 9,792 frames (0.204 of 0.408 s),
`short-long` 2.017 of 2.221 s, `twelve-short` 0.204 of 2.448 s; `long-short`,
`packet-two` and a 2 s + 3 s chain decoded whole.

**Cause** (read in Symphonia 0.5.5's Ogg reader). When a section starts, the
reader probes that section's end to learn its length, which leaves its
"current page" pointing at a page from elsewhere. The section's first audio
is already queued, but packets are only handed out for the stream of the
current page, so the queue waits for the section's next page. A long section
has one and recovers; a short section that fits in ONE audio page (how ffmpeg
packs 0.2 s of Vorbis) does not: the next page is the next section's start,
the reader resets, and the queued audio is discarded. The last section always
survived because its end probe stops on its own last page. S8's tests used the
crate's own encoder, whose page packing hid this.

**Changed** (`src-tauri/src/decode.rs`). A chained Ogg is split into its
sections by reading page headers only (`ogg_sections`; a section starts at the
first of a run of beginning-of-stream pages), and each section is decoded from
its own byte range as a standalone Ogg (`FileRange`), so every section takes
the ordinary single-stream path. Every section must match the first's format
(S8's clear message otherwise) and must decode to its declared length,
allowing 4,096 frames of codec padding; less fails with "Part of this file's
audio could not be read…". The waveform of a chained file is drawn from the
same section-by-section decode. Ordinary files never enter this path
(`ogg_sections` returns nothing for non-Ogg and single-section Ogg), and a
reset that still reaches the ordinary loop now fails clearly instead of
continuing. As a side effect, the waveform of an ordinary Ogg no longer reads
the file a second time to count frames (the header gives the same number).

**Tests (ran):** `tests/chained_ogg_external.rs` on the committed fixture,
running everywhere (no encoder): all three sections decoded, each section's
own tone dominant in its own place and not quiet; the waveform covers all
frames with signal in every third; the import duration equals the audio
delivered. Before 0 of 3, after 3 of 3. S8's encoder-based chained tests (3),
decode unit tests (23), contracts (54), hostile (8) and surface (2) pass. The
audit's files after the fix: every one decodes whole and matches its import
duration; the different-format chains still fail with S8's message.
**Export baseline (D4) after R1: 987 fields, 0 differences, exit 0**
(`export-r1.json`).

**Hand test:** join two short `.ogg` files made by another tool (for example
`copy /b first.ogg + second.ogg chained.ogg` in a Command Prompt, using two
short clips exported from a DAW or converted with ffmpeg). Import it. **Expect:**
the duration is both clips together, and playing to the end plays the first
clip and then the second.

### R4: one export at a time, owned from the click until it settles

**Owner decision:** one active export job across Track and Album; an album
export is one job; switching views mid-export still shows that job's progress
and its Cancel.

**Reproduced** (`repairs/R4-before.txt`): 5 of 6 new tests failed on the old
code. Two quick Create Master clicks opened two save dialogs, and the second
call's dismissed dialog cleared the busy state of the first export while it
was still rendering (the `finally` of a call that never began). With a Track
export running, switching to Album hid its progress and Cancel and enabled
Export Album, which started a second native render (also true in released
0.9.2: `App.tsx` chose the busy flag by the mode on screen). After the file was
written, Cancel was still offered during the report checks, where it could
only produce "Cancelling…" followed by a success report. The sixth test (an
Album export still reads "Rendering Album...") is a control and passed
throughout.

**Changed.**
- `useTrackMaster.ts`: an export owner (`claimExport`/`releaseExport`), taken
  synchronously at the click by the Track and the Album export and released
  only when that call ends. Any second export (a double click included)
  returns before opening a dialog, so only the owning call ever clears the
  busy state. Once the Track render command returns with the file written,
  the progress is marked `finishing`: it reads "Master render · Finishing…"
  and `cancelActiveRender` does nothing.
- `App.tsx`: the rail is busy whenever either export runs, and is told which
  one (`runningExport`) so only that button reads "Exporting..." or
  "Rendering Album..."; the other mode's button is disabled with the existing
  "An export is already running" reason, and the running job's progress and
  Cancel show in both modes.
- `RightRail.tsx`, `StandardView.tsx`: no Cancel while `finishing`; Standard's
  Create Master also counts a running Album export.
- No new wording: existing strings only.

**Tests (ran):** hook: a double click opens one dialog and the busy state lasts
until the owning render settles; Album cannot start during a Track export
(no folder dialog, no plan, no render) and Track cannot start during an Album
export; once the file is written Cancel sends nothing and the bar clears when
the call ends. Rendered (App with a mocked hook): in Album mode during a Track
export, "Master render" progress and an enabled Cancel show, Export Album is
disabled with the "already running" reason, and Cancel reaches the hook. Before
1 of 6, after 6 of 6. S7's Cancel tests and the Checkpoint 1 point D test stay
green; full frontend suite 1,037 passed. Landing captures re-taken
(pixel-identical).

**Hand test:** export a long track (Create Master or Export Master). While the
bar is moving, switch to **Album Master**. **Expect:** the bar ("Master
render") and **Cancel** are still there, and **Export Album** is greyed with
"An export is already running". Switch back and let it finish. **Expect:** at
the very end the bar reads "Finishing…" with no Cancel, then the report opens.

### Round 3 (R8 to R11)

After an independent review of `c24746c` reproduced five remaining cases (the
planning session re-ran its patch on a clean copy), the owner approved four
more slices. The review's five tests are in place exactly as written: each was
checked to be present verbatim. (This round's own tests sit between them in
the same file, so the review's patch no longer reverses as one block.)

### R11: the comparator compares whether a field is present

**Reproduced** (`repairs/R11-before.txt`): with `report_lufs` (null) removed
from one album output in a copy of `export-s9.json`, the comparator printed
"0 differences" and exited 0: `.get()` returned None for the absent field and
for the present null alike. The review's fourth control failed; the three
existing controls passed.

**Changed** (`compare_baseline.py`). A field present in one run and absent in
the other is a difference ("missing in one run"), whatever the present value.
The evidence README says so.

**Test (ran):** `check_comparator.py`, four controls: before 3 of 4, after 4 of
4. All five recorded runs (`0829c4c`, S7, S8, S9, R1) still compare clean
(987 fields, 0 differences).

### R10: "Finishing" is final for that export

**Reproduced** (`repairs/R10-before.txt`). The review's test: progress at 80%,
the render command returns (file written, "Finishing…", no Cancel), then the
100% message arrives. In real use the last progress message and the command's
reply are not ordered. That late message replaced the progress state, dropped
`finishing`, brought Cancel back, and `cancelActiveRender` called the native
cancel for a written file. A second case failed the same way: when the reply
arrives before any progress message, a late message created a fresh bar with
Cancel. Two of three tests failed; the third (a new export afterwards shows
progress and Cancel normally) is a control and passed throughout.

**Changed** (`useTrackMaster.ts`). Each render job whose command has returned
(track export, album export, offline preview) is recorded by its job id. A
progress event for such a job is ignored, and `cancelActiveRender` refuses
it. Job ids are unique per render, so a later export shows its own progress
and Cancel.

**Tests (ran):** the review's test (kept as written), the late-first-event
case, and the new-export control. Before 1 of 3, after 3 of 3. Full frontend
suite 1,040 passed.

**Hand test:** not practical by hand (it needs the last progress message to
lose a race with the command's reply). The tests are the evidence.

### R8: a failed Open leaves everything as if it had never been requested

**Reproduced** (`repairs/R8-before.txt`). R3 made an Open take a request
number when the file was chosen and compared every finished read against the
newest request MADE. A request that then failed still counted. Restore
loading, Open B fails: the restored session was dropped as superseded and the
empty project was autosaved over the healthy session 1.5 s later (the review's
test). Open A loading, Open B fails: A was dropped, tracks `[]`. The same with
an unsupported schema. Five of six tests failed. The sixth (A loads while B is
pending, then B succeeds: B is final) already passed and is kept as a control.

**Changed** (`useTrackMaster.ts`). A finished read (Open or startup restore)
is compared with the request last ADOPTED (`adoptedRequest`, set when a
request's adoption begins), not the last made. A read is dropped only if a
newer request has actually replaced the project, so a request that never
adopts (a rejected read, an unsupported schema, anything that stops before
adoption) supersedes nothing. Its error is still shown unless a newer project
was adopted meanwhile.

Required end states, each covered: (1) restore pending and an Open fails,
before or after the restore resolves: the restored session is shown and no
empty session is autosaved; (2) Open A pending, Open B fails: A loads; (3)
the owner's case: B stays; (4) restore pending, Open B succeeds, restore
last: B stays; (5) A loads while B is pending, then B succeeds: B is final,
and A shows briefly in between (a logged choice: A was the user's own
request and had finished); (6) as 5 but B fails: A stays, nothing empty is
autosaved.

**Tests (ran):** the review's test (kept as written), the other ordering of
(1), (2), (5), (6), and an unsupported-schema variant of (2). Before 1 of 6,
after 6 of 6. The eight repair-R3 tests (the owner's A/B case included) stay
green; full frontend suite 1,046 passed.

**Hand test:** open a large project, and while it loads, open a project file
that no longer exists (or a file that isn't a project). **Expect:** an error
for the second file, then the large project finishes loading and stays open.

### R9: every wait is followed by a guarded write

**Cases (commit `d05db60`; `repairs/R9-before.txt`, `R9-after.txt`).** The
import picker captured the project only after the picker closed, so files
picked while A was open were added to B if B opened meanwhile (the review's
test). A play request from A that FAILED late set its error in B (R3 covered
only the late success). `openImportDialog` now captures at the click; a drop
says "Import canceled: a different project was opened." (owner-wording list).
`togglePlay` captures at the start; a late failure or resume from a replaced
project sets no error and changes no transport state. Before 0 of 3 (the
review's two plus the info-line test), after 3 of 3.

**The sweep (the sweep commit; `repairs/R9-sweep-before.txt`, `R9-sweep-after.txt`,
`R9-sweep-app-before.txt`, `R9-sweep-pin-before.txt`).** Every `await` in
`useTrackMaster.ts` (55) and `App.tsx` (12), plus the promise callbacks
(`.then`) that write state, with what each action writes after the wait and
its guard. Guards: **C** `captureProject()` taken at the start of the action;
**R** open-request order against the last adopted request (R3, R8); **A**
`adoptProject`'s own generation check; **T** per-track guard (the track is
still in the project and its analysis batch is still the latest; adoption
resets the batch map); **K** the action's own request counter, advanced by
adoption; **E** an effect's request id or `cancelled` flag, reset when the
selected track, its settings or the track list change (all change on
adoption). Line numbers are at the sweep commit.

| # | Line | Action | Wait | Written after the wait | Guard |
| --- | --- | --- | --- | --- | --- |
| 1 | 213 | chooseAlbumExportFolder | folder dialog | remembered export folder (app-wide) | none needed; the caller checks C right after |
| 2 | 843 | analysis-ready listener | waveform decode | that track's waveform | T |
| 3 | 1154 | adoptProject | evict old profiles | the new project's state | A |
| 4 | 1193 | adoptProject | analysis subscription | (next step) | A |
| 5 | 1197 | adoptProject | analysis | analysis map, gap notes | A + T |
| 6 | 1219 | adoptProject | waveform queue | (next step) | A |
| 7 | 1224 | adoptProject | waveform decode | waveforms, failure count | A |
| 8 | 1263 | startup restore effect | adoption | session-loaded flag (app-wide) | R + E (`cancelled`) |
| 9 | 1749 | analyzeKnownTracks | analysis subscription | (dispatch) | C (caller's) |
| 10 | 1753 | analyzeKnownTracks | analysis | analysis map | C (caller's) + T |
| 11 | 1783 | rebuildWaveforms | waveform queue | (next step) | C |
| 12 | 1788 | rebuildWaveforms | waveform decode | waveforms | C |
| 13 | 1812 | reanalyzeTracks | analysis | gap error | C |
| 14 | 1815 | reanalyzeTracks | waveforms | gap error | C |
| 15 | 1830 | reanalyzeTrack | reanalyzeTracks | nothing | none needed (delegates) |
| 16 | 1836 | reanalyzeAll | reanalyzeTracks | nothing | none needed (delegates) |
| 17 | 1846 | importDemoTrack | demo synthesis | import into the project, error | **fixed: C** |
| 18 | 1854 | importDemoTrack | import | error | **fixed: C** |
| 19 | 1868 | importFiles | import | tracks, settings, selection, transport | C |
| 20 | 1923 | importFiles | analysis | recommended settings | C |
| 21 | 1937 | importFiles | waveforms | gap error | C |
| 22 | 2007 | openImportDialog | file picker | import into the project, feedback, error | **fixed: C (R9 case)** |
| 23 | 2020 | openImportDialog | import | error | **fixed: C (R9 case)** |
| 24 | 2374 | exportAlbumPlan | folder dialog | plan dispatch | C (R3) + export owner (R4) |
| 25 | 2384 | exportAlbumPlan | album plan | render dispatch | C (R3) |
| 26 | 2414 | exportAlbumPlan | album render | album report, feedback, error | C (R3) |
| 27 | 2531 | updatePreview | preview render | fresh mark, feedback, **error** | C; **error fixed** |
| 28 | 2590 | runExport | free-name lookup | (dialog) | C (R3) + export owner (R4) |
| 29 | 2596 | runExport | save dialog | render dispatch | C (R3) |
| 30 | 2612 | runExport | track render | finishing state, feedback, receipt | C (R3), returned-job record (R10) |
| 31 | 2651 | runExport | report checks | receipt | C (R3) |
| 32 | 2705 | cancelActiveRender | native cancel | cancel state, error | **fixed: C** |
| 33 | 2717 | playWithKind | play original | loaded kind, device flags | C (R3) |
| 34 | 2730 | playWithKind | play mastered | loaded kind, device flags | C (R3) |
| 35 | 2793 | togglePlay | playWithKind | error | **fixed: C (R9 case)** |
| 36 | 2795 | togglePlay | pause | error | **fixed: C (R9 case)** |
| 37 | 2797 | togglePlay | resume | device flags, error | **fixed: C (R9 case)** |
| 38 | 2899 | setPlaybackKind | playWithKind | error | K (`playbackKindRequestRef`) |
| 39 | 2944 | seek | re-prepare play | error | **fixed: C** |
| 40 | 2946 | seek | native seek | error | **fixed: C** |
| 41 | 2966 | returnToStart | disarm loop | loaded track, transport, error | **fixed: C** (the track-id check alone passed for a reused id) |
| 42 | 2970 | returnToStart | stop | loaded track, transport | **fixed: C** |
| 43 | 2974 | returnToStart | native seek | transport, error | **fixed: C** |
| 44 | 2995 | toggleLoop | arm loop | loop rollback, error | **fixed: C** (the rollback could flip B's Loop) |
| 45 | 2997 | toggleLoop | disarm loop | loop rollback, error | **fixed: C** |
| 46 | 3073 | disarmLoop | disarm loop | error | **fixed: C** |
| 47 | 3086 | setRegion | move loop region | error | **fixed: C** |
| 48 | 3105 | clearRegion | clear loop region | error | **fixed: C** |
| 49 | 3290 | saveUserPreset | preset save | preset list (app-wide) | none needed |
| 50 | 3305 | deleteUserPreset | preset delete | preset list (app-wide) | none needed |
| 51 | 3376 | saveProjectAs (now `writeProject`, Ctrl+S addendum) | save dialog | "Save project canceled." | was none needed; **now C** (a save now sets the project's file) |
| 52 | 3403 | saveProjectAs (now `writeProject`, Ctrl+S addendum) | project write | **current project file**, feedback naming the file, error | was none needed; **now C** |
| 53 | 3431 | openProjectFromDisk | open dialog | "Open project canceled." | none needed (claims no request; the note is the user's answer) |
| 54 | 3455 | openProjectFromDisk | project read | adoption or error | R (R3, R8) |
| 55 | 3471 | openProjectFromDisk | adoption | feedback | A (`recovery.superseded`) |
| 56 | (merge) | chooseSmartMatchReference | reference file dialog | the measurement dispatch, "measuring" mark, error | **fixed at the merge: C** |
| 57 | (merge) | chooseSmartMatchReference | reference measurement | the song's Smart Match reference (a settings edit), refusal line | **fixed at the merge: C** (the per-song request number and "the song id exists" passed for a reused id) |
| 58 | (re-bounce) | refreshChangedSources | the engine's "which files changed" answer | (the re-analysis dispatch), stale marks | **C** (taken when the check is asked, before it queues) |
| 59 | (re-bounce) | refreshChangedSources | re-analysis of the changed songs | analysis map (inside analyzeKnownTracks: C + T), gap or error note, the songs' loaded kind, the reload request, waveforms | **C** |
| 60 | (re-bounce) | exportAlbumPlan | refreshChangedSources | the album plan's analyses (local), then the render | C (the action's own) |
| 61 | (re-bounce) | updatePreview | refreshChangedSources | the rendering flag, then the render | C (the action's own) |
| 62 | (re-bounce) | runExport | refreshChangedSources | the exporting flag, the receipt's source analysis (local), then the render | C (the action's own) |
| 63 | (re-bounce) | playWithKind | refreshChangedSources | (the play dispatch) | C (the action's own) |
| 64 | (re-bounce) | togglePlay | refreshChangedSources | (the resume or the load) | C (the action's own) |
| 65 | (re-bounce) | togglePlay | playWithKind (load the new file) | nothing after it | C (playWithKind's own) |
| 66 | (Codex review) | refreshChangedSources | the engine's probe of the changed files (length, rate, channels) | the songs' length and format, a loop region past the new end, the loop flag | **C** (the check's own: taken when it is asked) |
| App 1 | 126 | audio outputs: refresh | device list | device list (app-wide) | none needed |
| App 2 to 7 | 142 to 198 | audio outputs: apply, choose | device set and list | device list, messages (app-wide) | none needed |
| App 8 | 771 | Back to Standard: Save as preset | preset save | **resets the selected track's settings, switches view** | **fixed: C** (via the hook's exposed `captureProject`) |
| App 9, 10 | 1079, 1084 | Help: save diagnostics | dialog, write | Help dialog note | none needed |
| App 11 | 1192 | confirm dialog: Save | parent's save | the dialog's busy flag | none needed (local) |
| App 12 | 2028 | presets form: Save | preset save | the form's name field | none needed (local) |

Promise callbacks that write state: the live-chain update's failure
(**fixed: C**, captured when each update is sent); the readout and
compression-plan fetches and the album plan preview (E); the startup restore
(row 8); the free-name lookup (row 28); the user preset list, the adaptive
gate, the updater and build-info reads (app-wide, none needed); the listener
registrations (no state).

**Ctrl+S update.** Save and Save As now share `writeProject`, which takes
`captureProject()`: a save that finishes after another project was opened
sets neither the current file nor any message there (rows 51 and 52 moved
from "none needed" to C). The waits moved into the shared writer, so the
counts are unchanged: 55 in the hook, 12 in App; the key handler waits on
nothing itself.

**Project basics update (row App 13).** The unsaved-changes prompt's Save
waits on `tm.saveProject()` and then replaces the project. Guard **C**: it
takes `captureProject()` at the click and goes ahead only if the save
succeeded and that project is still the one open. Counts now: 55 in the
hook, 13 in App (the pin is updated). `newProject` waits on nothing.

**Feature stack merge update (2026-12-08, rows 56 and 57).** Merging Smart
Match, auto gain staging and the Advanced layout brought one new async
action into the hook, `chooseSmartMatchReference`, with two waits. It
checked only a per-song request number and that the song id still existed,
so a pick started in one project could land in another project sharing the
id (two saved copies of one project). It now takes `captureProject()` when
the pick starts and checks it after each wait: a pick whose project was
replaced measures nothing and writes nothing. Adoption also drops the old
project's Smart Match marks and readouts (the "measuring" mark, a refusal
line, the last Smart Match and auto gain staging readouts), which are kept
by song id. Tests: four in `useTrackMaster.integration.test.tsx` ("a pick
stays in the project it started in"), three of them failing before the
guard. Counts now: 57 in the hook, 13 in App (the pin is updated). The
auto gain staging and Smart Match readouts are promise callbacks under an
effect's `active` flag (E), like the existing readout fetches.

**Re-bounce fix update (2026-12-08, rows 58 to 65).** The fix for a mix
bounced over the same file (`docs/reviews/2026-12-08-rebounce-fix.md`) adds
one helper to the hook, `refreshChangedSources`, with two waits, and one
wait on it in each of `exportAlbumPlan`, `updatePreview`, `runExport`,
`playWithKind` and `togglePlay` (which also waits on the load of the new
file). The helper is not an `async` action in the pin's sense (it returns
the queued promise), but it takes `captureProject()` when it is asked,
before it queues behind an earlier check, and checks it after each wait: a
check answered after a project replacement analyses nothing and writes
nothing. The five callers already held their own capture and check it right
after the wait. The window-focus listener and the reload effect wait on
nothing themselves. Test: "a check answered after another project was
opened changes nothing there". Counts now: 65 in the hook, 13 in App (the
pin is updated).

**Codex review update (2026-12-11, row 66).** The re-bounce check now also
asks the engine for a changed file's length, rate and channel count (the
same probe an import uses), because a bounce can be shorter, longer or at
another rate. That is one more wait inside `refreshChangedSources`, under the
capture the check already takes when it is asked, and checked right after
the wait: a probe answered after a project replacement writes nothing. Its
writes are the songs' length and format, a loop region that ends past the
new end, and the loop flag. Counts now: 66 in the hook, 13 in App.

**Totals.** Waits listed: 67 (`await`: 55 in the hook, 12 in App) plus the
promise callbacks above (at the sweep commit; 70 after the two updates
above and the merge; 78 after the re-bounce fix). Already guarded: 28 in the hook. Fixed: 19 in the
hook (5 in the case commit, 14 in the sweep), 1 in App, and 1 promise
callback (the live chain). Needing none: 8 in the hook, 11 in App.

**Tests (ran).** One per fixed wait group, each failing before and passing
after: the demo import, preview, Cancel, seek, Return to start, Loop toggle,
disarm, move region, clear region and live-chain failures (10 hook tests,
before 0 of 10, after 10 of 10); the App flow (an Open lands while a preset
saves from the Back to Standard dialog: before, the new project's view was
switched to Standard; after, the dialog closes and Advanced stays; before 0
of 1, after 1 of 1).

**Structural pin** (`src/hooks/useTrackMaster.wait-guards.test.ts`). Every
async action in the hook must take `captureProject()` or be on a named
exemption list with its reason; every exemption must still exist; the number
of waits is pinned (55 in the hook, 12 in App), so a new wait fails the test
until it is added to this table. On the pre-sweep source the pin named exactly
the nine hook actions the sweep fixed (`R9-sweep-pin-before.txt`). Limit: it
reads `useCallback(async …)` actions only, so a wait inside a non-async
callback (the live-chain update) is pinned by its test, not by this check.

**Hand test** (the case most likely by hand): click **Import**, and before
choosing files, open another project (for example with a keyboard shortcut,
or let a slow Open finish). Choose files. **Expect:** they are not added, and
the message "Import canceled: a different project was opened." appears.

## Ctrl+S: save over the current project file (owner request, after the merge)

**The request.** After the merge the owner asked: "ctrl s should definitely
save and i dont think it does". The behaviour below is the planning
session's recommendation, shown to him before he said to go ahead: an
owner-delegated decision.

**Root cause.** There was no save key at all: the hook's key handlers knew
Space, the arrows, Home, A, L, Undo and Redo. The floppy button is Save As
(it always asks for a file), and nothing remembered which project file was
open, so there was nothing for a plain "Save" to write over.

**What it does now (commits `2270786`, `cda6ed0`, `2052309`).**

- The app remembers the current project file for this run: Open Project sets
  it to the file read (when the project is adopted), a successful save sets
  it to the file written, and the startup restore sets none. It is not
  persisted, so the project file and session format are unchanged.
- Ctrl+S (Cmd+S on a Mac): with a current file, writes over it with no
  dialog and shows "Project saved to <file>." every time; with none, behaves
  exactly like the floppy button, and the chosen file becomes the current
  one.
- Ctrl+Shift+S (Cmd+Shift+S): always asks; the chosen file becomes the
  current one. The floppy button stays Save As.
- Works while a text or number box has focus (a number still being typed is
  committed first, so the value on screen is the value saved); ignored while
  a modal dialog is open (as Undo/Redo are); the webview's own Ctrl+S is
  always prevented; a held key's repeats save nothing more.
- One save at a time: a second press during a save's dialog or write does
  nothing, so two writes never overlap on one file.
- A save belongs to the project open at the key press: if another project is
  opened meanwhile, the save does not become that project's file and nothing
  from it (success, cancel or error) shows there. A failed save reports
  through the error line and keeps the current file.
- The `?` list shows both keys.

**Tests (ran; `repairs/CtrlS-before.txt`, `CtrlS-after.txt`,
`CtrlS-draft-before.txt`, `CtrlS-draft-after.txt`).** Ten tests, 0 of 10
before (on `main` with only the tests added), 10 of 10 after (`cda6ed0`):
first Ctrl+S asks once and the second saves to the same file with no dialog,
naming it each time; after Open Project, Ctrl+S (and Cmd+S) saves to the
opened file; a restored session asks; Ctrl+Shift+S always asks and changes
the current file, and the floppy button stays Save As; a number box and a
text box with focus still save, and a modal dialog stops both keys (the
keys are still prevented); opening B while A's save is in flight leaves B's
file and B's message (and A's late failure sets no error in B); two quick
presses make one write and open one dialog; a failed save shows the error
and keeps the file; the `?` list shows both rows and the new note. Then the
typed-number case: 0 of 1 before (`cda6ed0`: the file had 0 while the box
showed -3.5), 1 of 1 after (`2052309`). The R9 pin passes with `saveProjectAs`
off its exemption list.

**Hand test** (any build or `npm run tauri dev` from `2052309` or later):

1. Open a project with the folder button. Change something (Intensity, for
   example). Press **Ctrl+S**. Expect: no dialog, and the message "Project
   saved to <its name>.ams.json." Press Ctrl+S again: the same message, no
   dialog.
2. Press **Ctrl+Shift+S**. Expect the save dialog; choose a new name. Then
   press Ctrl+S: no dialog, and the message names the new file.
3. In Advanced, click into a number box (a loudness or gain value), type a
   new number **without pressing Enter**, and press Ctrl+S. Expect the
   saved message. Open that file again with the folder button: the number
   you typed is there.
4. Restart the app (the last session comes back). Press Ctrl+S. Expect the
   save dialog, since this run has not opened or saved a file yet.
5. Press **?**. Expect the rows "Ctrl S, Save project" and "Ctrl Shift S,
   Save project as". With that list open, Ctrl+S does nothing.

## Project basics and version 0.9.3 (owner-authorized 2026-12-01; finished 2026-12-02)

**Authority.** The owner said to ship these without holding them for his
look ("just be confident af and make sure they're in a release"). The spec is
in `docs/plans/2026-12-01-release-0.9.3-handoff.md`. Not graded by the
planning session; the choices below are the conventional ones, logged here.

**What it does now (commits `8330348`, `4b99637`, `7db6a63`, `0a1b41d`).**

- **Unsaved state (B1).** The project is unsaved when what a save would write
  differs from what was last saved or opened. Undo back to the saved state
  reads as saved. Selecting a track or changing a per-track view is not a
  change. A project with tracks and no file is unsaved; the empty app never
  is. A successful Ctrl+S, Save As or Open makes it saved.
- **Prompt (B2).** Open project or New project on an unsaved project asks
  first, before any file picker: Cancel, Don't Save, Save. Save runs the
  Ctrl+S save and goes ahead only if it succeeds and the same project is
  still open; a failed or dismissed save closes the prompt and changes
  nothing. Escape and the backdrop are Cancel. Focus goes in, stays in, and
  returns to the opener. No prompt on quit and none for importing audio.
- **Window title (B3).** "<project> — YES Master", "Untitled" with no file,
  "• " in front when unsaved, "YES Master" when empty. The native title
  needed one Tauri permission, `core:window:allow-set-title`, added to
  `src-tauri/capabilities/default.json`; nothing else was granted.
- **Ctrl+O and New project (B4).** Ctrl+O is the folder button. New project
  is Ctrl+N and a button before Open: the same clean replacement Open uses,
  with an empty project and no current file. Both go through the prompt,
  work from a text or number box, are ignored behind a modal dialog, and
  prevent the webview's own handling. Shift+Ctrl+O/N are ignored.
- **Ctrl+S follow-ups.** After Ctrl+S from a number or text box, focus goes
  back to that box (before, typing on hit the transport keys A, L and Space).
  The save snapshot is built inside `writeProject`'s `try`, so a throw cannot
  leave a save permanently "in flight".
- **Version.** 0.9.3 everywhere the build reads it (`74493e6`):
  `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`,
  `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, both mobile
  `Cargo.lock` files, the preview mock string and the bug-report placeholder.
  `src/landing/release-config.ts` and the README's "current candidate" line
  still say 0.9.2 on purpose: they describe the published release.

**Tests.** Before-run: `repairs/Basics-before.txt` (22 failing, plus
`project-title` failing at import). On the WIP the previous session reported
31 UI tests and 198 hook tests passing. This session: the Ctrl+S draft test
now also asserts focus is back in the box; the R9 transitions test `7e` goes
through "Don't Save" (it failed on the WIP because Open now asks first); a
new headless scenario `unsaved-changes-dialog` at 1360x740 and 1440x900
checks the three buttons, focus containment, the "• Untitled" title, Escape
and focus restore. No test was added for the snapshot-in-`try` change (no way
to make the snapshot throw without mocking the builder).

**Final verification (on `e7fce68`, cloud container, Linux).**

- `npm test`: 98 files passed, 1 skipped; 1,097 tests passed, 3 skipped.
- `npm run build`: passed (inside `verify:headless`).
- `npm run verify:headless`: passed, run once (landing suite, then the app
  suite's 46 scenario/viewport checks). Run with Chromium 158 from the
  container, not the pinned build: the pinned browser could not be installed
  there. CI runs the pinned one.
- `npm run verify:landing-assets`: passed; captures re-taken twice (the New
  project button, then the 0.9.3 preview string).
- `cargo check` in `src-tauri` on Linux: passed with the new capability line
  and again with `--locked` after the version bump.
- Not run: the Rust test suite, the private-song lane, clippy and fmt, any
  Windows or macOS build, the Tauri app itself. No engine source changed
  (`git diff 03d07a1 e7fce68 -- src-tauri` is the capability line and the
  version entries only). Nobody had pressed these keys in the real app at
  that point; they were pressed on 2026-12-03 (see the run below).

**Hand test** (a 0.9.3 build or `npm run tauri dev`):

1. Start with the last session restored. The window title reads
   "• Untitled — YES Master". Press **Ctrl+S**, choose a name: the title
   becomes "<name> — YES Master" with no dot.
2. Change Intensity: the dot appears. Press **Ctrl+Z**: the dot goes.
3. Change something, then press **Ctrl+O**. Expect the "Unsaved changes"
   prompt before any file picker. **Cancel**: nothing changes. Ctrl+O again,
   **Save**: the project is saved, then the file picker opens.
4. Change something, press **Ctrl+N**, choose **Don't Save**: the app is
   empty and the title is "YES Master".
5. In Advanced, type a number in a box without Enter, press **Ctrl+S**, then
   keep typing: the typing goes into the box and playback does not start.

**Hand test run on the installed 0.9.3 (2026-12-03, office PC, Windows 11).**
The app was the published `YES.Master_0.9.3_x64-setup.exe` (SHA-256
`02bb4118…e3b6`, matched to `SHA256SUMS.txt`), installed silently over the
local 0.9.2; the installed `yes-master.exe` reports 0.9.3. The run was driven
through the screen by the agent, not by the owner. The autosaved session that
was on the PC was copied aside first and put back afterwards.

1. Passed. The restored session opened as "• Untitled — YES Master". Ctrl+S
   asked for a name; after saving `handcheck-093.ams.json` the title read
   "handcheck-093 — YES Master" with no dot.
2. Passed. Intensity dragged from 50% to 73%: the dot appeared. Ctrl+Z: 50%
   again and the dot went.
3. Passed. With a change pending, Ctrl+O showed "Unsaved changes" before any
   file picker. Cancel changed nothing (title still dotted). Ctrl+O again,
   Save: the title lost its dot, then the Open picker appeared.
4. Passed. With a change pending, Ctrl+N then Don't Save: the app was empty
   and the title read "YES Master".
5. Passed. In Advanced, `0.5` typed into Adapt Strength without Enter,
   Ctrl+S (the project saved, the value committed), then `5` typed: the box
   read `0.55` and playback did not start.

Also run: Import audio with `No Ceiling.wav` (analyzed, 2:34), then Create
Master. The app reported "Master created · -14.0 LUFS"; `ffprobe` reads the
file as 24-bit 44.1 kHz stereo, 154.92 s. The source file's size and date are
unchanged. The app log has no error or warning lines from the run.

Two things seen, listed and not blocking:

- **Space plays from a number box.** On a first pass of step 5 the agent
  pressed Space after Ctrl+S and playback started. That is the documented
  rule, not a focus loss: Space is transport everywhere except real text
  boxes, checkboxes, radios and open dialogs (the Space handler in
  `useTrackMaster.ts`), while A and L stay out of a number box. Step 5 holds
  for typed characters. The step's wording could say so.
- **A second launch starts a second copy.** The app has no single-instance
  guard, so opening it while it is running gives two windows that both write
  the one autosaved session. Seen when the automation launched it twice; not
  new in 0.9.3.

Not covered by this run: the installer's own screens, Windows'
unknown-publisher warning, the in-app update from 0.9.2, anything by ear,
and the Mac build. The in-app update was run separately later the same day
and passed on Windows; see the go/no-go ledger row "Updater proof (Windows)".

## Final verification after Ctrl+S (on `2052309`)

All on `2052309` (the only untracked file was this round's last evidence
file); the later commit changes only this note, the plan and evidence.

- `npm test`: 97 files, 1,074 tests passed (1,063 before plus the 11 new ones).
- `npm run build`: passed.
- `npm run verify:landing-assets`: passed (captures bound to `2270786`'s
  inputs; the later commits change no capture input).
- `npm run verify:headless`: passed (landing suite, then the app suite's 44 scenario/viewport checks), run once.
- Rust: not run; no Rust or web-engine file changed since `c24746c`
  (`git diff c24746c 2052309 -- src-tauri apps web` is empty).

## Final verification after round 3 (on `8584f35`)

All on `8584f35` with a clean working tree; the later commit changes only
this note and the plan ledger.

- `npm test`: 97 files, 1,063 tests passed (landing capture gate included).
- `npm run build`: passed.
- `npm run verify:landing-assets`: passed.
- `npm run verify:headless`: PASSED (landing suite; app suite 44 scenario/viewport checks, 0 failures).
- `check_comparator.py`: 4 of 4 controls (known match exits 0; one changed
  checksum, one missing output and one missing null field exit 1).
- Rust: not re-run; round 3 changed no Rust or web-engine file
  (`git diff c24746c 8584f35 -- src-tauri apps web` is empty). The last Rust
  runs (`a7d00b4` and the planning session's on `c24746c`) stand.
- Per-repair before/after (`evidence/2026-12-01-beta-fixes/repairs/`): R8 1/6
  to 6/6; R9 cases 0/3 to 3/3; R9 sweep 0/10 hook tests and 0/1 App test to
  11/11, pin 2/3 on the pre-sweep source to 3/3; R10 1/3 to 3/3; R11 3/4 to
  4/4 controls. The eight repair-R3 tests (the owner's A/B case included)
  stayed green throughout.
- The independent review's five tests are present verbatim and pass.

## Final verification after the repair slices (on `a7d00b4`)

All suites below ran on `a7d00b4` with a clean working tree (the later
commits change only this note and the plan ledger).

- `npm test`: 96 files, 1,037 tests passed (landing capture
  gate, wire-shape drift, Try-it engine stamp included).
- `npm run build`: passed.
- `npm run verify:headless`: PASSED (landing suite; app suite 44 scenario/viewport checks, 0 failures, including the new export-review-dialog scenario at both supported sizes; random port, not 1420).
- Rust (`src-tauri`, Rust 1.100.0 via `stable`): fmt clean; strict clippy
  clean; full `cargo test --target-dir target\codex-rc` with the slow
  fixture lane: 48 binaries, 749 passed, 0 failed, 40 ignored; the four real-fixture tests ran.
- iPhone bridge: cargo check --all-targets passed, cargo test 46 passed (1 ignored). Android bridge: cargo test 26 passed, cargo ndk -t arm64-v8a --platform 29 check passed.
- Export baseline (D4): rerun after R1 (the only repair touching decode or
  render): 987 fields, 0 differences, exit 0 (`export-r1.json`). R2 to R7
  touch no render code.
- `check_comparator.py`: 3 of 3 controls (known match exits 0; one changed
  checksum and one missing output exit 1).
- Per-repair before/after runs: `evidence/2026-12-01-beta-fixes/repairs/`
  (R1 0/3 to 3/3; R2 15/17 to 17/17; R3 1/8 to 8/8; R4 1/6 to 6/6; R5 1/3
  to 3/3 controls; R6 8/10 to 10/10; R7 0/3 to 3/3).
- After the push: no workflow run, check run, commit status or deployment for the branch (head a7d00b4); the newest deployment anywhere is the 2026-11-24 production one.

**Local Windows installer (not built):** `npm run build:windows` builds an
unsigned MSI and NSIS installer from this branch on this PC without signing
keys or secrets. The local configuration does not create updater artifacts,
so the updater key the release workflow requires is not used, and no Windows
code-signing is configured. Its one prerequisite, the staged encoder, verifies
here (`node scripts/check-staged-encoder.mjs`: `9a473b40…`). The result is
unsigned (Windows may show a SmartScreen prompt) and is not an
updater-capable release artifact.

## Final verification (on `5ded177`, all sixteen slices)

**Ran (this PC, this worktree):**

- `npm test`: 96 files, 1,016 tests passed (includes the landing capture gate,
  the wire-shape drift check, the Try-it engine stamp and the S15/S16 tests on
  the compiled WASM).
- `npm run build` (both type checks and the production build): passed.
- `npm run verify:headless`: PASSED. Landing responsive suite passed; app suite
  42 scenario/viewport checks, 0 failures (covers S6's dialog scenario, S7's
  progress text, and the S10 to S12 waveform, scale and EQ drawing in the
  browser build). Its preview server used a random free port, not 1420.
  Evidence in the git-ignored `test-output/headless/2026-12-01T19-39-55-211Z/`.
- Rust (`src-tauri`, Rust 1.100.0 via `stable`, build `0ef1bc386`):
  `cargo fmt --check` passed; `cargo clippy --target-dir target\codex-rc
  --all-targets -- -D warnings` passed; full `cargo test --target-dir
  target\codex-rc` with the slow fixture lane (`AMS_RUN_REAL_FIXTURE=1`, both
  private fixtures read in place): 47 binaries, 744 passed, 0 failed,
  40 ignored. The four real-fixture tests ran and passed.
- iPhone bridge (`apps/iphone-native/rust`): `cargo check --all-targets`
  passed; `cargo test` 46 passed, 1 ignored.
- Android bridge (`apps/android-native/rust`): `cargo test` 26 passed;
  `cargo ndk -t arm64-v8a --platform 29 check` passed.
- Export baseline: last engine change was S9; its rerun matched the Slice 0
  baseline (0 differences of 987 fields). Tier 3 and the demo slices changed
  no desktop engine code (S15 changed only the website engine crate).
- After the last push: no workflow run, check run or commit status on the
  branch head, and no deployment for the branch; the newest deployment
  anywhere is the 2026-11-24 production one.

**Reasoned, not run:** that ordinary music in the demo keeps its old Volume
Match gains (proved for the rule in a unit test, not on real music); that the
S12 curve matches the engine at sample rates other than 44.1, 48 and 96 kHz
(same formulas).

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
- S10 to S12 in the native app (proved in component tests and the browser
  preview build; the screenshots are from the browser preview).
- The website demo (S13 to S16) in a real browser with real files: the
  compiled engine and the modal ran under Node and jsdom, not in Chrome or
  Safari, and no real M4A or music was used (no private audio). The audit's 12
  music clips were not re-run; the unit test proves ordinary cases keep their
  old gains.
- Whether any analytics dashboard reads the old `message` property of
  `load_error` (S13).
- R3 and R4 in the running app: proved by hook tests and a mocked-hook App
  render; the audit's held-bridge browser probe of the two-mode export was not
  re-run. R7 ran in real Chromium (headless scenario).
- R1 with real-world chained files beyond the synthetic fixture and the
  audit's ffmpeg-made files.
- R2 against a real clock change (unit tests use fixed dates).
- R8 to R10 in the running app: proved by hook tests (R9's App case by a
  real-hook App render). Nobody has run this branch as an app.
- Ctrl+S in the running app: nobody has pressed it in WebView2 or on a Mac.
  The tests prove the handler prevents the webview's own Ctrl+S and accepts
  Cmd+S; the native dialogs are mocked.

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

30. **S10: one envelope for both views.** The overview uses the same
    louder-channel envelope as the main view (the plan named both views).
31. **S11: labels dropped by the current height, not one fixed size.** The
    plan said to drop labels that collide "at the supported minimum window
    size". The waveform is actually shorter at 1440x900 (205 px) than at the
    1360x740 minimum (234 px), so a fixed choice would be wrong somewhere; the
    scale applies the collision rule at whatever height it has. My first test
    assumed all four labels fit at 205 px; that was wrong and was corrected.
32. **S11: "-24" is gone.** The plan's label list was 0, -6, -12, -18; the old
    "-24" sat on the centre line.
33. **S12: the parity file is generated by the engine.** A new Rust test writes
    `src/eq-response-parity.json` from `ChainCoeffs` with a neutral Custom
    preset, so the bands are exactly the user's; the TS test reads it (the same
    pattern as the wire samples). The preset's baseline EQ is not drawn, as
    before (known limits).
34. **S12: sample rate plumbing.** The selected track's rate reaches the panel
    through `Macros` in `App.tsx` (new optional prop); 48 kHz when unknown.
35. **S13: reasons by location.** The `load_error` reason is chosen by which
    step failed, not by parsing the message; the worker timeout is recognised
    by a new error name, `ProcessingTimeout`. The property is renamed from
    `message` to `reason`.
36. **S14: a synthetic test replaced.** The old decode test put `mp4a` at the
    top level of a file; no real file has that layout, and the new walker
    (correctly) does not find it there. It was replaced by real box layouts.
37. **S15: the plan's signal does not reproduce on this branch.** The stereo
    -60 / -74 dBFS tone lands at exactly -14.00 on this branch's engine, with
    or without the worker's analysis profile (the audit's -22.06 came from an
    older engine, `4fef970`). A sweep of first/second levels in mono and stereo
    found the reproducing case (mono -62 / -74 dBFS: -14.00 reported, -16.49
    measured); the plan's signal is kept as a second test case.
38. **S15: formatting and toolchain.** The website engine crate has never been
    rustfmt-formatted and CI does not check it, so the change follows the
    file's own style instead of reformatting unrelated code. Asking for
    `cargo +1.100.0 fmt` made rustup re-sync its existing 1.100.0 toolchain
    (it downloaded cargo, rustc and rust-std again; no new version, no project
    change). That toolchain has no rustfmt or clippy component here, so the
    Rust format and lint checks ran with `stable`, which on this PC is the
    identical 1.100.0 build (`0ef1bc386`).
39. **S16: the shared level can move.** Following the plan ("the side with
    less headroom sets the level"), the level follows the master when the
    master has less room, so the (i) text's "one fixed level" was no longer
    true and was reworded (owner wording). The gain math moved to its own
    module so it is testable without React; the modal's `level` export, used
    nowhere else, was removed; a non-finite measurement now plays both sides
    as they are.
40. **S16 test material is synthetic.** "Ordinary material" is a generated
    kick-chord-noise signal (no private audio). With Oomph at Medium it showed
    the old rule's gap too (0.39 LU), so the engine tests assert the match,
    not "the original keeps its full lift"; the unit test pins the unchanged
    ordinary case exactly.
41. **S15 feeds S16.** Volume Match uses the engine's reported output
    loudness, so S16's match on quiet material depends on S15's corrected
    number.

42. **Repair order.** Worked and committed R5, R6, R2, R7, R3, R1, R4: quick,
    isolated ones first; R1 was committed only after its export baseline run
    finished (R3 was committed while it ran).
43. **R1: split, not continue.** Instead of continuing past Symphonia's reset
    (the S8 approach that lost short sections), a chained Ogg is split by page
    headers and each section decoded as a standalone file. A reset reaching
    the ordinary loop now fails clearly. Each section must decode to its
    declared length within 4,096 frames (Symphonia without gapless trimming
    decoded exactly the declared length in every probe).
44. **R1 fixture.** Made here with the ffmpeg on this PC (a gyan.dev
    2023-04-10 build with libvorbis; a local tool, not a project dependency)
    rather than committing the audit's file; recipe in the fixtures README;
    added with `git add -f` like the existing synthetic fixtures.
45. **R1 side effect.** The waveform of an ordinary Ogg no longer reads the
    file a second time to count frames; the header gives the same count.
46. **R1 audit-file evidence** came from a temporary, uncommitted test that
    called the public decode and import functions.
47. **R2: three in all.** "The retention limit applies to the other copies"
    was implemented as: this call's copy always takes one of the three slots,
    and the newest two of the others are kept, so the existing "newest three"
    test is unchanged.
48. **R3: what claims a request.** Open claims one once a file is chosen; the
    startup restore when it starts. A newer request drops an older read that
    has not been adopted yet. An adoption already running is superseded only
    by a later adoption (so if the newer file then fails to load, the earlier
    project still finishes loading).
49. **R3 beyond the list.** Import also captures the project at its start for
    its waveform step (same pattern as re-analysis). Errors from a replaced
    project's export are not shown.
50. **R4: how long ownership lasts.** Held until the export call ends,
    including the report checks, a little longer than "until the render
    command settles"; the button stays disabled until the report.
51. **R4: when busy shows.** The owner is a ref taken at the click (it blocks
    a double click before React re-renders); the screen shows busy from the
    render start, as before.
52. **R4 in Standard.** Create Master also counts a running Album export.
53. **R5 extras.** "Nothing compared" fails too; wrong usage exits 2. The
    README now separates the 72 track exports from the 5 `source_analysis`
    entries and the 12 album outputs.
54. **R6 browser detail.** A number box holding only "-" reads as empty in
    browsers; committing it means Auto, as before.
55. **R7 evidence.** The jsdom test is the before/after regression; the new
    real-browser scenario ran after the fix only.
56. **Evidence file headers.** "Before" files name the commit they ran on plus
    the uncommitted test; "after" files name the commit plus the fix, which
    was then committed as that repair's commit (hashes in the commits table).

57. **Round-3 order.** Worked R11, R10, R8, then R9 (cases, then the sweep),
    smallest and most isolated first; R9 is two commits so the sweep is
    reviewable apart from the two named cases.
58. **Review tests placement.** The five tests are verbatim; each was added
    with its own slice's commit, and this round's other tests sit beside them,
    so the review's patch no longer applies in reverse as one block.
59. **R8 mechanism.** Followed the suggested hypothesis: compare a finished
    read with the last ADOPTED request (`adoptedRequest`, set when adoption
    begins). Case 5 (A finishes while B loads): A is shown until B lands.
60. **R8 error reporting.** A failed Open still shows its error unless a newer
    project was adopted meanwhile.
61. **R9 demo track.** Not named in the spec; same hole as the import picker,
    so it reuses the same info line.
62. **R9 Return to start.** Its guard was the selected track id, which a new
    project can reuse; it now also requires the same project.
63. **R9 Save As.** Left unguarded on purpose: it writes the project as it was
    at the click (the user's request) and reports the real file name.
64. **R9 App.** The hook now returns `captureProject`; App's Back to Standard
    save keeps the preset but closes the dialog without resetting when
    another project opened meanwhile.
65. **R9 code move.** `projectGeneration` and `captureProject` moved up the
    hook (no behaviour change) so the live-chain callback, declared earlier,
    can list it as a dependency.
66. **R9 pin limits.** The pin checks `useCallback(async …)` actions; the
    live-chain update (a non-async callback) is covered by its own test. The
    pinned wait counts deliberately fail on any new wait.
67. **R10 scope.** Every render command's reply is recorded (track, album,
    preview), not only the track export the review named; late progress for
    any of them is ignored and Cancel refuses them.
68. **R11.** Presence is compared before values; nothing else in the
    comparator changed.
69. **No Rust re-run.** Round 3 touched no Rust; the spec asks for Rust suites
    only when Rust changes.
70. **Installer.** Marked superseded in place; not rebuilt, per the planning
    session.
71. **Owner decisions after the work.** The owner's decisions (round 3 is the
    last round; the independent re-review no longer gates the build; the new
    blocking bar) arrived after R8 to R11 were done. They change only the
    finish: nothing found in round 3 was below the bar and also more than a
    small guard, so nothing was parked.
72. **Fast-forward first.** Before the work the branch was fast-forwarded
    to `main` at `ad76e46` (the merge `6b482fd` plus the planning session's
    docs) and pushed, as asked.
73. **Typed number committed first (beyond the written spec).** A number box
    holds a draft until Enter or blur, so Ctrl+S in a box would have saved
    the old value while the box showed the new one: a normal user hits that,
    and the file misses what is on screen, so it is at the blocking bar. Own
    commit and own failing-then-passing test. Ctrl+S leaves the box (its own
    commit path) and saves on the next tick; focus is not put back (the
    knob's typed-value box closes when it commits).
74. **Floppy tooltip unchanged.** The button is Save As, whose key is
    Ctrl+Shift+S; naming Ctrl+S on it would mislabel it. The `?` list
    carries both keys.
75. **"When the floppy button would be disabled."** It is never disabled
    (always shown and enabled), so there is no such case to follow.
76. **The `?` note.** Its old sentence said every shortcut yields to text
    fields, which Save does not; changed to "(except Save)" and put on the
    owner wording list.
77. **Save As joins the guards.** The R9 sweep exempted Save As ("saves the
    project as it was at the click"). Now that a save sets the project's
    file, Save As shares Ctrl+S's writer: one save at a time, and a save
    that finishes after another project opened sets no file and no message
    there. The snapshot is still the project at the click, and the chosen
    file is still written.
78. **Snapshot timing.** The project state is now built before the dialog
    instead of after it. Same values (the callback already held the click's
    state); no behaviour change.
79. **Key details.** Matched by the character typed (`e.key`), as Undo/Redo
    are; Ctrl+Alt+S is ignored (AltGr layouts type characters with
    Ctrl+Alt); a held key's repeats are prevented and ignored.
80. **When the opened file becomes current.** When Open's adoption begins,
    not after re-analysis finishes, so a Ctrl+S during a slow re-analysis
    already saves to the opened file.
81. **No current-file indicator.** Not asked for; the success message names
    the file every time (listed under Known limits).
82. **Evidence runs.** `CtrlS-before` ran on `ad76e46` with only the new tests
    added; `CtrlS-after` on `cda6ed0`; `CtrlS-draft-before` on `cda6ed0`;
    `CtrlS-draft-after` on `2052309`.
83. **No Rust re-run.** No Rust touched.
84. **"A fresh import has none."** Read as: tracks imported into a project
    that has no file (a fresh start) give it none. Importing into a project
    that was opened from a file keeps that file, since it is still that
    project (listed under Known limits).
85. **Project basics, conventional choices (owner-delegated).** Button order
    Cancel, Don't Save, Save (Save is the primary); Escape and the backdrop
    are Cancel; a failed or dismissed Save from the prompt closes it and
    replaces nothing; selection and per-track view are not "changes"; the
    title uses a leading "• " for unsaved.
86. **Finished off the office PC.** The last commits were made in a cloud
    container: Linux, Chromium 158 standing in for the pinned 149 build (via
    a local link, no repo change), no private audio, no Tauri run.
87. **Ctrl+S focus return.** Focus is put back only if the box is still on
    the page and nothing else took focus meanwhile. Ctrl+O and Ctrl+N do not
    put focus back: a prompt or a replaced project follows them.
88. **Test `7e` changed, not weakened.** It clicked Open on an unsaved
    restored session, which now asks first; it now chooses "Don't Save" and
    asserts the read started, then checks the same R9 outcome as before.

