# 0.9.4 release candidate: export evidence (2026-12-07)

Evidence for the "2026-12-07, evening" block in
`docs/OPEN_THREADS_AND_DECISIONS.md`. No audio is kept here.

## `export-54a1248.json`

The export-identity harness `src-tauri/tests/export_baseline.rs`, run on
`54a1248` (branch `claude/release-0.9.4`: the dependency update, the Preview
LUFS speed-up, version 0.9.4) on the office Windows PC (Rust 1.100.0), with
the same staged encoder the recorded baseline used
(`9a473b40770b9b321187abdac77ac71837ee5c40784cab9a1fe876377ac9d86f`) and the
same two private fixtures. The run took 523 seconds. What the harness
records, and how to rerun it, is described in
`../2026-12-01-beta-fixes/README.md`.

Compared from `../2026-12-01-beta-fixes/`:

```powershell
python compare_baseline.py export-baseline.json ..\2026-12-07-release-094\export-54a1248.json
python compare_baseline.py ..\2026-12-07-deps-094\export-116cfa1.json ..\2026-12-07-release-094\export-54a1248.json
```

Result of each: `compared 987 fields; 0 differences`, exit 0.
`python check_comparator.py` passed its four controls in the same run, so a
changed checksum would have failed the comparison.

What this shows: with the speed-up's limiter scan and the updated
dependencies together, every export the harness makes (89 outputs: track
exports in nine formats, a three-song album and the source analyses) has the
same file checksum, decoded-audio checksum and reported measurements as the
recorded 0.9.3-line baseline. Ogg file checksums are not compared, as the
baseline README explains; Ogg is compared by decoded audio.

What it does not show: anything about preview playback, the installer, the
window or the updater, and nothing on a Mac.
