# YES Master adversarial DSP review

**11 December 2026 · Windows x64 · Recommendation to hold 0.9.5 publication**

The highest-risk finding is a transient above digital full scale during Mastered playback. I would fix that and the two source-refresh races before publishing. Smart Match also fails its direction requirement for a valid EQ layout. The checked WAV renders passed their loudness and peak tests. The playback transient is a separate finding.

[Inspect the measured waveform](playback.html) · [Probe sources and results](evidence/README.md) · [Test summary](evidence/tests.txt)

## What was reviewed

| Build | Scope |
| --- | --- |
| 0.9.4 `e22a63f` | The local checkout at `4ff5990` has the same `src-tauri` tree as the public tag. I built that source locally. |
| Remote main `37fcbae` | The smart-feature branch became remote main during this review. It includes the threaded rendering work, Smart Match, Auto gain staging, Advanced layout and same-path file refresh. This was the main test target. |
| 0.9.5 version bump `4477b79` and capture refresh `645510d` | Verified that the DSP, playback and hook sources for the findings below are unchanged from `37fcbae`. I did not test a packaged 0.9.5 installer. |
| Follow-ups `7b454e2` | Separate work on cached gain resolution, estimates, timing and readouts. Findings are called out separately where behavior differs. |
| MP3 `a211cd8` | Separate LAME quality-2 branch. Track and album MP3 export tests ran on this branch. No combined release artifact was assumed. |

## 1 · High — Cached gain changes can send playback above full scale

**Observed in the playback stream.** Universal at 50%, Preview LUFS on, Volume Match off, −14 LUFS target, −1 dBTP ceiling, 24-bit WAV. Send two seconds of a 1 kHz tone at −40 dBFS peak into the engine. Start with exact Clean gains and switch Auto gain staging off at one second with the off-state preview level already measured. A realistic way to warm that state is to play with the switch off, turn it on, let it settle, then turn it off again. The test supplied the two resolved states directly through the live update channel.

| Sample rate and channels | Before | During switch | After | Samples above full scale per measured channel |
| --- | ---: | ---: | ---: | ---: |
| 44.1 kHz stereo | −14.06 dBFS | **+1.25 dBFS** | −14.31 dBFS | 2 |
| 48 kHz stereo | −14.06 dBFS | **+1.52 dBFS** | −14.31 dBFS | 2 |
| 48 kHz mono | −11.05 dBFS | **+4.53 dBFS** | −11.30 dBFS | 15 |
| 96 kHz stereo | −14.04 dBFS | **+0.95 dBFS** | −14.22 dBFS | 15 |

At 48 kHz stereo the unchanged control peaked at −14.06 dBFS. The switched signal hit 1.1918 at sample 257, about 5.35 ms after the update. The probe runs the production Mastered source, both conversion stages at equal rates, device gain and metering. These are sample peaks before the OS mixer. Audibility, hardware clipping and incidence on music remain unmeasured. No sound was sent to a device by this probe.

**Also present in 0.9.4.** A separate 0.15-amplitude tone, changing Input gain from 0 to a previously measured −24 dB with Preview LUFS on, reached **+1.55 dBFS** at 48 kHz stereo and **+4.75 dBFS** at 96 kHz stereo. The 48 kHz control stayed at −14.05 dBFS. Auto gain staging introduces a new way to trigger an existing issue.

**Mechanism.** The new chain inherits the old chain’s delayed samples, limiter constraints and filter memory, but applies its new post-limiter gain immediately. At 48 kHz the lookahead holds 144 frames and the fade starts immediately over 512 frames. The new gain is 9.75× in the stereo switch example. The two post-limiter signals being mixed therefore include frames processed with the old input gain and the new output gain. The measured maximum also includes the effect of the inherited filter state. The size attributable to each state has not been isolated.

**Repair and regression.** Prime the incoming chain with recent source history and align its gain and output with the material that went through that chain before fading. Keep work bounded and allocation-free in the callback. Exercise cached switch-on, switch-off, input changes, interrupted edits and seeks across rates. Compare the entire emitted transition with both steady states, including peaks and sample-to-sample jumps. The existing allocation and steady-gain tests do not establish this property.

[Update and fade](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/sources.rs#L645-L724) · [Limiter inheritance](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/dsp.rs#L2874-L2892) · [Landing gain](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/dsp.rs#L2774-L2801) · [Cached gain selection](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/audio.rs#L2009-L2042) · [0.9.4 chain](https://github.com/DanielKinsner/yes-master/blob/e22a63fe290189044fdb42a1e493ed8832c96eea/src-tauri/src/dsp.rs#L2488-L2511) · [Measurements](evidence/verified.log)

## 2 · High — Play can resume the old mix after a replacement

**Reproduced on main and the follow-ups in the React hook with mocked native calls.** Pause at 42 seconds, replace the WAV, return focus to YES Master and press Play before reanalysis completes. The screen updated from −14 to −9 LUFS. The hook issued one `resumePlayback` and zero file reloads. The paused native buffer still belongs to the old mix.

The focus refresh and Play are serialized. The first refresh consumes the change and invalidates the loaded kind, but the queued Play already captured the old loaded state. Its own version check now sees no further change, so it resumes. Existing cases wait for the refresh to finish before pressing Play.

**Repair and regression.** Track which source version the native sink actually loaded. Recheck that version after every await and only resume on a match. Test Play while analysis is pending, after it succeeds and after it fails. Include a track switch during that interval.

[Refresh queue](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src/hooks/useTrackMaster.ts#L2188-L2246) · [Resume decision](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src/hooks/useTrackMaster.ts#L3274-L3304) · [Test output](evidence/ui-67.txt)

## 3 · High — Export checks and the receipt can use the previous mix

**Reproduced on both smart-feature branches.** Start exporting a −14 LUFS mix. While the save dialog is outstanding, complete a focus-triggered refresh for a replacement at −9 LUFS, then finish the save. The screen showed −9. Both `runExportChecks` and the receipt got **−14** as the source analysis. This test proves incorrect source attribution. It does not show that the resulting audio used the wrong processing.

When the second check returns no changes, the code falls back to the analysis captured before the dialog. Album export similarly captures the analyses and durations before the folder dialog. I traced that album path in code only.

**Repair and regression.** Have the refresh return a complete current snapshot for every requested track, including the version it measured. Use it for the export, report and album plan. Refuse a stale snapshot when the file changes before decode. Include focus during the export dialog and simultaneous folder selection in the tests.

[Track export](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src/hooks/useTrackMaster.ts#L3050-L3109) · [Album export](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src/hooks/useTrackMaster.ts#L2805-L2840)

## 4 · High — Smart Match can cut a band it says it boosted

At 48 kHz, Universal 50%, Smart Match 50%, I used the project’s typical six-band shape and a synthetic reference shifted by [0, +5, −5, +5, −5, +5] dB before renormalizing the shares. I compared the actual EQ coefficients with and without Smart Match using the project's pink-noise power metric at 4,096 points per band. The same preset and manual settings are present on both sides.

| Low Mid / Mid centers | Low-mid request | Low-mid result | Mid request | Mid result |
| --- | ---: | ---: | ---: | ---: |
| 400 / 1,500 Hz, default | −3.75 | −3.74 | +1.25 | +1.25 |
| 650 / 950 Hz | −3.75 | −2.99 | +1.25 | +1.03 |
| 750 / 850 Hz | −3.75 | −1.57 | +1.25 | **−0.13** |
| 790 / 810 Hz | −3.75 | **−1.05** | +1.25 | **−1.04** |

All figures are dB. The last case reports a 3.8 dB low-mid cut on the receipt, with `partial=false`. No cap was hit. The result violates the project’s explicit sign check for moved bands. The decision is made before the constrained filter fit. The readout and receipt describe that decision even when the fitted cascade cannot realize it. This is independent of whether the chosen Style is desirable.

**Repair and regression.** Verify the achieved response after fitting. Reject or reduce moves that reverse the requested direction. Surface a limited fit and report achieved changes when necessary. Pin the cases above alongside the existing 40 seeded layouts, including at 44.1 and 96 kHz. Verify off-state identity.

[Direction test](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/tests/smart_match_chain.rs#L353-L406) · [Solver](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/smart_match.rs#L665-L739) · [Receipt](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/smart_match.rs#L510-L538) · [Measurements](evidence/fitrange.log)

## 5 · Medium — A replacement can keep the old duration and format

The refresh updates analysis and waveform data without updating `ImportedTrack`. After replacing a 120-second song with a 30-second version, the hook still held 120. At a simulated native end tick of 30 seconds, Play called resume once and never loaded the song again at zero. The same metadata supplies keyboard seek limits and album durations. The stale duration and dispatch were reproduced. Downstream effects on an installed player were not measured.

**Repair and regression.** Refresh duration, rate and channel count with analysis, preserve the track ID, and reconcile playhead and loop bounds. Test shorter and longer bounces and changed sample rates.

[Refresh](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src/hooks/useTrackMaster.ts#L2218-L2245) · [End detection](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src/hooks/useTrackMaster.ts#L3276-L3291) · [Seek limit](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src/hooks/useTrackMaster.ts#L3530-L3538)

## 6 · Medium — Preserving file timestamps defeats the new source check

I wrote a two-second 48 kHz mono WAV with a quiet 100 Hz tone, analyzed it, then replaced it with a loud 3 kHz tone of the same length and deliberately restored the file’s previous modification time. The real engine returned `source_changed=false` and its render lookup accepted the old low-frequency profile at −38.82 LUFS. Fresh analysis of the bytes returned a bright profile at −7.85 LUFS. This is a controlled timestamp-preserving replacement. Normal bounces that advance the timestamp passed the project tests.

The key is canonical path plus modification time. The follow-up branch also uses that identity to accept cached gains at export. I verified the stale profile lookup directly. The further cached-gain consequence is inferred from the code.

**Repair and regression.** Use stable file identity plus a content check associated with the decoded source, particularly when accepting cached results at export. Adding length alone would miss this example. Keep file I/O off the real-time callback.

[Source identity](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/profile_store.rs#L26-L44) · [Render lookup](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/engine.rs#L187-L202) · [Follow-up gain reuse](https://github.com/DanielKinsner/yes-master/blob/7b454e23f725363c1bcd25814d65beda0bfd7899/src-tauri/src/engine.rs#L1479-L1498) · [Measurements](evidence/stamp.log)

## 7 · Medium — Whole-track tonal analysis skips the last partial window

The Welch loop takes only complete windows. At 48 kHz it can discard nearly 2.73 seconds of the ending, and at 44.1 kHz nearly 2.97 seconds. A 31.5-second accepted-length file with a one-second 1 kHz tone at the very end measured **−14.17 LUFS and −10.46 dBTP** at 48 kHz. Smart Match refused it as silent. Moving the identical tone to the middle was accepted at both rates.

The shared six-band and 31-band analysis can miss an outro. The original 0.9.4 loops also drop the remainder, so exact equivalence to the old loop preserves this defect. Short material and references with long quiet passages are the strongest cases.

**Repair and regression.** Account for the uncovered tail with a weighted final window or an evenly distributed window scheme. Verify equal treatment of starts and ends, check coverage around hop boundaries, and compare the resulting profiles with the existing fixture corpus before changing pinned values.

[Window loop](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/analysis.rs#L615-L660) · [Reference refusal](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/smart_match_reference.rs#L79-L105) · [0.9.4 loop](https://github.com/DanielKinsner/yes-master/blob/e22a63fe290189044fdb42a1e493ed8832c96eea/src-tauri/src/analysis.rs#L430-L445) · [Probe output](evidence/verified.log)

## Existing issue already corrected on the follow-up branch

On `37fcbae`, the Auto gain staging receipt decides whether the song fell short **before** lossy encoding. The receipt’s loudness and export checks are later updated from the decoded file. The two can disagree around the 0.25 LU threshold. Commit `c601b45` recomputes the target line after readback. The follow-up regression passed here. Carry that fix forward if it is absent from the final release tree. This is distinct from finding 3, which concerns the source mix.

[Before encoding](https://github.com/DanielKinsner/yes-master/blob/37fcbaed4cae2bbe03db3934c2ba2cfdb1e7f8a2/src-tauri/src/engine.rs#L1659-L1662) · [After encoding fix](https://github.com/DanielKinsner/yes-master/blob/7b454e23f725363c1bcd25814d65beda0bfd7899/src-tauri/src/engine.rs#L1785-L1793) · [Regression](https://github.com/DanielKinsner/yes-master/blob/7b454e23f725363c1bcd25814d65beda0bfd7899/src-tauri/src/audio/gain_staging_live_tests.rs#L2413)

## Verification and limits

| Code tested | Passing existing checks | Scope |
| --- | --- | --- |
| Public 0.9.4 engine | 44 Rust | Audio invariants, live meters, volume-match export isolation, filter precision, landing matrix, Track and Album rendering |
| Main `37fcbae` | 128 Rust, 307 frontend | 13 Rust integration suites and six frontend files. One opt-in Rust check ignored. The existing tests passed while the three additional hook cases failed as described. |
| Follow-ups `7b454e2` | 786 Rust, 314 frontend | Library and 14 integration suites, counted once per suite. 45 ignored. Three additional hook cases reproduced the same defects. |
| MP3 `a211cd8` | 3 Rust | MP3 Track and Album delivery and incremental analysis. No subjective codec comparison. |

I checked the path from decode, loudness and spectral analysis through adaptive EQ, compression, transient shaping, stereo width, saturation, limiter, rate conversion, volume matching, delivery protection, metering and receipts. The focused tests include serial versus threaded render equivalence, compressor shortcut equivalence, limiter state equivalence, real-time metering, dither and ceiling checks, cancellation and Track/Album output. I confirmed that the real-fixture tests ran on `Doors Open.wav` and the bright-song test on `funk.wav`. At a −9 LUFS target the bright fixture’s Reach target search kept its −11.59 LUFS pass when extra drive made it quieter. That is the expected peak-limited behavior.

The first overlapping branch runs collided on a Windows test executable. I reran the affected suites sequentially and excluded duplicate results. These are local checks. I did not run the installed UI, listen over speakers, measure a physical output, test macOS or mobile, qualify all sidecar encoders, or run a release pipeline. I changed no tracked files, presets or release state. The evidence folder contains generated probes and numeric results only, with no private audio.
