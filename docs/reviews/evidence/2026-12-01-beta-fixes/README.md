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
sample-rate conversion and 16-bit dither: 72 track exports. Each source also
has one `source_analysis` entry. A synthetic three-song album is rendered as
WAV, FLAC and Ogg (per-song files and the continuous file): 12 album outputs.

**Track exports** (72): file SHA-256 and size, SHA-256 of the PCM the crate's
own decoder reads back, decoded frames/rate/channels, and the render report's
integrated loudness, true peak, LRA, rate and bit depth. Every track export is
rendered twice in a run; `file_hash_repeats_within_run` is false only for Ogg,
whose container carries a random stream serial number per encode. Ogg outputs
are therefore compared by decoded PCM and measurements, never by file hash.

**Album outputs** (12) are narrower evidence: file SHA-256 and size, decoded
PCM SHA-256, decoded rate, channel and frame counts. Their report measurements
are null (the album path returns no per-file report into this harness), and
each album output is rendered once per run, so there is no within-run repeat
for them. They are compared across runs like the rest.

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
(it skips only Ogg's file hash and size). It exits 0 only when every compared
field matches, and 1 on any difference, an output or a field present in one
run only, or nothing compared (repair R5; before that it printed the
differences but always exited 0. Repair R11: a field absent from one run used
to compare equal when the other run's value was null). `python
check_comparator.py` keeps the controls: a known match (`export-baseline.json`
against `export-s9.json`) must exit 0, and a copy of `export-s9.json` with one
decoded PCM checksum changed, one output removed, or one null report field
removed, must exit non-zero.

## `export-0829c4c.json`

The same harness rerun on the S1 commit `0829c4c`. `compare_baseline.py`
against `export-baseline.json`: 987 fields compared, 0 differences. This shows
the baseline is reproducible run to run and that S1 changed no export.

## `export-s7.json`, `export-s8.json`, `export-s9.json`

The harness rerun after each Tier 2 engine change (S7, S8, S9; build stamps
show the parent commit plus that slice's uncommitted change). Each compared
with `export-baseline.json`: 987 fields, 0 differences, exit 0 (re-checked
with the R5 exit status).

## `repairs/`

Before-and-after runs for the repair slices R1 to R7: each file names the
commit it ran on, the command, and the output. The "before" run is the same
regression test against the pre-fix code.
