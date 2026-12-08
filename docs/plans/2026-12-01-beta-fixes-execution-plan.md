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

## Addendum: repair slices R1 to R7 (2026-12-01, owner-approved)

Sent by the planning session after a second independent audit
(`test-output/audit-feature-branches-20261201/YES-Master-Feature-Branch-Audit.md`,
git-ignored) re-run by the planning session against this branch. The audit is
evidence, not instructions; this section is the spec. Each slice is a case
where an earlier slice's own contract does not hold. They block the merge of
this branch into the feature stack. The FINAL STOP includes them.

### Owner decisions (Dan, 2026-12-01, relayed by the planning session)

- All seven repairs go ahead.
- R4: one active export job across Track and Album. An album export counts as
  ONE job (one progress, one Cancel for the whole album render). Switching
  views mid-export still shows that job's progress and its Cancel.
- The merge and the release stay parked: nothing merges anywhere, nothing to
  `main`, no tag, no deploy. The planning session merges into the feature
  stack only when the owner says so.

### Rules (a floor; the plan's rules still apply)

- Small commits, one slice each; the plan's do-not-touch list and
  environment rules.
- Each slice: reproduce first and keep the failing run as evidence; fix the
  cause; a regression test asserting the CORRECT behaviour; record it in the
  review note and this ledger; log every deviation or judgment call.
- **Evidence the owner asked for:** each repair's regression test FAILING on
  the broken version and PASSING with the fix, both runs kept in the evidence
  folder with the commit each ran on, the command and the output. The failing
  run is the same test against the pre-fix code, not a different probe.
- Verify against the actual diff: `npm test`; the affected Rust tests with the
  slow lane; `npm run verify:headless` and the landing gate for any rendered UI
  change; the D4 export baseline for anything touching decode or render. Run
  the affected suites at the final commit, not only per slice.
- The smallest change that makes the contract true is the right size.

### R1. Chained Ogg: a short first section is silently lost (S8's contract)

- Reproduce with the ffmpeg-muxed files in
  `test-output/audit-beta-codec-20261201-1031/`: `short-two.ogg` (ffmpeg
  decodes 19,072 frames, ~330 Hz then ~363 Hz; the decoder returned 9,792
  frames of the second tone only while import reported 0.408 s),
  `short-long.ogg` (2.221 s reported, 2.017 s decoded), `twelve-short.ogg`
  (2.448 s reported, 0.204 s decoded). `long-short.ogg`, `packet-two.ogg` and
  a 2 s + 3 s chain decode whole and must keep passing. The packet trace
  (reset before any first-section packet is returned) is a lead, not a
  diagnosis.
- Outcome: every section's audio is delivered, in decode and in the waveform.
  If it cannot be delivered, the import fails with the clear message; a
  success with less audio than the import reports is never acceptable
  (decoded frames can be checked against the summed declared length, allowing
  codec padding). If only the clear failure ships, the review note says so
  plainly.
- Tests: a small committed externally muxed fixture (a few KB, synthetic sine
  tones only, how it was made recorded); runs everywhere, not behind the
  staged-encoder opt-in; asserts content from EACH section (tone energy).

### R2. Autosave pruning can delete the copy it just made (S1's contract)

- Reproduce: three existing `session.unreadable-*.json` copies stamped later
  than `now`, then recover an unreadable session: the returned name no longer
  exists, the original is gone, autosave is allowed.
- Outcome: the copy made by this call is never pruned; the retention limit
  applies to the other copies. Before `kept_as` is returned and the gate
  opens, confirm the promised file exists; otherwise take the existing
  could-not-keep path (gate closed, no-copy notice).
- Test: a unit test with later-dated copies; existing S1 tests stay green.

### R3. Project replacement: the user's latest action wins (S2's contract)

- Reproduce: the six probes in `test-output/reaudit-probes-86cef198/probes.txt`
  (they assert the faulty behaviour and pass today).
- Outcome: (a) a project opened later is never replaced by one requested
  earlier; a slow startup restore never replaces a project the user opened; a
  dismissed Open dialog does not invalidate work in the current project.
  (b) Track export, Album export, re-analysis, waveform and play capture the
  project identity at the start of the action, before the first await, and
  check it before dispatching native work as well as before publishing a
  result; a render not yet dispatched when the project was replaced is not
  started; one already dispatched still writes its file and shows no report
  (Checkpoint 1 ruling). (c) A late play acknowledgement from the old project
  does not stop or alter the new project's transport.
- Tests: the six probes as correct-behaviour regressions, plus the owner's
  case: open A, open B, force A's load to finish last; B stays active with its
  own settings (selected song, B's setting values, feedback naming B) and
  nothing of A is present. Keep the Checkpoint 1 point D test. Make the
  identity easy to reuse from another callback (the feature stack's Smart
  Match picker will need it at merge).

### R4. One export owner from click to settle (S7's contract)

- Reproduce: the two hook probes in
  `test-output/planning-recheck-20261201/export-ownership-probes.txt` and the
  browser probe `test-output/interface-reeval/probe.mjs` (this worktree).
  Two quick Create Master clicks: the second click's dismissed save dialog
  clears the first export's busy state. Track export running, switch to
  Album: Cancel and progress vanish and Export Album starts a second native
  render (also in released 0.9.2).
- Outcome (one export at a time, owner decision above): from the first click
  until that export's render command settles, no second export starts, Track
  or Album, in either mode; the export button is disabled in both modes with
  the existing "already running" reason; the running job's progress and
  Cancel stay visible and working in both modes; only the call that owns the
  export clears busy state; a double click opens one save dialog; Cancel is
  offered only while it can still affect the file (once the file is written
  and only report checks remain, show the finishing state without Cancel).
  Reuse existing strings; any new sentence goes on the owner-wording list.
- Tests: both hook probes as correct-behaviour assertions, and a rendered
  check that Cancel is visible and Export Album disabled in Album mode during
  a Track export.

### R5. The export comparator must fail when exports differ

- Reproduce: change one `decoded_pcm_sha256` in a copy of `export-s9.json`;
  `compare_baseline.py` prints "1 differences" and exits 0.
- Outcome: non-zero exit on any difference or missing entry. Keep BOTH
  controls: a known match that exits 0 and a known one-checksum mismatch that
  exits non-zero. Correct the evidence README where it overstates the Album
  part (check the wording against the files).

### R6. Number field: Escape restores the value after the field was cleared (S5)

- Reproduce: Width 1.35, clear the field, type 0.4, Escape: shows
  "Auto · 1.11" (an empty `onChange` publishes `null` at once).
- Outcome: an empty draft stays local until commit; Escape restores the value
  from before the edit; committing an empty field still means Auto.

### R7. Export With Review contains keyboard focus (S6's sibling)

- Reproduce: open it on a warning track, Tab past Adjust Settings and Export
  Anyway: focus reaches Track Master and Album Master behind it; Escape leaves
  it there.
- Outcome: S6's modal behaviour: focus stays inside both ways, Escape means
  Adjust Settings, focus returns to the opener. Reuse the S6 handling.

### Round 3: repair slices R8 to R11 (2026-12-01, owner-approved)

Sent by the planning session (owner: "Send with additions") after an
independent review reproduced five remaining cases on `c24746c`; the planning
session re-ran the review's patch on a clean copy of `c24746c` (all five fail;
the eight "repair R3" tests still pass). The merge and release stay parked.

**Required tests.** `test-output/independent-review-c24746c/project-and-export-regressions.patch`
(git-ignored): four tests in `src/hooks/useTrackMaster.integration.test.tsx`
and one control in `check_comparator.py`. Kept as written (they may be moved
or renamed, never weakened); all five must pass, and the "repair R3" block,
the owner's A/B case included, must stay green.

**Rules.** As before: small commits; per slice the same test failing on the
pre-fix code and passing with the fix, both runs kept in
`evidence/2026-12-01-beta-fixes/repairs/` with commit, command and output;
record each slice here, in the review note and the ledger; log every
deviation; the smallest change that makes the rule true.

**R8. A failed Open leaves everything as if it had never been requested**
(caused by R3: an Open claims a request when the file is chosen and never
gives it back). Seen: startup restore loading, Open B fails, the restore is
discarded, the project stays empty and an EMPTY session is autosaved over a
healthy one; and Open A (slow), Open B fails, A is dropped, tracks `[]`.
Required end states: (1) restore pending and an Open fails, before or after
the restore resolves: the restored session is shown and autosave never gets
an empty session; (2) Open A pending, Open B fails before A resolves: A
loads; (3) Open A pending, Open B succeeds, A resolves last: B stays
(owner's test); (4) restore pending, Open B succeeds, restore resolves last:
B stays; (5) Open A resolves while Open B is pending, then B succeeds: B is
final (whether A shows briefly is a logged call); (6) as 5 but B fails: never
an empty project that autosaves over a healthy session, A shown preferred.
"Fails" = any Open that does not end in adoption. Hypothesis (not an order):
compare a finished read against the last ADOPTED request, not the last MADE.
Tests: the review's test 1, the sibling (2), and one each for 1 in the other
order, 5 and 6.

**R9. Every wait is followed by a guarded write.** Case 2: `openImportDialog`
captures the project only after the picker, so a file picked while A was open
is added to B; capture at the click, and when dropped show one info line
"Import canceled: a different project was opened." (owner-wording list).
Case 3: a playback request from a replaced project that FAILS late sets the
error in the new project; it must set no error and change no transport state.
The sweep: list every `await` in `useTrackMaster.ts` (55 at `c24746c`) and any
in `App.tsx` followed by a write to project-scoped state; table in the review
note (action, what is written after the wait, its guard or why none); fix
every unguarded one with a test; add a cheap structural pin if possible, or
say why not.

**R10. "Finishing" is final for that export.** A progress event after the
render command returned replaced the progress state and dropped `finishing`,
bringing Cancel back and letting the native cancel run on a written file. Once
an export is finishing, no later progress event for it brings Cancel back or
allows the native cancel; a new export afterwards shows progress and Cancel
normally.

**R11. The comparator treats an absent field as a difference.** A field
present in one run and absent in the other compared equal when the present
value was null. Compare presence, not only values; the review's fourth
control passes and the three existing ones stay.

**Finish.** On the final commit: `npm test`, `npm run build`,
`npm run verify:headless` and the landing gate, `check_comparator.py`; Rust
suites only if Rust changes. Mark the installer built from `c24746c` as
superseded (it contains these five cases). Do NOT rebuild the installer until
the planning session asks (after its re-grade; see the owner decisions below:
the independent re-review no longer gates the build). Push; report the exact final commit,
per-slice before/after counts, the sweep's totals and the deviation log.

**Owner decisions for round 3 (Dan, 2026-12-01, relayed by the planning
session after the round-3 spec).**
- Round 3 is the last fix round on this branch before the owner's hand test.
  After it passes the planning session's grade, the planning session asks for
  the installer to be rebuilt from that exact commit, the owner does a short
  hand test, and he decides on a 0.9.3. The independent re-review no longer
  gates the build (this replaces the earlier line saying the owner sends the
  commit for re-review first).
- The bar for blocking from now on: a finding blocks only if it loses a
  user's work, produces a wrong master, or is something a normal user hits in
  ordinary use. Anything else is written down and does not block.
- So a problem below that bar that is not a one-line fix is not chased: it
  goes to the parking lot with one line (what, how to trigger it, why it is
  below the bar). Fix what is at or above the bar, and anything genuinely
  trivial.
- Applied to round 3 (recorded after the work was done): every wait the sweep
  found unguarded was fixed with a small guard (a captured check and an
  early return), so nothing needed parking under this rule.

### Merge notes the planning session asked to carry (information, not work)

- A simulated merge of this branch into `claude/advanced-layout-06d0cc` at
  `11ceeb9` conflicted in 10 files (`engine.rs`, `wire_shape.rs`, `App.tsx`,
  three landing PNGs, `manifest.json`, `ExportReceiptCard.tsx`,
  `VisualEqPanel.tsx`, `vercel.json`). `engine.rs` conflicts in two places
  where the feature stack's gain-staging render meets this branch's cancel
  path; both must survive.
- On the feature stack, `chooseSmartMatchReference` checks only a per-song
  request number and that the song ID still exists, so a pick started in one
  project can land in another that shares the song ID. At the merge it must
  use R3's project identity, and adopting a project must invalidate
  outstanding picks.

### Final report additions

- One line per repair: passed or not, and what proves it.
- The exact commit the final suites ran on, with the counts.
- Whether a local Windows installer can be built from this branch on this PC
  without signing keys or secrets, and the exact documented command. Do not
  build it; if it would need keys or secrets, say so and stop there.

### Ctrl+S addendum (2026-12-01, owner request; owner-delegated behaviour)

After the merge into `main` (`6b482fd`, then `ad76e46`) the owner asked: "ctrl
s should definitely save and i dont think it does". The planning session's
recommended behaviour was shown to him before he said to go ahead, so it is
recorded as an owner-delegated decision.

- The app remembers the current project file: set by a successful Save As and
  by Open Project; a project not from a file (the startup restore, a fresh
  import) has none. In memory for the run only; no project-schema or
  wire-shape change (a known limit).
- Ctrl+S (Cmd+S): with a current file, save over it with no dialog and show
  the success message naming the file every time; with none, exactly the
  floppy button (Save As), and the chosen file becomes current.
- Ctrl+Shift+S (Cmd+Shift+S): always Save As; the floppy button stays Save As.
- Works with focus in a text or number box; ignored behind a modal dialog
  (the Undo/Redo rule); always prevents the webview's own Ctrl+S; does
  nothing when the floppy button would be disabled.
- A save belongs to the project open at the key press (R9 pin, counts and
  sweep table updated); no overlapping writes; a failed save reports through
  the error path and keeps the current file.
- Both keys on the `?` list; new sentences on the owner wording list.
- Tests failing before and passing after, kept in the evidence folder. Verify
  on the final commit: `npm test`, `npm run build`, `npm run verify:headless`,
  the landing gate; Rust only if touched. Push; no installer, no merge.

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

### Parking lot additions (2026-12-01 addendum; not fixed here)

- Analysis is stored per track ID with no check that the file changed on
  disk, so a mix bounced over the same path keeps its old analysis until
  re-analysed (also in 0.9.2). It gets its own plan.
- Cancel is only checked after the source decode returns.

### Parking lot additions (round 3 grade; below the blocking bar, does not block)

- The headless check "Album Master: keyboard reorder" (`transport-and-order`
  at 1440x900) failed once in three runs on a loaded machine; the probe reads
  the row order with no wait after the key press. This branch does not touch
  the reorder code.

### Parking lot additions (Ctrl+S; below the blocking bar, does not block)

- On a Mac the `?` list shows "Ctrl" for the save keys, as it already does
  for Undo/Redo, though the key there is Cmd; trigger: press `?` on macOS;
  cosmetic, and fixing it means platform detection for every row.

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

**R5 (2026-12-01).** Reproduced (one changed checksum and one missing output
both exited 0). The comparator exits non-zero on any difference;
`check_comparator.py` keeps the match and mismatch controls (before 1 of 3,
after 3 of 3). Evidence README's Album wording corrected.

**R6 (2026-12-01).** Reproduced (clear, type, Escape published Auto: 2 of 10
field tests failed). An empty draft stays local until commit; committing it
still means Auto. Before 8/10, after 10/10. Captures re-taken.

**R2 (2026-12-01).** Reproduced (later-dated copies: the new copy was pruned
and still reported kept). This call's copy is never pruned (three remain in
all); the copy is confirmed to exist before it is reported and the gate opens.
Before 15/17, after 17/17.

**R7 (2026-12-01).** Reproduced (Tab left the dialog; no focus return: 3 of 3
new tests failed). The review dialog uses S6's shared focus hook. Before 0/3,
after 3/3; headless scenario `export-review-dialog` added. Captures re-taken.

**R3 (2026-12-01).** Reproduced (the six audit probes passed, i.e. the defects
were present; as correct-behaviour tests 7 of 8 failed, the owner's case
included). Open requests are ordered (`projectRequest`); every flow captures
`captureProject()` before its first await and checks it before dispatch and
publish; a late play answer no longer stops the new project. Before 1/8,
after 8/8; frontend 1,031 passed.

**R1 (2026-12-01).** Reproduced (ffmpeg-muxed short sections: only the last
section decoded while import reported the full length; audit numbers matched
exactly). A chained Ogg is split by page headers and each section decoded as a
standalone file; each section must deliver its declared length (padding
allowed) or the import fails clearly. Before 0/3, after 3/3 on a committed
12.5 KB synthetic fixture; S8 tests green; D4 baseline 0 differences.

**R4 (2026-12-01).** Reproduced (double click cleared a running export's busy
state; a Track export's progress and Cancel vanished in Album mode and Export
Album started a second render; Cancel offered during report checks). One
export owner from click to end, across Track and Album; the running job's
progress and Cancel shown in both modes; no Cancel once the file is written.
Before 1/6, after 6/6; frontend 1,037 passed; captures re-taken.

**FINAL CHECKPOINT after the repair addendum (2026-12-01), suites on
`a7d00b4`.** R1 to R7 done, each reproduced and kept as a failing-then-passing
pair in the evidence folder. `npm test` 96 files / 1,037 passed;
build passed; `verify:headless` PASSED (landing suite; app suite 44 scenario/viewport checks, 0 failures, including the new export-review-dialog scenario at both supported sizes; random port, not 1420); Rust fmt clean, clippy clean,
full suite with the slow lane 48 binaries, 749 passed, 0 failed, 40 ignored; the four real-fixture tests ran; iPhone cargo check --all-targets passed, cargo test 46 passed (1 ignored); Android cargo test 26 passed, cargo ndk -t arm64-v8a --platform 29 check passed. D4
after R1: 0 differences. Local Windows installer: `npm run build:windows`, no
keys needed (not built). **STOP: report to the planning session.**

**Final grade (planning session, 2026-12-01): passed at `c24746c`.**
- Read the R1 to R7 changes.
- Re-ran the old failures against the repaired code at `a7d00b4` in a clean copy: the audit's six project-ordering probes and my two export-ownership probes no longer reproduce; the repaired decoder returns every section of the audit's seven ffmpeg-made chained Ogg files (checked against ffmpeg frame counts and the tones in each half), and still refuses mismatched sections clearly; the autosave reproduction keeps the named copy with its original bytes through the next autosave; the comparator exits 0 on a known match and 1 on a known mismatch.
- Own runs on `c24746c` in this worktree: `npm test` 96 files, 1,037 passed; `cargo test --target-dir target\codex-rc` with the slow lane 48 suites, 749 passed, 0 failed, 40 ignored (the four real-fixture tests ran); `npm run verify:headless` passed (44 scenario/viewport checks).
- Confirmed: `a7d00b4..c24746c` is docs only; no workflow run, deployment or tag for the branch.
- Not re-run by the planning session: fmt, clippy, the mobile bridges, the export baseline harness (the recorded `export-r1.json` was checked with the repaired comparator: 987 fields, 0 differences), and the hand tests. Nobody has run this branch as an app.
- Owner decision the same day: the merge into the feature stack and any release stay parked until he says otherwise.

**Local installer (2026-12-01).** Built at the planning session's request from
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

**R11 (2026-12-01).** Reproduced (a missing null field compared equal, exit
0). Presence is compared, not only values. Controls before 3/4, after 4/4;
all recorded runs still 0 differences.

**R10 (2026-12-01).** Reproduced (a progress event after the render returned
brought Cancel back and allowed the native cancel; also as a first event).
Returned render jobs are recorded; their late progress is ignored and Cancel
refuses them. Before 1/3, after 3/3 (the new-export control passed
throughout); frontend 1,040 passed.

**R8 (2026-12-01).** Reproduced (a failed Open superseded a pending restore
or Open, leaving an empty project autosaved over a healthy session). Reads
are compared with the last ADOPTED request; a request that never adopts
supersedes nothing. Before 1/6, after 6/6 (the B-succeeds control passed
throughout); R3 tests green; frontend 1,046 passed.

**R9 (2026-12-01).** Cases (`d05db60`): the import picker and a late play
failure now stay with their own project (before 0/3, after 3/3). Sweep: all 55
hook waits and 12 App waits listed in the review note with their guards; 28
already guarded, 19 hook waits, 1 App wait and the live-chain callback fixed,
19 need none; 11 tests (before 0/11, after 11/11) and a structural pin (async
actions must capture the project or be a named exemption; wait counts
pinned). Captures re-taken (App.tsx); frontend 1,063 passed.

**ROUND 3 FINAL CHECKPOINT (2026-12-01), on `8584f35`.** R8 to R11 done, each
with a failing-then-passing pair in the evidence folder; the review's five
tests present verbatim and passing. `npm test` 97 files / 1,063 passed; build
passed; landing gate passed; `verify:headless` PASSED (landing suite; app suite 44 scenario/viewport checks, 0 failures); comparator 4 of 4.
No Rust changed. The `c24746c` installer is marked superseded; not rebuilt.
**STOP: report to the planning session for re-grade.**

**Owner decisions recorded (2026-12-01).** Round 3 is the last fix round;
after the planning session's grade it asks for the installer rebuild from
that exact commit, the owner hand-tests and decides on a 0.9.3; the
independent re-review no longer gates the build. New blocking bar: loses a
user's work, produces a wrong master, or hit by a normal user in ordinary
use; anything else is parked with one line. Round 3 had nothing to park.

**Round 3 grade (planning session, 2026-12-01): passed at `de8e325` (code final at `8584f35`; the later commits are docs only).**
- Read the R8 to R11 changes and the sweep's guards.
- The review's five tests are present unchanged (checked line by line against the patch) and pass.
- Re-ran in a clean copy of `5e5bfb7`: the sibling case (Open A slow, Open B fails) now loads A; the audit's six round-2 ordering probes and my two export-ownership probes still do not reproduce; `check_comparator.py` 4 of 4.
- Own runs in this worktree on `de8e325`: `npm test` 97 files, 1,063 passed. `npm run verify:headless` three times: two passed (44 checks each); the first failed one check, `transport-and-order` at 1440x900, "Album Master: keyboard reorder failed". This branch does not touch the reorder code, and the check reads the row order immediately after the key press, so it is recorded as a timing-sensitive check on a busy machine, not as a defect of this branch.
- No Rust or web-engine file changed since `c24746c`, so the engine run there stands (48 suites, 749 passed, 0 failed, 40 ignored, slow lane included).
- No workflow run, deployment or tag for the branch.
- Not re-run by the planning session: build, landing gate, fmt, clippy, the mobile bridges, the export baseline harness, and the hand tests. Nobody has run this branch as an app.

**Local installer (rebuilt, 2026-12-01).** From exactly `de8e325` with
`npm run build:windows`; unsigned, local only, not installed or launched.
NSIS `YES Master_0.9.2_x64-setup.exe` 14,565,206 bytes, SHA-256
`282186ae5bee477063452b93d9f9328f2b7c172dc7647b59936bbc18c88f0384`; MSI
`YES Master_0.9.2_x64_en-US.msi` 17,006,592 bytes, SHA-256
`eecae2896cb1fef5b4dc4209e7659624f2d11b302551982ff51388e13bc7aafc`; build
stamp `de8e325 · 2026-12-01 13:49`. Replaces the `c24746c` build. Next: the
owner's hand test and his 0.9.3 decision.

**Ctrl+S (2026-12-01, owner request after the merge).** Branch fast-forwarded
to `main` `ad76e46` and pushed first. Commits `2270786` (the hook: current
project file, Ctrl+S / Ctrl+Shift+S, one save at a time, project identity;
Save As joins the guards), `cda6ed0` (the `?` list and its note; captures
re-taken, noise only) and `2052309` (a number still being typed is committed
before saving). Tests: 0 of 10 before, 10 of 10 after; the typed-number test
0 of 1 before, 1 of 1 after; R9 pin updated (Save As off the exemptions,
counts unchanged at 55 and 12). On `2052309`: `npm test` 97 files, 1,074 tests passed (1,063 before plus the 11 new ones); build
passed; landing gate passed; `verify:headless` passed (landing suite, then the app suite's 44 scenario/viewport checks), run once. No Rust changed.
One parking line (the Mac `?` list says Ctrl). **STOP: report to the planning
session for the grade; no installer, no merge.**

**Project basics and 0.9.3 (2026-12-01 to 2026-12-02, owner-authorized, not
graded).** Commits `8330348` (hook: unsaved state, New project), `4b99637`
(prompt, title, Ctrl+O/Ctrl+N; a WIP commit), `7db6a63` (Ctrl+S returns focus;
snapshot inside the `try`), `0a1b41d` (window-title permission, headless
scenario, test `7e` through the prompt), `74493e6` (version 0.9.3), plus two
capture commits. On `e7fce68` in a cloud container: `npm test` 98 files, 1,097
tests passed; build passed; `verify:headless` passed (46 app checks, Chromium
158 instead of the pinned build); landing gate passed; `cargo check` passed on
Linux. Not run: Rust tests, the private-song lane, Windows or macOS builds,
the app itself. Parking: the captures came from the cloud container's
browser; no automated test for the snapshot-in-`try` change. Details in the
review note's "Project basics and version 0.9.3" section.
