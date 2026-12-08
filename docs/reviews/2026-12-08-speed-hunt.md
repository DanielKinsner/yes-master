# Speed hunt: where YES Master makes you wait (2026-12-08)

Owner request, 2026-12-07, after trying 0.9.4: "id like to still try and make
things faster. this was built by so many agents over so long a time frame with
so many commits theres gotta be a way." Branch
`claude/quizzical-bhaskara-475d02`, cut from `main` at `e22a63f` (0.9.4). Meant
for 0.9.5; PR
[#65](https://github.com/DanielKinsner/yes-master/pull/65). Merged to `main` at `3556843` on 2026-12-08 on the owner's
word ("Yes, merge"). No version change, release or deployment.

## Bottom line

On this PC, opening the app with your eight saved songs now has them all
analysed **2.3 seconds after you start it instead of 7.5** (timed in the real
app window), and the first song is ready in 0.7 s instead of 1.7 s. Importing a 4-minute song analyses in **0.6 s
instead of 2.6 s**. A WAV export of a 4-minute song takes **4.3 s instead of
6.0 s**, a three-song Album **19.8 s instead of 25.5 s**, and an MP3 export
**22.8 s instead of 24.9 s**. The wait after each edit with Preview LUFS (and
in Standard view) barely moved, **4.4 s instead of 4.7 s**. Most of that wait
is the true-peak measurement, which already uses up to 16 cores, and changing
its maths would change the numbers.

Every change is exact: the same rendered samples and the same measured numbers,
bit for bit, as 0.9.4. No preset, sound, measurement rule or owner-gated
feature changed. The largest wait left in the app, MP3 export at about 23
seconds for a 4-minute song, is mostly LAME at its slowest quality setting;
making that faster changes the MP3 file, so it is your choice (below).

## The waits, before and after

Release builds on the office PC (i9-12900K, 24 logical cores), median of
alternating runs of the unchanged 0.9.4 code and this branch, taken in the
same session. "4-minute song" is "It's a coat" (4:05, 44.1 kHz, delivered at
48 kHz); Doors Open is 3:30 at 48 kHz.

| Wait | Before (0.9.4) | After | Faster |
| --- | ---: | ---: | ---: |
| **Open the app (real window) with your 8 saved songs: all analysed** | 7.47 s (7.42–7.69) | 2.32 s (2.30–2.41) | 3.2× |
| … first song ready, from launch | 1.74 s (1.73–2.03) | 0.70 s (0.69–0.80) | 2.5× |
| Same session, the analysis alone (bench) | 10.0 s (8.4–10.7) | 2.2 s (1.9–2.5) | 4.6× |
| … first song ready (bench) | 1.9 s (1.3–2.1) | 0.36 s (0.36–0.50) | 5.4× |
| Import one 4-minute song: analysis | 2.6 s (2.1–2.8) | 0.59 s (0.53–0.70) | 4.3× |
| One Preview LUFS edit, 4-minute song | 4.65 s (3.42–4.87) | 4.36 s (3.66–4.76) | 1.07× |
| One Preview LUFS edit, Doors Open | 3.66 s (3.27–3.94) | 3.48 s (3.28–3.66) | 1.05× |
| WAV export, 4-minute song | 5.99 s (5.39–6.33) | 4.32 s (3.78–4.61) | 1.39× |
| WAV export, Doors Open | 5.32 s (4.94–5.47) | 3.60 s (3.42–3.70) | 1.48× |
| MP3 320 export, 4-minute song | 24.9 s (24.0–25.9) | 22.8 s (21.8–23.7) | 1.09× |
| Album, three of your songs (11 min) | 25.5 s (25.0–26.4) | 19.8 s (19.3–20.2) | 1.28× |

Median of the per-round medians, with the fastest and slowest single run in
brackets. The two launch rows are the app itself: release builds of 0.9.4
(`e22a63f`) and of this branch with the same interface files, started four
times each, alternating, timed from the start of the process to the app
log's "analysis batch … finished" line. The bench rows below them call the same
analysis function without the window; unpinned, they also caught the slower
efficiency cores more often, hence the higher "before". The session restore is your real session (`No Ceiling`, three of
its excerpts, `The Machine Restocks on Friday.mp3`, `All Mine`, "It's a coat",
an ElevenLabs file); an earlier, quieter set of runs read 7.3–7.5 s before and
2.0 s after. The Album songs are the three private fixtures (Doors Open, Lay the
Money on the Desk, So Ouch...).

First Mastered playback and the Original/Mastered switch were already short
and were not changed: playback starts from the decoded song (kept from the
"prewarm" when the song is selected) and the loudness measurement runs in the
background. They were not timed (see "Not checked").

## Where the time went

Measured stage by stage before changing anything (same PC, release):

- **Analysis** (runs once per song at import, and for every song when a saved
  session reopens): on a 4-minute song about 3.0 s, all on one thread. Nearly
  half of it (1.45 s) was the same whole-song frequency analysis (an FFT over
  the whole song) done twice: once for the 6-band tonal balance and once
  for the 31-band tonal curve. The other half was loudness and true peak
  (0.42 s), the 3-second loudness maximum (0.52 s) and the window-by-window
  "deep" scan (0.48 s). Reading the file was cheap: 0.05–0.13 s even for an MP3.
- **Export** (WAV, 4-minute song, about 6 s): the mastering chain 3.4 s on one
  thread, the true-peak and loudness measurement 2.0 s (already spread over up
  to 16 threads), the rest under half a second. The Preview LUFS path already
  ran the same chain on three threads; export did not.
- **MP3 export** (about 25 s): the LAME encode alone 15.3 s, the receipt check
  (decode the finished MP3 and re-measure it) 3.0 s, the rest as for WAV.
- **Album** (three of your songs, 11 minutes of audio, about 26 s): the chain
  10 s on one thread, per-song measurement 5.3 s, the continuous album file
  and its own measurement 7 s.
- **Preview LUFS edit** (about 4 s): the chain's slowest stage (dynamics),
  then the measurement, then the final checks. This wait is not only for
  people who tick Preview LUFS: Standard view always applies the export
  level during Mastered playback, so it measures after every change there too.
- **The true-peak measurement** is the most expensive single job in the app:
  10.5 s of one core's time for a 4-minute song (16 FFTs for every 4,096
  samples). Changing that maths would change the numbers, so it was left alone.
  It already runs on many threads, and it is why smaller machines wait longer.

## What changed (three exact fixes, and the demo)

1. **Analysis does the frequency analysis once.** One pass now feeds both
   tonal readings, with the window shape and the band lookup worked out once
   instead of for every sample. The measurements that do not depend on each
   other (loudness and true peak, the frequency analysis, the 3-second
   maximum) run side by side on spare threads while the deep scan runs on the
   analysis thread. On a machine with no spare thread they run one after
   another as before. Same results, every field.
2. **Track and Album export use the three-lane chain render** that Preview
   LUFS already used: EQ on one thread, dynamics and limiter each one block
   behind on their own threads. Each stage sees the same samples in the same
   order, so the output is the same, sample for sample.
3. **The dynamics stage skips work that cannot change a sample.** When a
   compressor band is clearly below its threshold, the result is "no
   compression", so the logarithm per sample is skipped there; near the
   threshold the full calculation runs as before. The saturation's fixed
   divisor is worked out once per setting instead of once per sample frame,
   and the gain-reduction meters skip updates that cannot change them. The
   live audio callback uses the same code, so playback costs less CPU too.
4. **The website demo** was rebuilt from the changed engine files (it compiles
   them into the browser), with a stand-in that gives it no spare threads.

## How we know nothing changed

Each change has a regression that holds it to a verbatim copy of the old
code, bit for bit, in the style of the 2026-12-07 Preview LUFS tests:

- `welch_pass_matches_the_original_band_loops_exactly`: the shared pass
  against the two original loops, every band of both readings and the same
  "too short / silent" answers, at 22.05–96 kHz, one to three channels,
  empty to multi-window lengths, a click, silence and near-silence. Its twin
  `..._on_the_real_fixture` runs on the private song in the slow lane.
- `analysis_matches_the_original_one_thread_analysis_exactly`: the whole
  analysis result (every field, including the backend-only deep analysis)
  against the original one-thread function, with 0, 1, 2, 3 and 4 helper
  threads, on 44.1/48/96 kHz files, a too-short file and silence; plus the
  real fixture in the slow lane. A one-ulp change to the window weights fails
  both.
- `export_chain_render_matches_the_one_thread_export_loop_exactly`: the
  export render against the old 4096-frame loop (samples and the chain's
  final state) for four presets, three rates, mono and stereo, empty to
  two-second lengths; progress only moves forward and ends at 100%; a cancel
  returns no audio. The 0/1/2-helper equivalence of the render itself is the
  existing `offline_threaded_render_matches_process_interleaved_exactly`.
- `compressor_quiet_envelope_is_below_the_knee_for_every_f32` (every f32
  level in the safety margin, 981 thresholds),
  `dynamics_stage_matches_the_original_stage_exactly` (samples, follower
  state and meter readings for 12 preset settings and 5 manual compressor
  shapes, levels swept from silence to over full scale) and
  `dynamics_shortcuts_ignore_values_from_other_settings`. A quiet level 2%
  too high, a one-ulp change to the saturation divisor and dropping small
  meter updates each fail.

Lanes on this branch (office PC, Rust 1.100.0 toolchain):

- `cargo fmt --check`: clean. Strict clippy (`--all-targets -D warnings`):
  clean.
- Slow fixture lane, `AMS_RUN_REAL_FIXTURE=1` with `AMS_REAL_FIXTURE_PATH` =
  `Doors Open.wav` (the log shows "Fixture file: Doors Open.wav" and both new
  real-fixture checks naming it): 763 passed, 0 failed, 50 ignored, 48 test
  binaries. That is the 755 recorded for the Preview LUFS branch plus the 8
  new regressions; the 8 extra ignored are the opt-in benches.
- Export-identity harness (`src-tauri/tests/export_baseline.rs`, encoder
  `9a473b40…`, private fixtures "It's a coat" and `funk.wav`): 987 fields, 0
  differences against `docs/reviews/evidence/2026-12-01-beta-fixes/export-baseline.json`
  and against 0.9.4's run; the comparator's controls pass. Every Track
  format, the Album in WAV/FLAC/Ogg and the analysis results are covered. See
  `docs/reviews/evidence/2026-12-08-speed-hunt/`. That run (`299f2bb`) came
  before the last engine fix; the release session re-ran the harness on the
  head (`fe4a076`, `export-fe4a076.json`): 987 fields, 0 differences again.
- Landing gains: every Preview LUFS edit timed for this review landed on the
  same file and device gain, bit for bit, in both builds (144 timed edits at
  24, 8 and 4 cores; each song and Intensity has exactly one file-gain and one
  device-gain bit pattern).
- Web demo rebuilt (`npm run build:tryit-wasm`, stamp `93b531130fee`);
  `npx vitest run src/tryit`: 54 passed.
- iPhone bridge: `cargo check --all-targets` clean, `cargo test` 46 passed
  (1 ignored). Android bridge: `cargo test` 26 passed; `cargo ndk -t
  arm64-v8a --platform 29 check` clean.
- Frontend: `npm test`, 99 files, 1,100 tests passed.
- Not run: `npm run verify:headless` (no rendered interface change) and the
  installer build (no packaging change).

## Memory added

- Analysis: the measurements that now overlap each keep the scratch they
  always had (the Welch FFT buffer, 2 MiB for the largest window; each of
  the two loudness meters' 3-second buffers, about 2.2 MiB at 48 kHz stereo
  and 4.4 MiB at 96 kHz), so they exist at the same time instead of one after
  another: at most about 12 MiB together. The new window and band tables add
  about 1.3 MiB while the Welch pass runs. Up to three helper threads (and
  their stacks) exist while a song is analysed. All of it is released when
  the analysis returns. No audio is copied.
- Export and Album: none beyond two helper threads during the render; the
  stages hand blocks of the existing buffer to each other (at most four
  blocks in flight per hand-off, in place).
- Dynamics: 32 bytes per coefficient set. No allocation in the audio
  callback.

## Smaller computers (4 and 8 logical cores)

Only this PC exists to time, so smaller machines were imitated: the bench
process was pinned to the first 4 or 8 logical processors (two or four of the
fast cores with their second threads), and a test-only switch told the app's
thread budget it had that many cores, because Windows reports all 24 to the app
even under a pin (checked: it printed 24 under a 4-core pin). The app's rule
is unchanged: logical cores minus two, at most 16, and at least one; with one,
everything runs on one thread as before. There is no user setting for this.

| Wait | 8 cores: before → after | 4 cores: before → after |
| --- | ---: | ---: |
| Reopen with 8 saved songs: all analysed | 7.4 → 2.1 s | 7.1 → 4.0 s |
| … first song ready | 1.5 → 0.37 s | 1.4 → 0.77 s |
| Import one 4-minute song | 2.1 → 0.55 s | 2.0 → 1.1 s |
| Preview LUFS edit, 4-minute song | 4.9 → 4.9 s | 7.3 → 7.0 s (unchanged within noise) |
| Preview LUFS edit, Doors Open | 4.0 → 3.8 s | 6.0 → 6.0 s |
| WAV export, 4-minute song | 5.6 → 4.6 s | 7.5 → 6.8 s |
| WAV export, Doors Open | 4.7 → 3.9 s | 6.6 → 5.8 s |
| Album, three songs | 25.3 → 22.5 s | 36.7 → 34.8 s |

Medians of 4–8 runs per side in alternating rounds. On 4 cores the first set
of runs (old build always first in each round) had the new build's Preview
LUFS edits 4–6% slower and its Album about the same (36.5 → 36.8 s); the same
runs with the order reversed read 0–5% faster for both. The measurement code is identical in both builds, so the most likely
cause is run order (heat and turbo), and the table gives the reversed-order
runs for those rows.
The "before" column on 8 and 4 cores is lower than the 24-core "before" for
the one-thread waits because a pinned process stays on this CPU's fast cores,
while an unpinned single thread sometimes lands on one of its slower
efficiency cores.

What it means: everything that was single-threaded got faster on every
machine (analysis, the chain in exports). The Preview LUFS edit on small
machines is bounded by the true-peak measurement, which needs about 10
seconds of one core's time for a 4-minute song; a 4-core machine gets two
threads for it.

These are this PC's fast cores. A real 4-core laptop has slower cores and will
wait longer in absolute terms; the before/after ratio is the useful part.

## Tried, measured and dropped

- **Reading each song once instead of up to three times at launch** (analysis,
  waveform, playback prewarm). Measured: 0.05–0.13 s per song, and the waveform
  reads run on their own thread beside the analysis. A shared decoded-audio cache
  would hold 50–180 MB per song for a saving under half a second. Not done.
- **Folding the 3-second loudness maximum into the main loudness meter.**
  Possible, but it would rely on the meter giving identical results when fed
  in pieces. Running it beside the other measurements is exact by
  construction and gave the same saving.
- **Changing the true-peak maths** (smaller FFTs, skipping blocks). Every
  version that does less work rounds differently, which can move a landing gain
  by one bit. Not allowed; left as is.
- **Running the loudness meter beside the peak measurement** (0.14 s): it would
  take a thread from the peak measurement on small machines. Not worth it.

## Not done, worth doing next

- **Export reuses the audition's measurement.** In Standard view, Mastered
  playback always measures the whole song at the current settings (that is
  the Preview LUFS work). Export then renders and measures the same thing again.
  Reusing the stored render and measurement when the settings and file are
  unchanged would cut a WAV export from about 4 s to about 1 s after
  listening, and take about 4 s off an MP3 export, with an identical file. It
  shares a cache between playback and export, so it needs its own careful key
  and a byte-for-byte export test; not built in this pass.
- **Measure while rendering.** The peak measurement could start on blocks the
  chain has already finished, instead of waiting for the whole song. About a
  second off each Preview LUFS edit on this PC, little on 4-core machines
  (their cores are already busy). Large change; not built.

## Your choice: MP3 speed

LAME (the MP3 encoder) runs at its slowest setting, "quality 0". On a
4-minute song at 320 kbps:

| LAME setting | Encode time | Plain accuracy (signal-to-error) |
| --- | ---: | ---: |
| quality 0, today | 15.3 s | 32.0 dB (It's a coat), 32.4 dB (Doors Open) |
| quality 2 (LAME's own "high quality" setting, `-h`) | 6.7 s | 32.3 dB, 32.9 dB |
| quality 3 (LAME's default) | 3.6 s | 33.7 dB, 34.6 dB |

On that plain measure the faster settings stay as close to the original.
Signal-to-error does not judge how MP3 noise *sounds*; no listening test or
perceptual meter was run. Changing the setting changes MP3 files (WAV, FLAC
and the other formats are untouched); the receipt still measures the
delivered MP3.

- (a) Keep quality 0. No change.
- (b) Quality 2. About 9 s off every MP3 export. **(Recommended)**: it is
  LAME's own high-quality setting, and the plain measure shows no loss.
- (c) Quality 3. About 12 s off every MP3 export.

**Decided 2026-12-08: (b) quality 2.** Asked "Which MP3 setting should 0.9.5
use?", the owner answered "Quality 2". The change and its evidence are
recorded in [the MP3 quality 2 evidence](evidence/2026-12-08-mp3-quality-2/README.md).

## Not checked

- **First playback and the Original/Mastered switch were not timed**, and
  nothing was clicked in the window: the launch runs only opened the app with
  the saved session and closed it. The installed app (public 0.9.3) was not
  touched; `session.json` was copied aside before each launch and put back
  after (SHA-256 `4961593f…` before and after).
- **Launch on a small machine** was not timed in the window: the app's thread
  budget cannot be capped outside the test builds, by design.
- **Nothing by ear.** The exactness tests and the export comparison show
  the output is unchanged, so no listening check applies to these changes.
  The MP3 option *would* change sound and has not been listened to.
- **No Mac, no installed build, no Focusrite.** Windows only; CI runs the Mac
  test lanes.
- **Small machines were imitated**, not real (see above).
- **The live audio callback** runs the same dynamics code with less work per
  sample; its timing on a real device was not re-measured.

## Method

- Benches: `src-tauri/src/speed_bench.rs` and the existing
  `audio::preparation_cache::bench::preview_preparation_bench`, all `#[ignore]`,
  run from release test binaries (`cargo test --release --lib --no-run`).
  "Before" is `main` at `e22a63f` with only the bench added (commit
  `8155903`); "after" is this branch with all changes (`92d64b1`). Both
  binaries were saved and run alternately, round by round, in one session.
- Each wait calls the production function the app calls:
  `analyze_tracks_incremental_sync` for the restored session (Dan's eight
  restored songs), `analyze_one` for one import, `measure_device_with_cache`
  for a Preview LUFS edit (a new Intensity per run, fresh caches, 48 kHz
  device, Streaming Universal delivery), `mastering_render_format_with_cancel`
  for Track export (Universal 50% with the adaptive profile the app resolves
  from the song's analysis) and `render_album_plan_impl` for Album.
- Medians are the median of each round's median; ranges are the lowest and
  highest single run. The PC was shared (another session, a background
  Python job using about one core); anything that looked off was re-run.
- No leftover `cargo` or test processes were running during the final
  timing (checked before it started).
- Launch: `src-tauri/target/release/yes-master.exe` built by `cargo build
  --release` from this branch (`791dcd5`) and from a temporary checkout of
  `e22a63f`, both embedding the same `npm run build` interface, started with
  no other copy running, closed after the log's "finished" line; each run
  wrote no warnings or errors to the log.
- Small machines: the bench process pinned with a processor-affinity mask to
  logical processors 0–3 or 0–7 (P-core pairs on this i9-12900K) plus the
  test-only `YES_MASTER_LOGICAL_CORES` override, so the offline budget is 2
  (4 cores) or 6 (8 cores), as the app computes it on such machines.
