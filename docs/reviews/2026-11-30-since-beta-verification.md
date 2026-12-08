# Verification of everything added since the 0.9.2 beta

Date: 2026-11-30. Tested tip: `claude/advanced-layout-06d0cc` at `1f55b21`
(Smart Match, auto gain staging and the Advanced layout relocation, stacked).
Released baseline: `origin/main` at `ebee875`.

The owner asked for an independent check before his listening pass: is what
he is about to listen to implemented properly?

## Bottom line

- **The default paths are sound.** With both features off, exports are
  byte-identical to the released 0.9.2 engine. With auto gain staging on and
  priority `Clean`, every export contract held in about 1,000 renders.
- **Four real defects were found and confirmed.** None changes the default
  sound or a default export. Three of them touch the owner's hand test
  (V1 to V3).
- **Nine smaller defects and twelve notes** are listed below. None changes
  exported audio on a path the interface can reach today.
- **Status of the fixes** (the owner approved starting them on 2026-11-30):
  the interface fixes (V3, V5, V8 to V11) and the engine fixes (V1, V2, V6,
  V7) are done, graded and together on `claude/advanced-layout-06d0cc`
  from merge `a2cad63`. V4, V12, V13 and the reason sentence for V7 wait
  on owner decisions. See [Fixes](#fixes).
- **One defect was missed, and found on 2026-12-01.** An independent audit
  found that a song switch through Original carried the previous song's
  limiter drive into the next song's Mastered playback (F13). It is fixed
  and on the branch from merge `0785ce0`. See
  [the Phase C note](2026-11-25-auto-gain-staging-phase-c.md#f13-a-song-switch-through-original-2026-12-01).
- **A correction to this note's baseline.** `ebee875` is `origin/main`. The
  release tag `yes-master-v0.9.2-manual-10` is `6b3c7bb`, twelve commits
  earlier. The engine source differs between them by five lines (a lint
  cleanup in `peak_meter/tail_moments.rs` and `spectrum.rs`), so "identical
  to the released engine" here means identical to `ebee875`.

## How it was tested

Five Opus testers, one per area, each told to run the features and try to
break them. Every finding rated important was handed to a second agent told
to reproduce it or knock it down. The planning session then read the code
behind each confirmed finding.

| Area | Existing suites | Extra experiments | Held |
| --- | --- | --- | --- |
| Smart Match engine and export | all pass | 14 | 11 |
| Auto gain staging, export | all pass | 10 (about 850 renders) | 8 |
| Auto gain staging, live audition | all pass | 7 | 6 |
| Interface, saved settings, resets | 1059 of 1059; headless lane 82 checks | 21 | 14 |
| Real songs end to end | all pass | 13 (about 85 exports) | 9 |

The end-to-end tester built the released 0.9.2 engine from a scratch copy
and measured every exported file with two independent meters (ffmpeg's
ebur128 and pyloudnorm with an 8x true-peak meter).

Testers were read-only. Their probes were untracked files, deleted
afterwards; all three worktrees are clean except the known line-ending
noise in the gain staging worktree's `src-tauri/Cargo.toml`.

## What held

- **Off is the released sound.** New build with both switches off against
  the 0.9.2 engine: byte-identical on all 13 comparisons.
- **Smart Match is inert when it should be.** Exports were byte-identical
  with no reference, switched off, at 0%, matched to the song itself, and
  inside the dead zone, for three Styles, with auto gain staging on, and in
  Album renders.
- **Smart Match does what it says at the default EQ layout.** The EQ
  delivers the decided moves within 0.02 dB from 16 kHz to 192 kHz sample
  rates. The receipt always equals the decision. Saved projects reload the
  reference bit for bit. No boost into a missing band in 136 real-song
  pairs.
- **Auto gain staging's export contracts.** Delivered loudness never went
  above the target. `Clean` never limited more than 6.0 dB. No true peak
  passed the ceiling. Every export matched, bit for bit, a chain built from
  the reported gains. Volume Match never changed an export. A cancelled
  export left no file.
- **Audition and export agree.** They resolve the same gains bit for bit in
  160 encoding, profile and sample-rate cases. The fast estimate never
  landed above the exact drive (worst +0.005 dB in 108 cases).
- **Interface state.** Locked copy matches byte for byte. Reset all,
  undo/redo, the Equalizer reset and the return to Standard behave as the
  contracts say. Save and reopen restores the reference, the switch and the
  amount. Album disables both controls. The layout gates R1 to R3 equal
  main's numbers in all 13 states at all four sizes.

## Confirmed defects

Each was reproduced by a second agent and checked against the code by the
planning session.

### V1. Reach target delivers its worst pass when the peak check stops it

**Fixed** in `80297ec`: on that stop the export keeps its best pass, and the
stop cannot fire below the song's clean cap. Funkorama at -11 now delivers
-11.51 LUFS with 11.6 dB of limiting. What follows describes the defect as
found.

Important. Priority `Reach target` only, on bright material.

When a pass adds at least 1 dB of drive and gains less than 0.1 LU, the
search stops (`DriveSearch::after_pass`). `render_with_level` then delivers
that same pass: the one that just failed the test.

| Funkorama, full song | Delivered today | A pass it had already made |
| --- | --- | --- |
| Target -11 | -11.70 LUFS, 15.6 dB limiting | -11.51 LUFS, 11.6 dB limiting |
| Target -9 | -11.77 LUFS, 20.2 dB limiting | -11.59 LUFS, 14.2 dB limiting |

On a 60 s clip the stop fired at a dip in the loudness curve, so Reach
target ended quieter than `Clean` (-12.89 against -12.59 LUFS) while the
line said the song's peaks were the limit. More drive did reach -12.11.

This breaks decision A1 ("as much limiting as the chosen loudness needs, and
no more") and, on the clip, A4. The Checkpoint B ruling said "stop" without
saying which pass to keep, and the evidence file recorded only the final
pass, so the planning session never saw the better one. Found
independently by two testers.

Code: `src-tauri/src/gain_staging.rs`, `after_pass` and the `Err(stop)` arm
of `render_with_level`. The preview resolver has the same arm.

### V2. The fast estimate plays with a stale preview level

**Fixed** in `2a1e9c6`: the estimate plays at once at a predicted level,
then at its measured level, and nothing steps when the exact result agrees
(0.000 dB on the reference song). What follows describes the defect as
found.

Important. Audition only; exports are unaffected. Needs `Preview LUFS` or
`Volume Match` on.

The estimate is sent to the audio thread with no landing, device or Volume
Match gain (`audio.rs`, the `Estimated` message). The audio thread keeps the
previous chain's attenuation until the exact result and its measurement
arrive. So the first time the switch goes on for a given combination of
settings, audition plays quiet, then steps back up when the exact result
lands.

| Reference song, `Preview LUFS` on | Plays for about 16 s | Then |
| --- | --- | --- |
| Target -9 | -11.05 LUFS | -9.00 LUFS (+2.05 dB step) |
| Target -11 | -15.05 LUFS | -11.00 LUFS (+4.05 dB step) |

Flips after the first use the caches and settle in under 0.2 s with no
step. Slice 8 exists to stop a sound that shifts about 15 s after a change,
so this defeats its purpose whenever the preview level is on. `APP_BEHAVIOR`
says "nothing audible changes" when the exact result agrees with the
estimate; that is false in this case.

### V3. The export receipt never shows the auto gain staging line

**Fixed** in `d7aa3d3` on `claude/advanced-layout-06d0cc`: the card shows the
render's line verbatim after the Smart Match line, and `Reached … LUFS of ….`
under it when the drive stopped short of the target.

Important. The engine writes the line and the wire carries it;
`ExportReceiptCard.tsx` never renders `auto_gain_staging_digest` or
`auto_gain_staging_target_lufs`. A `Clean` export that stopped at -12.2 LUFS
for a -9 request shows a green "Export complete" and "Mastering target
Custom" with no sign that it fell short. `APP_BEHAVIOR`, `PRODUCT` and hand
test step 3 all promise the line. A gap between Slice 3 (data) and Slice 6
(interface).

### V4. With two EQ bands dragged together, Smart Match reports more than the EQ does

Minor (downgraded from important by the second agent). With the Mid band
dragged to 3 kHz, or High-mid to 2 kHz, and a gap of about 6 dB or more,
the line and receipt report the decided move (for example 4.0 dB) while the
EQ delivers about 2.2 dB. The direction is always right. Default band
positions are exact, and moving any other band, or any band by 25%, made no
difference. The plan asked only for the right sign on moved bands;
`PRODUCT.md` says without qualification that the texts report what the
chain used.

## Smaller defects

One tester each; not double-checked by a second agent. V5 and V6 were
confirmed by reading the code.

| # | What | Where | Status |
| --- | --- | --- | --- |
| V5 | `Clean` / `Reach target` are announced as radio buttons, but Space plays the song and the arrow keys move the playhead. Enter and click work. | `AutoGainStagingRow.tsx`, the global key handlers | Fixed, `24e5d8d` |
| V6 | A panic in `DriveSearch::first_drive` when the clean cap falls below -24 dB (`clamp` with min above max). Needs a `Custom` preset with very high input gain, which the interface cannot create today; a hand-made or old project could. The audition estimate shares the code. | `gain_staging.rs` | Fixed, `2cbded9` |
| V7 | The search can run out of passes, or hit the +24 dB drive bound, short of the target with nothing on the line or the receipt saying so. Seen on 60 s clips and at -6 only. The separate "target not reached" check still fires. | `gain_staging.rs`, `auto-gain-staging.ts` | Fixed in part, `9e003f4`: the receipt shows the target. A reason sentence is an owner decision |
| V8 | A reference pick still being measured when the user switches to Album is saved into the hidden Album settings instead of the song. | `useTrackMaster.ts`, the pick's apply step | Fixed, `8d9f232` |
| V9 | For a moment after switching Smart Match back on, raising the amount from 0, or returning from Album, the line says "Already close… Nothing to change." | `smart-match.ts`, `smartMatchView` | Fixed, `8d207c6` |
| V10 | A failed gain staging readout leaves the previous settings' line labelled settled. | `useTrackMaster.ts`, the readout effect | Fixed, `981d191` |
| V11 | At 1720 to 1920 wide and 820 tall, the gain staging status line is hidden entirely while on (the text stays in the tooltip). Deviation log entry 5 said that only happens below the supported sizes. | layout | Fixed, `d3e7a55` |
| V12 | The "never boost what the track lacks" rule fails when four or more of the six bands are empty (bass-only stems). The boost landed on content 80 dB down. | `smart_match.rs`, `below_typical_db` |  |
| V13 | Heavy Reach target limiting raises no export warning unless the result is louder than -8 LUFS. Hand test step 6 promises a warning. | `exports.rs` thresholds |  |

## Notes: by design, or already known

- A file with sound only above 16 kHz, or only DC, is accepted as a
  reference with meaningless numbers. No real music file came close.
- The Smart Match receipt names the three largest moves only (locked copy).
- With `Clean` at -6, an already-loud master can come out quieter than with
  the switch off (-6.44 against -6.00). Level in takes the push off the
  saturation, so the limiter has more to do. By design (A1, A3).
- With the switch on at -9, exports land at -9.05 to -9.09, inside the
  0.2 LU tolerance and never above the target. Off lands at -9.00.
- MP3 exports with the switch on show the lossy-peak advisory more often,
  because the PCM peaks sit at the ceiling more often.
- The estimate took 3 to 8 s, not 1.4 s, with a -3 ceiling, a quiet
  source, or a -6 target. Measured on a busy machine; low confidence.
- A reference pick cannot be cancelled or replaced while it is measuring.
  (That a pick on one song cancelled a pending pick on another, and that a
  pick landing after its track was removed left settings in the saved
  project, were both fixed with V8.)
- The Match amount box takes 0 to 1 beside a percentage label, the same
  convention as Adapt Strength.
- The bindings drift gate does not cover the gain staging readout or status
  types. They match today, by reading.
- On extreme mismatches the delivered Smart Match change follows the
  decided moves only approximately (up to 1.5 dB on solo harpsichord toward
  a band mix). The Checkpoint B caption already says so.
- On bright material the app's peak meter reads about 1.6 dB above
  independent true-peak meters, so landings stop early. This is 0.9.2
  behaviour and the parked limiter-versus-final-check item.

## Corrections to the owner's hand test

The hand test in the
[Phase C note](2026-11-25-auto-gain-staging-phase-c.md#hand-test-for-the-owner)
was wrong in three places as first written. With the fixes merged
(`a2cad63`), two corrections still apply and two are closed. The hand test
itself now says the same.

- **Step 2 needs `Preview LUFS` on. Still applies.** It is the checkbox in
  the track header, beside the Original / Mastered switch and
  `Volume Match`, and it is off each time the app starts.
  Without it, the switch-off version plays about 2 dB louder than the
  switch-on version on the reference song at High, so "off" will simply
  sound bigger. With it on, both play at the target.
- **Step 2, first flip. Closed by V2.** The dip of about 2 dB for about
  16 s is gone: on the reference song the level does not move at all when
  the switch goes on. The line still shows ` · refining…` until the exact
  numbers arrive; there is no need to wait for it before comparing.
- **Step 3. Closed by V3.** The receipt shows the `Auto gain staging:`
  line. The loudness may read -9.1 against -9.0.
- **Step 6. Still applies.** A warning appears only when the result is
  louder than -8 LUFS (V13).

## Fixes

The owner approved starting the fixes on 2026-11-30. The rulings below are
the planning session's, made on its own recommendation.

### Interface, on `claude/advanced-layout-06d0cc`: done and graded

Commits `d7aa3d3` to `f247158`, one per fix. Graded by the planning session
on 2026-11-30: it read every source change, viewed the V11 screenshots and
re-ran `npm test` itself (96 files, 1077 passed). The executor reports
`npm run build`, the landing-assets gate (after the recapture it asked for)
and `npm run verify:headless` (94 checks) passing. Nothing under `src-tauri`
and neither `bindings.ts` nor `wire-samples.json` changed.

| Fix | Ruling | Result |
| --- | --- | --- |
| V3 | Show the render's line verbatim after the Smart Match line. No line for a song whose settings never carried the switch. When the export stopped short, a second line `Reached −12.2 LUFS of −9.0.`, the first sentence of the locked stop lines. | Done. The engine already leaves the field off for a song that never had the switch. Component tests only: no browser or native export has shown the line on screen yet. |
| V5 | Standard radio group: one Tab stop, the arrows choose and move focus, Space chooses, and none of those keys reach the transport. | Done. The compressor-mode tabs keep main's pattern (parking lot). |
| V8 | A pick lands in its own song's Track settings whatever mode is showing, never the Album settings. Dropped if the song is gone. A pick on one song does not cancel another's. | Done. |
| V9 | A held readout from switched off, an amount of 0 or Album is not a result for the current settings. Show the existing waiting line. | Done. Standard's Smart Match row had the same flash and is fixed by the same change. |
| V10 | After a failed readout, show the existing "no usable measurement" line, never the old numbers. | Done. |
| V11 | One line of the status at every console size, with the deck, rail and workspace unchanged. | Done, with a judgment call the planning session accepts: at 1700 px wide and up, from 820 to 959 px tall, Advanced's `LOUDNESS TARGET` label and the loudness number share one header row and the number is a size smaller. Outside that band nothing changes. Main cuts the Intensity caption and the Tone Shape values at 1760×820 too; that is recorded as pre-existing and left alone. |

### Engine, on `claude/auto-gain-staging-bf8b35`: done and graded

Commits `2cbded9` to `18aaae5`, merged into the layout branch as `a2cad63`
on the owner's go-ahead. The full report, with every table, is the
[Verification fixes section of the Phase C note](2026-11-25-auto-gain-staging-phase-c.md#verification-fixes-2026-11-30).

Graded by the planning session on 2026-11-30: it read every source change
against the rulings and the evidence files against the report, and ran the
Rust suite with the slow lane itself at `18aaae5` (50 suites, 879 passed,
0 failed, 42 ignored; the reference-song and Funkorama tests ran). The
export comparison, the development runs, the mobile bridges, fmt, clippy
and the timings stand on the executor's report. The callback bench and the
native audio probes were not run; the audio callback itself is unchanged.

| Fix | Ruling | Result |
| --- | --- | --- |
| V1 | On a peak-check stop, deliver the loudest pass already rendered, and among passes within 0.1 LU of it the one with the least drive. Reach target never ends more than 0.1 LU below what `Clean` reaches on the same settings. Only that stop changes which pass is delivered. The frozen search parameters stay. Evidence records every pass. | Done, `80297ec`. The stop cannot fire below the song's clean cap. Of 1,036 development cases, 1,029 are identical to before; the 7 that changed are Funkorama's peak-check stops, now with 2.1 to 6.0 dB less limiting. Reach target's lowest margin over `Clean` is +0.035 LU. Such an export renders its chosen pass once more (about a fifth longer). |
| V2 | Option A of three the executor put forward: the estimate plays at once at a level predicted from its own reading, then its chain's real level is measured and applied before the exact search. No step at settle when the exact result agrees. No extra work when no preview level is in use. Rejected: holding the estimate until its level is measured, the prediction alone, and measuring alongside the exact search (it slowed the search from 4.4 to 7.4 s). | Done, `2a1e9c6`. Reference song: predicted, measured and settled levels all at the target, step 0.000 dB, Volume Match identical throughout. 900 development `Clean` cases: the prediction is within 0.3 dB of the measured level on 883. See the costs below. |
| V6 | No panic for any settings, pinned by a test. | Done, `2cbded9`. The three repro settings export, stop at -24 dB of drive, and still equal the chain built from the reported gains bit for bit. |
| V7 | Partial on purpose: the receipt carries the target whenever the delivered loudness is short of it by more than the existing "target not reached" threshold. No sentence gives the reason, and the Advanced line is unchanged. | Done, `9e003f4`. One shared threshold, 0.25 LU, so the card shows `Reached … LUFS of ….` exactly when the export's own check fires. |

**The costs of V2, as measured** (the planning session first quoted "about
1.5 s" for the measured level; that came from a cached case and was wrong):

- **Timing with `Preview LUFS` on,** reference song, release build: the
  estimate plays at 1.1 to 1.2 s, its measured level is applied at 7.7 to
  7.8 s, the exact numbers arrive at 13.1 to 13.3 s (6.5 to 8.6 s before
  the fix) and the sound is settled at 13.9 to 14.6 s (13.5 to 15.2 s
  before). On a 7-minute song the exact numbers arrive at 34 to 43 s
  (19 to 24 s before).
- **With no preview level in use,** timing is unchanged.
- **Bright songs can start loud.** Until the measured level is applied the
  prediction is up to 1.7 dB loud on Funkorama, and 0.3 to 0.4 dB on two
  more of the 75 development songs. 66 songs are within 0.1 dB. It is never
  louder than the same chain with `Preview LUFS` off.
- **Eight of 900 cases still shift at settle,** by 0.31 to 1.00 dB, where
  the exact result replaces the estimate's gains. That is the refine step
  itself, without the dip in front of it.
- A faster or bright-correct preview level is parked with the
  limiter-versus-final-check item.

**Judgment calls the planning session accepts:** the prediction is capped
at 0 dB (uncapped it boosted by up to 0.066 dB where the real level does
not); the try-it engine was rebuilt and committed because a doc comment in
`types.rs` changed its stamp; the debug assertions that the re-rendered
pass equals the recorded one stay (they held on the real-song tests).

**A known limit:** with V6's hand-made settings the line can read "stopped
at the clean limit" while showing more than 6 dB of limiting. The drive
stopped at its -24 dB bound, already past the clean limit.

### Left for the owner, each a wording or taste decision

- **V4.** Report the move the EQ realized, or add one sentence to the docs.
- **V7.** A reason sentence for a search that runs out short of the target.
- **V12.** Whether bass-only material needs its own rule.
- **V13.** Whether heavy Reach target limiting should raise a warning. It
  needs new copy.
- **V6's label.** Whether a drive stopped at its -24 dB bound needs its
  own words. Hand-made settings only; the interface cannot create them.
