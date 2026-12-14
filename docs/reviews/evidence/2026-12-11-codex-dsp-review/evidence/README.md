# Evidence guide

The report and waveform are self-contained after extracting the ZIP. Open playback.html locally. The waveform contains the first 721 samples after the 48 kHz stereo edit for the left channel. The CSV files include 9,000 samples each. No audio file or executable is included.

## Reading the evidence

- `verified.log` comes from `route.rs` on 37fcbae. `control true` republishes identical coefficients. `control false` switches to the named state. The AGS case injects the exact gains returned by the engine, and the landing gains are calculated independently for both chains. The native playback command queue and asynchronous cache scheduling are outside this probe. The code reads actual PCM from the live Mastered source with a matching device rate and inactive swap fade. `mid` is the maximum absolute sample across the transition. `stable` records the reference windows before and after it.
- `public.rs` and `public.log` are the equivalent input gain probe on the 0.9.4 Rust tree. It uses a larger source amplitude than the AGS case. Compare each transition with its own unchanged control.
- `fit.rs` searches synthetic normalized six-band profiles. `fitrange.rs` measures one counterexample with a 4,096-point grid per band. Units are dB in the order sub, bass, low mids, mids, presence, air. The two logs are from 37fcbae.
- `stamp.rs` writes synthetic temporary WAVs and restores the timestamp on the replacement. `stamp.log` records the render-time lookup and a fresh analysis on 37fcbae.
- `review.mjs` injects `review-cases.txt` into the existing hook test in memory. The expectation failures are deliberate regression checks. `ui-67.txt` and `ui-7b.txt` are output excerpts. In a checkout of either reviewed smart-feature revision, with the existing frontend dependencies, run the following from the repo root, replacing the config path with the extracted path.

```powershell
node node_modules/vitest/vitest.mjs run --config 'C:\path\to\evidence\review.mjs' -t 'review (queued|focus|shortened)'
```

- `tests.txt` contains excerpts from the stock test runs. New failing cases are separate from these counts. I used the locked Rust dependency graph with default features, the dev/test profile and Rust 1.100. The probes were compiled as standalone binaries against Cargo's `yes_master_lib` rlib with rustc, edition 2021, optimization level 1. The audio probes use the repo's source modules because their types are crate-private. Their `#[path]` entries record the worktrees in use at review time. Point them to the corresponding pinned checkout before recompiling. Link the same `rodio`, `rubato` and `audioadapter_buffers` builds as the engine, or `hound` for the file-version probe. The probes are source evidence and depend on the project and build environment.

