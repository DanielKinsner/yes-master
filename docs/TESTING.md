# Testing

## Choose verification by scope

**Owner-approved operating update, 2026-09-05:** use focused regressions and
experiments while iterating, then affected suites at a coherent checkpoint.
Run applicable full integration/platform gates before merge or release; those
gates are not a ritual before every small local commit. A checkpoint is a
complete behavioral change, not an arbitrary file or number of lines.

| Change | Checkpoint evidence | Additional integration evidence |
| --- | --- | --- |
| Docs or comments | Links, factual consistency, whitespace; existing doc-contract tests if affected | No app build solely for prose |
| Frontend logic/state | Focused regression, frontend tests and production build | Native evidence when the behavior depends on native APIs/audio |
| Rendered UI | Frontend checks plus `npm run verify:headless` before declaring the slice complete; inspect relevant captures | Refresh affected deterministic assets/manifest; native accessibility/scaling where relevant |
| Rust behavior | Focused regression, formatting, strict Clippy and applicable Rust suite | Native playback/output measurements for claims not proved by unit tests |
| Shared types, commands, or behavior used by bridges | Relevant desktop/contract regressions | Affected iPhone check + tests and Android host tests + API-29 cross-check before integration |
| DSP, export, or audition-trust behavior | Mechanical reference comparisons and focused native evidence | Slow fixture lane before merge; targeted listening when sound changes; exact platform evidence |
| Packaging/native shell/configuration | Build and exercise the affected native surface | Installer/package build for affected platform; final desktop integration/release retains required package/platform checks |

Explain the selected scope and any unavailable evidence. Reuse a passing run for
unchanged code/configuration; repeat it when changes or findings invalidate it.
Do not silently weaken acceptance criteria or call an unavailable check passed.
Tests of numerical correctness, real audio deadlines, subjective sound, and
installed behavior establish different things.

## Fast Lane

Commands below are a menu for the scope above, not a mandatory sequence for
every edit. `npm run verify:fast` is a broad convenience runner covering
frontend, desktop Rust, iPhone, and Android. Use the named lane wrappers or
explicit commands when only one surface is affected. CI/release requirements
remain defined by their workflows and the live release gate.

Run from repo root:

```powershell
npm test
npm run build
```

Run from `src-tauri`:

```powershell
cargo fmt --check
cargo clippy --target-dir target\codex-rc --all-targets -- -D warnings
cargo test --target-dir target\codex-rc
```

`cargo test --lib --target-dir target\codex-rc` is useful for a focused library
iteration. A subsequent full `cargo test` already includes library tests; do not
require both back-to-back as separate proof. If the full suite is run with the
fixture flag below, it also supplies the corresponding ordinary Rust test evidence.

Run `npm run build:windows` (or the documented Mac packaging lane) for packaging
changes and applicable final desktop integration/release checks. Installer
generation is not required for each documentation, helper, or visual iteration.

The explicit `target\codex-rc` directory avoids collisions with a running debug
app that may lock the default target executable on Windows.

For native window changes, cold-launch the installed package on the actual
display and inspect the whole window before moving or zooming it. On the M4
Mac, builder centering could move an already fitted 1512px-wide window 204px
off-screen after setup returned. Startup placement now belongs to the display
fit routine; its config regression prevents re-enabling that competing center
operation. A passing config test does not replace the native launch check.

## Listening follow-through regression coverage

`src-tauri/tests/mp3_export.rs` verifies normal mastered-PCM encoding parity,
source protection, incremental-ready callback order, Album rail order/override/
gap assembly, single continuous encode, decoded measurements and cancellation.
The `mp3` module tests all four bitrates at 32/44.1/48 kHz in mono and stereo,
collision handling and cancellation. These encoder tests require desktop's
`app-runner` feature; mobile bridges deliberately retain their prior WAV scope.
Use an independent decoder on an actual native export as well as these tests.
MP3 frame duration includes delay/padding; compare gapless decoded frames before
calling duration drift a defect. Delivered peaks may exceed pre-encode peaks.
MP3 receipt decoding must preserve samples above full scale; the synthetic
`receipt_decode_preserves_peaks_above_full_scale` regression detects decoder
clamping separately from peak estimation. Continuous Album receipts carry their
own decoded peak. The [B4 codec matrix](reviews/2026-09-15-encoded-peak-verification.md)
records qualified-meter/independent comparisons, exact lossless parity, bounded
correction failures and advisory scope. Run the opt-in lossless negative test with
`cargo test --lib lossless_readback_rejects_changed_pcm_frames_and_channels -- --ignored`.

The `transport-and-order` browser case drives actual pointer and keyboard rows,
insertion feedback, selection preservation, Return to start and edge scrolling.
The hook suite covers armed loops, playing/paused/end state and obsolete preview
preparation. `rail-mode-consistency` also compares header and waveform bounds.
`mp3-export` verifies encoding/bitrate controls do not reset Intensity and receipts
show the delivered bitrate. These browser scenarios use the preview bridge;
they do not establish native audio deadlines or sound quality.

The same browser probe also exports FLAC, M4A, ADTS AAC, Vorbis and AIFF,
checks default quality and delivered receipt identity, and preserves Intensity.
With a verified encoder staged, explicitly run `cargo test --test export_formats
-- --ignored` and `cargo test --test album_export_formats -- --ignored` for the
new-format engine matrices. These opt-in tests do not silently count as part of
ordinary `cargo test`. Package and independent-file verification are documented
in [the encoder source record](third-party/audio-encoders.md).

Set `YES_MASTER_INDEPENDENT_FFMPEG` to an independent FFmpeg 9+ executable for
the explicit Track matrix. Its M4A regression decodes the actual application
encoder's files and requires exact frame counts at 44.1/48 kHz, mono/stereo,
and short/non-round programme lengths. Older decoders can ignore edit-list tail
trimming and conceal a millisecond-duration rounding defect; do not substitute
one to make this regression pass.

## Device-rate gain preparation checks

The [device preparation record](reviews/2026-09-15-device-gain-preparation.md)
distinguishes protected file PCM from the device-derived gain. Focused desktop
regressions cover compensated source landing, post-device correction, full-file
cache reuse/invalidation and byte limits, concurrent gain-plan publication,
raw/output revisions, small attenuation, seek and callback allocation behavior.
The ordinary compensating-edit regression freezes a 0.01 dB maximum deviation
from the previous crossfade in each 5 ms window across eight +/-12 dB cases.
`compensating_device_and_volume_match_edits_preserve_combined_level` separately
checks simultaneous inverse gain changes and interruptions at 44.1/48/96 kHz;
the same 0.01 dB criterion retains its original failed 1.023 dB witness. Zero-gain
ramps must remain finite, monotonic and allocation-free. The ignored
`audio::native_callback_bench::mastering_quality_gain_transition_callback_bench`
uses the existing callback source/report/file-rate environment and sends 1,200
gain edits at 5 ms intervals with fixed DSP coefficients. Keep it distinct from
the existing 120-EQ-edit probe; see the [combined-gain record](reviews/2026-09-15-combined-gain-transition.md).
Additional tests compare actual source-gain/SRC PCM around the existing unity
shortcut and require fresh reconstruction before gain planning when the full-file
residual bound becomes inaccurate. These tests do not prove every dynamic
transition or hardware reconstruction meets a ceiling.
The new cancellable SRC entry rejects nonfinite PCM before the FFT backend and
checks cancellation during validation and conversion without changing valid PCM.

`audio::delivery_rate_probe::mastering_quality_protected_device_whole_files` is
an opt-in complete-original-source production/offline PCM comparison. Supply a
restored-source/settings manifest in `YES_MASTER_DEVICE_LIVE_INPUTS` and a fresh
`YES_MASTER_DEVICE_LIVE_OUTPUT` directory. Independently verify the written
complete WAVs with the frozen SOXR16/64 and LUFS checker; short synthetic route
comparisons do not replace this lane. Existing native lifecycle and callback
probes cover actual output response separately. The research helper
`scripts/research/mastering-quality-implementation-20260915/observe-native-test.ps1`
records a copied native test executable's hash, wall/CPU/memory observations and
separate stdout/stderr without changing OS volume or opening a visible helper.
These are process observations under the recorded workload, not DAC latency,
subjective listening or installer evidence.

Qualified peak passes split independent blocks across a bounded worker budget
(September 22). `peak_meter` regressions require every reported field to equal
the single-thread measurement for refinement-exercising signals, uneven splits,
staged WAV readers and dithered delivery reads; they also cover ordered block
ranges, cancellation and the shared budget. Test builds read
`YES_MASTER_PEAK_WORKERS` (for example `1`) so native callback benches can
compare single-thread and budgeted measurement on the same machine. Record the
device and granted callback sizes; a large-buffer device does not establish
low-latency interface headroom.

Preview LUFS edit wait (December 7). Exactness regressions hold each speed-up
to the previous results bit for bit: `ramp_envelope_matches_the_reference_scan_exactly`
and `limiter_output_and_state_match_the_reference_scan_exactly` compare the
blockwise limiter scan with the original one-frame scan (200,000 queue shapes;
whole-limiter output, gain and queue at 44.1-192 kHz, mono and stereo);
`offline_threaded_render_matches_process_interleaved_exactly` compares the
offline render with zero, one and two spare threads against
`process_interleaved` (output, flushed tail and final state);
`planned_gain_is_exactly_the_gain_delivery_applies` and
`same_rate_reuse_and_overlapped_verification_match_the_sequential_original`
cover the early gain plan, same-rate device reuse and overlapped verification.
Two opt-in timings, never CI assertions:

```powershell
# One cache-missing edit through the production preparation, per song.
# Optional: _RUNS, _STAGES, _FILE_RATE, _DEVICE_RATE, _LOOP_SECS.
$env:YES_MASTER_PREVIEW_BENCH = 'C:\path\a.wav;C:\path\b.wav'
cargo test --release --lib preview_preparation_bench -- --ignored --nocapture
# Muted native AudioPlayer: Intensity edits with Preview LUFS on, timed until
# the measurement settles and the emitted output carries it.
$env:YES_MASTER_BENCH_MUTE = '1'; $env:YES_MASTER_BENCH_FILE = 'C:\path\song.wav'
$env:YES_MASTER_LANDING_WAIT_REPORT = 'C:\path\fresh-report.json'
cargo test --release --lib mastering_quality_preview_lufs_edit_wait -- --ignored --nocapture
```

The bench prints each edit's gains as bit patterns, so a before/after pair of
runs also shows whether the landing changed.

## Audio correctness regressions

`cargo test` includes `tests/audio_invariants.rs` without private fixtures or
opt-in flags. It generates deterministic signals and checks preview/export
landing on a quiet-middle/loud-ends track, compressor monotonicity, stereo and
sample-rate invariance, saved-file metering, float headroom, and limiter attack
and independently measured true peaks (48 rate/frequency/phase/burst cases up
to 192 kHz). `tests/album_render.rs` additionally checks delivered-file LUFS and
continuous/per-track PCM parity at all three supported bit depths.
Album records also verify resolved targets and independently measured delivered
true peak. `tests/realtime_meter.rs` tracks allocations during three minutes of
synthetic playback plus reset, and compares the bounded live meter against exact
integration across loud, quiet, and silent sections at three sample rates.

Audio controller tests exercise actual background Volume Match/landing worker
messages, cache-only cold lookup, pending toggles, same-source A/B worker reuse,
and source-epoch isolation when an output-device change recreates the controller.
The B3 Original streaming path additionally uses ignored native tests
`mastering_quality_original_native_lifecycle` and
`mastering_quality_stream_failure_is_visible`. They require an output device;
the lifecycle probe requires `YES_MASTER_BENCH_MUTE=1`, an existing source in
`YES_MASTER_BENCH_FILE` and a fresh `YES_MASTER_LIFECYCLE_REPORT` path. The
negative probe mutes its own sink and injects a conversion failure. See the
[live-rate ledger](reviews/2026-09-15-live-rate-verification.md) for scope and results.
The output-revision regressions require both converter buffers and FFT overlap
to drain before acknowledging new settings, including the last mixed DSP frame
and seek resets. The muted Mastered lifecycle probe separately records background
measurement and emitted-output revisions, including a prepared paused cache hit.
Do not report these observations as DAC/speaker latency or collapse them into
one preparation timing.
Mastered uses `canonical_mastered_route_matches_finite_offline_cascade` for
sample-identical finite route comparisons and the ignored
`mastering_quality_canonical_live_rates` matrix with a fresh
`YES_MASTER_RATE_REPORT` JSON path. `mastering_quality_mastered_rate_lifecycle`
uses the same mute/source/report environment as the Original lifecycle. The
ignored `mastering_quality_streaming_callback_bench` accepts a fresh
`YES_MASTER_CALLBACK_REPORT` and optional `YES_MASTER_CALLBACK_FILE_RATE` to
load both converters and the concurrent background preparation at the requested
delivery rate. Each worker result records `file_rate`; verify it when comparing
loads. Before the September 22 Mac follow-up, that override changed only the
live converter while background preparation stayed at 48 kHz. Historical runs
retain their measured callback results but do not establish a 96 kHz background
load. Its requested/granted block sizes remain separate facts.
Run native probes and Cargo suites serially within one target directory on
Windows; a build-stamp change while the test executable is open can block linking.
`preview_codec_resolution_preserves_processing_and_requested_intent` checks
672 format/profile/rate/precision combinations. The preparation-cache regression
checks rate invalidation, precision-only reuse and direct whole-delivery parity.
The ignored `mastering_quality_codec_native_routes` uses test-only mute
(`YES_MASTER_BENCH_MUTE=1`) and a fresh `YES_MASTER_CODEC_REPORT` path to exercise
all seven encodings through actual native play/update handlers. It qualifies
pre-encode PCM routing, not lossy decoded fidelity. The Track hook regression
covers encoding changes, obsolete prewarm cancellation and retained user settings.
`cargo run --example limiter_bench` is a deterministic throughput diagnostic;
wall-clock performance thresholds are deliberately not CI assertions.

Output snapshots remain a separate change detector. When a mathematical DSP
correction intentionally changes them, keep existing tolerances, explain the
delta, and record listening approval separately. Passing snapshots alone does
not establish mathematical correctness or sound quality.
`tests/filter_precision.rs` reproduces source-normalization sensitivity on
synthetic low-frequency/noise inputs at 44.1/48/96 kHz, mono/stereo, and -40/-80
dB. The 1e-5 processed-sample budget is a numerical regression, not an audibility
threshold. Before the feedback precision correction all 12 cases failed; old
preset references remain under `preset_byte_identity/f32-feedback-20260915/`,
and the active reference tolerance stays 1e-6.

Frontend regressions cover delivered versus source receipt values, LRA wording,
resolved signal-chain activity, and removal of stale processing readouts. The
headless Standard scenario checks full control bounds and pointer reachability
at the supported minimum size before any scrolling; a screenshot or successful
auto-scrolling click alone is insufficient.

## Landing Marketing Proof (U7)

```powershell
npm run verify:landing-assets   # the gate — offline, no browser, milliseconds
npm run capture:landing         # recapture after changing a captured surface
npm run optimize:landing-art    # re-derive hero/icon variants from the master art
```

A screenshot on a marketing page has no expiry. The two desktop UI images
shipped from a 2026-06-28 capture and then U9, U10 and U11 changed the console
underneath them. Nothing failed, because nothing could.

`src/assets/landing/manifest.json` binds every capture to a **capture-input
digest**: a content hash over the explicit file list in
`scripts/lib/landing-assets.mjs` (`CAPTURE_INPUTS`) — the app shell, every
component, `preview-mock.ts`, and the capture script itself. Edit any of them
without recapturing and the gate fails.

**It is a content digest, not `HEAD`.** HEAD advances for reasons that cannot
affect a screenshot — docs, Rust, CI config — and a gate that cries wolf on
every commit is a gate people mute. An unrelated commit leaves valid proof
valid; this is verified by a negative control.

The gate catches four failures: **stale** (inputs changed), **missing**
(manifest promises a file that is absent), **altered** (bytes differ from the
capture), and **heavy** (eager imagery over 1.5 MB). It also fails if any
mobile UI image is imported by the landing page (R7).

**Eager budget.** Every capture is below the fold and `loading="lazy"` with a
declared intrinsic size; the hero art ships as a 1280w/3840w `srcSet` derived
from the owner's ultra-wide console plate (2026-09-01, a real session on
screen), so the hero can run full-bleed at every width. Since 2026-09-01 the page's plates are the owner's real-session
screenshots, bound in the manifest under `ownerCaptures` (hash, size, import);
the deterministic captures remain the mechanical regression evidence. Eager
imagery stays well under the
1.5 MB budget. Do not raise the budget — shrink the art. The pristine hero
master lives at `hero-control-room-studio-source.jpg`, is imported by nothing,
and reaches no bundle; the shipped variants are always re-derived from it so
repeated runs cannot stack generation loss.

## Visual EQ drag torture (manual, browser)

```powershell
node scripts/verify-eq-drag.mjs test-output   # needs the dev server on :5199 (or --url)
```

Pushes all seven EQ nodes to their frequency floors/ceilings and ±12 dB in the
real browser build and asserts clamping (via the live readout), band ordering
at the extremes, double-click reset, the panel reset button, one-step undo,
user-preset round trip, Standard↔Advanced round trip, album-mode drag, and a
clean console. Not a gate — run it after touching `VisualEqPanel.tsx` or the
EQ setters in `useTrackMaster.ts`.

## Headless Web Lane (landing + `/app`)

The default repeatable browser check for anything that renders. One command,
no prerequisites, no manually started server:

The `rail-mode-consistency` case measures nested right-rail overflow, matching
Track/Album section/footer bounds, and tooltip hover/focus at three sizes. It
also samples Width during mode switches; hook tests supply delayed/obsolete
backend replies. Page-level overflow and settled screenshots alone do not prove
these contracts.

```powershell
npm run verify:headless
```

It builds once, starts its own preview server on a free port, runs the landing
responsive suite and the `/app` scenario suite against it, and tears the server
down on every exit path. Evidence (screenshots + `summary.json`) lands under
`test-output/headless/<timestamp>/`.

**Browser runtime.** The lane uses Playwright's **bundled Chromium**, pinned by
the `playwright` entry in `package-lock.json` — deliberately not the installed
Chrome channel, whose version is whatever Chrome last auto-updated to and which
does not exist on a CI runner at all. Install it once per machine:

```powershell
npx playwright install --with-deps chromium
```

**A missing browser fails the lane.** This is a gate; a gate that skips itself
when a dependency is absent reports green and is worse than nothing.

## Try-it Engine Lane (website demo WASM)

The landing page's "Try it on your mix" demo runs the desktop's DSP and source
analysis compiled to WebAssembly (`web/tryit/wasm`, output checked in under
`src/tryit/engine/`). The binary is built by hand, so drift is guarded by a test:

```bash
npm test -- src/tryit            # 31 tests incl. engine-stamp.test.ts
npm run build:tryit-wasm         # rebuild + restamp after touching any tracked source
```

`engine-stamp.test.ts` recomputes a hash of the tracked desktop sources
(`types.rs`, `dsp.rs`, `export_format.rs`, `analysis.rs`, `deep_analysis.rs`,
`confidence.rs`, `guardrails.rs`, plus the crate's own files) and fails, naming
the drifted files, until the engine is rebuilt and `src/tryit/engine/` is
committed. Needs `rustup target add wasm32-unknown-unknown` and
`cargo install wasm-bindgen-cli --version 0.2.128 --locked`. The desktop crate
is unaffected by the engine; changing DSP without rebuilding only makes this
test red, never the app. Browser behavior evidence lives in
`docs/reviews/2026-09-14-web-tryit-rebuild.md`.

## RustSec Gate (audit S-01/S-02)

CI runs `cargo audit --deny unsound --ignore RUSTSEC-2024-0429 --file <lock>`
over all three lockfiles (desktop, iPhone, Android). `--deny unsound` fails
closed: a new unsoundness advisory turns CI red instead of warning into the
void (that blind spot let RUSTSEC-2026-0190 in `anyhow` sit unnoticed). The
single exception is **exactly** `RUSTSEC-2024-0429` — the Linux-only
GTK3/`glib 0.18` path Tauri pulls in — because Linux is deferred for this
beta; remove the `--ignore` when upstream leaves `glib 0.18`. Never widen the
exception to a category or suppress all warnings. Locally:

```powershell
cargo audit --deny unsound --ignore RUSTSEC-2024-0429 --file src-tauri/Cargo.lock
cargo audit --deny unsound --ignore RUSTSEC-2024-0429 --file apps/iphone-native/rust/Cargo.lock
cargo audit --deny unsound --ignore RUSTSEC-2024-0429 --file apps/android-native/rust/Cargo.lock
```

The static half of the gate (`release-readiness.test.ts`) pins all three CI
commands to that exact shape.

**Accessibility scans (audit A-02).** Axe-gated scenarios run the committed
`axe-core` build (pinned by the lockfile, injected from `node_modules`, never a
CDN) against WCAG 2.0/2.1 A + AA tags on the live settled state. Any violation
fails the lane; `incomplete` results are persisted in `summary.json` as review
evidence, not passes. An `axeCoverage` ledger requires each expected
state/viewport pair to be scanned exactly once with a positive rule total, so a
silently skipped or empty scan is a failure. Do not suppress a rule to green
the lane — a real violation gets its own focused fix commit.

Scans are **settled first** (phase-A review #1): before axe and the
screenshot, the runner awaits every finite CSS animation and fails if one is
still running — axe composites real pixels, and a scan taken during the 160ms
overlay entrance once measured the receipt's muted text at 4.07:1 while the
settled page passed. `--force-axe-fail <scenario>` is the standing negative
control: it plants a deliberately unreadable element after settle and the
named scenario's scan must go red, proving the gate can fail.

**Landing quality gates (added U8).** The matrix is now **13 viewports** —
`320×568` was added because S-A3 names it and nothing covered it. At every
viewport the lane also asserts: the acquisition CTAs are contained (per the
nav/hero rule below), no in-page link points at a missing section, every
external link is https and carries `rel` on `_blank`, exactly one `h1` with no
skipped heading levels, a `<main>` landmark, a skip link targeting `#main`,
title/description/canonical sanity, and — **at phone widths only** — touch
targets of at least 24px.

The touch rule is width-scoped on purpose: on a desktop width the input is a
mouse, and failing a 20px nav link there is noise. Links sitting *inline inside
a sentence* are exempt (WCAG 2.5.8), because their size comes from the prose
and padding them wrecks the paragraph.

**Nav CTA vs hero CTA (permanent rule; owner decision D10, 2026-09-01).** The
fixed nav CTA is the acquisition guarantee: it is gated on **both axes** at
every viewport, and a nav CTA that is clipped or below the fold anywhere fails
the lane. The hero CTA is a second door, not the only one: it is gated
**horizontally only** — horizontal clipping is a layout bug at any width — and
it may sit below the fold on short phones **by design**, because the
introductory copy comes first. Its per-viewport fold containment is still
recorded in `summary.json` (`heroCtaAllAxes`) as evidence, never as a gate.
This closed owner-queue row T-03 as "copy-first"; do not promote the hero
check to all-axis without a new owner decision.

**Accessibility scan.** axe-core runs at `1440×900` and `390×844` against
`wcag2a/wcag2aa/wcag21a/wcag21aa`. Best-practice rules are excluded — they are
opinions, and a gate that fails on an opinion gets disabled. **Serious and
critical violations fail the lane**; anything lower is recorded in
`summary.json` for review. Two widths, not twelve: axe findings are
overwhelmingly width-independent, so more runs buy repetition, not coverage.

**Keyboard path.** The first Tab stop must be the skip link, it must become
visible when focused and show a focus indicator, and the acquisition CTA must
be reachable within 40 stops without focus falling to `<body>`.

**200% zoom.** WCAG 1.4.4 is usually discharged as a "recorded manual check"
that nobody repeats. The lane zooms to 200%, re-measures overflow, and confirms
the CTA is still on screen.

**Reduced motion.** Every load-bearing sentence must be present with
`prefers-reduced-motion: reduce`. Content that only exists after an animation
is content some visitors never get.

The studio motion check (`scripts/lib/landing-motion.mjs`, included in the
landing lane) observes real animation events at 1440px and 390px. It requires
two finite hero entrances and three one-time artwork reveals, no replay after
scrolling, no animation at rest, immediate cancellation when reduced motion
is enabled, and visible content/working navigation when IntersectionObserver
is unavailable. Photos and text never begin hidden.

The 200% zoom pass also forces Arial fallback metrics. The beta/FAQ layout
uses its actual container width so desktop font substitutions cannot force
its columns beyond the page when CSS zoom leaves media queries unchanged.

**Indexability follows release state.** While no verified release exists the
page must carry `noindex` — indexing a page whose download is closed sends
search traffic somewhere it cannot be served. The check fails in *both*
directions, so U17 cannot forget to remove it and nobody can remove it early.

**Failed requests** fail the lane, except `ERR_ABORTED`: that is the browser
cancelling a superseded `srcset` candidate on a viewport change, which the
responsive hero produces by design.

**Production smoke (`npm run verify:landing-smoke -- <url>`).** Adds real
network checks that every outbound link resolves. Off by default because a
hermetic CI lane should not depend on third-party availability; U17 runs it
against the deployed URL.

**Landing release state (added U5).** At every viewport the landing suite
asserts that no anchor on the page links to `/releases/latest`, that the
`[data-release-state]` host exists, and — while no release is verified — that
zero download actions are rendered, an inactive action is present, and its
reason is *visibly painted* (non-zero box, not `display:none`/`hidden`/
transparent) and associated via `aria-describedby`. It also fails if the
visitor-facing reason contains `draft`, `unverified`, or `candidate`: the
five-state release model is internal, and leaking it is a build-detail
violation of `docs/landing-brief.md`.

This lane observes **S-A1** and **S-I1** on the real page. It cannot observe
**S-A2** (needs a verified release) or **S-B1** (needs a real draft); those are
injected-state cases in `src/landing/BetaDownload.test.tsx` and
`src/lib/release-readiness.test.ts`, and `summary.json` carries a
`scenarioCoverage` map that says so explicitly — so a green run is never
mistaken for coverage it does not have.

**`/app` preview scenarios.** Deterministic states selected with
`?scenario=<name>` (see `PREVIEW_SCENARIOS` in `src/lib/preview-mock.ts`):
`clean`, `empty`, `warning`, `long-copy`, `export-success`, `export-cancel`,
`album-1`, `album-4`, `album-12`, `album-long`, `album-warning`,
`smart-match-none`, `smart-match-active`, `smart-match-partial`,
`smart-match-off`, `auto-gain-staging-on`, `auto-gain-staging-stopped`.
`?empty=1` still works as an alias for `empty`. Every
scenario is checked at 1440×900 and, where layout matters, at the supported
minimum 1360×740.

**Smart Match scenarios (plan Slice 7).** The preview mock answers Smart Match
with fixed gaps and the backend's visible rules, so the sentences are known in
advance. Each runs at both sizes:

- `smart-match-standard-pick` drives Standard, picks a reference, then switches
  it off and on and removes it.
- `smart-match-standard-active` and `smart-match-standard-off` check the
  Standard row's line and switch (axe-gated when active).
- `smart-match-advanced` and `smart-match-advanced-partial` open the
  Advanced header control's popover in the Equalizer header (advanced layout plan,
  2026-11-30) and check the strip (six bands, capped bands marked), the
  Match amount slider, the three captions and the partial notice, that the
  graph's bars carry the strip's numbers (R5), and that Delivery Format and
  Export stay reachable. They run at 1440×900, 1360×740 and 1760×1125.

**Advanced layout gates (plan 2026-11-30).** The `advanced-layout-*`
scenarios walk every state the plan names (idle; Smart Match measuring, on,
switched off, partial and at amount 0; gain staging measuring, on and
settled, stopped at the clean limit and on Reach target; both in use; the
popover open and closed; Album) at `MIN_DESKTOP` 1360×740, `LAPTOP`
1440×900, `OWNER_DESK` 1760×1125, `OWNER_SCREENSHOT` 1760×990, and
`CONSOLE_SHORT` 1760×820 and `CONSOLE_SHORT_WIDE` 1920×820 (the shortest
console height at 1700 px wide and up, added for since-beta V11, where the
gain staging line must still show one whole line while on). Each state
is measured with `scripts/measure-advanced-layout.mjs`'s reader against
main's numbers in
`docs/reviews/evidence/2026-11-30-advanced-layout/main-5a18eaf.json`: R1 the
rail holds no Smart Match or gain staging element and its scroll height is
main's; R2 neither the rail nor the workspace scrolls further than main's;
R3 the deck's height is main's (at 1360×740 up to 24 px more is allowed),
nothing new is cut off inside it, and after the run one deck height holds
across every state at each size. The probe also checks the Equalizer plot
keeps its height and 280 px of width (L6), the popover (R6: click and Enter
open it; Escape, an outside click and focus leaving close it; Escape
returns focus to the header control; Tab enters, Shift+Tab returns, tabbing out
closes; inside the window, uncovered, not scrolling), the tooltips, the live
statuses (R7) and an axe scan of the key states. The Smart Match header
control's check (after the owner's look) pins its label and Beta tag to the
gain staging row's computed type, no border at rest and the deck's radius,
the narrow-header drop order with the amount always kept, no overflow, the
fixed accessible names, and its tooltip above the header, off the plot. Each state is saved as
`advanced-layout-<state>-<size>.png`.

`OWNER_DESK` is 1760×1125 rather than the owner's literal 1760×990 because
main's own rail already scrolls 135 px at 1760×990 in the preview; 1760×990
is still measured, against main's numbers there.

**A test-only hold for "measuring" states.** The preview mock answers
instantly, so the measuring states would flash past. For scenarios with
`previewHold`, the harness rewrites the browser-only preview-mock chunk as
it loads (Playwright `page.route`) so `mockInvoke` waits while
`globalThis.__previewHold` names the command, and releases it on cue.
Nothing in the app, the mock's source or any build changes; if the chunk
stops exporting `<name> as mockInvoke`, the hold fails loudly.

The Standard geometry probe also covers the Smart Match row: its buttons and
name chip must be visible and topmost, its card must sit below Loudness, and
its line must not be cut by the card or the window.

**Export-receipt shell geometry (audit U-02).** The `warning` scenario's
reduced-motion pass measures the OPEN receipt after two settled animation
frames, before any reachability scrolling: the card must fit the viewport,
Done / Show file / × must be initially visible and topmost at their centres,
the close target must be ≥24×24 px, and scrolling `.receipt-scroll-region`
(the only scrolling part of the card) must not move the pinned action/footer
rows. The probe **fails closed** (phase-A review #7): all three named
controls are required — no exemptions — and the scroll-invariance step must
achieve real scroll travel; zero travel means the overflow fixture proved
nothing and is itself a failure, mirroring the export-footer overlap probe's
"no overlap = failure" rule. The structural sibling-order half of this
contract is pinned in `src/components/ExportReceiptCard.test.tsx`.

**Console policy.** Any console error or warning fails the lane. The preview
mock warns on an unhandled command or listen channel, so a drifted mock contract
turns the lane red instead of producing noise nobody reads. Deliberately
unsupported native-only behavior (`install_update`) is logged at *info* level
with a named prefix and allowlisted in `scripts/verify-app-headless.mjs`.

**Reachability (`mustReach`, added U10(c)).** A separate question from both
"does the text exist" (`textContent`) and "does the page overflow sideways". A
control can exist, in the DOM, at the bottom of a scroll container, underneath
a sticky footer — present to every assertion and unreachable to every user. A
`mustReach` target is scrolled into view and then checked three ways:

1. it has a real layout box (non-zero width and height);
2. after scrolling, that box is inside the viewport;
3. it is the topmost element at its own centre — nothing is covering it.

Check 3 is the one worth having, and it is easy to write wrongly. Reachable
means the topmost element is the target **or a descendant** of it. Treating an
*ancestor* as acceptable ("it contains the button, so we must have hit it")
silently passes a `::after { inset: 0 }` sheet laid over a sticky export group:
the pseudo-element is not a node, so `elementFromPoint` returns the element
that generated it — the button's own parent. The first draft of this check did
exactly that and reported green while Playwright's click on the same button
timed out.

Current targets: the Delivery Format card and the Export action (Export Master
/ Export Album) in `clean`, `long-copy`, and every album scenario, at both
1440×900 and 1360×740. Per-target geometry is recorded in `summary.json` under
`reachability`, so a pass is a measurement rather than an absence of
complaints. Failures name the coverer.

**Reduced-motion variants (`reducedMotionVariant`, added U11).** A scenario so
marked runs a second time with Playwright's `reducedMotion: "reduce"`, writing
a `<label>-reduced-motion-<viewport>.png` alongside the normal shot. **The
assertions are identical in both passes**, which is the point: reduced motion
is meant to change how a state arrives, never which state you arrive at, so a
scenario that only passes with motion enabled is a real failure rather than an
expected difference. Currently on `clean` (the quality-verdict badge),
`warning` (the review-gate overlay entrance), and `album-4` (the album
sequence arc).

**Scenario IDs.** Every scenario carries the plan's `scenarioId`
(S-D1/S-E1/S-F1/S-F2/S-F3), and `summary.json` ends with a `scenarioCoverage`
map from ID to the scenario/viewport checks that covered it — so "the scenario
set is closed" is answerable from a file instead of from memory.

**What this lane does NOT prove.** Native dialogs, real audio device behavior,
installer signing, updater installation, and anything about how the product
sounds. Those are the installed-machine and owner-listening layers. Browser
results are labelled `evidenceLayer: "browser-headless"` in every summary so
they cannot be mistaken for native proof.

To prove the lane still fails when it should:

```powershell
node scripts/verify-app-headless.mjs --url http://127.0.0.1:5177 --force-fail album-12
```

It must exit nonzero and name the scenario, route, viewport, and screenshot path.

**A scenario that throws explains itself (2026-12-14).** A scenario that
throws (it never settles, or a step times out) used to report only the
thrown message; once a page stayed blank through the whole settle and
nothing said why. The failure now also carries what the page did: the page
at the throw (its address, load state, how much text and how many elements
it has, whether the app's root has anything in it), whether the renderer
crashed, page errors, failed requests with their network error, responses
of 400 and up, and the console messages of every type (the last twelve of
each in the failure, up to 200 in a `<scenario>-<viewport>.diagnostics.json`
beside the screenshot). This is evidence only: what passes and what fails
is unchanged. The standing control reproduces a blank page by aborting
every script request of one scenario:

```powershell
node scripts/verify-app-headless.mjs --url http://127.0.0.1:5177 --only auto-gain-staging-advanced-stopped --force-blank auto-gain-staging-advanced-stopped
```

It must exit nonzero, and each failure must list the aborted scripts under
"failed requests" (`net::ERR_FAILED`) with an empty page at the throw.
`npm run verify:headless -- --force-blank <scenario>` forwards it.

## iPhone Native Bridge Lane

Before integrating changes to shared Rust types, `yes_master_lib` behavior,
adaptive/profile resolution, or `#[tauri::command]` signatures that the phone
bridge depends on, also run:

```powershell
cd apps/iphone-native/rust
cargo check --all-targets
cargo test
```

The desktop lanes do not compile this bridge. A shared struct or signature can
drift here while all desktop checks stay green.

## Android Native Bridge Lane

Before integrating changes to shared Rust types, the iPhone facade crate,
`yes_master_lib` behavior, adaptive/profile resolution, or the Android bridge
crate that affect this bridge, also run:

```powershell
cd apps/android-native/rust
cargo test
cargo ndk -t arm64-v8a --platform 29 check
```

This lane needs the Android toolchain from `docs/ANDROID_NATIVE_SPEC.md`:
JDK 17 on `JAVA_HOME`, SDK/NDK r27.2 via `local.properties` or
`ANDROID_HOME`, Rust Android targets, and `cargo-ndk` 4.1.2 or newer.
`--platform 29` matches `minSdk`; cargo-ndk's default API 21 sysroot predates
`libaaudio`, so the audition link fails without it.

## Slow Fixture Lane

The repository's fixture runners conventionally use a local manifest under:

```text
private-audio-fixtures/
```

This is a runner/storage convention, not a requirement to move or regenerate
owner-supplied files. Reuse the documented [existing performance fixtures](listening/2026-09-05-performance-fixtures.md)
in their supplied location. Keep private sources and rendered evidence out of
git; resolve manifest/path inputs for the runner being used.

Run from `src-tauri`:

```powershell
$env:AMS_RUN_REAL_FIXTURE = "1"
# Optional: use an existing file in place instead of the directory convention.
# $env:AMS_REAL_FIXTURE_PATH = 'C:\path\to\existing-owner-fixture.wav'
try { cargo test --target-dir target\codex-rc }
finally { Remove-Item Env:\AMS_RUN_REAL_FIXTURE }
```

`AMS_REAL_FIXTURE_PATH` selects the existing source for the four real-fixture
contract tests. An explicitly missing file fails; it cannot silently skip.
`AMS_BRIGHT_FIXTURE_PATH` names the bright song for auto gain staging's
Reach target pin (`reach_target_delivers_its_best_pass_on_the_bright_song`):
the 2026-11-30 verification's Funkorama source,
`test-output/mastering-quality-20260915/sources/funk.wav` in the main
checkout. Unset, that test skips; set to a missing file, it fails. It takes
about two minutes.
Without this override, the directory lookup remains compatible with prior runs.
Record the selected file and actual test output; the environment flag alone does
not prove private audio was found. Remove the path environment variable after use.

Use this lane before merging changes to:

- DSP chain behavior.
- Compressor mode.
- Limiter/ceiling behavior.
- LUFS landing.
- Export checks.
- WAV writing.
- Source/master parity.
- Decode/playback paths that affect audition trust.

## Manual Listening Gate

Automated tests cannot approve taste.

The owner already conducted the September 5 native Windows listening pass;
[its reconciled results](listening/2026-09-05-owner-handoff.md) preserve the
successful checks and specific remaining findings. Do not repeat the full
questionnaire or treat this checklist as proof the session is missing. New
sound-affecting work needs targeted evidence; the installed-candidate spot-check
remains a separate release gate.

Use the following as a coverage catalog for relevant changed behavior, not a
fresh full-session requirement at every checkpoint:

- Intensity sweeps.
- EQ/tone sweeps.
- Output gain sweeps.
- Compressor threshold/density sweeps.
- Preview LUFS off and on.
- Original/Mastered switching.
- Volume Match off and on.
- Export and open output.

## Evidence-runner output paths (private runners)

The private runners below (fixture matrix, reference tuning, Smart Balance
reference measurement) take `--output`. A few rules, pinned by
`src-tauri/tests/evidence_runner_paths.rs`:

- **Relative output is expected and supported.** `--output ../test-output/...`
  from `src-tauri` is the documented form; the runner resolves it to an
  absolute path before deriving any render destination. (Before 2026-07-24 the
  matrix runner did not, and the documented command failed outright with
  `path traversal not allowed` — the raw `..` reached the render layer's
  traversal guard.)
- **Forward slashes, on every platform.** Windows accepts `/`, macOS does not
  accept `\`. A backslash path on macOS is one filename containing backslashes,
  not a path — so the commands below use `/` and work on both.
- **The output may not be inside the private source directory** (the manifest's
  folder, or the reference folder). Rendered masters do not belong next to
  private source audio. The runner rejects it *before* creating anything, and
  re-checks after creating in case a symlink or junction redirected it.
- Reports and renders land under the requested directory only, and every
  returned path is absolute so the evidence is unambiguous.

## Already-Mastered Regression Matrix

Use the local-only runner documented in `docs/PRIVATE_AUDIO_FIXTURES.md`:

```powershell
cd src-tauri
cargo run --example private_fixture_matrix -- --manifest ../private-audio-fixtures/manifest.json --output ../test-output/private-fixture-matrix
```

To validate the Phase B confidence gate in the same headless lane:

```powershell
cd src-tauri
$env:YES_MASTER_CONFIDENCE_GATING = "1"
cargo run --example private_fixture_matrix -- --manifest ../private-audio-fixtures/manifest.json --output ../test-output/private-fixture-matrix-confidence
Remove-Item Env:\YES_MASTER_CONFIDENCE_GATING
```

If the full private manifest is too slow for an interactive run, create a
local-only subset manifest under ignored private fixture storage and record that
the evidence is representative rather than complete.

Required coverage:

| Case | Preset | Compressor | Expected Evidence |
| --- | --- | --- | --- |
| Already-processed source | Universal | Preset | Source/render LUFS, TP, LRA, warning codes |
| Already-processed source | Universal | Off | Source/render LUFS, TP, LRA, warning codes |
| Already-processed source | Loud | Preset | Source/render LUFS, TP, LRA, warning codes |
| Already-processed source | Loud | Off | Source/render LUFS, TP, LRA, warning codes |
| Already-processed source | Clarity | Preset | Source/render LUFS, TP, LRA, warning codes |
| Already-processed source | Clarity | Off | Source/render LUFS, TP, LRA, warning codes |

The goal is not to prevent bold masters. The goal is to catch cases where the
app makes the output objectively flatter/hotter and then fails to make the user
review that fact.

## Private Reference Tuning

Use the local-only reference runner after preset/DSP retunes:

```powershell
cd src-tauri
cargo run --example private_reference_tuning -- --references "../tests for presets" --output ../test-output/private-reference-tuning
```

To compare reference gaps with Phase B confidence gating enabled:

```powershell
cd src-tauri
$env:YES_MASTER_CONFIDENCE_GATING = "1"
cargo run --example private_reference_tuning -- --references "../tests for presets" --output ../test-output/private-reference-tuning-confidence
Remove-Item Env:\YES_MASTER_CONFIDENCE_GATING
```

Use the ledger as evidence, but do not treat it as a listening substitute. The
runner output and rendered WAVs are private/ignored and must not be committed.

## Smart Balance Reference Measurement

**Smart Balance was dropped at Checkpoint A (2026-11-24); Smart Match replaced
it.** Smart Balance (automatic tone fixing) was dropped, and Smart Match (the
user picks a reference song) replaces it. The measurement below showed why one
"healthy range" for all music is too blunt. A finished master's bands sit 5 to
10 dB either side of typical, so the range would leave almost everything
alone. Where it did act, it would act on style (solo piano, scooped metal mids,
a dark film score). Its edges also moved 4 to 9 dB under resampling. Tone needs
a target someone chooses. The record is
`docs/reviews/2026-11-24-smart-balance-reference-range.md` and the plan's "Why
the plan changed" section
(`docs/plans/2026-11-24-smart-match-execution-plan.md`).

The tool keeps its old name, because renaming it would be churn. It still
serves Smart Match: its statistics generate
`src-tauri/src/smart_match_typical_shape.rs`, the library's typical shape that
Smart Match uses only for its missing-band rule. Re-run it with
`--emit-typical-shape <stats.json>`; the test
`smart_match_typical_shape_matches_the_committed_statistics` fails if the
generated file and the committed statistics disagree.

Local-only runner (`docs/plans/2026-11-24-smart-balance-execution-plan.md`,
Slices 1–2). It measures a folder of released songs, searched recursively,
through the app's own six-band meter
(`analysis::compute_spectral_balance_6band`; a unit test pins bit-identity with
`analyze_one`). It renders nothing and changes no product behavior.

```powershell
cd src-tauri
cargo run --release --example smart_balance_reference -- --references "../private-audio-fixtures/reference-masters" --output ../test-output/smart-balance/reference
```

From a git worktree, pass the main checkout's folder by absolute path instead;
private audio exists only there.

- Skipped with a logged reason, never failing the run: non-audio extensions,
  unreadable or undecodable files, songs under 30 s, sample rates under 32 kHz
  (the air band would be incomplete), silent files (peak under −60 dBFS), and
  byte-identical duplicates.
- `smart-balance-reference-ledger.{json,csv}` is private: it names files. It
  stays under the ignored `test-output/`.
- `smart-balance-reference-stats.json` holds only numbers and anonymous
  10-hex-digit content-hash prefixes. It is the file that may be committed. The
  same folder and seed give byte-identical statistics.
- The split is 75/25 by seeded hash rank (`--seed`, default `20261124`). The
  range comes from the build split only. Fewer than 40 accepted songs prints a
  warning and sets `meets_minimum_library_size: false`. Do not use it as the
  healthy range.
- `--exclude-matching <dir>` (repeatable) keeps held-out material out of the
  range. A library file with the same bytes as any file in that folder is
  skipped as `matches_excluded`. The Slice 2 run excludes the September test
  corpus's originals (`test-output/mastering-quality-20260915/originals`),
  because two corpus pieces are also in the free library.
- `--provisional` records `"provisional": true` in the statistics. Use it while
  the range comes from a stand-in library (plan decision D8 as changed on
  2026-11-24).

To place other songs against an existing range, measured through the same
meter, pass the statistics and one or more folders:

```powershell
cargo run --release --example smart_balance_reference -- --stats ../docs/reviews/evidence/2026-11-24-smart-balance-reference-range/smart-balance-reference-stats.json --place "<folder>" --output ../test-output/smart-balance/placement
```

It writes `smart-balance-placement.{json,csv}`: each song's position, which
bands are inside, and the signed distance beyond the nearest edge. It names
files, so it stays private. Placement never changes the range.

The output rules in "Evidence-runner output paths" apply. The output may not be
inside the reference folder, an excluded folder, or a placed folder.

## Smart Match Evaluation

Local-only evidence runner for the Smart Match gates G1–G10 (plan Slice 6):
`src-tauri/src/smart_match_evaluation.rs`, run by
`examples/smart_match_evaluation.rs`, and tested in
`tests/smart_match_evaluation.rs`. It changes no product behavior. Known-answer
copies are made with an independent FFT equalizer, never the chain's own
filters.

```powershell
cd src-tauri
cargo run --release --example smart_match_evaluation -- --phase development --library "<free-cc folder>" --library-sources ../docs/reviews/evidence/2026-11-24-smart-balance-reference-range/library-sources.json --corpus-json ../docs/reviews/evidence/2026-09-15-mastering-quality/corpus.json --corpus-root "<mastering-quality-20260915 folder>" --owner-dir "<tests for presets folder>" --output "<private dir>" --evidence "<committable dir>"
```

- Every path is required. From a worktree, pass the main checkout's private
  folders by absolute path; private audio exists only there. The exact command
  used is in `docs/reviews/2026-11-24-smart-match-evaluation.md`.
- `--phase development` runs every gate on development material; use it for
  any tuning. `--phase holdout --frozen-commit <sha>` runs G3 and G6 once on
  held-out material with frozen parameters. Do not re-run the holdout to
  chase a result.
- The ledger names files and stays under `test-output/`. The summary written
  to `--evidence` is committable: free-library and corpus names, with the
  owner's files as anonymous IDs.
- G6 (gap closed end to end) failed as written at Checkpoint B and was
  accepted with a documented limitation. The EQ ahead of the compressor and
  limiter is partly given back on heavily limited material. The runner reports
  the EQ stage alone beside the end-to-end figure, so the two can be told
  apart.

### Lanes a Smart Match change requires

| Change | Lanes |
| --- | --- |
| `smart_match.rs`, `smart_match_reference.rs`, or the Smart Match parts of `dsp.rs`, `guardrails.rs` or `types.rs` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --target-dir target\codex-rc` (includes `smart_match_readout`, the evaluation runner's tests, the identity and fingerprint suites), the slow fixture lane, both mobile bridge lanes, `npm run build:tryit-wasm` and its tests (the try-it compiles `smart_match.rs`) |
| A wire type (`types.rs`, `bindings.ts`) | The above, plus `npm test` (`bindings-drift`, `wire-samples`) and `npm run build` |
| The row, the Advanced header control, popover or graph bars, the copy or the hook | `npm test`, `npm run build`, `npm run verify:headless` (the Smart Match scenarios and the advanced layout gates above), and `npm run verify:landing-assets` (Standard and Advanced are captured surfaces) |
| The reference pick (`chooseSmartMatchReference`) or anything else in the hook that waits | `npm test`: the hook's "a pick stays in the project it started in" tests (a pick never lands in another project that shares the song ID) and the wait-guard pin `useTrackMaster.wait-guards.test.ts`. A new wait fails the pin until it is added, with its guard, to the sweep table in `docs/reviews/2026-12-01-beta-fixes.md` |
| Caps, default amount, dead zone or fade | An owner decision first. Then the development phase of the evaluation runner, and a new holdout only with the planning session's agreement |

## Auto Gain Staging Research

Local-only evidence runner for Phase A of
`docs/plans/2026-11-24-auto-gain-staging-execution-plan.md`. It changes no
product behavior: it lives entirely in
`src-tauri/examples/auto_gain_staging_research/`, and
`tests/auto_gain_staging_research.rs` compiles its core module into the normal
suite. For every development song, each Standard Style at default Intensity and
each Standard loudness, it renders T (today), S (turn-down first) and G (level
in plus limiter drive, priority Clean) through Standard's export recipe, then
applies the plan's decision rule R1–R7.

```powershell
cd src-tauri
cargo run --release --example auto_gain_staging_research -- --library "<free-cc folder>" --library-sources ../docs/reviews/evidence/2026-11-24-smart-balance-reference-range/library-sources.json --corpus-json ../docs/reviews/evidence/2026-09-15-mastering-quality/corpus.json --corpus-root "<mastering-quality-20260915 folder>" --owner-dir "<tests for presets folder>" --owner-extra "<private-audio-fixtures folder>" --suno "<suno-set folder>" --unmastered "<unmastered-mixes folder>" --output "<private dir>" --evidence "<private dir>/evidence"
```

- Every path is required. From a worktree, pass the main checkout's private
  folders by absolute path.
- **How the limiter drive is rendered without product changes.** The chain's
  stages run once with a pass-through limiter, which captures the exact signal
  that reaches the limiter. A real limiter then takes that signal times the
  drive. With no drive the split is bit-identical to the production chain; the
  runner checks that on every song and Style before any number counts, and
  `--timing 1` checks it again at full length.
- The free library's held-out songs are identified by content hash and never
  decoded. All eight September corpus pieces are development material.
- `ledger.{json,csv}` names files and stays under `test-output/`.
  `evidence/phase-a-summary.json` holds numbers, library and corpus titles, and
  the owner's files as anonymous IDs; it is the file that may be committed.
- `--only "<a>|<b>"` and `--excerpt-seconds <s>` are for smoke runs only; the
  decision needs the full set. `--timing 1 --only "<a>|<b>|<c>"` times the
  production render, T and G single-threaded, three runs each.
- **Slice 4, the production path:** `--path production`.
  - T and G are rendered by the real export
    (`engine::mastering_render_to_path`) to a scratch WAV, read back and
    deleted.
  - T must equal the research render at the 24-bit PCM level; the WAV
    writer's dither is replayed by `wav_writer::DeliveryPcm`.
  - G's gains come from the export receipt's own line, and Reach target runs
    wherever Clean stopped at the clean limit.
  - The rule applied is the one frozen at Checkpoint A: R1b, R1c and R2–R7.
- **Other options:**
  - `--quiet <folder>` adds the open-licensed quiet, dynamic pieces, split
    75/25 by content hash.
  - `--phase holdout --frozen-commit <sha>` runs the held-out songs: the
    library's 14 and the quiet folder's 25%. Run it once.
  - `--path production --timing 1 --only "…"` times real exports with the
    switch off and on.
  - `--max-passes 4` reproduces the Phase A runs, which predate the frozen
    limit of 6.
  - `--path production --reach-check <ledger.json>` re-runs Reach target,
    through the export's own resolver, on every case a prior production
    ledger shows stopped at the clean limit (Checkpoint B, E4).
  - `--path production --estimate-check shipped` (Slice 8, F1) compares the
    estimate audition plays (Clean only) with the exact resolution on every
    Clean case; `--exact-from <estimate-check.json>` reuses a prior run's
    exact results instead of resolving them again. Research readings
    (`4x:0`, `lp:0`, `q:0`, `verified:0`, with true-peak margins in dB) need
    the build flag `--features gain-staging-research` and also run Reach
    target. The feature exists only for this runner; release builds never
    contain the research readings.
  - `--export-hashes <json> --pack "1 Name=<path>|…"` (Slice 8, F4) writes
    the SHA-256 of every switch-off, Clean and Reach target export of each
    song, for comparing two commits byte for byte.
  - `--path production --pass-history 1` (2026-11-30, V1) records every pass
    of the export's search and the pass delivered, Clean and Reach target,
    on F1's case set.
  - `--path production --landing-check 1 --exact-from <estimate-check.json>`
    (2026-11-30, V2) compares the estimate's predicted landing with its
    chain's real preview landing on every Clean case, and the level audition
    then plays with the settled level.
  - `--path production --timing-reach 1 --only "…"` times real exports with
    Reach target against the switch off, three runs each, and records the
    export's progress trace (updates, monotonic, longest gap).
- **Product tests:** the setting, the chain stages and export resolution are
  pinned by `src-tauri/tests/auto_gain_staging.rs`. Its reference-song test
  needs the slow fixture lane with `AMS_REAL_FIXTURE_PATH` set to
  `It’s a coat-original-test.wav`.
- **A bounce over the same file (2026-12-08):** `tests/source_rebounce.rs`
  writes a real file, analyses it through the desktop analysis path
  (`analyze_tracks_into_store`) and writes a different mix over it: the
  change is found, the old level and a silent file's "no usable loudness"
  are not applied to the new file, a render never applies the old mix's tone
  profile (`analysis_store_for_render`), the Smart Match moves an export
  applies are exactly the new mix's
  (`an_export_with_smart_match_matches_the_new_mix_not_the_old_one`), and a
  half-written file is tried again only when it next changes. The audition
  side is
  `the_analysed_level_is_not_applied_to_a_new_bounce_of_the_file`. Both run
  in the normal suite, with no private fixture. App side: `npm test`, the
  hook's "a new bounce over the same file is noticed" tests (focus, play,
  resume, export, Album, a failed analysis, the project guard). A change to
  `profile_store.rs`, to `analyze_tracks`, to gain staging's use of the
  analysed level in `audio.rs`, or to the hook's `refreshChangedSources`
  runs these; a new wait in the hook also needs its sweep-table row.
- **The two copy lines (2026-12-08):** `npm test` pins the gain staging
  hint in the view (`auto-gain-staging.test.ts`: only while the switch works
  and `Preview LUFS` is off) and in the row (`AutoGainStagingRow.test.tsx`:
  its place, the tooltip, what describes the switch), and Standard's Smart
  Match note (`SmartMatchRow.test.tsx`, `StandardView.test.tsx`: only beside
  the invitation). `npm run verify:headless` checks them in the page: the
  Standard pick scenario reads the invitation with its note and keeps the
  line inside its card and the window, and `agsDeckCheck` holds the hint to
  its rules at every console size (never drawn while the status line is cut
  short; in the tooltip wherever it is not drawn; absent with `Preview
  LUFS` on).
- **Cancel:** an export with the switch on takes the gain staging render in
  place of the three-lane chain render.
  `tests/export_cancellation.rs::cancel_with_auto_gain_staging_on_leaves_the_folder_untouched`
  cancels one before the decode, before the render, in the middle of the
  render and before the write: the status is cancelled, the folder and the
  source are exactly as before, and a mid-render cancel stops the render by
  its own checks.
- **Speed set (2026-12-08 follow-ups), in the normal suite:**
  `an_export_reuses_auditions_resolution_and_writes_the_same_file` (the
  delivered bytes, measurements and receipt line equal an export that
  resolves for itself: Clean, Reach target, a delivery at another rate),
  `an_export_resolves_for_itself_when_the_file_or_the_settings_differ`,
  `an_export_resolves_for_itself_when_a_replacement_keeps_the_timestamp`
  (other audio over the same file with the same modification time: the
  export searches and writes what a cold export writes),
  `auditions_resolution_of_a_replacement_uses_the_replacements_own_level`,
  `the_audio_fingerprint_tells_decoded_audio_apart_bit_for_bit`,
  `the_prepare_job_sees_a_level_already_measured_with_the_switch_on` and
  `the_worker_reuses_the_estimates_landing_only_for_the_same_chain`. A
  change to how the export, the prepare job or the audition worker reuse a
  resolution or a measurement runs these and the export-identity harness.
  Timings: `speed_bench::speed_gain_staging_waits` (opt-in, release build;
  `YES_SPEED_PRIORITIES="clean;reach"`), before and after; its "content
  check alone" row is what the export's fingerprint costs.
- **The one preview-worker permit (2026-12-08 follow-ups, step 2), in the
  normal suite:**
  `the_advanced_line_reads_a_resolved_answer_while_the_permit_is_held` (the
  line's request answers while another job holds the permit, with the
  song's audio prewarmed and without it; a request that needs a search
  still waits) and
  `the_worker_releases_the_permit_before_it_reports_finished` (on every way
  a job can end). In the hook's integration tests, "the line's request and
  the live line (perf-3)": no request while the live chain is busy and one
  read once it has settled, a running request for the same settings is
  kept, a superseded one is stopped, and the line is asked for when the
  live line goes away mid-measurement. A change to who takes the permit, or
  to when the Advanced line asks, runs these. Timings:
  `speed_bench::speed_ticket_waits` (opt-in, release build).
- **The exact search's set-up and its kept pass (2026-12-08 follow-ups,
  step 3), in the normal suite:**
  `offline_stage_capture_matches_the_frame_by_frame_capture_exactly` and
  `offline_stage_capture_stops_between_blocks_when_cancelled` (`dsp.rs`:
  the stages ahead of the limiter on two threads, bit for bit, with the
  chain state), `detector_level_of_ranges_is_the_whole_scans_level`,
  `the_stage_capture_and_its_readings_are_exact_on_any_budget` (worker
  budgets pinned to 1, 2, 3, 4 and 9),
  `the_search_keeps_the_pass_a_peak_check_stop_would_deliver`, and
  `a_peak_check_stop_delivers_its_best_pass`, which compares the kept pass
  with the pass rendered twice and with the rule 9 chain. A change to
  `capture_stages`, `stage_readings`, `Limiter::detector_level`, or to what
  a search keeps runs these, both fixture lanes and the export-identity
  harness. `dsp.rs` is shared with the website demo: rebuild its engine
  (`npm run build:tryit-wasm`). Timings, both opt-in, release build:
  `speed_gain_staging_waits` from a copy of the bench built before and one
  built after, run back to back, and
  `speed_bench::speed_reach_target_delivered_pass`
  (`YES_SPEED_TARGETS="-9;-11"`).
- **Three truth fixes (2026-12-08 follow-ups, step 5), in the normal
  suite:** `a_lossy_exports_receipt_is_judged_on_the_delivered_loudness`
  (F11; it exports a real MP3);
  `the_estimate_is_the_same_at_every_worker_budget`,
  `the_estimates_chunked_work_does_not_depend_on_the_budget` and
  `peak_meter::tests::the_fixed_range_layout_does_not_depend_on_the_budget`
  (F09), with `reach_target_on_bright_material_has_no_estimate` holding
  each research reading to one outcome at three pinned budgets;
  `an_exact_result_nothing_played_arrives_with_its_level` (the worker's
  message order with `Preview LUFS` on). A change to how the estimate
  splits its work, to the worker's messages, or to the receipt's target
  runs these. A number recorded from the estimate needs no pin any more;
  `PinnedRangeBudget` still pins `map_ranges_on_budget`'s split and the
  thread count of the fixed layout. Measurement, opt-in, release build:
  `speed_bench::estimate_against_the_worker_budget` (the Clean estimate at
  budgets 1 to 16 on real songs, next to the exact result).
- **Audition (Slice 5), in the normal suite:**
  - `audio::gain_staging_live::tests` cover the inert states, rule 8 as
    amended 2026-12-08 (while pending the gains that play are held, level in
    and drive alike, never settled), the first switch-on
    (`the_first_switch_on_changes_nothing_until_a_verified_result`: on a
    song whose level in is not 0 the pending chain is, to the coefficient,
    the chain that was playing, with its measured landing, device correction
    and Volume Match, boost included; in the fixture lane
    `a_real_song_switches_on_without_a_level_step` prints the measured step
    on the song `AMS_REAL_FIXTURE_PATH` names), audition
    resolving bit-identically to the export, the worker resolving before
    Volume Match and landing (Volume Match within 1 LU of the source), and a
    superseded resolution being cancelled, never stored and never shown;
  - Slice 8's fast estimate, in the same module: the Clean estimate lands
    within 0.5 dB of the exact drive and stops at the clean limit where the
    export does; Reach target never produces an estimate (wrapper and
    worker); refining changes nothing below 0.3 dB; and why Reach target has
    none (`reach_target_on_bright_material_has_no_estimate`, a bright signal
    where the cheap research readings miss the exact drive by more than
    1.5 dB, restated after V1).
  - The 2026-11-30 verification fixes: `gain_staging::tests` pin a clean cap
    below −24 dB (V6), the pass delivered on a peak-check stop, the peak
    check waiting for the clean cap, and Reach target never ending below
    Clean on curves with dips (V1);
    `a_peak_check_stop_delivers_its_best_pass` pins V1 end to end (rule 9
    and audition); the worker test pins V2's messages (the estimate with
    its own Volume Match and predicted landing, then its chain's real
    landing, then the exact result, with no step at settle);
    `audio::tests::a_predicted_landing_applies_only_to_its_own_settings`
    pins the prediction's scope. `tests/auto_gain_staging.rs` pins V6
    through the export and the estimate, and V7 against the export's own
    `target_not_reached` check and on a real export.
  - Slow lane: `reach_target_delivers_its_best_pass_on_the_bright_song`
    (`AMS_BRIGHT_FIXTURE_PATH`) and
    `the_reference_song_switches_on_without_a_level_step`
    (`AMS_REAL_FIXTURE_PATH` set to the reference song).
  - Timing probes, opt-in with `YES_MASTER_BENCH_FILE`:
    `v2_real_landing_alongside_the_exact_search` and `v2_worker_timeline`
    (written to run on the code before V2 as well).
    `gain_staging::tests::a_clean_search_never_drives_past_its_cap` pins
    the search's cap by construction;
  - `sources::render_alignment_tests::auto_gain_staging_drive_updates_crossfade_without_allocating`
    sends the switch and four drives through the coefficient crossfade with
    zero callback allocations.
- **Audition, native and opt-in (muted):**
  - `audio::native_callback_bench::mastering_quality_auto_gain_staging_live`
    times a settings change to the estimate playing (Clean) and to a
    settled sound, against today's settled loudness, on the production
    `AudioPlayer`, and checks the line, the cached revisit,
    Original/Mastered playhead and Volume Match. With Reach target there is
    no estimate, so its two times are the same wait. It needs
    `YES_MASTER_BENCH_MUTE=1`, `YES_MASTER_BENCH_FILE` and a fresh
    `YES_MASTER_GAIN_STAGING_REPORT` path.
  - `mastering_quality_streaming_callback_bench` with
    `YES_MASTER_CALLBACK_AUTO_GAIN_STAGING=1` puts resolved gains in the
    chain, moves the drive on every coefficient edit and runs the estimate
    and then the exact resolution as the concurrent worker; compare its
    deadline misses with the same run without the variable.
- **Reusing a reference (follow-ups step 7b, 2026-12-11):** app only. The
  list (`recent-references.test.ts`: order, five at most, no duplicates, a
  loudness never lost, a damaged list, a refusing store), the menu and the
  question (`ReferenceMenu.test.tsx`: what is offered when, each choice
  once, focus back on the button, every key stopped before the window,
  Escape cancelling the question once), the row and the popover
  (`SmartMatchRow.test.tsx`, `SmartMatchPill.test.tsx`), and the hook
  (`useTrackMaster.integration.test.tsx`: a pick is remembered, a recent
  reference applies with no file as one undo step, "Use for every song"
  copies to every other song as one undo step with each song's amount
  kept and no target moved, nothing in Album). The headless lane seeds a
  recent reference and checks the menu in Standard at 1440×900 and
  1360×740 (whole inside the window, worked from the keyboard, Space
  choosing without starting playback), and, in Track Master with four
  songs at 1360×740, "Use for every song" from the Advanced popover: the
  copy, the question on a second song, Escape cancelling the question
  only. Twenty-one fault checks, all caught.
- **The reference's loudness (follow-ups step 7a, 2026-12-11):** in the
  engine, the loudness is the meter's own reading of the decoded audio, 6 dB
  quieter audio reads 6.02 LU lower, and a 1 kHz stereo sine at −23 dBFS
  reads −23.0 LUFS (EBU Tech 3341, case 1); a file the meter cannot read is
  a reference with no loudness (`smart_match_reference.rs`). In
  `tests/smart_match_chain.rs`: an active match renders the same samples
  with the number and without it at every preset and rate; a project keeps
  it; a reference without one is written as before; and a stand-in for
  0.9.5's record reads this build's reference and writes it back without
  the number. In the app: the line, the button, the mark, `Measure again`
  and the hook's two actions (`smart-match.test.ts`,
  `standard-mapping.test.ts`, `SmartMatchRow.test.tsx`,
  `SmartMatchPill.test.tsx`, `StandardView.test.tsx`,
  `useTrackMaster.integration.test.tsx`). The headless lane checks the line
  and the mark in Standard at 1440×900 and 1360×740 (whole, inside the card
  and the window, the mark inside its choice, the choices equal in height),
  `Measure again` on the switched-off scenario's older reference, also
  switched on, and presses `Use reference loudness` in the Advanced
  popover. Nineteen fault checks, all caught, and the headless checks were
  run once against a deliberately broken build to see them fail.
- **The 2026-12-11 wording items (follow-ups step 6):** each is pinned by a
  test that fails when the item is taken out (seventeen fault checks, all
  caught): the heading and tab names, the stop-short sentence on the line
  and the receipt, and the 0.25 LU allowance's parity with the engine
  (`auto-gain-staging.test.ts`, `AutoGainStagingRow.test.tsx`,
  `ExportReceiptCard.test.tsx`, `smart-feature-parity.test.ts`); the
  partial notice, the withheld mark and note, and Standard's "at half
  strength" (`smart-match.test.ts`, `SmartMatchRow.test.tsx`,
  `StandardView.test.tsx`); in the engine, the reported move and the
  withheld flag (`tests/smart_match_readout.rs`), the heavy-limiting export
  note (`exports.rs`) and the limiting figure read back from the receipt
  line (`gain_staging.rs`).
- **Interface (Slice 6):** `src/lib/auto-gain-staging.test.ts` (every copy-table
  state), `src/components/AutoGainStagingRow.test.tsx`,
  `src/lib/standard-managed.test.ts`, and the hook's pending, superseded,
  live-line and Album paths in `useTrackMaster.integration.test.tsx`. The
  headless lane's `auto-gain-staging-advanced` and
  `auto-gain-staging-advanced-stopped` scenarios check the row in the
  Loudness Target block (advanced layout plan, 2026-11-30) at 1440×900,
  1360×740 and 1760×1125: reachability, the line and tabs, the tabs'
  heading ("If it can't get this loud cleanly:", visible text since
  2026-12-11) as their name, whole and on one line, with neither tab name
  wrapped, the one-row off state, an axe scan, Reach target and the switch.
  In the deck's shortest wide sizes (1760×820, 1920×820) the heading must
  give way to the status line's one line, and nowhere else. The on scenario also drives the
  Loudness priority radios from the keyboard against the real transport
  (since-beta V5): one Tab stop, the arrows choosing and moving focus with
  wrapping, Space and Enter choosing, and neither Space nor an arrow playing
  the song or moving the playhead. The advanced layout gates above cover
  its measuring, Album and size behaviour.

### Lanes an auto gain staging change requires

| Change | Lanes |
| --- | --- |
| `gain_staging.rs`, or the gain-staging parts of `dsp.rs`, `types.rs`, `analysis.rs` or `engine.rs` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (and again with `--features gain-staging-research` when the research readings or the runner change), `cargo test --target-dir target\codex-rc` with the slow fixture lane on the reference song (identity, fingerprint and `auto_gain_staging` suites), both mobile bridge lanes, `npm run build:tryit-wasm` and its tests (the try-it compiles `dsp.rs`, `types.rs` and `analysis.rs`) |
| A wire type (the setting or the receipt fields) | The above, plus `npm test` (`bindings-drift`, `export-receipt`) and `npm run build` |
| The clean limit, the reference level or the pass limit | A planning-session or owner decision first (see the plan), then the development run through `--path production`; a new holdout only with the planning session's agreement |
| Chain speed | `chain_bench` with and without `--auto-gain-staging` against the saved baseline binary |
| Audition (`audio/gain_staging_live.rs`, the preview worker, `sources.rs`) | The Rust lanes above, then the native probes above on a short, a medium and a long song, and the callback bench with and without the variable |
| The Loudness Target row, its copy or the hook | `npm test`, `npm run build`, `npm run verify:headless`, and `npm run verify:landing-assets` (recapture the scripted captures with `npm run capture:landing` if it asks; never the owner's plates) |

## Preset Fingerprint Harness

The committable, synthetic-fixture counterpart to the private runners:
`src-tauri/tests/preset_fingerprint.rs` renders every factory preset against
deterministic in-test fixtures (pink bed, drum loop, tonal pad, 1 kHz probe)
and gates three properties in CI:

- **safety bounds** — band-tilt/crest/LUFS/width/THD caps at default intensity;
- **distinctness** — a minimum character distance across every preset pair;
- **tolerance golden** — the full fingerprint table pinned OS-independently
  (`tests/golden/preset_fingerprint.json`).

After a deliberate, owner-approved retune:

```powershell
cd src-tauri
$env:YES_MASTER_UPDATE_GOLDEN = "1"
cargo test --test preset_fingerprint
Remove-Item Env:\YES_MASTER_UPDATE_GOLDEN
# then commit the JSON diff and queue the listening note
```

To arm a listening sitting with the owner-readable report
(`test-output/preset-fingerprints/`, git-ignored):

```powershell
cd src-tauri
cargo test --test preset_fingerprint write_owner_fingerprint_report -- --ignored
```

## Tooling Notes

- Clippy is part of the hard local gate. If it is missing on a fresh toolchain,
  install it with `rustup component add clippy`.
- CI and the release workflow pin Rust to one exact version (`1.100.0` since
  2026-11-24, tracker C17) in `ci.yml`, `audio-encoders.yml` and `release.yml`;
  a contract test in `src/lib/release-readiness.test.ts` fails if any setup
  floats or the three disagree. Run local gates on the same version
  (`rustup install 1.100.0`, then `cargo +1.100.0 …`, or make it the default).
  To bump: on the new version run `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings` and the three `cargo test` lanes,
  fix any findings, then change all three workflows together.
- Windows packaging should produce MSI and NSIS artifacts under ignored
  `src-tauri/target/release/bundle/` and should not leave
  `src-tauri/target/release/produce_dialog_smoke.exe` registered as an app
  binary.

### Studio marketing verification (2026-09-04)

The two hero bands now use separate, byte-bound studio background and laptop
assets. Eager Standard artwork plus the background/icon stays under the existing
1.5 MB budget; the Advanced laptop and flat proof images are lazy. This
supersedes the retired 1280w/3840w single-photo hero description above. Intrinsic
source sizes are declared even for CSS crops, so native lazy loading can see
the image before it decodes (the Intensity crop previously had a zero-height
image outside the visible viewport).

The headless landing lane visits each visible lazy plate in order, and tests
closed album details and screenshot dialogs through their opening controls.
At desktop and phone widths it opens every screenshot with Enter, waits for
full-resolution image decode, closes with Escape and verifies focus returns.
It also checks FAQ keyboard toggles and absence of the removed demo placeholder.
The old minimum hero height tied to a single 45vw image is replaced by a
non-collapse bound for the approved two-band composition. Overflow, all-axis
nav acquisition, metadata, closed release, contrast and reduced-motion checks
remain enforced.
