# Smart features on `main`: evidence (2026-12-08)

Evidence for `docs/reviews/2026-12-08-smart-features-on-main.md`. No audio is
kept here.

## `export-f27cdd6.json`

The export-identity harness `src-tauri/tests/export_baseline.rs` on the merged
branch `claude/loving-raman-8a1bf0` at `f27cdd6` (build stamp `f27cdd6`, no
`+`). The engine source did not change after that commit. Office Windows PC,
Rust 1.100.0, the staged encoder the recorded runs used
(`9a473b40770b9b321187abdac77ac71837ee5c40784cab9a1fe876377ac9d86f`, copied
from the main checkout's `src-tauri/binaries` and checked with
`node scripts/check-staged-encoder.mjs`), and the same two private fixtures
(`AMS_REAL_FIXTURE_PATH` = "It's a coat-original-test.wav",
`AMS_BRIGHT_FIXTURE_PATH` = `funk.wav`). The harness renders with default
settings, so Smart Match has no reference and auto gain staging is off.
`cargo test --target-dir target\codex-rc --test export_baseline -- --ignored
--nocapture`: 1 passed, 457 seconds.

Compared from `../2026-12-01-beta-fixes/`:

```powershell
python compare_baseline.py ..\2026-12-08-speed-hunt\export-fe4a076.json ..\2026-12-08-smart-features-on-main\export-f27cdd6.json
python compare_baseline.py export-baseline.json ..\2026-12-08-smart-features-on-main\export-f27cdd6.json
python check_comparator.py
```

Results: `compared 987 fields; 0 differences`, exit 0, for both; the
comparator's four controls passed in the same session.

`export-fe4a076.json` is the speed hunt's run on its branch head. `main` at
the merged commits (`8c8945b`, then `5acd828`) differs from `fe4a076` in
docs only, so it stands for the `main` that was merged.

What this shows: with both features off, every output the harness makes
(track exports in nine formats on three synthetic sources and both private
fixtures, a three-song Album in WAV, FLAC and Ogg, and each source's
analysis) has the same file checksum, decoded-audio checksum and reported
measurements on the merged branch as on `main`. Ogg is compared by decoded
audio, as the baseline README explains.

What it does not show: anything with a feature switched on, preview
playback, the window, an installed build, or anything on a Mac. The file
contains no private paths.
