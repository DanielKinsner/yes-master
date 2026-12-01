# Beta fixes: execution plan (2026-12-01)

**What this is.** A decision-complete plan for fixing defects that exist in the
released desktop beta 0.9.2 and the public website demo. They were found by an
independent product and engineering audit of commit `4fef970` on 2026-12-01.
The planning session traced 13 of the audit's 25 findings in the code before
writing this plan; all 13 were real.

**Who decided.** The owner approved a two-track plan on 2026-12-01:

1. Defects that only exist in the unreleased features (Smart Match, Auto Gain
   Staging, the Advanced layout) are fixed on the feature stack. Not this plan.
2. Defects that are already in released 0.9.2 are fixed on their own branch cut
   from the release line, so they can ship as a fix release without the new
   features. **This plan.**

**The drift rule.** If this plan contradicts what the code or docs actually say,
verify reality, follow reality, and log the discrepancy. Do not improvise a new
decision. The audit's line numbers refer to `4fef970`, not this branch, so this
plan names functions and files rather than lines. Every "the code does X" below
is a starting hypothesis: reproduce it on this branch before fixing it.

**The full audit** is on the office PC only (git-ignored, not committed):
`C:\Users\SM - Dan\Documents\GitHub\yes-master\test-output\audit-4fef970-20261201\YES-Master-Product-and-Engineering-Audit.md`.
That folder also holds the audit's synthetic probe files and logs. Read them for
reproduction detail. Do not commit them; this plan restates what each slice needs.

---

## 1. Decisions locked

| # | Decision | Consequence |
|---|---|---|
| D1 | This branch is cut from local `main` (`5a18eaf`: the release line `ebee875` plus one docs commit). | It never contains the new features. The planning session merges it into the feature stack later. |
| D2 | Nothing merges to `main`, no tag, no release, no version bump, no site deploy. | A 0.9.3 release is the owner's later decision. The branch is pushed as a backup only. |
| D3 | The GitHub repo is public. | No private audio in the repo. Test audio is synthesized in test code. |
| D4 | What a normal mono or stereo source sounds like and exports as does not change. | Prove it against a baseline captured in Slice 0. Any difference is a stop trigger. The only intended audio differences are multichannel sources (S9) and chained Ogg files (S8). |
| D5 | An autosave that cannot be read, or has a newer format, is kept aside and never overwritten. | S1. |
| D6 | Opening a project is one clean operation and is not undoable. | S2. |
| D7 | In Standard, the existing export mapping is the contract. Audition and the highlighted loudness button follow it. Stored settings are not rewritten. | S3. Going back to Advanced still shows the Advanced values. |
| D8 | A receipt describes the file that was rendered, from a snapshot taken when the render was submitted. | S4. |
| D9 | Escape cancels a typed number. | S5. |
| D10 | Cancel stays available until the export command has truly finished. | S7. |
| D11 | A chained Ogg file imports whole, or fails with a clear message. Never a silent partial. | S8. |
| D12 | The stereo fold uses the file's tagged speaker positions. Untagged files keep today's assumption. | S9. |
| D13 | The waveform shows the louder of the channels at each point. | S10. One waveform, same look for ordinary stereo. |
| D14 | Drawn scales and curves must be true. Fewer labels beats wrong labels. | S11, S12. Display only, no sound change. |
| D15 | Website demo fixes are code only on this branch. | S13 to S16. Going live is an owner-approved deploy, outside this plan. |
| D16 | Progress is recorded in this plan's ledger (section 8) and one new review note. `docs/OPEN_THREADS_AND_DECISIONS.md` and `docs/CHANGELOG.md` are not edited on this branch. | Those two files have diverged on the feature stack. The planning session reconciles them at merge time. |
| D17 | Every bug fix ships with a regression test that fails before and passes after, and a plain-English root-cause receipt in the commit body. | Applies to every slice. |
| D18 | Small commits: one concern each, each leaves the tree building and its tests passing. | Applies to every slice. |

## 2. Lanes

**Owner lane (not yours):** the by-ear listening pass on the feature stack;
whether and when to release 0.9.3; any site deploy; the wording decisions in the
parking lot; a look at the screenshots from Tier 3.

**Executor lane (yours):** everything in section 4, in order.

## 3. Environment rules (the owner's test app is running)

- Work only in your own worktree. Other agents (Claude and Codex) have their own.
- **Never** build or test into another worktree's folders. In particular
  `...\worktrees\auto-gain-staging-bf8b35\src-tauri\target` holds the build the
  owner's running app is using. Put Rust test output in `target\codex-rc` inside
  your own worktree.
- Do not stop, restart or drive the owner's app. Do not use port 1420. Do not
  open audio devices: no native audio probes, no callback bench.
- CI and release workflows pin Rust 1.100.0. Use it for fmt and clippy.
- On this PC `gh` needs `GITHUB_TOKEN=` cleared on each call.
- The Windows user folder has a space in it. Quote every path.
- Private fixtures for the slow lane, read in place, never copied or committed:
  - `AMS_RUN_REAL_FIXTURE=1`
  - `AMS_REAL_FIXTURE_PATH` = `C:\Users\SM - Dan\Documents\GitHub\yes-master\tests for presets\It’s a coat-original-test.wav` (the apostrophe is a curly one; resolve it with a wildcard)
  - `AMS_BRIGHT_FIXTURE_PATH` = `C:\Users\SM - Dan\Documents\GitHub\yes-master\test-output\mastering-quality-20260915\sources\funk.wav`

## 4. Slices, in order

**Verification, for every slice.** Follow "Choose verification by scope" in
`docs/TESTING.md`. The lists below are a **floor, not a ceiling**: after each
slice, recheck the repo's own "if you touch X, also run Y" rules (`CLAUDE.md`,
`docs/TESTING.md`) against your actual diff. A slice that grows beyond its
predicted footprint grows its verification with it. Rendered interface changes
need `npm run verify:headless` (it binds a free port on 127.0.0.1, which is
fine). A changed shared type needs the bridge checks. Changes to decode, export
or audition trust need the fixture lane. Report what you ran and what you only
reasoned about, separately.

### Slice 0: branch setup

1. First commit, before any push: add this branch's exact name to
   `git.deploymentEnabled` in `vercel.json` with the value `false`, so a push
   starts no preview deploy.
2. Copy this plan to `docs/plans/2026-12-01-beta-fixes-execution-plan.md` and
   commit it.
3. Install dependencies. Run and record the baseline in the ledger: `npm test`,
   `npm run build`, the Rust suite (with the slow lane), fmt, clippy.
4. Capture the D4 baseline before touching engine code: output hashes and
   measured loudness and peak for a small export set on the two private
   fixtures and a few synthetic mono and stereo files, across the export
   formats. Use the repo's existing harnesses where they fit (the preset
   fingerprint harness, the fixture lane). Keep the hashes in the review
   note's evidence folder; keep no audio.
5. Push. Confirm no workflow run, no deployment and no check run started.

### Tier 1: protect the session, and make what you hear match what you get

**S1. An unreadable autosave is kept, not overwritten (audit F03).**
- Hypothesis: `load_recent_session` in `src-tauri/src/project.rs` returns the
  same empty result for "no session", "cannot parse" and "unsupported schema".
  The hook's mount effect in `src/hooks/useTrackMaster.ts` then marks the
  session loaded, and the 1.5 s debounced autosave writes an empty session over
  the same `session.json`.
- Outcome: on a parse error or an unsupported schema, the file is renamed to a
  sibling backup (`session.unreadable-<UTC timestamp>.json`) before anything can
  write. Keep the newest three backups. The frontend learns which of the three
  outcomes happened.
- What the user sees, once, in the app's existing notice surface: "Your last
  session could not be reopened. A copy was kept so it is not lost."
- If the backup cannot be made, autosave stays off for this run and the notice
  says so. The intent is: never destroy the only copy.
- Named project files and source audio are not involved.
- Tests: the three native outcomes; backup bytes equal the original; pruning to
  three; a hook test where an unreadable session plus idle time leaves the
  backup intact; the cannot-back-up case.

**S2. Opening a project is one clean operation (audit F04, F05).**
- Hypotheses: opening a project never clears the undo stack, so Undo restores
  the previous project's whole settings map. Opening while playing sends no
  stop. Reopening a project whose track ID repeats, with a failed re-analysis,
  leaves the old analysis selected.
- Outcome: one routine for whole-project replacement, used by every entry point
  that replaces the track list and settings wholesale. Find them all; do not
  trust this list: project open, and anything like "new" or "clear all". It:
  stops the native transport; empties undo and redo and resets the coalescing
  timestamp; clears every piece of state derived from the old project
  (analysis, waveforms, stale flags, loop regions, receipts, readouts, pending
  preview work); and makes late async completions from the old project unable
  to write into the new one.
- Invariant: after a project is replaced, nothing derived from the old project
  is visible, selectable or restorable, and Undo is unavailable until the next
  edit.
- Keep it bounded to project replacement. If the native per-track stores have
  no way to drop a stale entry, log that in the deviation log; do not build new
  store plumbing (that is parked, see R2 in the parking lot).
- Tests: two projects with Undo after the switch; a switch during playback;
  repeated track IDs with a failed re-analysis; overlapping callbacks from the
  old project; the startup restore path still works.

**S3. Standard auditions the recipe it exports (audit F06).**
- Hypothesis: `exportStandardMaster` sends `standardExportSettings(...)`
  (`src/lib/standard-export.ts`), which snaps the loudness target to Standard's
  Low, Medium and High grid and fixes the ceiling. Audition (`playMaster`,
  `sendUpdateChain`, preview preparation) sends the raw stored settings. After
  choosing Broadcast US in Advanced and returning to Standard, audition asks for
  -24 LUFS and -2 dBTP while export asks for -14 LUFS and -1 dBTP, and no
  loudness button is highlighted.
- Outcome: one pure function resolves Standard's effective settings. The
  highlighted button, preview preparation, playback, live edits and export all
  use it. In Standard, loudness target, delivery profile and ceiling are
  identical between audition and export. Delivery-only format fields (bit
  depth, sample rate) must not alter how audition behaves; check what the
  native preview path does with them.
- Stored settings are not rewritten. Returning to Advanced shows Broadcast US
  again. Clicking a Standard loudness button stores that target, as today.
- The iPhone parity mapping (`standard-mapping-parity.json`) is unchanged.
- Tests: for Broadcast US and Apple Music set in Advanced then viewed in
  Standard, the settings sent to preparation, playback, update and render carry
  the same target, profile and ceiling; exactly one button is highlighted and
  it is that target; Advanced is unaffected.

**S4. The receipt describes the file that was rendered (audit F07).**
- Hypothesis: `ExportReceiptCard` is given `tm.selectedSettings`, the current
  controls, so changing the style after an export changes what the receipt
  says about the finished file.
- Outcome: the exact settings object submitted to the render is stored with the
  receipt, and every receipt surface reads that snapshot. Album receipts and
  Standard's own success panel too, wherever they show settings.
- Invariant: every value on a receipt comes from the render job or from a
  snapshot taken when it was submitted. Search for every live read.
- Tests: export, then change style, target and selected track, then reopen the
  report: it still describes the rendered file.

**CHECKPOINT 1: STOP.** Report (section 6) and wait for the planning session
to grade before starting Tier 2.

### Tier 2: controls, cancel and rare files

**S5. Escape cancels a typed number (audit F24).**
- Hypothesis: in the shared numeric field in `src/components/fields.tsx`,
  Escape clears the draft and blurs; the blur handler then commits the value
  still in the input.
- Outcome: Escape discards. Enter, Tab and a pointer blur commit exactly once.
  Apply it to every field that shares the pattern.
- Tests for all four keys and paths.

**S6. The Back to Standard confirmation behaves like a dialog (audit F23).**
- The audit saw this on the feature stack. The dialog also exists on this
  branch (`role="dialog" aria-label="Back to Standard"`). Reproduce here first:
  focus stays behind the dialog, Tab reaches controls behind it, Escape does
  not close it. If it does not reproduce here, log that and move on.
- Outcome: the same focus behavior as the app's other dialogs (`ChromeDialog`):
  focus moves in, Tab and Shift+Tab stay inside, Escape takes the safe choice
  (stay in Advanced), and focus returns to the control that opened it.
- Tests, including the headless accessibility checks.

**S7. Cancel works until the export is truly finished (audit F10).**
- Hypothesis: the final DSP chunk reports 100% before sample-rate conversion,
  peak verification, encoding and readback. The hook clears the job identity
  600 ms later, so Cancel sends nothing during that tail. On the Track path the
  source decode happens before a job identity exists.
- Outcome, interface: the cancel control stays tied to the pending render
  command and is cleared when that command settles. While progress is 100% and
  the command is still pending, the bar shows a finishing state ("Finishing…",
  matched to the app's existing wording style).
- Outcome, engine: the job identity is published before the source decode; the
  cancel flag is checked between the post-DSP stages and inside any long loop
  there where a check is cheap; the same for Album final assembly. A cancelled
  export leaves no output file and no temporary file, never touches an existing
  file, and returns the existing cancelled status.
- Uncancelled exports are byte-identical to the Slice 0 baseline.
- Tests: cancel during decode, DSP, verification, encoding and assembly, each
  checking the target folder and prior files afterwards.

**S8. A chained Ogg file imports whole or fails clearly (audit F01).**
- Hypothesis: both packet loops in `src-tauri/src/decode.rs` (full decode and
  waveform peaks) treat Symphonia's `ResetRequired` as a clean end of file. A
  valid chained Ogg (two streams back to back) decodes only its first section
  and reports success.
- Outcome: on a reset, re-read the track list, recreate the decoder and keep
  appending when the next section has the same sample rate and channel count.
  If either changes, fail the import with a clear message. Invariant: no packet
  loop anywhere in the crate treats `ResetRequired` as a clean end. Check that
  the duration the import shows is right for a chained file.
- If Symphonia 0.5.5 cannot continue past the reset, fall back to failing the
  import with the clear message, and log it. The intent is that a successful
  import always contains the whole file.
- Tests: build a chained file in the test from two short, distinguishable
  Vorbis streams made with the crate's own encoder (`export_encoding.rs`);
  full length and second tone present in decode and waveform; the changed-rate
  case fails cleanly.

**S9. Multichannel files fold to stereo by speaker, not by count (audit F02).**
- Hypothesis: `downmix_frame_to_stereo` picks coefficients from the channel
  count alone, so a tagged 2.1 file's LFE is treated as a center, and a tagged
  3.1 file's center lands in the left speaker only.
- Outcome: carry the source's tagged speaker layout from the decoder
  (`codec_params.channels`) to the fold. Front left to left and front right to
  right at 1.0; front center to both at 0.7071; LFE excluded; side and back
  left to left, side and back right to right, at 0.7071; back center to both at
  0.5. Keep the existing weight normalization. A layout with a position this
  table does not cover, and any untagged source, keeps today's count-based
  fold, with a diagnostics note for the uncovered case.
- Mono and stereo output stays bit-identical. A standard-order 5.1 file gives
  the same result as today. Header probes and album records keep reporting the
  file's real channel count. Direct-PCM callers without a layout are unchanged.
- Tests: each named speaker alone in 2.1, 3.0, 3.1, 4.0 with back center, quad,
  5.0, 5.1 and 7.1, from WAV files synthesized in test code with explicit
  channel masks; the mono, stereo and 5.1 pins.

**Checkpoint 2:** write the ledger entry and deviation log, then continue.

### Tier 3: drawings that must be true

**S10. The waveform shows both channels (audit F20).**
- Hypothesis: the main waveform and the overview draw channel 0 only, so audio
  panned hard right shows as silence.
- Outcome: each bar is the larger of the channels at that point (D13).
- Test: silent left with full-scale right draws full bars, and the reverse.

**S11. The waveform dB scale is at true positions (audit F21).**
- Hypothesis: `WaveformDbScale` spaces 0, -6, -12, -18, -24 evenly, top to
  bottom twice. The waveform is linear in amplitude, so -6 dB belongs halfway
  between center and full scale.
- Outcome: tick positions use the same amplitude-to-height transform the bars
  use (including the bars' fill factor), mirrored about the center line. Labels
  0, -6, -12, -18. Drop any label that collides at the supported minimum window
  size (D14).
- Tests at ±1, ±0.5 and ±0.25 amplitude.

**S12. The EQ curve is drawn from the real filter (audit F22).**
- Hypothesis: `bandResponseDb` in `src/components/VisualEqPanel.tsx` draws a
  Gaussian or a sigmoid, which is much narrower than the engine's filters. The
  audit's example: +6 dB at 1.5 kHz at 48 kHz is really +4.11 dB at 1 kHz and
  +2.43 dB at 3 kHz, and the graph showed +0.43 and +0.003 dB.
- Outcome: the curve plots the engine's actual magnitude response for the
  current band settings, at the selected track's sample rate (48 kHz when
  unknown), combined the way the engine combines the bands. Check the engine's
  topology in `src-tauri/src/dsp.rs`; do not assume it.
- Pin it: a checked-in parity file of response values at shared anchor
  frequencies and rates, written from the Rust coefficients and read by both a
  Rust test and a frontend test (the repo already does this for Standard's
  mapping). The drawing matches within 0.1 dB.
- Dragging, hit-testing and the handle positions do not change. No sound
  changes.
- Evidence for the owner: before and after screenshots at the supported
  minimum size and at 1440 x 900, for S11 and S12.

**Checkpoint 3:** ledger entry and deviation log, then continue.

### Website demo (code only, no deploy)

**S13. The demo never sends a file name to analytics (audit F19).**
- Hypothesis: `TryItModal.tsx` sends `file.name.split(".").pop()` as `format`.
  For a file with no extension that is the whole lowercased name.
- Outcome: `format` is one of the demo's supported extensions or `"unknown"`.
  Audit every `trackTryIt` call for other free text (names, raw error
  messages) and replace it with fixed categories.
- Tests.

**S14. A valid M4A is decoded at its real rate (audit F18).**
- Hypothesis: `sniffSampleRate` in `src/tryit/decode.ts` falls through to an
  MP3 header scan for an MP4 file whose metadata sits after the audio, and
  returns 44.1 kHz for a 48 kHz file.
- Outcome: for an MP4 container, read the rate from its boxes (the audio sample
  entry, with the media header timescale as the fallback), wherever `moov`
  sits. Walk box headers rather than scanning a prefix. If it cannot be found,
  the answer is unknown, never an MP3 guess.
- Tests with synthetic box layouts: metadata first, and metadata last beyond
  4 MiB.

**S15. The demo reports the loudness of what it returns (audit F17).**
- Hypothesis: the web engine adds the applied gain to an earlier loudness
  reading. Blocks that cross the measurement gate make that wrong: the audit's
  quiet file reported -14.00 LUFS and measured -22.06.
- Outcome: measure the returned samples. Rebuild the committed WASM as the
  Try-it Engine Lane in `docs/TESTING.md` describes.
- Test on the compiled WASM: a 5 s, 44.1 kHz, 1 kHz sine stepping from -60 to
  -74 dBFS, Universal at 50%; the reported value equals a fresh measurement of
  the returned audio within 0.1 LU.

**S16. The demo's Volume Match uses a level both sides can reach (audit F16).**
- Hypothesis: the original is raised to its own peak headroom before the
  master's feasible gain is known, leaving up to 5.13 LU between the two on the
  audit's synthetic case.
- Outcome: choose the comparison level after both headrooms are known. Both
  sides play within 0.1 LU of each other whenever a common level exists; the
  side with less headroom sets the level; nothing clips. Audition only.
- Tests: the audit's two-level 1 kHz case with Oomph, and ordinary material
  staying matched.

**FINAL CHECKPOINT: STOP** and report.

## 5. Do not touch

- Presets, voicing, any DSP constant, the Adaptive Compressor's
  `TBD-CALIBRATION` constants, Phase-B confidence, album-character gating.
- `AGENTS.md` and `CLAUDE.md`.
- Version numbers, release and CI workflows, updater configuration, signing.
- `main`, tags, releases, the production site.
- `docs/OPEN_THREADS_AND_DECISIONS.md` and `docs/CHANGELOG.md` (D16).
- Other worktrees and their build folders.
- The tone analysis window (audit F08): parked, see section 7.

## 6. Reports, and the only reasons to stop

**At each checkpoint, report:** what changed (commits), what the evidence
establishes, what is not verified, and a **deviation log**: where this plan was
unclear or wrong and what you did about it, every judgment call, every claim
that did not match reality, every ripple beyond the spec. For each fix a person
can see, give the hand test: exactly what to click and what should appear.
Write the same into `docs/reviews/2026-12-01-beta-fixes.md`.

**Stop and ask only when:**

1. A mono or stereo export differs from the Slice 0 baseline in bytes or
   measurements.
2. A fix would need a change to the project or session file format or its
   schema version.
3. A fix would need a new dependency or a toolchain change.
4. Anything would publish: a merge to `main`, a tag, a release, a deploy.
5. S2 cannot be kept bounded to project replacement.
6. You would need private audio beyond the two fixtures named above.

A finding that does not reproduce on this branch is not a stop: record the
evidence, skip the slice, and say so. A technical choice (test structure,
helper names, where a function lives) is yours. Wording not specified here:
use plain, neutral wording that makes no new product promise, and list it in
the deviation log.

## 7. Parking lot (explicitly not in this plan)

- **Feature-stack defects** (they do not exist on this branch): F13 song-switch
  gain carry-over (being fixed there now), F09 estimate loudness depending on
  the thread budget, F11 the lossy-export receipt target, and cancellation
  inside the Auto Gain Staging exact pass. Queued for after the owner's
  listening pass.
- **F08 tone scan skips the ending.** Real, small on full songs. Fixing it
  shifts the tonal measurements that adaptive tone and Smart Match were
  evaluated on, so it needs its own evaluation plan.
- **Owner wording and behavior decisions:** F12 (whether Standard shows a
  moderate decoded-peak note), F14 (Album audition omits the sequence loudness
  offset), F15 (what Flow Off and a single track should promise).
- **F25** transient density depends on sample rate (it feeds role inference, so
  it changes behavior), the spectrum's mono-fold labeling, the known saturation
  discontinuity (an existing voicing decision).
- **Refactors R2 to R4** from the audit (analysis result ownership, skipped
  work behind disabled gates, browser memory copies): performance work that
  needs benchmarks first.
- **Cross-version sessions:** 0.9.2 drops fields it does not know when it
  resaves a newer autosave. S1 does not solve that; it needs unknown fields
  preserved, on the feature stack.
- **Release documentation wording** (README and go/no-go prepublication
  language; naming both `6b3c7bb` and `ebee875` in comparisons) and the mobile
  companion notes.

## 8. Progress ledger

The executor fills this in: one entry per slice with the commits, what ran,
and what it established. Baseline numbers from Slice 0 go first.

### Ledger entries

Details, hand tests and the deviation log are in
[`docs/reviews/2026-12-01-beta-fixes.md`](../reviews/2026-12-01-beta-fixes.md).

**Slice 0 (2026-12-01).** `dbdcd1a` Vercel entry, `1d15875` this plan,
`2cbb9a1` export-baseline harness, `f348e8b` baseline evidence.
Baseline, ran: `npm test` 90 files / 917 passed; `npm run build` passed;
Rust 1.100.0 fmt and strict clippy passed; full `cargo test` with the slow
fixture lane 722 passed / 0 failed / 36 ignored (44 binaries, the four
real-fixture tests ran). D4: 72 track exports + 12 album files hashed and
measured; a second run on `0829c4c` matched on all 987 compared fields (Ogg by
decoded PCM: its container serial is random). Push: no workflow run, check
run, status or deployment.

**S1 (2026-12-01).** `0829c4c`. Reproduced (code; 4 hook tests failed before).
Unreadable or unsupported-schema autosave renamed to
`session.unreadable-<UTC>.json`, newest three kept, native autosave gate, one
notice. 9 native + 5 hook tests. Format and schema unchanged.

**S2 (2026-12-01).** `74a1acb`. Reproduced (6 of 7 hook tests failed before).
One `adoptProject` routine for Open Project and the startup restore; project
generation guard on late writers; source profiles evicted through the existing
command. Bounded to project replacement.

**S3 (2026-12-01).** `693a0d4`. Reproduced (2 hook + 4 view tests failed
before). One resolver; audition keeps the stored delivery format because the
native audition renders at it. Stored settings and iPhone parity unchanged.

**S4 (2026-12-01).** `3bff63e`. Reproduced (App test failed before: the
report said Oomph for a Universal render). Receipt stores the submitted
settings, track and analysis; the card reads only the receipt.

**Checkpoint 1 (2026-12-01), on `3bff63e`.** Ran: `npm test` 90 files / 943
passed; `npm run build` passed; `verify:landing-assets` passed; `verify:headless`
PASSED (landing suite + 40 app checks); Rust fmt and strict clippy passed; full
`cargo test` with the slow fixture lane 731 passed / 0 failed / 36 ignored;
iPhone bridge check + 46 tests passed; Android bridge 26 tests + API-29 NDK
check passed. Not run: a native session of this branch's app (hand tests are in
the review note). STOP for the grade.

**Checkpoint 1 grade (planning session, 2026-12-01): passed.** It read the S1
to S4 source changes against the plan's decisions; at `445e880` it ran
`npm test` (90 files, 943 passed) and `cargo test` with the slow lane (44
suites, 731 passed, 0 failed, 36 ignored; real-fixture tests ran); it confirmed
the Vercel entry is the first commit, origin has `445e880`, and GitHub shows no
workflow run for the branch and no deployment since 2026-11-24. Not re-run by
it: the build, verify:headless, the landing gate, fmt, clippy, the mobile
bridges, the export baseline and the fail-before runs (they stand on the
report). All six judgment calls accepted. Added asks: merge notes on the
branch, owner-wording and known-limits lists in the review note, and an S7 test
that a project opened mid-export leaves no stuck progress bar or Cancel.

**S5 (2026-12-01).** `57d21ae`. Reproduced (4 of 6 tests failed: Escape
committed, Enter twice). Enter/Escape settle the edit and mark their own blur.

**S6 (2026-12-01).** `dafba9a`. Reproduced on this branch (focus never entered
the dialog). Shared `useModalDialogFocus` for ChromeDialog and the
confirmation; Escape = stay in Advanced; focus back to the opener. Headless
scenario added; lane passed (42 checks).

**S7 (2026-12-01).** `b24c7bc`. Reproduced (4 hook tests; job published after
decode; 100% before tail/SRC/verify/write). Bar and Cancel tied to the command,
"Finishing…" at 100%; job published before decode; cancel at every post-DSP
stage; album assembly pinned. Includes the planning session's point D test.
Export baseline after S7: 0 differences.

**S8 (2026-12-01).** `d0ed883`. Reproduced (3 chained-file tests). Continue past
ResetRequired when the format matches, fail clearly when not; import duration
and waveform resolution fixed for chained Ogg. Export baseline: 0 differences.

**S9 (2026-12-01).** `a0bfdc9`. Reproduced with the audit's probe files. Fold by
the WAV header's declared speaker mask; untagged keeps the count fold; 5.1
bit-identical. Full Rust suite 742 passed. Export baseline: 0 differences.

**Checkpoint 2 (2026-12-01), on `a0bfdc9`.** Ledger and deviation log written
(review note entries 18 to 29); lanes in the review note's "Checkpoint 2
verification". Continuing to Tier 3.

**S10 (2026-12-01).** `5afbb7d`. Reproduced (silent left / full right drew empty
bars). Louder channel per point in the main view and the overview; cached per
peaks object. Landing captures re-taken.

**S11 (2026-12-01).** `fae4c5d`. Reproduced (nine evenly spaced labels, "-24" on
the centre line). One amplitude-to-height transform for bars and scale; 0, -6,
-12, -18 mirrored; colliding labels dropped at the current height (234 px at
1360x740 shows all four; 205 px at 1440x900 drops -18). Captures re-taken.

**S12 (2026-12-01).** `7087ef5`. Reproduced (~0.44 dB drawn at 1 kHz for +6 dB
at 1.5 kHz; the engine gives 4.11). The curve mirrors the engine's RBJ cascade
at the track's rate; pinned by an engine-generated parity file (27 cases,
within 0.1 dB, worst 0.041). Before/after screenshots `7341fb9`.

**Checkpoint 3 (2026-12-01), on `7341fb9`.** Ledger entry; review note
sections S10 to S12 and deviation entries 30 to 34. No engine code changed in
Tier 3, so the export baseline stands. Continuing to the website demo.

**S13 (2026-12-01).** `884575e`. Reproduced (whole file name sent as format;
raw error text sent). Format is a supported extension or "unknown";
`load_error` sends a fixed `reason`. Code only.

**S14 (2026-12-01).** `d72876e`. Reproduced (48 kHz M4A with metadata after
4 MiB read as 44.1 kHz). MP4 box walk; never an MP3 guess for an MP4.

**S15 (2026-12-01).** `9c99196`. Reproduced with a swept signal (mono -62/-74
dBFS: -14.00 reported, -16.49 measured); the plan's exact signal lands
correctly on this branch (deviation 37). Re-measure after the landing gain;
WASM rebuilt (stamp `36b5dca9871a`).

**S16 (2026-12-01).** `2149acc`. Reproduced (the audit's two-level tone with
Oomph: 5.65 LU apart). Shared level = the lower of the two sides' reaches;
ordinary cases keep their old gains. Old rule fails 6 of 10 new tests; the fix
passes 10 of 10. Volume Match (i) text reworded (owner wording).

**FINAL CHECKPOINT (2026-12-01), on `5ded177`.** All sixteen slices done,
each reproduced first (S15 with a swept signal; the plan's exact signal does
not reproduce on this branch, deviation 37). Lanes: `npm test` 96 files / 1,016
passed; build passed; `verify:headless` PASSED (42 app checks); Rust fmt,
strict clippy and the full suite with the slow fixture lane (744 passed,
0 failed, the four real-fixture tests ran); iPhone check and tests (46);
Android tests (26) and the API-29 check. Export baseline unchanged since S9
(0 differences). Pushed; no runs, checks or deployments for the branch.
Review note complete with merge notes, owner wording, known limits, hand
tests and deviation log 1 to 41. **STOP: report to the planning session.**

