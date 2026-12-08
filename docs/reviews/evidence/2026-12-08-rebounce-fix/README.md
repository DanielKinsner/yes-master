# Re-bounce fix: evidence (2026-12-08)

Evidence for `docs/reviews/2026-12-08-rebounce-fix.md`. No audio is kept
here.

## `export-bbf2d82.json`

The export-identity harness `src-tauri/tests/export_baseline.rs` on
`claude/loving-raman-8a1bf0` at `bbf2d82` (build stamp `bbf2d82`, no `+`).
The engine source did not change after `440efdb`; nothing but documents
changed after `bbf2d82`. Office Windows PC, Rust 1.100.0, the same staged
encoder and the same two private fixtures as the recorded runs
(`AMS_REAL_FIXTURE_PATH` = "It's a coat-original-test.wav",
`AMS_BRIGHT_FIXTURE_PATH` = `funk.wav`). The harness renders with default
settings, so Smart Match has no reference and auto gain staging is off.
`cargo test --target-dir target\codex-rc --test export_baseline -- --ignored
--nocapture`: 1 passed, 416 seconds.

Compared from `../2026-12-01-beta-fixes/`:

```powershell
python compare_baseline.py ..\2026-12-08-smart-features-on-main\export-f27cdd6.json ..\2026-12-08-rebounce-fix\export-bbf2d82.json
python compare_baseline.py ..\2026-12-08-speed-hunt\export-fe4a076.json ..\2026-12-08-rebounce-fix\export-bbf2d82.json
python compare_baseline.py export-baseline.json ..\2026-12-08-rebounce-fix\export-bbf2d82.json
python check_comparator.py
```

Results: `compared 987 fields; 0 differences`, exit 0, for all three; the
comparator's controls passed in the same session (exit 0).

What this shows: with both features off, every output the harness makes has
the same file checksum, decoded-audio checksum and reported measurements
after the re-bounce fix as before it and as on `main`. The harness renders
through the engine directly and replaces no file, so it does not exercise
the fix itself; `src-tauri/tests/source_rebounce.rs` does.
