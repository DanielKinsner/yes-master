# 0.9.6 merge: export evidence (2026-12-23)

Evidence for the "2026-12-23" block in `docs/OPEN_THREADS_AND_DECISIONS.md`.
No audio is kept here.

`export-98093c7.json` is the export-identity harness
(`src-tauri/tests/export_baseline.rs`) on `98093c7`, office Windows PC, Rust
1.100.0, the staged encoder of the earlier records
(`9a473b40770b9b321187abdac77ac71837ee5c40784cab9a1fe876377ac9d86f`) and
`AMS_REAL_FIXTURE_PATH` = "It's a coat-original-test.wav".

Compared from `../2026-12-08-mp3-quality-2/`:

```powershell
python compare_outside_mp3.py ..\2026-12-11-release-095\export-a471d5b.json ..\2026-12-23-release-096\export-98093c7.json
python compare_outside_mp3.py export-c1e10d7.json ..\2026-12-23-release-096\export-98093c7.json
```

Both compared 794 fields and exit 1, with the same 10 differences: every
`private-bright` entry, "missing in one run". No value differs.

- Against 0.9.5, only the seven MP3 outputs changed (true peak by at most
  0.062 dB, loudness by at most 0.0005 LU).
- Against the quality-2 record of 2026-12-08, those seven MP3 outputs are
  identical, checksums included.

**The gap:** `private-bright` (`funk.wav`) could not run. Its `sources` and
`originals/funk` folders under `test-output/mastering-quality-20260915/` in
the main checkout have been empty since 2026-12-15 10:01. The test
`reach_target_delivers_its_best_pass_on_the_bright_song` skipped for the same
reason. The song is Kevin MacLeod's "Funkorama" (CC BY 4.0); `acquire.py` and
`corpus.json` in that folder hold its address and both SHA-256 values. The
2026-12-08 record covers this song with the same MP3 setting.
