# Smart features review: speed, DSP math, bloat and the feature itself (2026-12-08)

Owner request, 2026-12-08: "send out a small dynamic work flow and report on
the yes master smart features. look for optimization, bloat, dsp logic/math,
basically anything that could make it run smoother, adding quality, adding
performance... and honestly the overall feature. don't just look for what i
asked necessarily."

**What was reviewed:** branch `claude/loving-raman-8a1bf0` at `926442c` (Smart
Match, Auto gain staging and the Advanced layout, merged with all of `main`;
the build installed on the office PC).

**How:** a read-only workflow of eight agents. Four reviewers each covered
one area: DSP math, speed and smoothness, bloat and robustness, and the
feature as a product. Each reviewer's findings then went to an independent
checker, told to disprove each one against the code. After that I checked
the top findings in the code myself. Every finding below has an ID (for
example `dsp-2`); the full evidence, with file and line references, is in
the workflow record of the session that wrote this note.

**What was not done:** nothing was built, run, timed or listened to. Every
time and dB figure below is an estimate from the code and the recorded
evidence unless it says "measured".

## Bottom line

- **Nothing found loses work or makes a wrong master in ordinary use.**
  "Off means off" still holds: with both features off, exports are
  bit-identical to `main`. Of the 26 findings, all but one survived the
  checker in whole or in part (the other was already on the release list).
  Most were rated lower than the reviewer first rated them.
- **One thing to fix before release (small):** the first time you switch
  Auto gain staging on for a song, the level can jump for a second or more
  before it settles (`dsp-2`). Every test and the hand test so far used "It's
  a coat", the one song where this cannot show.
- **The best free win is speed.** With the gain staging switch on, exports
  and the `refining…` wait redo work the app has already finished. Four
  fixes would leave the sound and the exported files bit-for-bit identical.
- **The biggest open sound question (your ears):** Smart Match measures the
  gap against your raw mix, and the Style then adds its own EQ on top. With
  a strong Style it can overshoot the reference. This was a recorded design
  choice (M14), not a bug.
- **The most valuable next feature:** also measure the reference's
  loudness. Today only its tone is matched, and loudness is the first thing
  anyone hears when comparing two songs.

## Two additions to today's hand test

1. **Flip Auto gain staging on with an ordinary mix too**, not only "It's a
   coat". Expect a short level jump on the first flip before it settles.
   That is `dsp-2`. Later flips of the same song come from memory and should
   be smooth.
2. **Don't open and save a smart-feature project in public 0.9.4** (for
   example on the home PC). The older build silently drops the reference,
   the amount and the gain staging switch when it saves (`rob-2`). This
   stops mattering once every machine runs the release that has the
   features.

## 1. Fix before release

**Done 2026-12-08** (owner: "go with A but lets follow up immediately with
everything else"): `dsp-2` and both copy lines below, with the re-bounce fix.
The step was measured (1.2 to 1.3 dB on two real songs, 2.7 to 3.6 dB on a
quiet synthetic one) and is now 0.00 dB. See
[2026-12-08-smart-features-fix-set.md](2026-12-08-smart-features-fix-set.md).

| ID | What you'd notice | Why | Fix |
| --- | --- | --- | --- |
| `dsp-2` | The first switch-on of Auto gain staging on a song: the sound jumps louder (mix with headroom) or quieter (hot mix) for about a second, or many seconds on `Reach target` or a long, quiet song, then settles. That is exactly the A/B moment. Audition only; exports are untouched. | While no measured answer exists, the app applies the song's "level in" at once but keeps the old limiter drive and drops any boost from the preview level (`gain_staging_live.rs:290-316`, `audio.rs:2011-2013`). On "It's a coat", level in is exactly 0 by design, so the test `the_reference_song_switches_on_without_a_level_step` cannot see it. No other song is tested. Size is estimated from the formula (roughly 1.5 to 4 dB) and not measured. | Small. Hold the previous gains, level in included, until the fast estimate arrives, then apply level in and drive together. Add a regression on a song whose level in is not 0, and measure the step once before and after. |

Two one-line copy additions. They are your wording calls, and both are
cheap:

- `product-3`: with Preview LUFS off (how the app starts), the gain staging
  "off" version plays about 2 dB louder (measured in the 2026-11-30
  verification), so flipping by ear is unfair to the feature. Nothing in the
  app says so. Suggested line under the switch while it is on: "To compare by
  ear, turn on Preview LUFS."
- `product-2`: in Standard, Smart Match sits under "3 · Loudness" with "Pick
  a song you want this track to sit next to", but it matches tone only (only
  the Advanced card says so). Suggested line: "Matches tone. Loudness stays
  at your Loudness choice."

## 2. Free speed: the sound and the files stay identical

Think of these like render-cache misses: the app renders something it
already has on disk.

**Done 2026-12-08:** `perf-1` and `perf-2` (step 1), `perf-5`, `perf-3`
and `rob-1` (step 2), then `perf-4` (step 3), measured, in
[2026-12-08-followups.md](2026-12-08-followups.md). The sizes below were
estimates; the measured ones are there (`perf-4` came to about half a
second, not one). One difference from the row below:
the Advanced line's request is skipped while the live chain is busy on the
song (measuring or refining), not for the whole time it plays Mastered, and
is made once the live line has settled. Skipped throughout, the line would
have read "Measuring this song…" for a moment on every switch to Original.

| ID | What changes | Size (estimated) |
| --- | --- | --- |
| `perf-1` | **An export with gain staging on redoes the whole drive search** that audition has usually just finished, and it skips `main`'s faster three-lane render. Reuse the cached exact answer (the cache is keyed by file, modification time and settings) and fall through to the normal renderer. Existing tests already pin that this gives the same file. | A switch-on export as fast as a switch-off one whenever the line already shows its numbers. That is the common case in Advanced; from Standard the stored format can differ, and a miss falls back to today's path. It also removes the known one-second Cancel delay on that path. |
| `perf-2` | **After each edit the same loudness landing is measured two or three times.** The background "prepare" job's "already done?" check can never match while the switch is on, because the settings it compares are never equal. | About 0.8 to 1.5 s of wasted whole-song work per edit on a 4-minute song (the gap between `exact numbers` and `settled` in `v2-timing.json`). Two extra full measurements on songs over about 7 minutes. |
| `perf-4` | **The exact `refining…` search does its set-up on one core:** the Style stages, the limiter-level scan and a loudness read. `main` already has proven bit-identical ways to split that work across cores. `Reach target` also renders its delivered pass twice. | About 1 s off a 4.4 s exact search on a 4-minute song, and one whole pass off some `Reach target` exports. |
| `perf-3`, `perf-5`, `rob-1` | **One "worker ticket" for all heavy background jobs.** It is like one render slot: a background prefetch holds it, and the fast estimate for what you're hearing waits behind it. The Advanced line also waits for the ticket just to read an answer that is already cached. | The song you just selected can play at the wrong level for several seconds instead of about one. The line can say "Measuring this song…" for about 9 s instead of about 4.4 s. Fixes: check the cache before waiting for the ticket; skip the Advanced line's request while that song plays Mastered; release the ticket before the "finished" message. |
| `perf-6` (known) | The known "waits not re-timed" item is likely worse on laptops. Every trial pass ends with the true-peak check, which gets 16 threads here and about 2 on a 4-core laptop. | Re-time with the speed bench under 4- and 8-core pins before release; `perf-1` to `perf-4` are the cheapest cuts. |

## 3. Sound quality questions: these change the sound, so they need your ears

- **`product-1`: Smart Match and the Style don't know about each other.**
  Smart Match measures "reference minus raw mix", closes half of that gap,
  and the Style's EQ goes on top. In video terms, it's like shot-matching the
  log footage to a reference and then putting your LUT over the match. With
  Oomph (a big bass lift) and a bass-heavy reference, the master can end up
  with more low end than the reference, while the screen says "added 2.0 dB
  of deep bass". With Universal, the match is smaller than the screen
  implies. Confirmed in `smart_match.rs:190-202` and `:654-658`. Options:
  (A) say it in the copy ("Your Style still applies on top"); (B) measure the
  gap against the predicted master instead (reverses decision M14 and
  changes the sound); (C) a hybrid that never lets Smart Match undo the
  Style's direction by more than a set amount.
- **`dsp-3`: gain staging sets its level from the single loudest peak.** For
  most unmastered mixes, "level in" means "put the loudest peak at -1.9
  dBTP", and the Clean limit is also read from the loudest peak. It's like
  setting a clip's exposure from one specular glint: one stray click can
  give about 5 dB less drive into the Style and make Clean stop early ("Reached
  -11.2 of -9.0"). The evaluation itself says typical unmastered band mixes,
  the app's main input, were never tested (your unmastered folder was
  empty). Before gain staging ever becomes default-on: try three to five
  real unmastered mixes, one with an isolated loud transient. A possible fix
  is robust statistics (for example the 99.9th percentile of short-block
  peaks instead of the single maximum); it would need your decision on A5 and
  rule 2.
- **`dsp-4`: a reference from another genre mostly hits the caps.** In the
  committed cross-genre run, 20 of 25 pairs showed the "partial" notice, with
  a median of four bands moved by 1 dB or more. The reviewer's synthetic test
  also suggests the key of the bass line leaks into the bass and low-mid
  numbers (unverified in the repo). Another master of the same song works
  well (0.4 to 1.0 dB moves, all in the right direction). Option: scale the
  amount down when the reference is very different, so a far-off reference
  gets a gentle overall tilt instead of capped zig-zags.
- **`dsp-5` (minor): the "air" move lands mostly above 12 kHz** and keeps
  going past 16 kHz, where the meter stops looking, so it can sound hyped
  rather than airy. Small, and the dB figures are unverified.

## 4. Product: what would make it better

The product reviewer's verdict, which I agree with: both features are
carefully built and honest. **Smart Match is the stronger product**: anyone
understands "pick a song you like", it settles in under a second and costs
almost nothing to run. **Auto gain staging is a good engine idea with an
engineer's label**: a Beta switch, Advanced only, turned off on the way back
to Standard, with "Level in · limiter drive · limiting" readouts and two
unlabelled tabs.

In order of value:

1. **Measure the reference's loudness** (`product-2`): one extra meter pass
   on audio that is already decoded. Show "Your reference: -8.3 LUFS",
   point Standard at the nearest Loudness chip, and offer "Use reference
   loudness" in Advanced. Exports stay unchanged unless the user picks it.
2. **"Use this reference for every song"** plus a recent-references list
   (`product-6`). A reference is only a name and six numbers, so reuse is
   free; today an EP means a file dialog per song.
3. **Strength in Standard** (`product-7`): at the fixed 50%, a same-genre
   reference moves less than 1 dB, so "nothing changed" is a likely first
   reaction. Say "at half strength" in the line, or offer Light / Half / Full
   chips like Intensity.
4. **Auto gain staging should end up invisible** (`product-4`): already the
   plan of record (A2, "turning it on by default is a later owner
   decision"). Meanwhile, show its one-sentence explanation as visible text
   (today it is hover-only) and give the tabs a visible heading in musician
   words, for example "If it can't get this loud cleanly: Stay clean / Push to
   target".
5. **Clearer warnings** (`product-5`): "the match is partial" appears exactly
   when a band moved as far as Smart Match allows. "Some bands moved as far as
   Smart Match allows (up to 4 dB). Check it by ear." says that more plainly.
   Also mark bands where the safety rule cancelled a boost; today the strip
   shows "Gap 6.0, Closed 0.0" with no reason.

## 5. Housekeeping: no user effect

- `bloat-1`: two research tools (about 3,000 lines: the old Smart Balance
  reference measurer and the Smart Match evaluation runner) are compiled
  into the engine on desktop, iPhone and Android. The installer is very
  likely no bigger, because the linker drops uncalled code; the cost is
  build time and tidiness. Put them behind a cargo feature like
  `gain-staging-research`. Of the 115k added lines, 88k are documents and
  evidence JSON, and none of that ships. Two leftovers can go:
  `MasteringChain::apply_limiter_drive` (no caller) and the `.ags-controls`
  CSS rule (unused).
- `arch-1`: gain staging carries its own copy of the export renderer and two
  near-copies of its "try a drive, measure, adjust" loop. Each change also
  re-renders the Style stages, even when only the target or Clean/Reach
  changed, which cannot affect that part. Post-release cleanup; `perf-1`
  and `perf-4` take the speed part of it.
- `arch-2`: a few constants and phrase tables live in both Rust and
  TypeScript, with no test that they match (the default amount, refusal
  reasons, the 6 dB figure, the band-naming rule). A small test in the style
  of the existing band-edge test would pin them.
- `arch-3`: the feature state sits inside the app's largest files
  (`useTrackMaster.ts` 4,168 lines, `audio.rs` 7,056). Extract
  `useSmartMatch` and `useAutoGainStaging` hooks when the features next
  change.

## What this review adds to the known release list

- **The bounce-over row reaches the export through Smart Match** (`dsp-1`).
  The release list describes the stale analysis after bouncing a new mix over
  the same file as a playback-only gain staging issue. Smart Match also
  reads that stored analysis, and the export uses it, so an export after an
  in-place re-bounce applies moves computed for the old mix: up to -4 / +3
  dB per band, larger than Adapt's trims. Confirmed:
  `profile_store.get(&track_id)` at `engine.rs:814-818`, with no path or
  modification time in the store. The fix is the one already written down:
  stamp the analysis with path and modification time and re-analyse when
  they change. **The row's open question matters more now: do you bounce
  fixed mixes over the same file while the project is open?** If yes, my
  recommendation moves it to block.
  **Fixed 2026-12-08** (owner: "Yes, fix it first"), the export side
  included: [2026-12-08-rebounce-fix.md](2026-12-08-rebounce-fix.md).
- **"Waits not re-timed" is likely worse on laptops** (`perf-6`). See
  section 2.

## What's strong, and should be kept

- Off means off: no reference, the switch off, 0% or a self-match all skip
  the stages entirely, so exports are bit-identical.
- The audio thread stays real-time safe with both features on. Smart Match's
  extra bass filter usually borrows an idle shelf slot (no extra per-sample
  work), coefficient
  changes are crossfaded, and the limiter drive never rises on an unverified
  value.
- Smart Match's EQ is a real least-squares solve over the chain's own
  filters, accurate to about 0.02 dB at default band positions, in about 10
  µs per change, and it only accepts steps that improve the fit.
- Audition and export provably compute the same gain staging numbers, and
  tests pin it.
- A reference is stored as six numbers and a name, never the file, so a
  project reopens with its match on any machine. Presets never carry a
  reference.
- The copy is honest: every number on screen is the number the audio used.
- Evaluation discipline: held-back material and gates fixed in advance. The
  failed G6 gate is documented, not tuned away.

## Recommendation

- **A (my recommendation):** fix `dsp-2` now on this branch: hold the gains
  until the estimate, add a regression on a non-reference song, and measure
  the step before and after. Add the two copy lines if you OK the wording.
  Then run the bit-identical speed set (`perf-1`, `perf-2`, the
  check-the-cache-first part of `perf-5`) as its own change, proven with the
  export-identity harness before the merge to `main`.
- **B:** leave everything on the list and do the hand test first.
- **C:** go straight to the sound questions (`product-1`, `dsp-3`). These
  change the sound and need listening, so they fit after the release
  rather than before it.
