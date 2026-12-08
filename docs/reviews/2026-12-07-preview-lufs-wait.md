# Preview LUFS: the wait after each adjustment (2026-12-07)

Owner report, 2026-12-07: with **Preview LUFS** ticked, "it can take a longggg
time to calculate every new adjustment in the playback." Branch
`claude/preview-lufs-speed`, cut from `main` at `15f4c4c`. No merge, version
change or release.

## Bottom line

One adjustment with Preview LUFS on now settles about **1.7 times sooner** on
ordinary songs and **2.8 times sooner** on a 96 kHz file, on this PC: a 4-minute
44.1 kHz song went from about 7 seconds to about 4, and a 4-minute 96 kHz file
from about 19 seconds to about 7. The level you hear lands on exactly the same
number as before, bit for bit, so the preview is as truthful as it was: it
still equals what an export of the same settings measures. Nothing about the
sound, the presets or the export changed.

## What happens after each adjustment

Preview LUFS promises that what you hear is at the loudness the export will
land at. A new setting changes the whole master, so the app does, in the
background, what an export does: it runs the **whole song** through the
mastering chain, measures its loudness and its qualified true peak, works out
the landing gain, then checks every delivered sample. Only then does playback
switch to the new level. Until then it keeps the old level, never louder.

Think of it as a full render behind a timeline edit: playback already uses the
new EQ and dynamics, but the final level waits for the render. The render cache
already covers going back to a recent setting and changing only the loudness
target; those were and still are about a second. Every other edit is a fresh
render, and that wait is what got shorter.

## What was slow, and the four exact fixes

Measured with release builds on the office PC (24 logical cores), before any
change, per adjustment of "It's a coat" (4:05, 44.1 kHz, delivered at 48 kHz):
chain 3.1 s, measuring the delivery copy 1.15 s, measuring the device copy
again 1.4 s, the two final checks one after the other 1.1 s.

1. **The limiter's lookahead re-read itself every sample.** For every output
   sample the limiter walked its 3 ms lookahead queue to find the lowest
   attack ramp. On loud material that is most of the queue, every sample,
   and the queue doubles in length when the sample rate doubles, so the cost
   grows with the square of the rate. On the 96 kHz file the limiter alone took
   11 s of the 17 s chain. The scan now looks at the queue eight frames at a
   time: one test on the last frame of a block tells whether the stop point
   is inside it (the stop test can only switch from "go on" to "stop" along the
   queue), and only that last block is walked frame by frame. The same values
   are compared in the same way: 11.1 s became 3.4 s on that file, 1.0 s became
   0.6 s on the 44.1 kHz song. Live playback uses the same limiter, so it also
   costs the audio callback less.
2. **The chain used one core.** The chain is three stages in a row: EQ, then
   the dynamics (compressor, transient shaper, width, saturation), then the
   limiter. Each keeps its own memory and none feeds back into an earlier one.
   The background render now runs them like an assembly line on three threads,
   each one 8,192-frame block behind the stage before, so each stage still
   sees exactly the same samples in the same order. The two extra threads come
   from the existing shared offline budget (logical cores minus two, at most
   16); with only one spare, the limiter alone moves; with none, it renders on
   one thread as before. Export, Album and live playback still render on one
   thread. On "It's a coat" the stages take about 0.75 s (EQ), 1.4 s
   (dynamics) and 0.6 s (limiter), so the render now takes about as long as
   its slowest stage instead of all three added together.
3. **The device copy was measured twice.** When the playback device runs at
   the delivery rate (48 kHz delivery on a 48 kHz device: the usual case), the
   device copy is an exact copy of the delivery audio, and its full peak and
   loudness measurement repeated the delivery's own. It now shares the same
   samples and facts.
4. **The two final checks ran one after the other.** The landing gain is
   decided before the delivery check reads every sample, so the device check
   now starts at the same time. Each check holds a whole-song working copy, so
   songs over 192 MiB of delivery audio (about 8.7 minutes of 48 kHz stereo)
   keep the old order to bound memory.

## Evidence

**Per-adjustment preparation, production code, before and after.** Opt-in bench
`audio::preparation_cache::bench::preview_preparation_bench` calls the exact
worker routine (`measure_device_with_cache`) with fresh caches; each run is a
new Intensity (0.50, 0.55, 0.60, 0.65), so every run is a cold render, as after
a knob move. "Before" is `main` at `15f4c4c` with only this bench added
(separate worktree and target directory). Three alternating rounds of four
edits per song, release builds, 48 kHz device rate, Streaming Universal
delivery (48 kHz, 24-bit, -14 LUFS, -1 dBTP), Universal preset. Seconds per
edit, 12 edits each side:

| Owner file | Length, source rate | Before: median (range) | After: median (range) | Speed-up |
| --- | --- | ---: | ---: | ---: |
| `No Ceiling.wav` | 2:35, 48 kHz | 4.04 (3.69–4.39) | 2.29 (2.16–2.44) | 1.8× |
| `Doors Open.wav` | 3:30, 48 kHz | 5.45 (5.05–7.15) | 3.21 (2.80–3.40) | 1.7× |
| `It's a coat-original-test.wav` | 4:05, 44.1 kHz | 6.87 (6.37–8.24) | 3.99 (3.70–5.04) | 1.7× |
| `Downloads/test.wav` (32-bit float) | 4:05, 96 kHz | 19.12 (18.46–19.98) | 6.83 (6.45–7.87) | 2.8× |

**The real playback engine, muted.** New opt-in probe
`audio::native_callback_bench::mastering_quality_preview_lufs_edit_wait` drives
the actual `AudioPlayer` on the default output device (Windows, 48 kHz) with the
sink muted: it plays with Preview LUFS on, then makes four Intensity edits and
times each from the edit to the moment the emitted output carries the new
level (the measurement's settled snapshot is within 0.2 s of that). Two
alternating rounds, 8 edits each side:

| Owner file | Before: median (range) | After: median (range) | Speed-up |
| --- | ---: | ---: | ---: |
| `No Ceiling.wav` | 3.96 (3.75–8.99) | 2.38 (2.21–2.45) | 1.7× |
| `It's a coat-original-test.wav` | 6.74 (6.60–7.04) | 4.08 (3.83–4.84) | 1.7× |
| `Downloads/test.wav` | 19.19 (19.03–19.78) | 6.94 (6.19–7.17) | 2.8× |

This is application output timing, not DAC latency, and not the window UI.

**Live playback did not get slower.** `examples/chain_bench` (the live
frame-by-frame chain) on "It's a coat", five alternating runs: 2.97 s before,
2.77 s after (median, 4:05 of audio, about 82× and 88× realtime). On the 96 kHz
file, 16 s before and 8–12 s after. `examples/limiter_bench` while limiting:
44.1 kHz 78–123× → 173–310× realtime, 96 kHz 22–31× → 65–96×, 192 kHz
6.8–8.1× → 18–31×; unlimited input unchanged.

The PC was shared with the owner's own work during the runs (an AutoPod/ffmpeg
export used about 14 cores at one point); rounds alternated so drift hit both
sides, and a first, noisier set of runs (with an earlier two-thread version of
the render) showed the same direction.

**Truthfulness.** Across all 96 timed edits, each song and Intensity has exactly
one file landing gain and one device gain, as bit patterns, before and after
(for example `3eed12ba` and `3f800000` for "It's a coat" at Intensity 0.50). The preview
gain is the export's gain computation on the same rendered samples, so an
unchanged gain means the preview lands where it did, and where an export of
those settings lands. New regressions hold each fix to the old behaviour:

- `ramp_envelope_matches_the_reference_scan_exactly`: 200,000 random queue
  shapes, block scan against the original one-frame scan, bit for bit.
- `limiter_output_and_state_match_the_reference_scan_exactly`: the whole
  limiter, old scan against new, over loud, square, silent, quiet, noisy,
  transient, swept and near-Nyquist programme at 44.1/48/96/192 kHz, mono and
  stereo, three ceilings: every output sample, the gain and the queue.
- `offline_threaded_render_matches_process_interleaved_exactly`: the render
  with zero, one and two spare threads against `process_interleaved` for six
  stage combinations, two rates, mono/stereo, empty to ragged lengths and two
  block sizes, including the flushed tail and final state; plus cancellation
  between blocks.
- `planned_gain_is_exactly_the_gain_delivery_applies` and
  `same_rate_reuse_and_overlapped_verification_match_the_sequential_original`:
  the early gain plan equals the delivered gain (and fails where delivery
  fails) for every format, target and ceiling; shared device facts equal a
  fresh device preparation; both gains equal the old sequence at matching and
  differing rates.

Deliberately broken versions (dropping a lane from the block minimum, scaling a
ramp, reversing a helper thread's frame order) fail these tests. Two other
plausible "bugs" (checking the stop rule one frame later, widening its slack)
do not, because they only change how far the scan looks: frames past the stop
point can never lower the envelope, which is the original design's guarantee.

**Lanes.** `cargo fmt --check`; strict Clippy (`--all-targets -D warnings`);
the fixture lane with `AMS_REAL_FIXTURE_PATH` = `Doors Open.wav` (755 passed,
0 failed, 42 ignored; the four real-fixture contracts ran, including the
metering snapshot); each intermediate commit's focused DSP and preparation
tests; the iPhone bridge (check, 46 passed) and Android bridge (26 passed,
arm64 check); `npm run build:tryit-wasm` and `npm test -- src/tryit` (54
passed, engine stamp current). Not run: `npm run verify:headless` (no rendered
UI change; the demo engine's output is bit-identical).

## How many cores it uses

None of this needs a particular machine: each step takes what the shared
offline budget grants and falls back to one thread, which is the old path.
The budget (`peak_meter::worker_budget`) is the machine's logical cores minus
two (left for the audio callback, the window and the system), at least 1 and
at most 16. It has shipped since the 2026-09-22 measurement work and is in
the released 0.9.3; this branch adds the chain render and the overlapped
checks to it.

| Logical cores | Budget | Chain render | Peak and loudness measurement |
| ---: | ---: | --- | --- |
| 24 (office PC) | 16 | 3 threads | up to 16 threads |
| 16 | 14 | 3 threads | up to 14 threads |
| 8 | 6 | 3 threads | up to 6 threads |
| 4 | 2 | 2 threads (limiter on the helper) | up to 2 threads |
| 2 or 3 | 1 | 1 thread, as before | 1 thread, as before |

Live playback is one audio thread on every machine and is outside this
budget. Only the preview render asks for helper threads
(`render_preview_source`); Export and Album render the chain on one thread,
as before. Only the office PC (24 logical cores) was timed: the waits on
smaller machines are not measured.

## What the owner decides

**Decided 2026-12-07: (a), keep exact-only.** The owner tried build `633bb7f`
in the window on the office PC (a release-optimised development build started
from this branch's folder; the app log reads "YES Master 0.9.3 (build 633bb7f ·
2026-12-07 11:33) starting") and said "its definitely faster" and "i like
keeping it exact". (b) and (c) are not being built. No timing was taken in
the window.

The choices as they were put (they change what you hear or see, so none was
built ahead of the decision):

- **(a) Keep exact-only (my recommendation for now).** Feel the shorter wait
  first. During the wait the app keeps the previous level (never louder) and
  shows "Measuring preview level…", as today.
- **(b) Provisional level first, exact level after.** Apply an estimate at once
  (for example from the 8-second window Volume Match already measures), then
  switch to the exact whole-song value when it lands. Responds in well under a
  second, but the level moves a second time when the exact value lands: by
  about half a dB on typical songs (that window's documented accuracy) and
  more on songs whose middle differs from the rest. The Measuring state must
  stay visible until then.
- **(c) Measure only after a pause in editing.** Saves work during long drags;
  does not shorten the wait after the last move.

## Exact work still possible

For a 4-minute song on this PC the wait is now roughly: the slowest chain stage
(dynamics) 1.4 s, peak and loudness measurement 1.2 s (already on up to 16
cores), final checks 0.6 s. The compressor computes a logarithm per band and
channel for every sample, even far below threshold; skipping that where it
provably cannot matter is a candidate, but needs its own exactness proof. No
other large exact saving is in view: the measurement needs the whole song first.

## How to try it

Build the branch with release optimisation, so it compares fairly with the
installed app: from a checkout of this branch (the main folder stays on `main`
and does not have the change), `npm run tauri dev -- --release` (the first
build takes several minutes; on 2026-12-07 it was started in PowerShell as
`npm.cmd run tauri dev -- --release`). Close the installed app first: both
use the same autosave file. Import "It's a coat-original-test.wav"
from `tests for presets`, open Advanced, tick **Preview LUFS**, press Play,
then move **Intensity** once. Count until "Measuring preview level…" in the
right panel disappears: about 4 seconds here, against about 7 in the installed
0.9.3 doing the same.

## Not checked

- Nothing by ear as a listening check. No Mac, no installed build. The agent
  did no UI click-through (the owner was using this PC; the native engine was
  exercised muted instead); the owner then tried the release development
  build in the window on 2026-12-07 and judged the wait shorter by feel,
  untimed.
- Small machines: see "How many cores it uses". Nothing below 24 logical
  cores was timed.
- Plain `npm run tauri dev` builds the app's own code at a lower optimisation
  level (`opt-level = 1`), so waits there will be longer than these numbers;
  not measured.
- Other machines: the measurement step leans on many cores (up to 16 here), so
  a laptop with fewer cores will see longer waits before and after.
