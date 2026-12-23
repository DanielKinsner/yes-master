# Architecture

YES Master is split between a web UI shell and a native Rust audio backend.

## Frontend

- `src/App.tsx` composes the main workspace.
- `src/components/RightRail.tsx` owns the right-rail quality/export area.
- `src/hooks/useTrackMaster.ts` owns Track Master state, playback calls, render
  calls, export receipt state, and user-setting transitions.
- `src/lib/*` holds pure helpers with co-located Vitest coverage.

Important frontend helpers:

- `src/lib/settings-transitions.ts` injects source LUFS and handles profile /
  loudness-setting transitions.
- `src/lib/compressor-auto.ts` computes requested preset/density defaults for
  Manual initialization and accurately labeled pre-Adapt fallback display.
  Current band readouts come from `guardrails::readout_for`'s actual resolved
  `ChainCoeffs`; the hook associates each response with source, settings,
  analysis and mode/gate identity. Missing or stale values cannot appear resolved.
- `src/lib/export-location.ts` tracks last-used export folders and path helpers.
- `src/lib/shortcuts.ts` is the one keyboard-shortcut catalogue (handlers,
  the `?` overlay and Help all read it).
- `src/lib/smart-match.ts` words Smart Match from the backend readout (the
  locked copy, the view state, and the per-edit settings helpers).
  `src/components/SmartMatchRow.tsx` renders the Standard row and the
  Advanced card. `useTrackMaster` owns the pick (file dialog, then
  `measure_smart_match_reference`), the superseded-pick counter, the refusal
  and the last-readout-while-pending state. Every number shown comes from the
  readout; the frontend never recomputes a correction.
  `src/lib/recent-references.ts` keeps the last five references in the app
  window's storage (validated on read, never part of a project), and
  `src/components/ReferenceMenu.tsx` is the menu under the row's button and
  the question before "Use for every song" replaces other songs'
  references. Both are drawn on the page body and carry an attribute the
  Advanced popover reads, so a click or focus in them counts as inside it.

## Rust Backend

- `src-tauri/src/audio.rs` handles playback, live chain updates, realtime
  metering, and preview LUFS landing workers.
- `src-tauri/src/dsp.rs` defines preset calibration, chain coefficients,
  filters, compressor behavior, saturation, width, limiter, and metering.
- `src-tauri/src/engine.rs` handles analysis, rendering, LUFS landing, output
  measurements, and album render entry points.
- `src-tauri/src/peak_meter/` supplies offline finite-signal reconstruction
  intervals and replayable bounded PCM reads. `output_protection.rs` applies
  optional loudness landing with a format-specific rounding/dither reserve,
  scans exact delivery PCM, and remeasures final loudness. A retained peak result
  may be reused only under a uniform gain plus a verified whole-file residual;
  wide intervals require fresh reconstruction. These modules never run in the
  audio callback. See the September 15 peak/reuse qualification records.
  The finite-sinc and FIR passes split each channel's independent blocks
  across worker threads from one process-wide budget (logical cores minus two,
  at most 16) and merge in block order, so results equal a single-thread
  measurement; refinement stays serial. Staged WAV readers open one reader per
  worker. See the [September 22 preview follow-up](reviews/2026-09-22-preset-preview-investigation.md#follow-up-multi-core-peak-measurement-implemented).
- `src-tauri/src/exports.rs` runs export quality checks.
- `src-tauri/src/demo.rs` synthesises the empty state's demo track once into
  app-data (`prepare_demo_track`); swap the generator for a bundled file
  without changing the command's contract.
- `src-tauri/src/types.rs` defines shared command/data contracts.
- `src-tauri/src/smart_match.rs` is Smart Match's decision and realization:
  `decide_for_settings` turns the stored reference and the track's six-band
  profile into per-band corrections (amount, caps, dead zone, fade, partial
  flag), and `realize` fits those corrections onto the 7-band EQ plus one
  corrective 140 Hz peak. The same decision feeds the chain, the readout
  (`readout_for_settings`) and the receipt (`receipt_digest`), so all three
  agree by construction. `smart_match_reference.rs` measures a chosen file
  with the track analysis's own decoder and six-band meter, and its
  integrated loudness with the export's meter
  (`engine::measure_integrated_lufs`) on the same decoded audio. The
  loudness is stored as `SmartMatchReference::loudness_lufs`, optional and
  not written when absent, so a reference without one is stored exactly as
  0.9.5 stored it; nothing in the chain, the decision or the readout reads
  it. And
  `smart_match_typical_shape.rs` is generated from the committed reference
  statistics.
- `src-tauri/src/gain_staging.rs` is auto gain staging (Beta): level in from
  the source's measured loudness and true peak, and the limiter-drive search
  on the delivered loudness. `render_export` runs the Style stages once,
  then limiter passes over that signal (each through the post-limiter stages,
  the export's sample-rate conversion and its qualified finalizer) and keeps
  the last pass as the delivered audio. The Style stages run as the offline
  renderer runs them, the EQ on the calling thread and the dynamics stages
  one block behind on a helper when the offline budget has a thread
  (`MasteringChain::process_stages_offline`); the two readings the search
  starts from, the stages' loudness and the limiter's detector level, are
  read side by side, the detector scan split across the budget with every
  frame reading its true history (`Limiter::detector_level_in`). All of it
  is bit-identical to one thread. Reach target's peak-check stop is the
  exception to "the last pass": it delivers its best pass (the loudest, or
  the lightest within 0.1 LU of it), from that pass's own buffers when they
  were kept (one delivery of up to 256 MiB is, `KeptDelivery`), else
  rendered once more, and its peak check never fires below the material's
  clean cap (`DriveSearch::delivered_pass`,
  `DriveSearch::with_peak_check_floor`). A test pins the delivered audio
  bit-identical to a chain built from the resolved gains, kept or rendered
  again. The gains live in
  `AdvancedSettings::gain_staging_resolved`, backend-only (`serde(skip)`),
  and the chain applies them only through
  `MasteringSettings::active_gain_staging`, so off or inert is bit-identical.
  The receipt line comes from the same resolved values (`receipt_digest`).
- `src-tauri/src/album_render.rs` is the active album render path
  (`render_album_plan_impl`), invoked by the `render_album_plan` command in
  `engine.rs`. `album.rs` is the separate album *planner*; the two are
  complementary, not duplicate.

## Preview and measurement lifecycle

Preview LUFS measures the whole processed track off the audio thread. Cold
Volume Match uses the shared preview worker and returns its representative
8-second measurement first. A cache-only command path applies gains; one active
worker plus the latest pending edit avoids duplicate jobs on the same source.
Source epochs reject old results after track/device changes, independently of
playback coefficient generations. Same-source A/B switching reuses in-flight work.

Each cache-missing edit renders the whole track, prepares the delivery-rate
facts (qualified peak, loudness) and verifies the delivered PCM, as an export
does. Since 2026-12-07 that work is shorter with identical results: the
offline render runs the dynamics stages and the limiter on up to two spare
threads from the shared offline worker budget, each one block behind the stage
before (`MasteringChain::process_interleaved_offline`; per-channel EQ and
dynamics memory are separate for this); the limiter's lookahead envelope scan
tests eight queued frames at once; a device at the delivery rate shares the
delivery buffer and its prepared facts instead of copying and re-measuring
them; and the delivery and device verifications run side by side for sources
within the 192 MiB device-cache budget (longer ones keep the sequential order
to bound memory). Export, Album and live playback still render on one thread.
See the [review](reviews/2026-12-07-preview-lufs-wait.md).

Live integrated metering uses bounded 0.1 LU histogram history and fixed batches;
feed/reset allocate nothing. Export receipts measure delivered PCM with exact
history. Album assembly streams delivered tracks into the continuous WAV.
Original/Mastered sources share `OutputMeter`; seeking reuses both momentary
and integrated meter storage. The [B3 rate route](reviews/2026-09-15-live-rate-verification.md)
places meters and swap fades after conversion, at the opened device rate.
Original converts directly; Mastered aligns/drains the finite DSP source, then
converts through the requested file rate and the device rate. A live file-rate
edit reconstructs these converters from cached source PCM while preserving
playhead and pause state. Preview commands also carry the selected encoding:
the backend resolves its pre-encode PCM rate and precision with the export
encoder's own rules. A transient settings copy preserves the effective target,
ceiling and exact processing coefficients; requested/saved settings stay intact.
Matching PCM responses share preparation even across formats, while changed
rates invalidate it. This does not simulate lossy decoding. Device planning
measures complete file/device PCM. File landing remains in the compensated DSP
crossfade; device-specific correction and attenuation-only Volume Match run after
both converters, before meters/fade. Source/file raw PCM shares a two-entry,
288 MiB cache (one allocation at equal rates); a separate two-entry, 192 MiB cache
holds device raw PCM. Target edits reuse nonlinear DSP and peak facts, recompute
actual landed/SRC PCM, scan its entire residual against the cached response and
verify complete delivery. Excess residual uncertainty triggers fresh measurement
before planning correction. These 480 MiB retained caps exclude transient buffers.
Oversized responses are not retained; device checking still needs temporary
conversion/delivery buffers. File-only prewarm is never device-qualified. See
[device preparation](reviews/2026-09-15-device-gain-preparation.md) for measured
cost and verification scope. Conversion or
matching device-preparation failure carries a unique
failed-source epoch to the existing UI error surface; replay reconstructs the
source rather than resuming an exhausted iterator.
Preview measurement readiness and output application are distinct. Each
coefficient publication receives a revision separate from the logical settings
generation. Raw-processing revisions are separate: file-landing edits participate in the
compensated DSP transition; VM-only edits can reuse the raw revision. The DSP crossfade and
both converters propagate raw revisions as PCM is emitted; the post-device gain
stage acknowledges the matching plan after its ramp, followed by the final fade. `PlaybackSnapshot` exposes the
requested/applied tokens for diagnostics; a paused edit may be prepared without
being emitted. This is application-output readiness, not DAC/speaker latency.
`audio/output_route.rs` opens CPAL directly and retains the successful stream
configuration through format/device fallback, while retaining Rodio's mixer and
sinks. Rodio's stream helper hides its internal format fallback. Callback errors
set a flag handled by the existing device-loss path on the control thread.
Signal-chain indicators use backend-resolved stage activity rather than copied
frontend preset tables.
Auto gain staging (Beta) resolves on the same preview worker, before its
Volume Match and landing measurements, with the export's own resolution
(`gain_staging::resolve_preview`). `audio/gain_staging_live.rs` keeps the
resolutions in a bounded cache keyed by file, modification time and the
settings without resolved gains; the audio command thread only `try_lock`s
it, so it never waits on a worker. While a resolution is pending, the chain
holds the gains it already applies, level in and limiter drive alike
(contract rule 8 as amended 2026-12-08); the analysis in the profile store
decides only whether the song has a usable loudness, and only for the file
version it measured. The per-song landing, device and Volume Match caches
are keyed by the chain that plays (`played_chain_hash`: the landing hash
with auto gain staging reduced to the gains the chain applies), so a
pending plan that holds gains of zero finds the switch-off chain's
measurements. A superseded resolution is cancelled and never stored. A Track
export reads the same cache (`audio::resolved_gain_staging_for_export`): for
the same file version, settings and export format it takes the exact gains
and the plain three-lane render, which delivers the same bytes as its own
search; on any difference it searches for itself. The file version (path
and modification time) is not enough for that: a new mix written over a
file can keep its modification time. So every answer is kept with a
fingerprint of the decoded audio it was worked out on
(`gain_staging_live::AudioFingerprint`: sample rate, channel count, sample
count and a 64-bit hash of every sample's bits), the export fingerprints
its own decode when there is an answer to take, and takes it only when the
two are equal (`lookup_for_audio`; since 2026-12-14). The source level
remembered per file is bound to the same fingerprint, so an answer is never
worked out from another mix's level. Audition's own reads are by the key
alone, as before. With priority Clean, the worker first plays
a fast estimate (Slice 8, `gain_staging::estimate_preview`: the same search
on chunks run on the shared peak-measurement thread budget, its final
check emulated from the lowpass half of the qualified peak meter; the
chunks are cut the same way on every machine,
`peak_meter::map_fixed_ranges_on_budget`, so the estimate does not depend
on the core count or on what else borrows from the budget), then the
exact result, which replaces it only when the drives differ by 0.3 dB or
more (`gain_staging_live::audition_gains`). With a preview level in use, the
estimate carries the landing it predicts for itself (`gain_staging::Estimate`,
never a boost), which the audio thread applies to exactly those settings
from a one-slot store, never the measurement caches, while their real landing
is pending; the worker measures the estimate chain's real landing before the
exact search, so an exact result that keeps the estimate's gains reuses it,
and the estimate's Volume Match gain is measured at once. Reach target has no estimate.
Exports never use it. The research readings behind the
`gain-staging-research` feature are never in a release build. The
`auto_gain_staging_readout` command
resolves the selected song in the background on the same permit and cache,
and `auto-gain-staging:status` carries the loaded song's live line,
`Measuring` while pending. The command reads an answer that is already in
the cache without the permit; to name the answer it needs the file's
decoded rate, which it takes from the prewarmed audio or from the rate the
cache remembers for a file version it has resolved (recorded from decoded
audio, never from a header). The frontend does not send the command while
the selected song's live line reads measuring or refining, so the live
chain's worker does not race it for the permit, and asks again once the
live line has settled or gone. The worker releases the permit before its
last message (`finish_preview_work`), because the audio thread starts the
next queued job on that message.

## Signal-Chain Direction

Recursive biquad feedback uses f64 state/arithmetic with the designed f32
coefficients and f32 output at each filter boundary. This corrects amplification
of tiny input-rounding differences; it does not retune filter coefficients or
preset calibration. The [full-chain comparison](reviews/2026-09-15-drive-gain-consistency.md)
records numerical improvements, preserved baseline references and callback cost.

The mastering chain, as implemented in `MasteringChain::process_frame_inplace`
(`src-tauri/src/dsp.rs`), is:

1. Decode/source PCM.
2. Input gain.
3. Preset/tone EQ (7 bands), then the Warmth and Presence/Air shelves.
   Smart Match adds its corrections to the 7 band gains and places its
   corrective 140 Hz peak in whichever shelf slot is idle, or in a stage of
   its own when the user has both shelves in use. With no reference this
   step is unchanged, bit for bit.
4. Creative/preset multiband compression.
5. Transient shaping.
6. Stereo width (M/S) — applied before saturation so the non-linear stage
   doesn't smear the chosen image back toward mono.
7. Saturation/warmth.
8. Limiter/ceiling (true-peak lookahead).
9. Audition-only Volume Match when enabled.
10. User output trim, then export LUFS landing where applicable.
11. Output measurement/check/report.

Compressor Off bypasses step 4 only.

## Export Flow Today

1. Right rail derives preflight review rows from current source analysis until
   an export receipt exists.
2. Clean path shows `Export Master`.
3. Warning/critical review rows show `Export With Review`.
4. First review click opens an inline review panel instead of rendering.
5. `Adjust Settings` closes review; `Export Anyway` calls the normal export
   path.
6. User chooses an explicit save path.
7. Frontend calls `renderTrackMaster`.
8. Backend renders and returns output measurements.
9. Frontend builds an `ExportReport`.
10. Frontend calls `runExportChecks`.
11. Receipt is stored and rendered.

Quality review rows are advisory. Technical failures still stop export in the
render/save path.

## Historical Docs

Old phase plans and handoffs are intentionally not the active architecture
source. Use git history or the historical repo only when recovering context.

## Desktop listening follow-through (September 5)

Desktop analysis publishes `analysis:ready` only after populating its authoritative
profile store. `analysis:progress` includes batch and track identity. The original
batch-return API remains for bridges; desktop consumers reject stale batches and
prepare waveforms incrementally. One desktop analysis worker bounds overlapping
batches without locking the playback thread.

Selected-track Preview LUFS preparation shares the live heavy-preview permit and
uses source/settings identity plus cancellation; it does not create a playback
sink. The bounded last-result cache is a setup optimization, never a substitute
for matching resolved settings.

Desktop render commands accept optional `mp3Bitrate` (128/192/256/320); absence
keeps the existing WAV path. `mp3.rs` encodes final float PCM with embedded LAME
(constant bitrate at LAME quality 2, its `-h` setting: the owner's choice of
2026-12-08 over the slower quality 0) and measures a fresh Symphonia gapless decode. Album staging remains lossless and
bounded on disk; the continuous file is encoded once. `mp3_bitrate_kbps` identifies
lossy delivery in reports; `bit_depth` is 0 for MP3, where PCM bit depth does not
apply. The legacy `album_wav_path` field carries either delivery extension for
wire compatibility. Do not infer codec or bit depth from that field's name.
