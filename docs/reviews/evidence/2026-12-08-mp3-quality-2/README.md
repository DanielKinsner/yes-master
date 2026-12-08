# MP3 at LAME quality 2 (2026-12-08)

Evidence for the owner's choice of 2026-12-08: asked "Which MP3 setting
should 0.9.5 use?" with the options in
[the speed hunt review](../../2026-12-08-speed-hunt.md#your-choice-mp3-speed),
the owner answered "Quality 2". No audio is kept here.

## The change

`src-tauri/src/mp3.rs` encodes at `LAME_QUALITY = Quality::NearBest` (LAME
quality 2, its `-h` setting) instead of `Quality::Best` (quality 0). Bitrate,
constant-bitrate mode, the gapless tag and the receipt (a fresh decode of the
delivered bytes) are unchanged. Commit `7ddfe9d`; a rustfmt-only follow-up
rewraps two lines of its test.

The phone apps build the engine without the desktop `app-runner` feature, so
their `mp3::write` is a stub that returns "MP3 delivery is available in the
desktop app"; the web demo stubs only `mp3::delivery_rate`. Neither compiles
the changed line.

## Regression test

`mp3::tests::delivered_mp3_records_the_chosen_lame_quality` writes a mono
128 kbps and a stereo 320 kbps MP3 through the app's own `mp3::write` and
reads the quality LAME records in the delivered file's Info tag (`100 - 10 *
VBR_q - quality`, the four bytes before the `LAME` version string). On the old
code it failed reading 60 (quality 0); it passes now, reading 58 (quality 2).

## Timing

Release library test binaries on the office PC (i9-12900K, 24 logical
cores, whole machine): `main.exe` from `main` at `f399033` (quality 0) and
`q2.exe` from this branch's code. Run alternately with pwsh 7, no other cargo
or test process running. `speed_bench::speed_track_export` with
`YES_SPEED_FORMATS=mp3` times the whole Track export (decode, render, encode,
receipt): three alternating rounds of two runs each, so six runs per build.
`speed_bench::speed_mp3_stages` times the LAME encode alone (the app's
`mp3::write`): two alternating rounds of two runs, so four per build.

| 320 kbps, median (range) | Quality 0 | Quality 2 | Saved |
| --- | ---: | ---: | ---: |
| MP3 export, "It's a coat" (4:05) | 17.8 s (16.7–19.4) | 11.3 s (10.0–11.5) | 6.5 s, 1.57× |
| MP3 export, Doors Open (3:30) | 15.6 s (14.2–18.1) | 9.8 s (8.8–14.5) | 5.7 s, 1.58× |
| LAME encode alone, "It's a coat" | 11.3 s (11.0–11.8) | 4.5 s (4.5–4.6) | 6.8 s, 2.5× |
| LAME encode alone, Doors Open | 9.8 s (9.6–10.8) | 3.9 s (3.9–4.3) | 5.8 s, 2.5× |

The review estimated "about 9 s" from the day before, when the same quality 0
export measured 22.8 s; the PC ran faster this morning, and the encode ratio
(2.3–2.5×) held both days.

## `export-c1e10d7.json`

The export-identity harness `src-tauri/tests/export_baseline.rs` on `c1e10d7`
(clean build stamp), office Windows PC, Rust 1.100.0, the staged encoder the
recorded baseline used (`9a473b40770b9b321187abdac77ac71837ee5c40784cab9a1fe876377ac9d86f`,
checked with `node scripts/check-staged-encoder.mjs`) and the same two private
fixtures (`AMS_REAL_FIXTURE_PATH` = "It's a coat-original-test.wav",
`AMS_BRIGHT_FIXTURE_PATH` = `funk.wav`). The run took 851 seconds. The
rustfmt follow-up after it changes no code.

Compared from this folder:

```powershell
python compare_outside_mp3.py ..\2026-12-01-beta-fixes\export-baseline.json export-c1e10d7.json
python compare_outside_mp3.py ..\2026-12-07-release-094\export-54a1248.json export-c1e10d7.json
python compare_outside_mp3.py ..\2026-12-08-speed-hunt\export-fe4a076.json export-c1e10d7.json
```

Each printed `outside MP3: compared 891 fields; 0 differences` and exit 0.
The strict `..\2026-12-01-beta-fixes\compare_baseline.py` reports 40
differences across 987 fields: five fields in each of the eight MP3 outputs,
nothing else. Its four comparator controls (`check_comparator.py`) passed in
the same session.

The eight MP3 outputs (320 kbps; two settings shapes on three synthetic
sources, the recommended shape on both private fixtures) against the baseline:

- file and decoded-audio checksums changed, as a new encoder setting must;
- file size and decoded length are identical (same bitrate, same gapless
  padding);
- integrated loudness moved by at most 0.0005 LU, loudness range by at most
  0.004 LU, true peak by at most 0.062 dB (largest: "It's a coat", −6.572 →
  −6.634 dBTP; `funk.wav` −2.988 → −2.940 dBTP).

What this shows: every non-MP3 output (WAV 24/16/32f, FLAC, AIFF, M4A, AAC,
Ogg on every source, the Album in WAV, FLAC and Ogg, and each analysis) is
unchanged, and the MP3 changes are encoder detail at a level the receipt
reports truthfully.

What it does not show: how the MP3s sound (no listening test; signal-to-error
in the review is not a perceptual judgement), or anything on a Mac.

## Lanes

On `c1e10d7`: strict clippy (`--all-targets -D warnings`) clean; the full
`cargo test` with `AMS_RUN_REAL_FIXTURE=1` and `AMS_REAL_FIXTURE_PATH` =
Doors Open ("Fixture file: Doors Open.wav") 764 passed, 0 failed, 51 ignored.
`cargo fmt --check` flagged the new test's line wrapping; after the rustfmt
follow-up it is clean and the four `mp3::tests` pass again. The iPhone,
Android, `npm test` and demo lanes were not rerun: none of them builds the
changed code.
