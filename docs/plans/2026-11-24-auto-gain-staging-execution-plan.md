# Auto gain staging: execution plan

Written by the planning session on 2026-11-24 for an executor that was not in
the planning conversation. It follows the
[Smart Match plan](2026-11-24-smart-match-execution-plan.md), whose work is
built and waiting on the owner's hand test.

**What this is.** A decision-complete plan to make the mastering chain
level-aware: it should limit a song only as much as the chosen loudness needs.
This is the unfinished September "smart drive" work, restarted with a simpler
design and a decision rule fixed in advance.

**Approval.** Dan approved the direction and the product rules below on the
planning session's recommendation. He does not evaluate the technical options
himself. Record it that way, and never tell him "you decided".

**Drift rule.** If this plan contradicts current code or docs, verify reality,
follow reality, and note the discrepancy in the deviation log. Do not improvise
a new decision.

**Plans describe outcomes.** Code structure here is a starting hypothesis. The
decisions, contracts, gates and stop triggers are not.

**Where it runs.** The office Windows PC, in a new worktree cut from
`claude/smart-balance-2e58b2`, on its own branch. Private audio lives only in
the main checkout at `C:\Users\SM - Dan\Documents\GitHub\yes-master` and is
referenced by absolute path. Do not work in, build in, or change the Smart
Match worktree: the owner hand-tests from it.

## The problem, in plain words

Every Style adds a fixed push, however loud the song already is. Then the app
measures the result and turns it up or down to land on the chosen loudness.

- **A loud song** is pushed into the saturation and the limiter, flattened, and
  then turned down. Turning it down does not bring the punch back.
- **A quiet song** is not pushed hard enough, and the final gain stops at the
  ceiling, so it can miss the chosen loudness.

Evidence already in the repo:

- `docs/reviews/2026-09-15-mastering-quality-final-synthesis.md`, section 1.
- `docs/reviews/2026-09-14-dynamics-stage-investigation.md`: on the owner's song
  at −9 LUFS, peak-to-average contrast was 8.95 dB with all stages, 9.42 with
  the compressor off, 11.14 with saturation bypassed, and 10.74 with the limiter
  bypassed. The squash comes mostly from saturation and limiting.
- `docs/reviews/2026-09-14-yes-export-vs-landr.md`: the same export's peaks
  ended at −2.6 dBTP under a −1 dBTP ceiling. That unused 1.6 dB is the
  fingerprint of "flattened, then turned down".
- `docs/reviews/2026-11-24-smart-match-evaluation.md`, gate G6: on loud masters
  the compressor and limiter gave back up to about two thirds of a tone change.

## The design, in plain words

Two automatic gains, which is ordinary gain staging:

1. **Level in.** Before the Style's EQ, compressor and saturation, bring the
   song to the level the Styles were voiced at. Every song then meets the Style
   at the same level, so a Style behaves the same on a quiet mix and a loud
   master.
2. **Limiter drive.** After the Style and just before the limiter, add only as
   much gain as the chosen loudness needs. If the loudness can be reached with
   the peaks under the ceiling, the limiter does nothing.

The existing final loudness landing and peak protection stay as the last,
exact step.

September studied a single gain in front of the whole chain. That forced one
knob to do two jobs: pushing a quiet song to its loudness meant driving the
saturation and compressor hard, which changed the tone
(`docs/reviews/2026-09-16-single-first-development-results.md`). Splitting the
gain is this plan's new hypothesis. Phase A tests it before anything is built
into the product.

## Decisions locked

| # | Decision | Consequence |
| --- | --- | --- |
| A1 | The goal is: use as much limiting as the chosen loudness needs, and no more. | No preset is retuned. No limiter, saturation or compressor algorithm changes. |
| A2 | It ships as a switch in Advanced, **Auto gain staging**, with a Beta tag, off by default. | Off is bit-identical to today. Standard shows no new control and follows the default. Turning it on by default is a later owner decision, after his hand test. |
| A3 | It never refuses loudness. By default it reaches the chosen loudness if that takes no more than the **clean limit** of limiting; otherwise it stops at the clean limit and says what it reached. | A song is never squashed past the clean limit unless the user asks. |
| A4 | Advanced offers **Loudness priority: Clean / Reach target**. "Reach target" goes past the clean limit, with the existing export warnings. | Users can still push a song as hard as they like. Nothing that exists today is removed: input gain, output gain, ceiling and custom targets all stay. |
| A5 | The clean limit is the most the limiter may take off the loudest peak automatically. It starts at 6 dB. | Raising it needs the planning session. |
| A6 | The reference level is anchored to the owner's reference song, `It’s a coat-original-test.wav`: that song's level-in gain is exactly 0 dB. | The Style stages meet that song exactly as they do today. |
| A7 | With no loudness target, in Album mode, or with no usable loudness measurement, the feature is inert. | No new behavior on those paths. |
| A8 | Audition stays responsive, Original/Mastered keeps the playhead, and Volume Match stays audition-only. | Gains are resolved off the audio thread. The callback never waits, allocates or boosts on an unverified value. |
| A9 | Every number shown comes from the computation the audio used. | The frontend never recomputes a gain. |
| A10 | Proof is measured gates with held-back songs, then the owner's ears. | This feature changes how a master sounds when on, so the hand test at the end is required. Do not propose any other listening session. |
| A11 | It must work together with Smart Match and must not change Smart Match's decisions. | Smart Match reads the two songs' tone, which gain does not change. |
| A12 | Mobile apps and the browser try-it get no new control. | Their engines must still build and behave exactly as before. |
| A13 | No public claim, landing page or marketing change. | |
| A14 | No push and no merge without the planning session. | The planning session publishes the branch after each checkpoint it has graded. Nothing merges to `main` without the owner. |
| A15 | It must not depend on, or switch on, any gated system. | `ADAPTIVE_COMPRESSION`, `CONFIDENCE_GATING` and `ALBUM_CHARACTER` stay false. |
| A16 | Checkpoints A and B are graded by the planning session. Checkpoint C is the owner's hand test. | |

### Locked copy

Advanced only. Switch label `Auto gain staging`, tag `Beta`.

| State | Line shown |
| --- | --- |
| Off | `Sets the level for this song automatically, so it is limited only as much as your loudness needs.` |
| On, still measuring | `Measuring this song…` |
| On, no limiting needed | `Level in −3.3 dB · limiter drive 0.0 dB · no limiting needed.` |
| On, limiting | `Level in +2.1 dB · limiter drive +4.5 dB · limiting up to 3.1 dB.` |
| On, stopped at the clean limit | `Reached −11.2 LUFS of −9.0. Going louder needs more than 6 dB of limiting.` |
| On, no loudness target | `Choose a loudness target to use auto gain staging.` |
| On, no usable measurement | `Not enough audio to measure this track.` |
| Album mode (disabled) | `Auto gain staging applies to Track Master, not Album renders.` |

Numbers use one decimal place and a real minus sign. The priority control is
labelled `Loudness priority`, with choices `Clean` and `Reach target`, and is
shown only while the switch is on.

Added 2026-12-08, owner-approved as worded (the review's `product-3`): while
the switch is working (measuring, refining or a settled line) and
`Preview LUFS` is off, a second line under the status line reads
`To compare by ear, turn on Preview LUFS.` It follows the advanced layout
plan's L5: it is drawn when a whole line is left over and is otherwise in the
row's tooltip.

Export receipt line: `Auto gain staging: off`, or
`Auto gain staging: level in −3.3 dB · limiter drive 0.0 dB · limiting 0.0 dB`,
with ` · stopped at the clean limit` appended when that applies.

## The contract

Tests must pin each rule.

1. **Inputs.** The source's integrated loudness and true peak from the app's
   own analysis, the loudness target, the ceiling, the switch, the priority
   choice, and the measured level of the signal just before the limiter. It
   does not read the preset, Intensity, EQ or Smart Match directly; those act
   through the measured pre-limiter signal.
2. **Level in.** `level_in = min(NOMINAL_LUFS − source loudness,
   NOMINAL_PEAK − source peak)`, limited to the existing ±24 dB input range. It
   adds to the Style's own push and to the user's input gain. The peak term
   stops a quiet, very dynamic mix from being pushed until its transients clip
   in the saturation stage.
3. **Limiter drive.** A gain applied after the Style stages and immediately
   before the limiter, chosen so the delivered loudness equals the target.
   - If the target is reachable with the pre-limiter peak under the ceiling,
     the drive is exactly the difference and the limiter stays idle.
   - Otherwise the drive is increased until the target is reached.
4. **Clean limit.** The limiter's load is how far the driven pre-limiter peak
   exceeds the ceiling, in dB. With priority `Clean` the drive stops when that
   load reaches the clean limit. With `Reach target` it does not stop there.
5. **Never above the target.** The resolved drive must not leave the delivered
   loudness above the target by more than the landing tolerance. The existing
   landing trims any small remainder.
6. **Activation.** Active only when the switch is on, a loudness target exists,
   the surface is Track Master, and a usable source measurement exists.
7. **Identity.** Switch off or inert: coefficients and rendered bytes are
   identical to today. The limiter-drive stage is skipped entirely when idle.
8. **Pending.** While a new resolution is in flight during audition, level in
   applies at once (it comes from analysis), and the limiter drive may hold or
   fall but never rises on an unverified value. A pending result is never
   labelled settled.

   *Amended 2026-12-08 (owner: "go with A", the review's `dsp-2`; deviation
   70).* Level in no longer applies at once. While pending, the chain keeps
   the gains it applies now, level in and drive alike, so nothing is heard
   to change; a verified result (the fast estimate under Slice 8, or the
   exact resolution) applies both together. Nothing rises on an unverified
   value, and a pending result is never labelled settled, as before.
9. **Truth.** The readout and receipt report the gains and the limiter load the
   chain used.
10. **Unchanged stages.** The limiter, saturation, compressor, loudness landing
    and peak-protection code paths keep their algorithms and contracts. This
    plan adds gain in front of them; it does not edit them.

### Parameters

| Parameter | Start | You may move it | Planning session needed for |
| --- | --- | --- | --- |
| `NOMINAL_LUFS`, `NOMINAL_PEAK` | The owner's reference song's own analysed loudness and true peak (about −12.3 LUFS and −1.9 dBTP) | Not at all | Any change |
| Clean limit | 6.0 dB | Lower only | Raising |
| Target tolerance when resolving | 0.2 LU | 0.1 to 0.25 LU | Outside that |
| Maximum resolution passes | 4 | 2 to 6 | Outside that |

Tune only on development material. Freeze parameters and record the commit
before any holdout run.

## Test material

Reference everything by absolute path. Commit numbers only. Free-library and
corpus songs may be named; the owner's files appear as anonymous IDs.

| Set | Where | Role |
| --- | --- | --- |
| Free library, 55 finished masters | `private-audio-fixtures\reference-masters\free-cc-2026-11-24\` | Loud, already-mastered input. Keep the existing seeded 41 / 14 split: the 14 are holdout. |
| September corpus, 8 pieces | `test-output\mastering-quality-20260915\` | Development only. September's holdout was used up (`docs/reviews/2026-09-15-drive-prototype-protocol.md`). Includes three quiet, dynamic stem mixes. |
| Owner's songs | `tests for presets\`, `private-audio-fixtures\*.wav` | Development. The reference song anchors A6. |
| Owner's Suno songs | `private-audio-fixtures\suno-set\` | If any are present at Slice 0, split 75 / 25 by content hash. Empty is not a blocker; say so in the report. |
| Owner's unmastered mixes | `private-audio-fixtures\unmastered-mixes\` | Same rule as the Suno set. |

Do not use `private-audio-fixtures\_held-fma-stream-2026-11-24\`.

If fewer than six quiet, dynamic pieces (source loudness below −18 LUFS) are
available across all sets, say so at Checkpoint A. The planning session will
gather more before the holdout run.

## Phase A: prove the design offline

No product behavior changes in this phase. Build a research runner in the style
of `src-tauri/examples/smart_match_evaluation.rs`. September's metric
definitions and tooling are reusable: `scripts/research/`, and the runners kept
on the tags `archive/codex/mastering-quality` and
`archive/codex/mastering-bidirectional-research` (read them with `git show`; do
not merge the tags).

### Slice 0: preflight

- Confirm the audio locations. Record what the two owner folders contain.
- Baseline lanes on the new branch, as in the Smart Match plan's Slice 0. If the
  baseline is red, report and stop.
- Measure the owner's reference song with the app's analysis and record the
  two nominal values.

### Slice 1: three candidates, measured

For every development song, each of the four Standard Styles at default
Intensity, and each Standard loudness (−14, −11, −9 LUFS), render and measure:

- **T, today.** The production chain unchanged.
- **S, turn-down first.** A fallback design. Where today's chain overshoots the
  target and the landing turns it down, move that reduction in front of the
  chain and repeat until the overshoot is within tolerance. It never raises the
  drive.
- **G, two gains.** This plan's design, with priority `Clean`.

For each render record: delivered loudness, true peak, peak-to-loudness ratio,
loudness range, section contrast loss and attack loss as September defined
them, tone-band deviation from the source, mid/side change, the resolved gains,
the limiter load, and the number of full-track renders needed to resolve.

Also record **Style distinctness**: for each song and loudness, the pairwise
distance between the four Standard Styles' outputs, using the distance already
defined for `src-tauri/tests/preset_fingerprint.rs`.

### Decision rule, fixed in advance

Build **G** if all of these hold on the development material:

| # | Condition |
| --- | --- |
| R1 | Where T and G both land within tolerance of the target, G's peak-to-loudness ratio is never more than 0.1 dB below T's. |
| R2 | G lands within tolerance of the target in at least as many cases as T. |
| R3 | Where T's landing turns the result down by 1 dB or more, G's median gain in peak-to-loudness ratio is at least 1.0 dB. |
| R4 | Where T misses the target by more than 0.5 LU, G reaches the target or stops at the clean limit in every case. |
| R5 | On songs louder than −14 LUFS at the source, median Style distinctness under G is at least that under T. |
| R6 | On the owner's reference song, level in is 0.0 dB, and at each loudness G's tone bands are within 0.5 dB of T's. |
| R7 | Every G render is finite and under the ceiling by the existing qualified peak check. |

If G fails R1, R6 or R7 but **S** satisfies R1, R3 and R7, build S instead.
S then covers only the overshoot case, and the quiet-song case is reported as
open. If neither qualifies, stop.

Report every condition with its number, whether or not it passed.

**Amended at Checkpoint A (planning session, 2026-11-24), frozen before any
holdout run.** As written, the rule selected S. The planning session overrode
it and chose G; see "Checkpoint A: graded" in the execution status for the
history and the reasons. From Slice 4 onward the conditions are:

| # | Condition |
| --- | --- |
| R1b | Where T and G both land within tolerance, G's peak-to-loudness ratio is never more than 0.5 dB below T's. |
| R1c | Over the same cases, compare G with T on section contrast change and on the paired-attack median. On each measure, G may be worse than T by more than 0.5 dB in at most 5% of cases, and by more than 1.0 dB in none. |
| R2–R7 | Unchanged. R4 must hold on the development material before the freeze; the maximum resolution passes may rise to 6, or the resolver may step better. |

R1 as written and R1a (G's limiter load never more than 0.1 dB above T's)
are retired. S is dropped and is not built. The clean limit bounds the
limiter's load, so there is no separate load condition.

### Checkpoint A

Stop. Report in plain language: which design the rule selects, each condition
with pass or fail and its number, what G costs in extra renders and seconds on
this PC, the three or four most instructive songs (include a loud master, a
quiet dynamic mix and the owner's reference song), anything that surprised you,
and the deviation log. The planning session grades this and tells you whether
to build.

## Phase B: engine and export

Build the design the rule selected. The slices below describe G; for S, drop
the limiter-drive stage and the clean-limit rules and keep the rest.

### Slice 2: setting and chain

- Add the switch and the priority choice to `AdvancedSettings` with
  `#[serde(default)]`. Absent means off. Follow the forward-compatibility
  finding already recorded in the Smart Match plan's execution status: a
  project that never used the feature must still open in 0.9.2.
- Add level in to the input gain, and a limiter-drive gain immediately before
  the limiter, in `ChainCoeffs` and `MasteringChain`. The drive stage is skipped
  when idle (contract rule 7).
- The resolved gains reach the chain as backend-resolved values, not as wire
  fields the frontend can set.
- **Cache invariant.** Every cache, hash or equality check keyed on settings
  must distinguish the switch, the priority and the resolved gains. Search for
  them all; start at `audio.rs::settings_landing_hash`.
- **Wasm ripple, expected.** Rebuild the try-it engine if tracked sources
  change, as in the Smart Match plan.
- Tests: off identity against the existing goldens, which stay untouched; the
  level-in rule on synthetic levels and peaks; the reference song gives exactly
  0.0 dB; idle drive stage adds no per-sample work; Smart Match's decision is
  unchanged with the switch on.

### Slice 3: resolve and export

- Resolve the limiter drive for an export from a whole-track measurement of the
  signal just before the limiter, then render. Reuse the existing prepared
  measurement path where it is valid
  (`docs/reviews/2026-09-16-preset-and-target-reuse-results.md`).
- The existing landing and final-rate peak protection run unchanged afterward.
  A render that would exceed the ceiling still errors as it does today.
- Receipts carry the digest line and, when the clean limit stopped the drive,
  the delivered loudness against the target.
- Tests: contract rules 3 to 6 on synthetic and real material; the mirror
  invariant for every type that crosses to TypeScript, Kotlin or Swift.
- Verify: Rust lane, slow fixture lane, both bridge lanes, `npm test`,
  `npm run build`, `chain_bench` against a fresh baseline.

### Slice 4: engine evaluation

Re-run the Phase A measurements through the production export path instead of
the research runner, and confirm they agree with Phase A within 0.1 dB on every
recorded number. Then freeze parameters and run the holdout once.

| Gate | Pass condition |
| --- | --- |
| E1 Off identity | Every preset, switch off or inert: coefficients and bytes equal the baseline. No golden file changes. |
| E2 Decision rule holds | R1b, R1c and R2 to R7 hold on the development material through the production path. |
| E3 Holdout | R1b, R1c, R2, R4 and R7 hold on the holdout songs, run once. |
| E4 Clean limit | With priority `Clean` the limiter load never exceeds the clean limit. With `Reach target` the target is reached wherever the ceiling allows it. |
| E5 Never above target | No delivered loudness exceeds the target by more than the tolerance. |
| E6 Smart Match unchanged | With a reference active, Smart Match's corrections are identical with the switch on and off. |
| E7 Performance | `chain_bench` with the switch off is within 2% of baseline; on is at least 95% of off. Report export time against today for a short, a medium and a long song. |
| E8 Safety | Silent, very short, mono, already-clipped and extremely quiet sources never panic, never produce non-finite audio, and resolve to inert or to a bounded gain. |

Write the results to `docs/reviews/<date>-auto-gain-staging-evaluation.md`,
including failures and what the evidence does not establish.

### Checkpoint B

Stop and report as at Checkpoint A, with the gate table. The planning session
grades it.

## Phase C: live audition, interface, documents

### Slice 5: live audition

- Resolve the gains on the existing preview worker, never in the audio
  callback. Extend that worker's result; do not add a second worker.
- Apply contract rule 8. Updates go through the existing coefficient-update
  crossfade.
- Report the time from a settings change to a settled sound, against today's
  time to a settled loudness, on a short, a medium and a long song.
- Tests and probes: allocation-free callback; no deadline misses in the existing
  native callback probes; no rise on a pending value; a superseded resolution is
  discarded; Original/Mastered switching keeps the playhead; Volume Match still
  compares at matched loudness.

### Slice 6: interface

- Advanced only, beside the existing gain controls: the switch, its line from
  the copy table, and the priority control. Leave Standard unchanged.
- The switch is an Advanced edit under `src/lib/standard-managed.ts`, like other
  Advanced values, until the default is flipped.
- Tests: every copy-table state, the hook's pending and superseded paths, album
  disabled state, and new preview scenarios with reachability at both window
  sizes.
- Verify: `npm test`, `npm run build`, `npm run verify:headless`, and
  `npm run verify:landing-assets` (recapture the deterministic captures if the
  gate asks; never touch the owner's plates).

### Slice 7: documents

Update `docs/PRODUCT.md`, `docs/APP_BEHAVIOR.md`, `docs/ARCHITECTURE.md`,
`docs/TESTING.md`, `docs/OPEN_THREADS_AND_DECISIONS.md`, `docs/IDEAS_BACKLOG.md`
and `docs/CHANGELOG.md`. In `CLAUDE.md` and `AGENTS.md`, kept byte-identical,
add: "Auto gain staging ships off by default; do not turn it on by default,
raise its clean limit, or move its reference level without an owner decision."
State only what was verified.

### Checkpoint C

Stop. Report all lanes and gates, the hand test below, and the deviation log.

## Hand test for the owner

To be run from this plan's worktree with `npm run tauri dev`.

1. Load "It’s a coat-original-test.wav". In Advanced, choose Universal and the
   High loudness, and export a master with **Auto gain staging** off.
2. Turn the switch on. The line should settle on values for level in, limiter
   drive and limiting. Play Mastered and flip the switch a few times: the
   loudness should stay the same, and the on version should have more punch.
3. Export again. The receipt should show the same loudness as step 1, a peak
   closer to the ceiling, and the `Auto gain staging:` line.
4. Try each of the four Standard Styles with the switch on, then off. With it
   on, the Styles should be easier to tell apart.
5. Load one of your Suno songs and repeat step 2.
6. If you have a quiet, unmastered mix, load it and pick High. With priority
   `Clean` the line should say what loudness it reached. Switch to
   `Reach target`: it should get louder and the export should warn you.

The part only the owner can judge is whether the on version sounds better.

## Do not touch

- Preset calibration and voicing in `dsp.rs`.
- The limiter, saturation and compressor algorithms, and the loudness landing
  and peak-protection contracts.
- Every `TBD-CALIBRATION` constant and the existing Adapt deadbands and caps in
  `guardrails.rs`.
- The gate statics and their defaults.
- Golden and snapshot references under `src-tauri/tests/golden/`. Never set
  `YES_MASTER_UPDATE_GOLDEN` in this work.
- Smart Match's decision, caps and copy.
- Landing page, release workflows, version numbers, updater configuration.
- Private audio, and the Smart Match worktree.

## Stop and ask

Stop only for these. Otherwise execute without asking.

1. You are not on the office PC, or the test audio is missing.
2. Any golden, snapshot or fingerprint reference would have to change.
3. Switch off is not bit-identical to today.
4. Neither design qualifies under the decision rule.
5. A holdout run fails.
6. A gate can only pass by raising the clean limit, moving the reference level,
   or editing a stage this plan says to leave unchanged.
7. The native callback probes show a deadline miss or an allocation that today's
   build does not.
8. The work would need a preset retune, a gate flip, or a public claim.
9. Push, merge, release, deployment or spending.
10. The worktree contains changes you did not make.

## Deviation log

At every checkpoint, report "where the plan was unclear or wrong and what I did
about it": every judgment call, every plan claim that did not match reality,
every parameter moved and why, and every ripple beyond a slice's stated
footprint. Keep it in an "Execution status" section of this file and in the
evaluation note.

## Parking lot

Not in this plan.

- **Setting Adapt's triggers from real music.** Measured on 2026-11-24 against
  the free library: the "already bright" trigger fired on 0 of 55 songs and the
  "already bassy" trigger on 42 of 55, 34 of them at full strength. That is the
  next plan, kept separate so each change to the sound can be judged alone.
- Turning auto gain staging on by default.
- **The limiter and the final check disagree on bright material**
  (`docs/IDEAS_BACKLOG.md`), together with the two items that share its root
  cause: **a fast estimate for Reach target** and **a faster finite-sinc half
  of the qualified peak meter**, and, from the 2026-11-30 verification fixes,
  **a faster real landing for audition's estimate** and **a predicted
  landing that reads bright material correctly**. One later, separate plan.
- Retuning any preset, or changing the saturation curve (September's item E).
- A deliberate hard-clipping option past the ceiling.
- Auto gain staging in Album mode, on mobile, or in the browser try-it.
- The Adaptive Compressor, confidence gating and album character.
- A DAW plugin.
- Landing page, marketing, pricing or release work.

## Execution status

### Verification fixes: graded by the planning session (2026-11-30)

Passed. The planning session read every source change against its rulings,
checked the evidence files against the report, and ran the Rust suite with
the slow lane itself at `18aaae5` (50 suites, 879 passed, 0 failed, 42
ignored; both real-song tests ran). On the owner's go-ahead it merged the
branch into `claude/advanced-layout-06d0cc` as `a2cad63` and rewrote the
hand test's "What to expect" there. The record, with what it did not
re-run and the judgment calls it accepted, is in the
[Phase C note](../reviews/2026-11-25-auto-gain-staging-phase-c.md#graded-by-the-planning-session-2026-11-30-passed).
The native audio probes and the callback bench stay not run.

### F13: graded by the planning session (2026-12-01)

Passed. An independent audit of `4fef970` found that a song switch through
Original carried the previous song's limiter drive into the next song's
Mastered playback. Fixed in `4180e9f`: one shared track-change step for
both plays, and one struct for everything learned per song. The planning
session read the change and ran the Rust suite with the slow lane itself at
`4180e9f` (50 suites, 880 passed, 0 failed, 42 ignored), then merged the
branch into `claude/advanced-layout-06d0cc` as `0785ce0` on the owner's
go-ahead. The record is in the
[Phase C note](../reviews/2026-11-25-auto-gain-staging-phase-c.md#f13-a-song-switch-through-original-2026-12-01).
No native run; the probes and the callback bench stay not run.

### Verification fixes V1, V2, V6 and V7 (2026-11-30)

**All four engine fixes the 2026-11-30 verification found are done, as ruled
by the planning session; stopped at the checkpoint.** Nothing pushed. The
report is the
[Phase C note's verification-fixes section](../reviews/2026-11-25-auto-gain-staging-phase-c.md#verification-fixes-2026-11-30).

- `2cbded9` V6: no panic when the clean cap falls below −24 dB.
- `9e003f4` V7: the receipt's target whenever the export says the target was
  not reached.
- `80297ec` V1: Reach target delivers its best pass on a peak-check stop, and
  its peak check never fires below the clean cap.
- `2a1e9c6` V2: the fast estimate plays at the settled level (option A).
- `1db6ff9` the planning session's early review: Reach target's progress
  keeps a share for the re-render, and two comments made truthful.
- `e356341` the try-it engine rebuilt (its stamp tracks `types.rs`, where
  V7 changed a doc comment).
- **Lanes:** fmt and clippy with and without the research feature; the Rust
  suite with the slow lane, 878 passed, 0 failed, 42 ignored; 353 of 360 F4
  exports byte-identical to `5d80431`, the 7 others exactly Funkorama's Reach
  target peak-check stops; both mobile bridges; try-it (32); `npm test`
  (1006) and the build. All passed.
- The documents commit: this plan, the Phase C note, APP_BEHAVIOR, PRODUCT,
  ARCHITECTURE, TESTING, IDEAS_BACKLOG, the module comment in
  `gain_staging.rs`, and
  `docs/reviews/evidence/2026-11-30-auto-gain-staging-verification-fixes/`.
- **Open:** the native audio probes and the callback bench (they open an
  audio device and the owner's app was running); the hand test's "What to
  expect" paragraph (the planning session updates it after the merge).

### Checkpoint D: graded by the planning session (2026-11-27)

**Passed. Slice 8 is accepted as reported.** The planning session pushed the
branch at `0c86667`, a fast-forward from `e1dcab8` that started no workflow
run and no deployment; main is untouched. It checked the three evidence
files against the report, the estimate path and the fencing of the research
readings and `finite_upper`, and that `dsp.rs`, `engine.rs`,
`output_protection.rs`, `guardrails.rs` and `smart_match.rs` are unchanged
from `08509ab` and no golden or audio file changed on the branch. It re-ran
`cargo test --lib gain_staging` (17 passed, 5 ignored) and
`--test auto_gain_staging` (29 passed) on `0c86667`.

Rulings:

1. **F2's 7-minute switch-on** (4.41 s against 4.0 s) failed as written by
   0.41 s and is accepted by the planning session.
2. **"The Clean estimate never lands above the exact drive"** holds on the
   measured songs only (+0.25 dB development, +0.23 dB holdout), not by
   construction. Accepted, with that wording kept as it is in the
   documents.
3. **A narrow exception to rule 9, now recorded** (deviation 53 and
   APP_BEHAVIOR's audition paragraph). When the exact drive is within
   0.3 dB of the estimate's, audition keeps playing the estimate's drive
   while the line shows the exact resolution. This is F3 working as
   designed. It applies to audition only, to less than 0.3 dB of limiter
   drive; exports and receipts always use and report the exact gains.

Next: the owner's hand test; the Mac build.

### Checkpoint D (2026-11-27)

**Slice 8 is done as ruled: audition plays a fast estimate for priority
Clean only; Reach target has no estimate.** Nothing pushed or merged. The
report is the
[Phase C note's Slice 8 section](../reviews/2026-11-25-auto-gain-staging-phase-c.md#slice-8-fast-settling-checkpoint-d).

- **The wait, reference song (4:05), office PC:** with Clean, the estimate
  plays 1.40–1.49 s after a settings change and the exact result lands
  16.0–16.8 s after it; with Reach target (a switch from Clean), the exact
  result plays after 7.1 s. Today's switch-off target edit settles in 1.5 s.
- **Gates:** F1 passes on Clean, on development (891 of 900 within 0.5 dB,
  most above +0.25 dB) and on the holdout (228 of 228, +0.23 dB; frozen
  `5d80431`; the holdout's second use, for a different measure). F2 passes
  except the 7-minute switch-on, 4.41 s against 4.0 s, failed as written
  and accepted by the planning session. F3: the exact result replaced the
  estimate (≥ 0.3 dB) on 15 of 900 development and 0 of 228 holdout cases.
  F4: 360 of 360 exports bit-identical to `08509ab`. F5: all Slice 5 probes pass (0 callback allocations, 0 deadline misses in 607 and 754 callbacks with the switch off and on, no rise on a value from other settings, superseded work discarded, playhead kept, Volume Match matched).
- **Lanes on the final code** (`5d80431` plus the documents): fmt; clippy
  with and without the research feature; the Rust suite with the slow lane,
  868 passed, 0 failed, 40 ignored (golden and fingerprint included); both
  mobile bridges (iOS 46 passed, Android 26 passed, the arm64 NDK check);
  try-it rebuilt with no change and its tests; `npm test` 1006 passed; the
  build; `verify:headless` (54 app checks and the landing suite); and
  `verify:landing-assets`. All passed.
- **Product code carries only what ships.** The research readings (4x,
  qualified, verified), `estimate_preview_with`, the 4x meter and
  `peak_meter::finite_upper` exist only in test builds and with the
  research runner's `gain-staging-research` feature; the
  `YES_MASTER_ESTIMATE_PEAK` switch is gone. `peak_meter` changed only by
  additions (84 lines, none removed): the shipped estimate uses
  `lowpass_upper` and `map_ranges_on_budget`; `finite_upper` is research
  only. `output_protection.rs` and `src-tauri/tests/golden/` are untouched
  since the branch began, and the golden tests pass.
- **"Never higher" on Clean:** the clean-limit cap holds by construction
  and is pinned; that the estimate never lands above the exact drive holds
  only on the measured songs (largest +0.25 dB).
- **Open:** the owner's hand test (its waiting wording is updated); the Mac
  build.

### Slice 8: done (`2a27706`, `b06b2b2`, `5d80431`, documents)

- `2a27706`: the callback bench runs the estimate, then the exact result;
  APP_BEHAVIOR's refining line.
- `b06b2b2`: the trade-off research (the readings, the runner's
  `--exact-from`).
- `5d80431` (frozen for the holdout): the shipped design. Clean only via
  `gain_staging::has_estimate`; Reach target returns no estimate and skips
  the level measurement; the research readings behind the feature. Tests:
  Reach target never produces an estimate (wrapper and worker); rule 8
  pending for both priorities; a Clean search never drives past its cap;
  the Clean estimate stops at the clean limit with the export; the bright
  signal restated for the shipped behaviour.
- The documents commit: APP_BEHAVIOR, PRODUCT, ARCHITECTURE, TESTING,
  IDEAS_BACKLOG, OPEN_THREADS, CHANGELOG, this plan (the parking lot joins a
  fast estimate for Reach target and a faster finite-sinc half to the
  limiter-versus-final-check item), the Phase C and evaluation notes, and
  `docs/reviews/evidence/2026-11-27-auto-gain-staging-slice-8/`.

### Slice 8: stopped at the F1/F2 trade-off (2026-11-27; ruled: option 1)

Resumed 2026-11-27 (the pause entry below is history). **No estimate design
found meets both F1 and F2, so Slice 8 stops here, as the ruling asks, for
the planning session to choose.** Nothing pushed or merged. The holdout is
unused; F1's holdout check waits for the chosen design.

- **The checks skipped at the pause** passed after one fix: the try-it
  engine needed rebuilding for the new readout type (`62bccd1`). Rust 865
  passed, `npm test` 1006 passed, the build passed.
- **Why the two gates pull apart.** The export's final check reads the peak
  with both halves of the qualified meter. The lowpass half is cheap and
  equals the full reading on almost all music. The finite-sinc half costs
  about 1.5 s per read of a 4-minute song even on 16 threads, and on very
  bright material it reads higher (1.4–1.9 dB on Funkorama), so the final
  check pulls those masters down further. With Reach target, the export's
  search can then stop early at its no-progress peak check, which an
  estimate that never reads the sinc half cannot see.
- **F1, development material** (75 songs, 1036 cases;
  `docs/reviews/evidence/2026-11-27-auto-gain-staging-slice-8/f1-development.json`):

  | Estimate reading | Within 0.5 dB | Within 1.0 dB | Most above | F1 |
  | --- | --- | --- | --- | --- |
  | 4x true peak | 91.3% | 95.1% | +5.78 dB | fail |
  | Lowpass half | 98.0% | 99.03% | +2.44 dB (one case) | fail |
  | Lowpass, Clean cases only (900) | 99.0% | 99.67% | +0.25 dB | pass |
  | Verified: lowpass, then both halves once on the stopping pass, searching again when they disagree | 100% | 100% | +0.33 dB | pass |

  The one lowpass failure is Funkorama, Clarity, −9 LUFS, Reach target:
  +2.44 dB. Verified searched again on 60 cases (11 songs). A synthetic
  bright signal shows Verified still has a hole: with Reach target the
  export stops early at the peak check on a pass Verified never reads in
  full, and Verified lands about 10 dB above it. Only the qualified reading
  on every pass follows it (a test pins this).
- **F2, native audition** (median of three runs, seconds from the settings
  change to the estimate playing;
  `.../f2-audition.json`):

  | Song (budget) | Lowpass | Verified |
  | --- | --- | --- |
  | Sideways City, 2:13 (2.0 s) | 0.84–1.17 | 1.46–1.88 |
  | Reference song, 4:05 (2.0 s) | 1.36–1.53 | 2.60–3.04 |
  | Unraveling, 7:24 (4.0 s) | 2.22–2.44; switch-on 4.51 | 4.31–4.50; switch-on 6.61 |

  The lowpass estimate misses F2 only at the 7-minute switch-on (three
  search passes). A profile puts the time in the stage capture (0.8 s) and
  about 1.15 s per pass, half of it the lowpass read; result-neutral
  speed-ups would save roughly 0.3 s.
- **Options for the planning session** (my recommendation first):
  1. **Lowpass estimate for Clean only; Reach target keeps today's wait.**
     F1 passes on Clean, and a low peak reading can only make a Clean
     search stop sooner, never higher. F2 passes except the 7-minute
     switch-on (4.51 s against 4.0 s). Needs a ruling on Reach target
     getting no estimate, and on that one F2 miss.
  2. **Verified everywhere** (the committed default now): F1 passes on
     development; F2 fails on the 4- and 7-minute songs; the Reach hole
     above remains.
  3. **Lowpass everywhere:** the fastest; F1 fails on Reach target.
  4. **Speed up the qualified meter's finite-sinc half**, then read both
     halves on every pass. That is peak-meter work, on this plan's
     do-not-touch list, so a separate decision.
- **Built and committed:** `2a27706` (the callback bench runs the estimate,
  then the exact result; APP_BEHAVIOR's refining line), `b06b2b2` (the
  estimate's readings, `peak_meter::finite_upper`, the runner's
  `--exact-from` and the probe switch `YES_MASTER_ESTIMATE_PEAK`).
- **Not done until the choice:** the holdout F1 check, the final F2/F3/F5
  runs on the chosen design, and the remaining documents.

### Paused 2026-11-25 (owner out of usage until Friday)

Paused by the planning session in Slice 8. Nothing pushed or merged.

- **Finished:**
  - The Checkpoint C rulings are recorded (below and in the Phase C note).
  - The owner's listening pack: 16 files and `READ ME.txt` in
    `test-output/auto-gain-staging/listening-pack/` (private). Doors Open
    at High is not a fair pair (A 0.4 dB quieter).
- **Half-done, Slice 8 (committed as work in progress):**
  - Built: the fast estimate (`gain_staging::estimate_preview`: parallel
    chunked stage capture and limiter passes, emulated final check), the
    worker sending the estimate then the exact result, the 0.3 dB refine
    rule (`gain_staging_live::audition_gains`), the `estimated` readout and
    the ` · refining…` line, and the probe's F2 timing.
  - Verified at the WIP commit: `cargo clippy --all-targets` clean;
    `gain_staging_live` tests 7 of 7; `tsc` clean; the affected frontend
    tests (146) pass. **Not run:** the full Rust suite, full `npm test`,
    headless, landing gate, bridges, native probes.
  - **No gate is measured yet.** F1's development run was stopped before a
    song finished. F2–F5 are not measured. The estimate now plays in
    audition when the switch is on, before passing F1.
- **Findings worth keeping:**
  - A 4x true-peak reading is useless on a limited master: it reads the
    limiter's own ceiling (−1.10 dBTP) at any drive.
  - The recorded-lowpass half of the qualified peak meter equals the full
    qualified reading on normal music at a fraction of the cost; the
    estimate uses it (`EstimatePeak::Lowpass`).
  - Funkorama and bright noise are dominated by the sinc half (1.4–1.9 dB
    higher on Funkorama), so the estimate misses the final check's
    pull-down there. On a synthetic bright signal with Reach target it came
    out 10 dB *above* the exact drive. F1 must show how often this happens
    on real songs.
  - On normal songs the estimate matched the exact drive to within 0.3 dB
    in 0.5–2.9 s, against 3.5–24 s for the exact resolution.
- **Partial results** (private, under
  `test-output/auto-gain-staging/slice8/`): `export-hashes-08509ab.json`
  (360 exports made with product code equal to `08509ab`, for F4),
  `research-08509ab.exe`, `f1_analysis.py`, `f4_compare.py`.
- **Next step to resume:** rebuild the runner and run F1 on development:
  `--path production --estimate-check "4x:0,lp:0,lp:0.1,lp:0.25"` (with the
  usual discovery arguments and `--quiet`), then
  `python f1_analysis.py estimate-check.json`. If no variant passes F1,
  try one qualified check on the estimate's last pass and weigh it against
  F2, then report the trade-off as the ruling asks.

Executor: the auto gain staging session, on `claude/auto-gain-staging-bf8b35`,
started 2026-11-24 from `a8231b5`. Nothing pushed or merged by the executor.
Phase A changed no product code; Phases B and C did (see each slice).

### Slice 0: done

- **Machine and audio.** The office Windows PC. Every location in "Test
  material" exists. `private-audio-fixtures\suno-set\` and
  `private-audio-fixtures\unmastered-mixes\` are **empty**, so nothing was
  split.
- **Baseline at `a8231b5`**, recorded in
  `test-output/auto-gain-staging/baseline/`:

  | Lane | Result |
  | --- | --- |
  | `cargo fmt --check` | Clean |
  | `cargo clippy --target-dir target\codex-rc --all-targets -- -D warnings` | Clean |
  | Rust suite with the slow fixture lane (`AMS_RUN_REAL_FIXTURE=1`, `AMS_REAL_FIXTURE_PATH` = `It’s a coat-original-test.wav`) | 48 suites, 796 passed, 0 failed, 35 ignored; the four real-fixture tests ran |
  | `npm ci`; `npm test` | 92 files, 982 passed |
  | `npm run build` | Succeeded |
  | `chain_bench`, release, 7 runs each | Coat (44.1 kHz) median **83.42×** realtime (81.85–83.94); Doors Open (48 kHz) median **91.24×** (87.29–91.43). The binary is kept as `chain_bench-a8231b5.exe` for E7 |

- **Nominal values (A6):** the app's analysis of `It’s a coat-original-test.wav`
  gives **−12.3312845 LUFS** and **−1.882721 dBTP**. Level in for it is
  exactly 0.0 dB.

### Slice 1: done (`ecb9c09`, `682d030`, `bbe56f0`)

The research runner is `src-tauri/examples/auto_gain_staging_research/`,
tested by `src-tauri/tests/auto_gain_staging_research.rs` (13 tests) and
documented in `docs/TESTING.md`. It measured 61 development songs × 4 Styles
× 3 loudnesses × T, S and G: 2,196 delivered masters per run, all finite and
under the ceiling.

The results and the condition table are in
[the Phase A note](../reviews/2026-11-24-auto-gain-staging-phase-a.md), with
numbers-only evidence in
`docs/reviews/evidence/2026-11-24-auto-gain-staging-phase-a/`.

### Checkpoint A

**The rule selects S.** G fails R1 (2 of 594 cases; worst −0.21 dB) and R4
(3 of 126). S satisfies R1, R3 and R7. Stop trigger 4 does not apply, because
S qualifies. Stopped here for the planning session's grade. Phase B has not
started.

| # | G | S |
| --- | --- | --- |
| R1 | Fail: 2 below −0.1 dB, worst −0.210 dB (594 cases) | Pass: worst +0.000 dB |
| R2 | Pass: 674 against T's 594 | Fail: 573 against 594 |
| R3 | Pass: median +2.61 dB (555 cases) | Pass: median +3.57 dB |
| R4 | Fail: 70 reached, 53 stopped at the clean limit, 3 neither (126 cases) | Fail: 0 reached |
| R5 | Pass: 3.93 against 3.58 | Pass: 4.03 against 3.58 |
| R6 | Pass: level in 0.0 dB; largest tone difference 0.364 dB | Fail: 0.897 dB |
| R7 | Pass: 732 of 732 | Pass: 732 of 732 |

Lanes at Checkpoint A (office PC, on the committed runner):

| Lane | Result |
| --- | --- |
| `cargo fmt --check`; `cargo clippy --target-dir target\codex-rc --all-targets -- -D warnings` | Clean |
| `cargo test --target-dir target\codex-rc` | 49 suites, 820 passed, 0 failed, 35 ignored. The 24 new tests are the runner's 13 and the resampler's 11, which its `#[path]` include compiles in a second time |
| `npm test` | 92 files, 982 passed |
| Slow fixture lane, bridges, try-it | Not re-run: no file under `src-tauri/src/` or `src/` changed since the baseline |

For the planning session:

- only 5 quiet, dynamic pieces (below −18 LUFS) were available, one short of
  six;
- the export's final true-peak check, which is today's code, often decides
  the delivered loudness (surprise 1 in the note);
- S re-voices the Styles at low targets and lands on target in 21 fewer cases
  than today (surprises 2 and 3);
- G's cost: about today's time when one limiter pass suffices, plus 1.5–6 s
  for each extra pass; 0.35 extra passes per render across the set.

### Checkpoint A: graded by the planning session

The planning session graded Checkpoint A on 2026-11-24. It checked the
committed evidence against the report and re-ran the runner's tests. In order:

1. **The rule as written selected S.** G failed R1 (2 of 594 cases, worst
   −0.21 dB) and R4 (3 of 126 cases). S satisfied R1, R3 and R7.
2. **The planning session overrode it and chose G.** Its reasons:
   - The fallback clause was the planning session's own mistake. It let S
     qualify without asking whether S keeps the reference song's tone or lands
     on target as often as today. S fails both: R6 at 0.897 dB, and R2 at 573
     against 594. S also cannot help any quiet song.
   - G's two R1 misses are 0.125 and 0.21 dB. They come from level in letting
     the Style act at its designed level on quieter songs, and in both the
     limiter did less than today's. That is the design working as intended,
     measured against a threshold written too tightly.

   This is recorded as an override, not as a pass.
3. **R1a was tried and dropped.** It said G's limiter load is never more than
   0.1 dB above T's where both land within tolerance. On the development data
   it failed in 26 of 594 cases (worst +1.37 dB).
   - All 26 are songs that level in turned down; 19 of them are at −9 LUFS.
   - With less input, the Style's saturation and compressor make less
     density, so the limiter carries more (median load 3.21 dB against 2.74).
   - The result still keeps more dynamics than today on those cases: PLR
     median +0.34 dB, section contrast +0.15 dB, paired attacks +0.36 dB.

   The planning session dropped R1a as the wrong measure: it asked which stage
   does the work rather than judging the result.
4. **R1b and R1c are the frozen conditions** (see "Amended at Checkpoint A"
   under the decision rule). On the development data:
   - **R1b holds.** The worst case is −0.21 dB against a −0.5 dB limit.
   - **R1c holds:**

     | Measure | Worse than T by more than 0.5 dB | By more than 1.0 dB | Worst case |
     | --- | --- | --- | --- |
     | Section contrast change | 2 of 594 (0.34%) | 0 | −0.737 dB (Small Colin – A Winters Fairytale, Tape, −14) |
     | Paired-attack median | 5 of 594 (0.84%) | 0 | −0.602 dB (owner 15b03e81c8, Tape) |

5. **Carried forward:**
   - R4 must hold on the development material before the freeze.
   - S is dropped.
   - The limiter / final-peak-check disagreement is recorded in
     `docs/OPEN_THREADS_AND_DECISIONS.md` and `docs/IDEAS_BACKLOG.md`. The
     limiter and the final check stay on the do-not-touch list.
   - The planning session added `d0554a7` (no preview builds for this branch)
     and published the branch.
   - More quiet, dynamic material is being gathered into
     `private-audio-fixtures\quiet-dynamic-2026-11-24\`, to split 75/25 by
     content hash at Slice 4.

### Deviation log (Slices 0–1)

1. **Branch.** The desktop app cut the worktree branch
   `claude/auto-gain-staging-bf8b35` from `claude/smart-balance-2e58b2` at
   `a8231b5`, as the plan asks ("a new worktree … on its own branch"). Used
   as it is.
2. **Where the runner lives.** The plan says "in the style of
   `smart_match_evaluation.rs`", which is a crate module. This runner is an
   example only (`examples/auto_gain_staging_research/`), and
   `tests/auto_gain_staging_research.rs` compiles its core module into the
   normal suite. Reason: no file under `src/` changes, so Phase A cannot
   change product behavior, and nothing ripples into the phone bridges or the
   try-it engine. The app's resampler is crate-private, so both crates include
   `src/sample_rate.rs` by path, as `tests/realtime_meter.rs` already does.
3. **How the limiter drive is rendered.** A product change was not allowed in
   Phase A, so a render is split in two: the real chain with its limiter
   swapped for a pass-through one (same lookahead, a ceiling of +200 dBFS),
   which captures the exact signal that reaches the limiter, then a real
   `Limiter` built as the chain builds it, fed that signal times the drive.
   - With no drive the split is bit-identical to the production chain. The
     runner checks it on the first 20 s of every song for every Style, the
     tests check it on synthetic music at 44.1 and 48 kHz, and the timing
     mode checks it over whole songs.
   - With a drive, the drive is one f32 multiply immediately before a real
     limiter: the stage Phase B would add.
   - Level in multiplies the chain's input gain (the Style push plus the
     user's input gain). Phase B would add it in dB before one `powf`; the
     two differ by float rounding only. Slice 4 re-runs everything through the
     product and must agree within 0.1 dB.
   - The limiter's two timing constants are private in `dsp.rs`. The runner
     mirrors them (3 ms, 50 ms); the bit-identity check fails if they drift.
4. **Limiter load.** Measured as the limiter's largest gain reduction over the
   delivered render. To cap the drive at the clean limit without trial
   renders, the runner replicates the limiter's own detector (every sample,
   and 1.012 × the four-phase reconstructed peak). A test pins the replica
   against the limiter's measured reduction within 0.01 dB at 0.5, 3 and
   6 dB, and idle just below the threshold.
5. **How G resolves the drive** (contract rules 3–5). The Style stages run
   once and their loudness is measured. The first drive is the difference to
   the target, capped at the clean limit. When the limiter stays idle at that
   drive, this is exactly the contract's "the drive is the difference". Each
   further step adds the remaining delivered shortfall, still capped. A dB of
   drive adds at most a dB through a limiter, and the export's landing never
   leaves a master above the target, so no step overshoots. Resolution stops
   within 0.2 LU below the target, at the clean limit, or after four limiter
   passes. (Run 1 measured loudness before delivery; see entry 16.)
6. **How S resolves.** The plan gives S no pass limit. It uses the same
   tolerance (0.2 LU) and pass limit (4 full renders, T's included). Its
   overshoot is the chain output's loudness at the source rate minus the
   target. When T does not overshoot by more than 0.2 LU, S is T.
7. **What "today" is.** Standard's export as the app sends it: the frontend
   defaults (`useTrackMaster.ts`), Intensity 0.5, Adapt at its default with
   the backend-resolved profile, Volume Match off, then
   `standardExportSettings`: Custom profile, the target, −1 dBTP, 24-bit,
   44.1 kHz. The chain, the 44.1 kHz conversion and the qualified finalizer
   are the export's own functions. The confidence, adaptive-compressor and
   album-character gates are checked off at start-up.
8. **"Within tolerance"** for R1, R2 and R4 is |delivered − target| ≤ 0.2 LU,
   the plan's resolving tolerance, read from the export finalizer's own
   loudness.
9. **Metrics.** September's definitions, at 48 kHz, through the app's own
   resampler rather than scipy's `resample_poly`. They are consistent within
   this study but not numerically identical to September's tables.
10. **Style distinctness.** `preset_fingerprint.rs` defines its distance on
    synthetic fixtures. On real songs the runner uses the same formula and
    weights on: band tilt over the app's six bands (from the Welch spectrum,
    top band closed at 20 kHz), crest (delivered sample peak minus loudness),
    width change, and half-weighted delivered loudness. The THD term needs the
    harness's 1 kHz probe tone and is left out. A song's distinctness at one
    loudness is the mean of the six pairwise distances. R5 compares medians
    over (song, loudness) cases whose source is louder than −14 LUFS.
11. **R6 read strictly:** all four Styles at each loudness on the reference
    song, not only one Style.
12. **Owner material.** `tests for presets\` holds the reference song plus ten
    files mastered from it (four BandLab, three LANDR, three YES exports). The
    plan lists the folder as development material, so all are used.
    - Two files are byte-identical (`YES-compressor-on.wav` and the
      Universal-75 YES export), so 13 owner songs count, not 14.
    - Ten of the 61 songs are therefore the reference song, which could weigh
      the medians toward it. The Phase A note gives R3 and R5 without them as
      context. The graded numbers include them, and leaving them out changes
      no outcome.
13. **Corpus.** All eight September pieces are development, as the plan
    states. The Smart Match runner had treated three as holdout; September's
    holdout was used up. The corpus "coat" piece is the reference song and is
    counted once.
14. **Suno and unmastered folders** were empty at Slice 0, so nothing was
    split.
15. **Nominal values** come from the app's analysis of the reference song,
    full precision. Level in for that song is therefore exactly 0.0 dB, and G
    reuses T's stage pass for it.
16. **Correction after run 1: G now resolves on the delivered loudness.** Run
    1 resolved G on the chain's output loudness at the source rate. It assumed
    the export's landing would only trim a small remainder. That assumption
    was wrong, and it departed from contract rule 3 ("chosen so the delivered
    loudness equals the target").
    - The export's qualified true-peak check often turned G's masters down
      0.2–2.8 dB after the limiter. That one cause made 30 of G's 34 R4
      failures and 59 of its 66 R2 losses.
    - `bbe56f0` puts the 44.1 kHz conversion and the export's finalizer inside
      every resolution pass. That is the graded run.
    - No rule, parameter or product code changed, and the selection is S in
      both runs.
    - Run 1 stays reproducible with `--g-resolve chain-output`. Its condition
      tables are committed beside run 2's summary. T and S are identical, row
      for row, in both runs.
17. **Run 1's provenance.** Its binary was built from the working tree just
    before `ecb9c09`, which differs from it by rustfmt formatting only. Its
    summary records `682d030`, the HEAD when it finished.
18. **Not tried: a higher pass limit.** The plan allows 2–6 passes, and more
    would likely clear G's three R4 cases. The task forbids tuning to make a
    design qualify, and it would not change the R1 result.
19. **Evidence size.** The committed run 2 summary is the runner's output
    with floats rounded to four decimals and written compactly (1.5 MB instead
    of 3.6 MB). It records the SHA-256 of the full-precision file, which stays
    in the private ledger folder.

### R4 before the freeze: the pass limit is 6

The planning session allowed the maximum resolution passes to rise to 6, or
the resolver to step better, as long as R4 holds on the development material
before the freeze.

- The limit is now 6, inside the plan's 2–6 bound. The step itself is
  unchanged: it adds the delivered shortfall, which can never overshoot the
  target or add limiting that is not needed (A1). A larger step could.
- Only two development songs had renders that ran out of passes at 4
  (Funkorama and C. Scott – Determinate). Re-run at 6:
  - all five such renders now reach the target (3) or stop at the clean
    limit (2), so R4 holds;
  - the other 31 G rows on those two songs are unchanged.

  Every other development render resolved in 4 passes or fewer, so the change
  cannot touch it.

### Slices 2 and 3: done (`6901451`)

**Setting (`types.rs`).**

- `AdvancedSettings.auto_gain_staging: Option<{ enabled, priority: clean |
  reach_target }>`. It is omitted when absent, so a project that never used it
  is written exactly as before, and the public 0.9.2 build reads it (the
  Smart Match finding).
- The resolved gains are `AdvancedSettings.gain_staging_resolved`,
  `serde(skip)`, like `source_confidence` and `compression_guards`. The
  frontend can never set them.
- `MasteringSettings::active_gain_staging()` returns them only with the
  switch on, a loudness target, Track Master and finite values (contract rule
  6).

**Chain (`dsp.rs`).**

- Level in is added to the Style push and the user's input gain, in dB, before
  the existing `powf`.
- A limiter-drive multiply sits immediately before the limiter and is skipped
  entirely when idle (rule 7).
- Inert adds nothing, not even `+0.0`, so coefficients and audio are
  bit-identical.
- `process_frame_inplace` is now four inlined calls: the stages, the drive,
  the limiter and the post-limiter stages. This is a pure refactor; the golden
  byte-identity references are untouched.

**Resolution (`gain_staging.rs`, `engine.rs`).**

- Level in reads `analysis::measure_source_level`. The track analysis now
  calls the same function, so the reference song gives exactly 0.0 dB; the
  slow fixture lane pins it on the real file.
- An export with the feature active works like this:
  - the Style stages run once;
  - each pass runs a fresh limiter (built as the chain builds it), the
    post-limiter stages, the export's sample-rate conversion and its qualified
    finalizer;
  - the drive is chosen on the delivered loudness (rule 3), capped at the clean
    limit for Clean, within ±24 dB, and in at most 6 passes;
  - the last pass is the delivered audio, so no extra render.
- A test pins that the delivered audio equals a chain built from the resolved
  gains, bit for bit (rule 9).
- The landing and the final peak protection run unchanged (rule 10).

**Receipt.**

- `RenderedMeasurements` and `ExportReport` gain `auto_gain_staging_digest`
  (the locked line) and `auto_gain_staging_target_lufs` (present only when the
  clean limit stopped the drive).
- Both are omitted when absent. They are mirrored in `bindings.ts`, the wire
  samples, `export-receipt.ts`, Kotlin `WireModels.kt` and Swift
  `NativeMasteringBridge.swift`.

**Cache invariant.**

- `settings_landing_hash` serializes the settings, so it covers the switch and
  the priority. The resolved gains are added explicitly, together with a
  finiteness guard and a regression test.
- The preparation cache keys on coefficient equality, which already includes
  level in and the drive.
- The live audition never resolves gains yet (that is Slice 5). The switch
  without resolved gains is inert there, so audition sounds as today.

**Tests:** `src-tauri/tests/auto_gain_staging.rs` (15) and module tests (3).

Lanes for Slices 2–3 (office PC, on the committed code):

| Lane | Result |
| --- | --- |
| `cargo fmt --check`; `cargo clippy --target-dir target\codex-rc --all-targets -- -D warnings` | Clean |
| Rust suite with the slow fixture lane (`AMS_REAL_FIXTURE_PATH` = `It’s a coat-original-test.wav`) | 50 suites, 851 passed, 0 failed, 35 ignored. The four real-fixture tests and the reference-song level-in test ran; `preset_byte_identity` and `preset_fingerprint` passed with their goldens untouched |
| iPhone bridge (`cargo check --all-targets`; `cargo test`) | 46 passed, 0 failed, 1 ignored |
| Android bridge (`cargo test`; `cargo ndk -t arm64-v8a --platform 29 check`) | 26 passed, 0 failed; the NDK check built |
| Try-it engine (`npm run build:tryit-wasm`; `npx vitest run src/tryit`) | Rebuilt (stamp `66493ff2aeb7`); 32 passed |
| `npm test`; `npm run build` | 92 files, 983 passed; the build (with the type gate) succeeded |

### Slice 4: done (`4a0fd0c`, `998b6bc`)

- **Production path.** The runner's `--path production` renders T and G
  through `engine::mastering_render_to_path` and reads the WAV back.
- **Agreement with Phase A.** Within 0.1 dB on every recorded number over
  1,464 rows:
  - audio measures: worst 0.000005 dB;
  - level in: identical;
  - drive and load: within 0.05 dB, read from the receipt's one decimal.
- **Development run (E2).** Through production, 75 songs and 900 cases,
  binary built at `4a0fd0c`. All of R1b, R1c and R2–R7 hold.
- **Freeze.** Parameters frozen at `998b6bc`: clean limit 6.0 dB, tolerance
  0.2 LU, 6 passes, reference level as in A6. Its measurement code is
  identical to `4a0fd0c`; the diff only adds timing tools and docs.
- **Holdout (E3).** Run once at `998b6bc`, through production, on 19 songs
  (228 cases). R1b, R1c, R2, R4 and R7 hold.
- **Write-up.**
  [The evaluation note](../reviews/2026-11-25-auto-gain-staging-evaluation.md),
  with numbers-only evidence in
  `docs/reviews/evidence/2026-11-25-auto-gain-staging-evaluation/`.

### Checkpoint B

Stopped here for the planning session's grade. Slices 5–7 have not started.

| Gate | Result |
| --- | --- |
| E1 Off identity | Pass |
| E2 Decision rule, development, production path | Pass (R1b, R1c, R2–R7) |
| E3 Holdout, run once | Pass (R1b, R1c, R2, R4, R7) |
| E4 Clean limit | Clean: pass (largest load 6.0 dB). **Reach target: fail as written.** 109 of 136 development and 48 of 50 holdout cases reach the target. Of the 27 development misses, 7 (Funkorama) are blocked by the final peak check; the other 20 reach the target with 7–10 passes in a 12-pass diagnostic, against the frozen 6. |
| E5 Never above target | Pass (0 of 1,314 renders) |
| E6 Smart Match unchanged | Pass (test and 94 songs) |
| E7 Performance | Pass. Off −0.40% and −0.56% against the baseline; on 97.1% and 102.6% of off |
| E8 Safety | Pass |

For the planning session:

- **E4's Reach-target half.** Allowing more passes would go outside the plan's
  2–6. A bigger step for Reach target only would be a resolver change. Either
  is the planning session's call; Clean is unaffected.
- **Funkorama** shows today's limiter / final-check disagreement; it is
  already recorded as its own item.
- **Saved user presets** carry the switch and priority (deviation 21).
- **Mac:** the Swift receipt model change is uncompiled.

Lanes for Slice 4 (on the committed code). The Rust suite, both bridges, the
try-it engine, `npm test` and `npm run build` are the Slices 2–3 runs above;
no product code changed since `6901451`.

| Lane | Result |
| --- | --- |
| `cargo fmt --check`; `cargo clippy --target-dir target\codex-rc --all-targets -- -D warnings` | Clean |
| Runner tests (`tests/auto_gain_staging_research.rs`) | 15 passed (26 with the resampler's included tests) |

### Deviation log (Phase B, Slices 2–4)

20. **Where the resolved gains live.** They sit in a `serde(skip)` field of
    `AdvancedSettings`, the pattern the backend-resolved confidence and
    compressor guards already use. They are applied only through
    `active_gain_staging()`, so a stale value cannot act while the switch is
    off, in Album, or without a target.
21. **Saved user presets carry the switch and the priority.** They are
    ordinary Advanced values like input gain. Smart Match's rule of stripping
    its state from presets (its M12) was specific to Smart Match. The resolved
    gains are never saved. The planning session may want a different rule;
    nothing depends on it yet.
22. **The chain's per-frame function was split** into the stages, the drive,
    the limiter and the post-limiter stages. The plan's starting hypothesis
    was only "a gain immediately before the limiter"; the split lets the export
    run the stages once and the limiter several times without duplicating
    code.
    - It is a refactor with `#[inline(always)]`.
    - The byte-identity goldens pass untouched; E7 measures the cost.
23. **The export renders no extra pass.** The resolver's last pass is the
    delivered audio, so a song that needs one pass costs about what today's
    export costs. A test pins that this audio equals what a chain built from
    the resolved gains produces, bit for bit, through the same conversion and
    finalizer.
24. **Level in is measured from the decoded file at export.** Measuring it
    there, rather than reading the analysis cache, keeps
    `mastering_render_*` usable without the app's profile store (tests,
    runners). It reads the same `ebur128` measurement the analysis reports,
    from the same samples, and costs one extra true-peak pass per export.
    The analysis was refactored to call that one function.
25. **Both gains are bounded to ±24 dB,** level in by contract rule 2 and the
    drive by the same range (E8, "a bounded gain"). This also bounds
    Reach target.
26. **The receipt has two fields.** One is the locked line. The other is the
    target, present only when the clean limit stopped the drive ("the delivered
    loudness against the target"); the delivered loudness is the receipt's
    existing measured loudness.
    - `Auto gain staging: off` appears when the setting exists but is off or
      inert.
    - Nothing appears when the song never used the feature, so receipts and
      the `export_report` golden keep their shape (as Smart Match did).
27. **Wire samples** were refreshed from the `wire_shape` test's own
    generated JSON, after checking that only the new keys differ. The sample
    switches the feature on without resolved gains, so nothing downstream
    changes. `YES_MASTER_UPDATE_GOLDEN` was never set.
28. **Live audition is unchanged until Slice 5.** With the switch on but no
    resolved gains, the live chain is inert.
29. **How Slice 4 renders through production.**
    - T and G go through `engine::mastering_render_to_path` to a scratch WAV
      and are decoded back.
    - T is checked against the research render at the level of 24-bit sample
      codes, with the writer's deterministic dither replayed by
      `DeliveryPcm`.
    - G's drive and load are read from the receipt line, so they come in
      0.1 dB steps. Level in is recomputed exactly with the export's own
      function.
    - T's landing amount, which a receipt does not carry, comes from the
      research render that was just proven identical.
30. **The pass limit is 6** (see "R4 before the freeze").
31. **`chain_bench --auto-gain-staging`** times the chain with level in
    (−2 dB) and an active drive (+1.5 dB) for E7.
32. **The quiet folder's split.** It held 19 pieces with a 19-entry
    `_sources.json` at Slice 4. The 75/25 content-hash split gave 14 to
    development and 5 to the holdout. The pieces are open-licensed, so they
    are named in the evidence, like the library.
    - Their source list is committed as attribution
      (`docs/reviews/evidence/2026-11-25-auto-gain-staging-evaluation/quiet-dynamic-sources.json`),
      with IDs and split; every file's SHA-256 matched it.
    - The set is classical and piano heavy, with no band mixes. That limit is
      stated in the evaluation note.
33. **`--priority reach`** is a diagnostic-only runner option: the research
    path with priority Reach target, used once with `--max-passes 12` on the
    E4 misses. It is part of no gate and changed no frozen parameter.
34. **R6 in the holdout summary reads "fail (0 cases)"** only because the
    reference song is development material. E3 does not include R6.

### Checkpoint B: graded by the planning session

Graded 2026-11-25. Continue to Phase C after three items; still no push or
merge. Each item below was approved on the planning session's
recommendation.

1. **E4, Reach target.** E4 stays recorded as failed as written. Clean keeps
   its never-overshoot step and 6 passes. Reach target only may use a faster
   step, may overshoot, and may run 8 passes. Acceptance, on the 20
   development cases the 12-pass diagnostic reached: within 0.2 LU of the
   target in every one, in at most 8 passes; limiter load no more than 0.5 dB
   above the 12-pass reference's; never above the target after landing (E5).
2. **No-progress stop.** When a pass adds at least 1 dB of drive and the
   delivered loudness rises by less than 0.1 LU, stop. Line: `Reached −11.3
   LUFS of −9.0. This song's peaks stop it going louder under your
   ceiling.` Receipt: ` · stopped by the peak check`.
3. **Pin `Limiter::detector_level`** with a regression across signals, rates
   and channel counts.

Also: report the slowest Reach-target export on the long song and confirm
the export's progress keeps moving across passes; carry the uncompiled Swift
fields to Checkpoint C as an open Mac item; keep the quiet-material limit.

### The three items: done (`5b63cea`)

- **Reach target's step** is a secant through the last two passes, aimed half
  a tolerance under the target, at least the remaining shortfall and at most
  6 dB per pass; at most 8 passes. Clean is unchanged.
- **The no-progress stop** applies to Reach target only (deviation 35).
- **`Limiter::detector_level`** is pinned by
  `the_limiter_level_helper_matches_the_limiters_own_detection`: 4 signals ×
  44.1/48/96 kHz × 1/2/6 channels. A gain putting the detector level exactly
  at the ceiling reduces nothing; 0.1% more reduces about 0.0087 dB; 1 dB
  more reduces about 1 dB. Changing the 1.012 factor to 1.015 fails it.

**E4 re-check, through the production resolver at `5b63cea`**
(`docs/reviews/evidence/2026-11-25-auto-gain-staging-evaluation/reach-target-recheck.json`):

| | Result |
| --- | --- |
| The 20 acceptance cases | **19 of 20 meet every condition.** All 20 land within 0.2 LU (worst −9.17 for −9.0), all in 4 passes, none above the target. **One fails the load condition:** Small Colin – All On Me, Universal, −9: 10.66 dB of limiting against the reference's 10.07 dB, 0.59 dB more where 0.5 dB is allowed. It landed at −9.06 LUFS where the reference stopped at −9.20; the last 0.14 LU cost the extra limiting. Not tuned. |
| Development, 136 cases (where Clean stopped) | 129 within 0.2 LU (was 109). 7 stopped by the peak check, all Funkorama. 0 above the target. Passes: 2 (12), 3 (76), 4 (46), 5 (1), 6 (1). |
| Holdout, 50 cases | 50 within 0.2 LU (was 48). 0 stopped by the peak check. 0 above the target. Passes: 2 (3), 3 (28), 4 (19). |

E4 as written stays failed. Under the amended acceptance it fails on one case
by 0.09 dB; that is for the planning session.

**The slowest Reach-target export on the long song** (Scott Buckley –
Unraveling, 7:24, Universal, single thread): 21.6 s at −9 LUFS against 9.6 s
with the switch off; 11.5–11.7 s at −14 and −11. Progress rose monotonically
to 100% with 49–61 updates and advanced on every pass; its longest pause was
3.4 s, inside a pass, while that pass's conversion and final check ran.

### Slice 5: done

- Resolution on the existing preview worker, before its Volume Match and
  landing measurements, with the export's own resolution
  (`gain_staging::resolve_preview`, pinned bit-identical to the export).
- Rule 8: level in from the analysis (stored in the profile store) applies at
  once; the drive holds what the chain plays and never rises on an
  unverified value; the line reads "Measuring this song…" until it settles.
- Updates go through the existing coefficient crossfade; superseded work is
  cancelled, never stored and never shown.
- Time to a settled sound, office PC (Universal, Intensity 0.75):

| Song | Today, target edit | Switch on | Target edit, on | Already resolved |
| --- | --- | --- | --- | --- |
| Sideways City (2:13) | 0.89–0.96 s | 10.7 s | 8.1–8.2 s | 0.13 s |
| Reference song (4:05) | 1.42–1.44 s | 15.4 s | 14.8–14.9 s | 0.19 s |
| Unraveling (7:24) | 2.37–2.38 s | 42.6 s | 26.6–27.2 s | 0.12 s |

- Probes: 0 callback allocations through the crossfade; 0 deadline misses
  off and on (606 / 607 callbacks; the device granted 480–1056 frames for
  256 requested); Original/Mastered keeps the playhead (≤ 0.01 s); Volume
  Match within 1 LU of the source with the resolved chain.

### Slice 6: done

- Advanced Controls card, under the knobs: the switch with its Beta tag, the
  locked line (including the peak-check line) and `Loudness priority` while
  on. Standard unchanged; Album shows it disabled.
- An Advanced edit under `standard-managed.ts` while on; the card's reset,
  Reset all and the return to Standard turn it off.
- `npm run verify:headless` passed with two new scenarios at both window
  sizes. The landing gate asked for new scripted captures, retaken with
  `npm run capture:landing`; the owner's plates were not touched.

### Slice 7: done

`PRODUCT`, `APP_BEHAVIOR`, `ARCHITECTURE`, `TESTING`, `OPEN_THREADS`,
`IDEAS_BACKLOG`, `CHANGELOG`, and the line in `CLAUDE.md` and `AGENTS.md`
(byte-identical). Phase C note:
`docs/reviews/2026-11-25-auto-gain-staging-phase-c.md`.

### Checkpoint C

Stopped here for the owner's hand test (in the Phase C note and above).
Nothing pushed or merged.

Commits on top of `5b63cea` (Checkpoint B's three items):

- `560a7a2`: the E4 re-check evidence and the Reach-target export timing;
- `97a2854`: Slice 5, live audition;
- `6586a1b`: Slice 6, the interface;
- `01be25b`: the scripted landing captures;
- the commit carrying the Phase C note: Slice 7, the documents.

Lanes (this PC):

| Lane | Result |
| --- | --- |
| `cargo fmt --check`; `cargo clippy --target-dir target\codex-rc --all-targets -- -D warnings` | Clean |
| `cargo test --target-dir target\codex-rc`, slow fixture lane on the reference song (`AMS_RUN_REAL_FIXTURE=1`, `AMS_REAL_FIXTURE_PATH`) | 863 passed, 0 failed, 36 ignored (the opt-in native and private probes) |
| iPhone bridge: `cargo check --all-targets`, `cargo test` | Clean; 46 passed |
| Android bridge: `cargo test`, `cargo ndk -t arm64-v8a --platform 29 check` | 26 passed; clean |
| Try-it engine: `npm run build:tryit-wasm`, `npx vitest run src/tryit` | Rebuilt; 32 passed |
| `npm test` | 1,005 passed (94 files) |
| `npm run build` | Pass |
| `npm run verify:headless` | Pass: 54 scenario/viewport checks, including the two new ones |
| `npm run verify:landing-assets` | Pass, after `npm run capture:landing` retook the three scripted captures (the owner's plates untouched) |
| Native, opt-in, muted | `mastering_quality_auto_gain_staging_live` on 3 songs; `mastering_quality_streaming_callback_bench` off and on |

Open:

- **E4 under the amended acceptance:** one of 20 cases, 0.09 dB over the
  load condition. The planning session's call.
- **Audition settling time** (above). Ideas recorded in
  `docs/IDEAS_BACKLOG.md`; none tried.
- **Mac:** the Swift receipt model's two optional fields are uncompiled.
- **The quiet material** is classical and piano heavy; nothing establishes
  how G treats a typical unmastered band mix.

### Checkpoint C: graded by the planning session

Graded 2026-11-25: the build is accepted, with two more pieces of work before
the owner's hand test. Approved on the planning session's recommendation:

- **E4's one case** (Small Colin – All On Me, Universal, −9, 0.59 dB more
  limiting than the 12-pass reference) is **failed as written by 0.09 dB and
  accepted by the planning session**: it landed 0.14 LU closer to the target
  than the reference did, and that cost the extra limiting.
- **Audition settling time** needs work before the owner listens in the app,
  because a sound that shifts 15 seconds after each tweak makes tuning by ear
  confusing. That is Slice 8.
- **First, a listening pack**: Universal at default Intensity, the reference
  song and three of the owner's songs, Medium and High, switch off and on
  (Clean), through the production export, kept private.
- **Slice 8, fast settling:** a fast estimate of the limiter drive first, then
  the exact resolution, on the existing preview worker. Rule 8 is amended for
  this slice only: an estimate that has passed gate F1 may raise the drive in
  audition; a value left over from different settings still may not. Exports
  never use the estimate. Gates F1–F5; F1 is checked once on the holdout (its
  second use, for a different measure). If F1 and F2 cannot both be met, stop
  and report the best trade-off.

### Deviation log (Checkpoint B items and Phase C)

35. **The no-progress stop applies to Reach target only.** Clean was frozen
    by the Checkpoint B grade, and Clean already stops at the clean limit, so
    a Clean search never adds 1 dB without progress before stopping there.
36. **Reach target's step** is a secant through the last two passes, its
    slope clamped to 0.1–1, aimed at the target minus half the tolerance, and
    clamped between the remaining shortfall and 6 dB (or the shortfall when
    that is larger). The first pass, and Clean, are unchanged.
37. **The level in audition plays while pending** comes from the analysis,
    newly stored in the profile store at analysis time. The resolution itself
    measures the decoded file once per song, exactly as the export does
    (deviation 24), so the settled gains equal the export's.
38. **A readout command and a status event were added,** beyond the plan's
    "extend the worker's result": `auto_gain_staging_readout` resolves the
    selected song when it is not playing, so the line has something true to
    show, and `auto-gain-staging:status` carries the loaded song's live line,
    edge-triggered like the landing status. Both share the one permit and the
    one cache with the worker.
39. **Preparing the preview level also resolves** when the switch is on, so
    the prepared landing is measured on the chain audition will play.
40. **Switching off keeps `{enabled: false, priority}`** in the settings, so
    the receipt reads `Auto gain staging: off` and the priority survives;
    Standard's reset and the card's reset clear it.
41. **The row reuses Smart Match's look** through shared CSS selectors, with
    its own class names so nothing that looks for Smart Match's switch can
    match it.
42. **Test support beyond the slice's files:** three App test fakes gained
    the hook's new view (as they did for Smart Match), and one reset-payload
    expectation gained `auto_gain_staging: null`.
43. **Runner options:** `--reach-check` (the E4 re-check) and
    `--timing-reach` (Reach-target export timing with the progress trace).
44. **Native probe and bench variant (test-only):**
    `mastering_quality_auto_gain_staging_live`, and
    `YES_MASTER_CALLBACK_AUTO_GAIN_STAGING=1` for the callback bench.
45. **Audition settling time was reported, not optimized.** The plan asks for
    the report; speeding it up would change how audition resolves and is
    recorded for the planning session.

### Deviation log (Slice 8)

46. **The estimate's peak reading.** A 4x true peak reads the limiter's own
    ceiling on a limited master, so the estimate reads the qualified
    meter's lowpass half instead (`peak_meter::lowpass_upper`, a new
    read-only helper over the existing filter).
47. **The trade-off stop.** Neither the lowpass reading (F1 fails on Reach
    target) nor a once-verified reading (F2 fails) met both gates; Slice 8
    stopped and the planning session chose Clean only. The verified and
    qualified readings stay as research behind the feature.
48. **A Cargo feature, `gain-staging-research`,** keeps the research
    readings out of release builds while the runner can still measure them.
    The runner's `shipped` reading needs no feature.
49. **Runner options:** `--estimate-check` (`shipped`, and research readings
    with margins), `--exact-from` (reuse prior exact results; the export
    path is pinned bit-identical), `--export-hashes`, and the earlier
    `--listening-pack`.
50. **F2 is timed from the backend command** (the native probe's
    `update_chain`); the interface's 180 ms debounce comes before it. One
    trade-off run on Sideways City reached the song's end before the probe
    finished and was re-run.
51. **The bright-signal test asserts the research readings' overshoot**
    (more than 1.5 dB above the exact drive) as the recorded reason Reach
    target has no estimate; a fix to that root cause would update it.
52. **The Clean-limit pin is two tests:** the search's cap by construction
    (`a_clean_search_never_drives_past_its_cap`), and on a signal where the
    clean limit binds, the estimate stopping there within 0.01 dB of the
    export.
53. **Rule 9 has a narrow audition exception (F3).** When the exact drive
    is less than 0.3 dB from the estimate's, with the same level in,
    audition keeps playing the estimate's drive so nothing audible changes,
    while the line shows the exact resolution. It applies to audition only,
    to less than 0.3 dB of limiter drive. Exports and receipts always use
    and report the exact gains. Recorded at the planning session's grading.

### Deviation log (verification fixes, 2026-11-30)

54. **V6: the cap is held in the drive's range.** `DriveSearch::new` clamps
    the cap to ±24 dB, and `first_drive` uses `max`/`min`. A cap that is not
    a number means no cap; the pure test found that case (a first drive of
    +51 dB) beyond the tester's repro. Such a song stops at −24 dB of drive,
    labelled reached or "stopped at the clean limit" though its limiting
    there exceeds 6 dB: going louder does need more than the clean limit,
    and the receipt shows the limiting as it is. Judgment call, existing
    copy.
55. **V7: one threshold.** The inline 0.25 LU of the export's
    `target_not_reached` check is now `exports::TARGET_NOT_REACHED_LU`, used
    by both, and the engine passes the receipt's own sanitized loudness, so
    the two compare the same value. The hand-written comment on the field in
    `src/bindings.ts` is now out of date (interface branch).
56. **V1: "within 0.1 LU" is read as "less than 0.1 LU quieter"**, the
    no-progress rule's own measure of "no louder".
57. **V1: render again rather than keep buffers.** A peak-check stop never
    delivers its last pass, so the export renders the delivered pass once
    more (bit-identical; no extra memory, one more pass, about a fifth of
    such an export's time). Audition needs only the gains and the loudness
    and skips that render. Debug builds assert the render equals the
    recorded pass bit for bit; the slow-lane Funkorama pin exercised that
    on three real renders, and the release-build development run's 7
    renders equalled their recorded passes.
58. **V1, ruling 2: the mechanism is the planning session's hypothesis**, a
    peak-check floor at the material's clean cap. It is not a guarantee by
    construction. It holds on curves with dips (a pure test), on all 136
    development Reach target cases (lowest +0.035 LU against Clean) and on
    the real Funkorama clip. `ExportOutcome` gains `history` and
    `delivered_pass`; the runner gains `--pass-history 1`.
59. **The Slice 8 bright-signal test is restated** (deviation 51 expected
    it). With the floor, the synthetic signal at −9 now reaches the target,
    where its peak check used to fire at a dip below the clean cap; its
    cheap research readings now land more than 1.5 dB below the exact drive.
    At −6 it still stops by the peak check, past the clean limit, with the
    lowpass reading more than 1.5 dB above.
60. **V2, as ruled by the planning session (option A):** play the estimate
    at once with its predicted landing, then its chain's real landing as
    soon as it is measured; within 0.3 dB of the settled level from that
    moment with `Preview LUFS` on, from the first moment with `Volume Match`
    on, and zero step at settle when audition keeps the estimate's gains.
61. **V2 timing, as ruled by the planning session after the correction.** My
    first estimate of about 1.5 s for the real landing was wrong: it renders
    the whole song again and reads both peak meters. Measured in the release
    build on the reference song: real level applied at 7.7–7.8 s, exact
    numbers at 13.1–13.3 s (before V2: 6.5–8.6 s), settled at 13.9–14.6 s
    (before: 13.5–15.2 s); in the dev profile about 8 s of predicted level.
    Accepted: the predicted-level window (up to 1.7 dB loud on bright
    material for that whole window), and the later exact numbers.
62. **V2 condition 2: sequential.** Alongside the exact search the landing
    slowed it from 4.4 to 7.4 s (release build, reference song), so the
    landing runs before the search, as ruled.
63. **V2: the prediction never boosts.** The development run found the
    uncapped rule boosting (at most +0.066 dB) on 117 cases where the real
    landing did not, against condition 1. The prediction is now capped at
    0 dB: the real landing's boosts were at most +0.065 dB, so the error
    distribution is unchanged (867, 883 and 892 of 900 within 0.1, 0.3 and
    0.5 dB), and the predicted level is never louder than with
    `Preview LUFS` off.
64. **V2: where the exact result replaces the estimate, the level can still
    move at settle.** On 8 of 900 development cases, all where the drives
    differ by 0.3 dB or more (F3's refine), the settled level differs from
    the estimate's real level by 0.31–1.00 dB, because the chain itself
    changes. The amended acceptance holds on the other 892.
65. **V2: the prediction is held apart from the measurements**, in a
    one-slot store keyed by the settings it was made for, cleared with the
    landing caches; the line stays "Measuring preview level…" while it
    plays. Its split between the chain's landing and the device stage
    mirrors `measure_for_device`, with no device-rate correction yet.
66. **V2: the test that pinned the estimate as "never measured" now pins the
    new contract**, as the ruling asked.
67. **The runner gains `--landing-check 1`.** It reuses F1's exact gains for
    Clean, which these fixes leave unchanged (the V1 run matched all 900).
68. **Reach target's progress keeps a share for the re-render** (planning
    session review, item 2). Its passes each take 0.6/9 of the bar instead of
    0.6/8, so a peak-check stop on the last allowed pass (reachable: Oomph at
    −9 on Funkorama used 6 passes) no longer reads 100% during the render.
    Clean's progress is unchanged.
69. **Which V2 figure to quote** (review, item 3): 883 of 900 within 0.3 dB,
    the shipped prediction against the real preview landing of the
    estimate's own chain. The earlier "891 of 900 and 228 of 228" was a
    proxy from the F1 runs (predicted against exact delivered loudness).
    By song: 66 of 75 within 0.1 dB in every case; only Funkorama is more
    than 0.5 dB loud before the real level lands (up to 1.71 dB); Komiku
    (0.43 dB) and Titus 12 (0.34 dB) are the other two above 0.3 dB.
70. **Rule 8 amended, and the audition caches keyed by the chain that plays
    (2026-12-08; the 2026-12-08 review's `dsp-2`, owner: "go with A but lets
    follow up immediately with everything else").** The first switch-on
    stepped the level before anything was measured, on every song whose
    level in is not 0: rule 8 applied level in at once with no drive, and
    the landing, device and Volume Match caches, keyed by the raw settings
    hash, missed for a chain that had not changed, so the "never carry a
    boost into unmeasured settings" rule dropped the landing boost that was
    playing. Measured on the office PC (Universal 0.75, Custom, ceiling -1,
    at -9 and -14): +1.23 dB on "Doors Open" (level in +2.16 dB), -1.27 dB
    on `funk.wav` (level in -1.96 dB), 0.00 on the reference song (level in
    0, which is why its tests could not see it), and +2.70 dB (`Preview
    LUFS` on) or +3.60 dB (off) on a quiet synthetic song. Now 0.00 in every
    case: the pending chain is, to the coefficient, the chain that was
    playing, with the measurements already made for it. Level in and the
    drive arrive together with the fast estimate (Clean) or the exact
    result (Reach target). Unchanged and still as documented: on Reach
    target with `Preview LUFS` on, the exact result plays for a few seconds
    with only the attenuating part of the old landing until its own landing
    is measured. Tests:
    `the_first_switch_on_changes_nothing_until_a_verified_result` and, in
    the fixture lane, `a_real_song_switches_on_without_a_level_step`.
71. **The one permit: who waits for it (2026-12-08; the review's `perf-5`,
    `perf-3` and `rob-1`).** Entry 38 has the readout command and the worker
    share one permit and one cache. Three refinements, none of which changes
    a gain or a measurement. The readout command reads an answer that is
    already in the cache without the permit; the cache remembers the
    decoded sample rate of each file version it has resolved, so that read
    needs no decode either. The frontend does not send the readout command
    while the selected song's live line reads measuring or refining, and
    sends it once that line has settled or gone; a request already running
    for the same settings is left to finish, and one whose settings changed
    is stopped. The worker releases the permit before its final message.
    Measured: the line's wait behind another job 0.8 to 1.3 s before, 0.00 s
    now (`speed_ticket_waits`). Tests:
    `the_advanced_line_reads_a_resolved_answer_while_the_permit_is_held`,
    `the_worker_releases_the_permit_before_it_reports_finished`, and the
    hook's "the line's request and the live line (perf-3)".
72. **The exact search's set-up uses more than one core, and a Reach target
    search keeps the pass it delivers (2026-12-08; the review's `perf-4`).**
    Nothing a search computes changes. The stage capture runs the EQ on the
    calling thread and the dynamics stages one block behind on a helper
    (`MasteringChain::process_stages_offline`, the split `main`'s offline
    renderer uses). The stages' loudness is read beside the limiter's
    detector level, and that scan is split across the offline budget with
    every frame reading its true history (`Limiter::detector_level_in`),
    unlike the estimate's overlap split, which is not exact and is left as
    it is. On Reach target, where a peak-check stop delivers its best pass
    and not its last (V1), the search keeps one finished delivery, the one
    such a stop would choose at that moment, up to 256 MiB
    (`KeptDelivery`), and delivers it without the second render that V1
    added; a larger delivery, or another pass, is rendered again. The
    progress share reserved for that render (`pass_progress_span`) is then
    crossed in one step at the end. Measured: about 4.1 s to about 3.5 s for
    the exact search on two 4-minute songs; 11.65 s to 9.47 s for a Reach
    target export of `funk.wav` at -9 with the pass kept.
73. **The receipt's target is decided from the delivered file (2026-12-08;
    audit F11).** `auto_gain_staging_target_lufs` was set from the loudness
    before encoding, while the receipt's loudness and the export's
    `target_not_reached` check use the delivered file's. It is now set again
    after the delivered file is measured. For a WAV it is the value already
    set. Test: `a_lossy_exports_receipt_is_judged_on_the_delivered_loudness`.
74. **The estimate's chunks are cut the same way on every machine
    (2026-12-08; audit F09).** Slice 8 split the estimate's work into as
    many chunks as it had worker threads at that moment, so its result
    followed the core count and whatever else borrowed from the shared
    budget. The chunked loudness reading is what moved (each chunk's meter
    starts without the history of the one before); the stage capture moved
    in the last bits; the limiter pass and the detector scan did not move
    on the test signals. The layout is now fixed: as many chunks as the
    largest worker budget makes, fewer for a short song
    (`peak_meter::map_fixed_ranges_on_budget`), run on as many threads as
    the budget gives. That is the layout a full-budget machine made, the
    one the estimate was evaluated with, so the committed evaluation
    figures stand. Measured before the fix, budgets 1 to 16, three real
    songs at -9, -11 and -14: the drive identical in eight cases, a range
    of 0.23 dB in the ninth (`funk.wav` at -11). The cost: on a small
    machine every pass now pays fifteen two-second warm-ups. Tests:
    `the_estimate_is_the_same_at_every_worker_budget`,
    `the_estimates_chunked_work_does_not_depend_on_the_budget`.
75. **An exact result nothing has played arrives with its level
    (2026-12-08).** With `Preview LUFS` on, the worker sent an exact
    resolution at once and the measured landing of its chain seconds later;
    the new gains played meanwhile with only the attenuating part of the
    previous chain's landing. For a result no estimate has been playing
    (Reach target; Clean when the resolution was already cached) the worker
    now sends one message with the resolution, the landing, the device
    correction and Volume Match. Rule 8 covers the wait: the chain that was
    playing keeps playing and the line reads `Measuring`. With an estimate
    playing nothing changes (V2). Test:
    `an_exact_result_nothing_played_arrives_with_its_level`.
76. **The tabs' heading is visible and the tabs are renamed on screen
    (2026-12-11, owner: option A of the follow-ups' decision brief, 6a).**
    The copy table's `Loudness priority`, `Clean` and `Reach target` become
    the visible heading "If it can't get this loud cleanly:" and the tabs
    `Stay clean` and `Push to target`. The priority values, the engine, the
    receipt's stop phrases and this plan keep Clean and Reach target. It
    replaces the layout plan's L4 (the heading was the group's accessible
    name only). The tabs' padding is tighter and their names do not wrap,
    so at 1360x740 the status line keeps the two lines it had.
77. **A third stop sentence (2026-12-11, owner: 6d; verification item V7).**
    When the delivered loudness is more than the export's
    `TARGET_NOT_REACHED_LU` (0.25 LU) under the target and neither stop flag
    is set, the line reads `Reached X LUFS of Y. This is as close as auto
    gain staging gets on this song.` and the receipt adds the same sentence
    under its line.
78. **An advisory export note for heavy Reach target limiting (2026-12-11,
    owner: 6e; verification item V13).** Export check
    `reach_target_heavy_limiting`, level Info: "Reach target limited this
    song by up to 9.4 dB to get to -9.0 LUFS. Check it by ear. Clean stops
    at 6 dB." It fires when the priority is Reach target and the receipt
    line's own limiting figure is over the clean limit
    (`gain_staging::receipt_limiting_db` reads it back from the line, so the
    note never quotes another number).
