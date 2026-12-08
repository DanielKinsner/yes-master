# Dependency update for 0.9.4: export evidence (2026-12-07)

Evidence for the 2026-12-07 block in `docs/OPEN_THREADS_AND_DECISIONS.md`
(branch `claude/deps-094-rustsec`). No audio is kept here.

## `export-116cfa1.json`

The export-identity harness `src-tauri/tests/export_baseline.rs`, run on the
lockfile commit `116cfa1` on the office Windows PC (Rust 1.100.0), with the
same staged encoder the recorded baseline used
(`9a473b40770b9b321187abdac77ac71837ee5c40784cab9a1fe876377ac9d86f`) and the
same two private fixtures. What the harness records, and how to rerun it, is
described in `../2026-12-01-beta-fixes/README.md`.

Compared from `../2026-12-01-beta-fixes/`:

```powershell
python compare_baseline.py export-baseline.json ..\2026-12-07-deps-094\export-116cfa1.json
```

Result: `compared 987 fields; 0 differences`, exit 0. The same result against
`export-r1.json`. `python check_comparator.py` passed its four controls on the
same day, so a changed checksum would have failed the comparison.

What this shows: with the updated dependencies, every export the harness
makes (89 outputs: track exports in nine formats, a three-song album and the
source analyses) has the same file checksum, decoded-audio checksum and
reported measurements as before the update. Ogg file checksums are not
compared, as the baseline README explains; Ogg is compared by decoded audio.

What it does not show: anything about the installer, the window or the
updater. Those are in the block named above.
