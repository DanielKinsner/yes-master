# 0.9.5 release candidate: export evidence (2026-12-11)

Evidence for the "2026-12-11" block in
`docs/OPEN_THREADS_AND_DECISIONS.md`. No audio is kept here.

## `export-a471d5b.json`

The export-identity harness `src-tauri/tests/export_baseline.rs`, run on
`a471d5b` (branch `claude/095-codex-fixes`: `main` at `37fcbae`, the four
fixes from Codex's review, version 0.9.5 and the re-taken captures; build
stamp `a471d5b`, no `+`) on the office Windows PC (Rust 1.100.0), with the
same staged encoder the recorded baseline used
(`9a473b40770b9b321187abdac77ac71837ee5c40784cab9a1fe876377ac9d86f`) and the
same two private fixtures (`AMS_REAL_FIXTURE_PATH` = "It's a
coat-original-test.wav", `AMS_BRIGHT_FIXTURE_PATH` = `funk.wav`). The
harness renders with default settings, so Smart Match has no reference and
auto gain staging is off. `cargo test --target-dir target\codex-rc --test
export_baseline -- --ignored --nocapture`: 1 passed, 511 seconds. What the
harness records, and how to rerun it, is described in
`../2026-12-01-beta-fixes/README.md`.

Compared from `../2026-12-01-beta-fixes/`:

```powershell
python compare_baseline.py ..\2026-12-08-speed-hunt\export-fe4a076.json ..\2026-12-11-release-095\export-a471d5b.json
python compare_baseline.py ..\2026-12-08-rebounce-fix\export-c64292c.json ..\2026-12-11-release-095\export-a471d5b.json
python compare_baseline.py export-baseline.json ..\2026-12-11-release-095\export-a471d5b.json
python check_comparator.py
```

Result of each comparison: `compared 987 fields; 0 differences`, exit 0
(against `main` before the smart features, against the fix set, and against
the original baseline). The comparator's four controls passed in the same
run.

This is the comparison that covers finding 1's change to `dsp.rs`: the
post-limiter gain ring and the rescaled inherited memory run only on a chain
that inherited another chain's state during a live edit. An offline render
never does, and every rendered checksum and measurement here is unchanged.
