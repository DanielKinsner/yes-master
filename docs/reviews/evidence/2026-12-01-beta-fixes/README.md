# Beta-fix branch evidence (2026-12-01)

Evidence for `docs/reviews/2026-12-01-beta-fixes.md`. No audio is kept here.

## `export-baseline.json` (plan D4, Slice 0)

Written by the opt-in harness `src-tauri/tests/export_baseline.rs` on the
release-line engine (commit `2cbb9a1`: the harness commit on top of `5a18eaf`;
the stamp's `+` is frontend-only work in progress, no Rust source differed from
`2cbb9a1`). Run on the office Windows PC with the staged, hash-verified encoder.

Sources:

- three synthetic files generated in the test (44.1 kHz mono 16-bit, 48 kHz
  stereo 24-bit, 96 kHz stereo 32-bit float);
- `private-real`: the owner's "It's a coat" original (`AMS_REAL_FIXTURE_PATH`);
- `private-bright`: the September 15 bright fixture `funk.wav`
  (`AMS_BRIGHT_FIXTURE_PATH`).

Each source is rendered in nine export shapes (WAV 24/16/32f, FLAC, AIFF,
MP3 320, M4A 256, AAC 256, Ogg q6) with the analysis recommendation, and the
synthetic sources also with a coloured "Loud + CD profile" variant that forces
sample-rate conversion and 16-bit dither. A synthetic three-song album is
rendered as WAV, FLAC and Ogg (per-song files and the continuous file).

Per output: file SHA-256 and size, SHA-256 of the PCM the crate's own decoder
reads back, decoded frames/rate/channels, and the render report's integrated
loudness, true peak, LRA, rate and bit depth. Every render is done twice;
`file_hash_repeats_within_run` is false only for Ogg, whose container carries
a random stream serial number per encode. Ogg outputs are therefore compared
by decoded PCM and measurements, never by file hash.

To compare a later commit, rerun the harness to a new JSON and diff them:

```powershell
cd src-tauri
# The two private fixture paths are listed in the plan's section 3.
$env:AMS_REAL_FIXTURE_PATH = "<path to It's a coat-original-test.wav>"
$env:AMS_BRIGHT_FIXTURE_PATH = "<path to funk.wav>"
$env:YES_MASTER_EXPORT_BASELINE_OUT = "..\test-output\beta-fixes\export-<commit>.json"
cargo test --target-dir target\codex-rc --test export_baseline -- --ignored --nocapture
```

Then compare: `python compare_baseline.py export-baseline.json <new run>.json`
(it skips only Ogg's file hash and size).

## `export-0829c4c.json`

The same harness rerun on the S1 commit `0829c4c`. `compare_baseline.py`
against `export-baseline.json`: 987 fields compared, 0 differences. This shows
the baseline is reproducible run to run and that S1 changed no export.
