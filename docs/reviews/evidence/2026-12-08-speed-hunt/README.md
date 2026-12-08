# Speed hunt evidence (2026-12-08)

Evidence for `docs/reviews/2026-12-08-speed-hunt.md`. No audio is kept here.

## `export-299f2bb.json`

The export-identity harness `src-tauri/tests/export_baseline.rs` on this branch
(build stamp `299f2bb+`: the `+` is an uncommitted edit to the test-only
`speed_bench.rs`, which the harness binary does not compile; `src-tauri` is
identical to `92d64b1`). The engine changed once after this run: `94b229a`
corrects the progress fraction a cancelled render reports (`engine.rs`, cancel
path only); `export-fe4a076.json` below covers the branch head. Office Windows
PC, Rust 1.100.0, the staged encoder the recorded baseline used
(`9a473b40770b9b321187abdac77ac71837ee5c40784cab9a1fe876377ac9d86f`, copied
from the `beta-fixes-90f815` worktree and checked with
`node scripts/check-staged-encoder.mjs`), and the same two private fixtures
(`AMS_REAL_FIXTURE_PATH` = "It's a coat-original-test.wav",
`AMS_BRIGHT_FIXTURE_PATH` = `funk.wav`). The run took 459 seconds.

Compared from `../2026-12-01-beta-fixes/`:

```powershell
python compare_baseline.py export-baseline.json ..\2026-12-08-speed-hunt\export-299f2bb.json
python compare_baseline.py ..\2026-12-07-release-094\export-54a1248.json ..\2026-12-08-speed-hunt\export-299f2bb.json
python check_comparator.py
```

Results: `compared 987 fields; 0 differences`, exit 0, for both; the
comparator's four controls passed in the same session.

What this shows: with the analysis, export/Album render and dynamics changes,
every output the harness makes (track exports in nine formats on three
synthetic sources and both private fixtures, a three-song Album in WAV, FLAC
and Ogg, and each source's analysis) has the same file checksum,
decoded-audio checksum and reported measurements as the recorded baseline and
as 0.9.4. Ogg is compared by decoded audio, as the baseline README explains.

What it does not show: preview playback, the window, an installed build, or
anything on a Mac.

## `export-fe4a076.json`

The same harness on the branch head after `94b229a`, run by the 0.9.4
release session in this worktree: commit `fe4a076` (build stamp `fe4a076`,
no `+`), Rust 1.100.0, the same staged encoder (`9a473b40…`) and the same
two private fixtures. `cargo test --target-dir target\codex-rc --test
export_baseline -- --ignored --nocapture`: 1 passed, 463 seconds.

Results: `compare_baseline.py` against `export-baseline.json` and against
`../2026-12-07-release-094/export-54a1248.json`: `compared 987 fields; 0
differences`, exit 0, for both; `check_comparator.py`: all four controls
passed. Re-checked by this branch's session against the same two files and
against `export-299f2bb.json`: 987 fields, 0 differences each. The file
contains no private paths.
