use crate::analysis::{analyze_one_with_progress, nudge_role_by_position, sanitize_lufs};
use crate::sample_rate::convert_interleaved;
use crate::types::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use ebur128::{EbuR128, Mode};
use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager};

#[derive(Debug, Clone, Deserialize)]
pub struct AnalyzeRequest {
    pub id: TrackId,
    pub path: String,
}

/// Phase 12.1 export progress — emitted on the "render:progress" Tauri event
/// channel during `render_track_master` / `render_track_preview` so the
/// frontend can render a real progress bar.
#[derive(Debug, Serialize, Clone)]
pub struct RenderProgress {
    pub job_id: String,
    pub track_id: TrackId,
    pub kind: RenderKind,
    pub fraction: f32,
}

#[derive(Default)]
pub struct RenderJobRegistry {
    jobs: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl RenderJobRegistry {
    pub fn register(&self, job_id: String) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        let mut jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        jobs.insert(job_id, flag.clone());
        flag
    }

    pub fn cancel(&self, job_id: &str) {
        let jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(flag) = jobs.get(job_id) {
            flag.store(true, Ordering::SeqCst);
        }
    }

    pub fn remove(&self, job_id: &str) {
        let mut jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        jobs.remove(job_id);
    }
}

#[tauri::command]
pub async fn cancel_render(
    job_id: String,
    render_jobs: tauri::State<'_, RenderJobRegistry>,
) -> CommandResult<()> {
    crate::diagnostics::info(format!("render cancel requested: job {job_id}"));
    render_jobs.cancel(&job_id);
    Ok(())
}

pub fn analysis_progress_event(batch_id: &str, fraction: f32, label: &str) -> AnalysisProgress {
    AnalysisProgress {
        batch_id: batch_id.to_string(),
        fraction,
        label: label.to_string(),
    }
}

#[tauri::command]
pub async fn analyze_tracks(
    app: tauri::AppHandle,
    tracks: Vec<AnalyzeRequest>,
    batch_id: Option<String>,
    profile_store: tauri::State<'_, std::sync::Arc<crate::profile_store::SourceProfileStore>>,
) -> CommandResult<Vec<AnalysisResult>> {
    let batch_id = batch_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let profile_store = profile_store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        // One desktop analysis worker across overlapping imports/restores.
        // Playback never acquires this lock. Publish each profile BEFORE ready.
        static ANALYSIS_WORKER: Mutex<()> = Mutex::new(());
        let _worker = ANALYSIS_WORKER.lock().unwrap_or_else(|e| e.into_inner());
        let started = std::time::Instant::now();
        crate::diagnostics::info(format!("analysis batch {batch_id} start: {} tracks", tracks.len()));
        let result = analyze_tracks_into_store(&profile_store, tracks, |_, _, track_id, fraction, label| {
            let _ = app.emit(
                "analysis:progress",
                serde_json::json!({"batch_id":batch_id,"track_id":track_id,"fraction":fraction,"label":label}),
            );
        }, |result| {
            crate::diagnostics::info(format!("analysis batch {batch_id} ready {} at {:.3}s", result.track_id.as_str(), started.elapsed().as_secs_f64()));
            let _ = app.emit("analysis:ready", serde_json::json!({"batch_id":batch_id,"result":result}));
        });
        crate::diagnostics::info(format!("analysis batch {batch_id} finished at {:.3}s", started.elapsed().as_secs_f64()));
        result
    })
    .await
    .map_err(|e| CommandError::Other(format!("analyze task: {e}")))?
}

/// The desktop analysis, free of the Tauri runtime: analyse `tracks`, publish
/// each result to the backend-owned store before `ready` hears of it, and
/// record which version of its file each analysis measured.
///
/// The version (path and modification time) is read before the file is
/// decoded, so a file replaced during its own analysis reads as changed
/// afterwards and is analysed again. A track that fails keeps the version of
/// the attempt with no analysis, so it is tried again when the file next
/// changes (a bounce still being written) and not on every check.
pub fn analyze_tracks_into_store(
    profile_store: &crate::profile_store::SourceProfileStore,
    tracks: Vec<AnalyzeRequest>,
    progress: impl Fn(usize, usize, &TrackId, f32, &str),
    ready: impl Fn(&AnalysisResult),
) -> CommandResult<Vec<AnalysisResult>> {
    let requested: Vec<(TrackId, crate::profile_store::SourceStamp)> = tracks
        .iter()
        .map(|r| {
            (
                r.id.clone(),
                crate::profile_store::SourceStamp::of(Path::new(&r.path)),
            )
        })
        .collect();
    let requested_ids: Vec<TrackId> = requested.iter().map(|(id, _)| id.clone()).collect();
    let record_source = |track_id: &TrackId| {
        let stamp = requested
            .iter()
            .find(|(id, _)| id == track_id)
            .map(|(_, stamp)| stamp.clone());
        profile_store.set_source(track_id.clone(), stamp);
    };
    let result = analyze_tracks_incremental_sync(tracks, progress, |result| {
        // The analysis first, its version second: in between, the new
        // analysis reads as not current, never the old one as current.
        populate_profile_store(profile_store, std::slice::from_ref(result));
        record_source(&result.track_id);
        ready(result);
    });
    // B2: the backend is the SINGLE point that derives the adaptive source
    // profile (kills the dual TS/Rust mapper). The render / readout commands
    // and the live chain resolve from this store instead of an FE-injected
    // profile.
    let succeeded: Vec<TrackId> = match &result {
        Ok(results) => {
            populate_profile_store(profile_store, results);
            results.iter().map(|r| r.track_id.clone()).collect()
        }
        // Every requested track failed.
        Err(_) => Vec::new(),
    };
    // Evict stale profiles for any requested track that HARD-failed analysis
    // (skipped under the partial-success policy). Otherwise a re-analysis
    // whose source moved / was replaced under a persisted TrackId would keep
    // adapting the audition from old audio.
    crate::profile_store::prune_failed_profiles(profile_store, &requested_ids, &succeeded);
    for id in requested_ids.iter().filter(|id| !succeeded.contains(id)) {
        record_source(id);
    }
    result
}

/// The analysis a Track Master render of `path` applies: the stored one when
/// it measured this version of the file, otherwise a fresh analysis of the
/// file as it is now, held for this render only. The shared store is left
/// alone, so the frontend still finds the file changed and brings its own
/// copy (the numbers on screen, the waveform) up to date.
///
/// The frontend analyses a changed file before it exports. This is the
/// second lock: an export never applies Adapt or Smart Match moves computed
/// from another mix.
pub fn analysis_store_for_render(
    profile_store: &std::sync::Arc<crate::profile_store::SourceProfileStore>,
    track_id: &TrackId,
    path: &Path,
) -> CommandResult<std::sync::Arc<crate::profile_store::SourceProfileStore>> {
    if !profile_store.source_changed(track_id, path) {
        return Ok(profile_store.clone());
    }
    crate::diagnostics::info(format!(
        "render {}: the file changed since its analysis; analysing it again for this render",
        track_id.as_str()
    ));
    let result = analyze_one_with_progress(track_id.clone(), path, true, &|_, _| {})?;
    let fresh = crate::profile_store::SourceProfileStore::default();
    populate_profile_store(&fresh, std::slice::from_ref(&result));
    Ok(std::sync::Arc::new(fresh))
}

/// [`analysis_store_for_render`] off the async runtime's own threads.
async fn analysis_store_for_render_blocking(
    profile_store: &std::sync::Arc<crate::profile_store::SourceProfileStore>,
    track_id: &TrackId,
    track_path: &str,
) -> CommandResult<std::sync::Arc<crate::profile_store::SourceProfileStore>> {
    let store = profile_store.clone();
    let id = track_id.clone();
    let path = PathBuf::from(track_path);
    tauri::async_runtime::spawn_blocking(move || analysis_store_for_render(&store, &id, &path))
        .await
        .map_err(|e| CommandError::Other(format!("render analysis task: {e}")))?
}

/// Analysis core, free of the Tauri `State` so unit / contract tests can call it
/// directly. The `analyze_tracks` command wraps this and populates the
/// backend-owned profile store from the results. The Tier-2 deep scan is
/// always ON: desktop and the iPhone bridge both go through here, and the
/// bridge resolves the adaptive profile + confidence from `DeepAnalysis`.
/// (A `_lite` deep-scan-off variant existed for a never-shipped mobile
/// battery path; deleted 2026-06-09, owner-approved.)
pub async fn analyze_tracks_core(
    tracks: Vec<AnalyzeRequest>,
) -> CommandResult<Vec<AnalysisResult>> {
    analyze_tracks_core_with_progress_sync(tracks, |_, _| {})
}

/// `analyze_tracks_core` with a batch-level progress callback. The
/// per-track 0..=1 stage fraction from `analyze_one_with_progress` is
/// rescaled across the batch: track i of n spans [i/n, (i+1)/n].
pub async fn analyze_tracks_core_with_progress(
    tracks: Vec<AnalyzeRequest>,
    progress: impl Fn(f32, &str),
) -> CommandResult<Vec<AnalysisResult>> {
    analyze_tracks_core_with_progress_sync(tracks, progress)
}

pub fn analyze_tracks_core_with_progress_sync(
    tracks: Vec<AnalyzeRequest>,
    progress: impl Fn(f32, &str),
) -> CommandResult<Vec<AnalysisResult>> {
    analyze_tracks_incremental_sync(
        tracks,
        |index, total, _, fraction, label| {
            progress((index as f32 + fraction) / total.max(1) as f32, label);
        },
        |_| {},
    )
}

pub fn analyze_tracks_incremental_sync(
    tracks: Vec<AnalyzeRequest>,
    progress: impl Fn(usize, usize, &TrackId, f32, &str),
    ready: impl Fn(&AnalysisResult),
) -> CommandResult<Vec<AnalysisResult>> {
    let total = tracks.len();
    let mut out = Vec::with_capacity(total);
    let mut failures: Vec<(TrackId, CommandError)> = Vec::new();
    for (index, req) in tracks.into_iter().enumerate() {
        let track_progress = |frac: f32, label: &'static str| {
            if total > 0 {
                progress(index, total, &req.id, frac, label);
            }
        };
        match analyze_one_with_progress(req.id.clone(), Path::new(&req.path), true, &track_progress)
        {
            Ok(mut result) => {
                nudge_role_by_position(&mut result, index, total);
                ready(&result);
                out.push(result);
            }
            Err(e) => {
                failures.push((req.id, e));
            }
        }
    }
    // Partial-success policy: if every track failed, surface the first error
    // (otherwise the frontend has no signal at all). If at least one succeeded,
    // return the successes and log the failures — session restore and bulk
    // imports can keep working when one source file has moved.
    // `with_context` keeps the first error's VARIANT so the mobile bridges'
    // machine-readable error code reflects the real class (decode/io/...),
    // not a blanket `Other`.
    if out.is_empty() && !failures.is_empty() {
        let (_, first) = failures.swap_remove(0);
        return Err(first.with_context("analyze failed for all tracks"));
    }
    for (id, error) in failures {
        eprintln!("analyze_tracks: skipping {} — {}", id.as_str(), error);
    }
    Ok(out)
}

/// Derive each result's adaptive [`SourceProfile`] and cache it in the
/// backend-owned store (B2). `set` clears any stale entry when a re-analysis can
/// no longer derive one (e.g. a source that became too short). Pure over a plain
/// `&SourceProfileStore` so it's testable without the Tauri runtime.
pub fn populate_profile_store(
    profile_store: &crate::profile_store::SourceProfileStore,
    results: &[AnalysisResult],
) {
    for result in results {
        profile_store.set(
            result.track_id.clone(),
            SourceProfile::from_analysis(result),
        );
        // Move the (Arc-shared) DeepAnalysis into the store alongside the profile.
        // `None` (e.g. the soft "too short" path) clears any stale entry, keeping
        // the two maps in lockstep.
        profile_store.insert_deep(result.track_id.clone(), result.deep_analysis.clone());
        let band_psr = result
            .deep_analysis
            .as_deref()
            .and_then(crate::deep_analysis::band_psr_p10_db);
        profile_store.set_level(
            result.track_id.clone(),
            Some(crate::analysis::SourceLevel {
                lufs_integrated: result.lufs_integrated,
                lra: result.dynamic_range_lu,
                true_peak_dbtp: result.true_peak_dbtp,
            }),
        );
        profile_store.set_stand_down(
            result.track_id.clone(),
            Some(crate::guardrails::classify_already_mastered_stand_down(
                result.lufs_integrated,
                result.true_peak_dbtp,
                result.dynamic_range_lu,
                band_psr,
            )),
        );
    }
}

// ============================================================================
// Ceiling-bounded LUFS landing — shared helpers used by every render path.
//
// Pre-extraction, this math was duplicated across render paths
// (mastering_render_with_progress and render_album_plan_impl) plus a shape
// variant in audio.rs::export_landing_gain_lin_for_preview. The B6
// ceiling-bounded behavior shipped as near-identical blocks, and the
// album-plan copy was missed for almost a full session — exactly the drift the
// extraction is meant to prevent.
//
// Shared decision and delivery API:
//   * `ceiling_bounded_landing_delta_db`: pure math. Computes the
//     applied delta in dB given pre-measured LUFS+TP and the target/
//     ceiling. Returned value is 0.0 when the landing is a no-op
//     (silent signal, near-zero delta, or no headroom for upward push).
//   * `measure_and_apply_ceiling_bounded_landing`: qualified finite peak,
//     numeric reserve, scalar protection and exact delivered-PCM verification.
//     Shared by Track, rendered preview and album per-track output. The old
//     scalar-only apply helper is retained solely for the pure-math tests.
//
// The audio.rs live-preview helper delegates to `preview_landing` below and
// returns its gain scalar, so desktop and phone audition measure the same
// whole track at the render rate before applying the pure landing math.
// ============================================================================

/// Optional loudness landing bounded by independently available peak headroom.
/// Missing/gated LUFS or no target means zero desired gain, NOT a peak bypass.
/// An unknown peak cannot authorize a boost. Display floors never enter this
/// decision. Final PCM protection additionally applies an exact scalar cap and
/// format-specific numeric reserve, then verifies delivered samples.
pub(crate) fn ceiling_bounded_landing_delta_db(
    measured_lufs: Option<f32>,
    measured_true_peak_dbtp: Option<f32>,
    target_lufs: Option<f32>,
    ceiling_dbtp: f32,
) -> f32 {
    let delta_db = target_lufs
        .filter(|v| v.is_finite())
        .zip(measured_lufs.filter(|v| v.is_finite()))
        .map_or(0.0, |(target, measured)| target - measured);
    // Max delta that keeps post-landing true peak at or below the
    // ceiling. Negative when the chain output is already over it —
    // the trim case. With an unknown TP, allow attenuation but never
    // boost (the pre-fix conservative behavior).
    let tp_cap_db = if let Some(measured_true_peak_dbtp) =
        measured_true_peak_dbtp.filter(|v| v.is_finite() && ceiling_dbtp.is_finite())
    {
        ceiling_dbtp - measured_true_peak_dbtp
    } else {
        0.0
    };
    let applied_delta_db = delta_db.min(tp_cap_db);
    if applied_delta_db.abs() > 1.0e-4 {
        applied_delta_db
    } else {
        0.0
    }
}

/// Apply ceiling-bounded LUFS landing in-place to a sample slice given
/// pre-measured loudness + true peak. Returns the applied delta in
/// dB (0.0 if no gain was applied). True peak shifts by this amount;
/// integrated loudness is an estimate because the absolute gate can change
/// membership. Export receipts remeasure the final delivered PCM.
#[cfg(test)]
fn apply_ceiling_bounded_landing_with_measurements(
    samples: &mut [f32],
    measured_lufs: Option<f32>,
    measured_true_peak_dbtp: Option<f32>,
    target_lufs: Option<f32>,
    ceiling_dbtp: f32,
) -> f32 {
    let applied_delta_db = ceiling_bounded_landing_delta_db(
        measured_lufs,
        measured_true_peak_dbtp,
        target_lufs,
        ceiling_dbtp,
    );
    if applied_delta_db != 0.0 {
        let gain_lin = 10.0_f32.powf(applied_delta_db / 20.0);
        for s in samples.iter_mut() {
            *s *= gain_lin;
        }
    }
    applied_delta_db
}

/// Shared final-rate protection for album per-track delivery. Track export
/// and preview use the same measurement and gain decision below.
pub(crate) fn measure_and_apply_ceiling_bounded_landing(
    samples: &mut [f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    bits: u16,
    cancel: Option<&AtomicBool>,
) -> CommandResult<crate::output_protection::ProtectedPcm> {
    crate::output_protection::finalize(
        samples,
        sample_rate,
        channels,
        bits,
        settings.effective_target_lufs(),
        settings.effective_ceiling_dbtp(),
        cancel,
    )
}

/// Measure post-render integrated loudness (BS.1770) of an interleaved f32
/// buffer. Returns the raw ebur128 reading — callers should treat values
/// below -70 LUFS as "effectively silent" and skip downstream gain math, the
/// same way `analyze_tracks` does. Used by the LUFS-landing stage in
/// `mastering_render_with_progress` and by contract tests that verify the
/// landing actually lands.
pub fn measure_integrated_lufs(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
) -> CommandResult<f32> {
    let channels_u32 = u32::from(channels.max(1));
    let mut ebu = EbuR128::new(channels_u32, sample_rate, Mode::I)
        .map_err(|e| CommandError::Render(format!("ebur128 init: {e}")))?;
    ebu.add_frames_f32(samples)
        .map_err(|e| CommandError::Render(format!("ebur128 feed: {e}")))?;
    Ok(ebu
        .loudness_global()
        .map_err(|e| CommandError::Render(format!("ebur128 global: {e}")))? as f32)
}

/// File-path variant: decodes the WAV (or any supported format) via the same
/// pipeline `analyze_tracks` uses, then measures integrated LUFS. Convenience
/// for contract tests that want to read back the rendered output's loudness.
pub fn measure_integrated_lufs_at_path(path: &Path) -> CommandResult<f32> {
    let pcm = crate::decode::decode_full(path)?;
    measure_integrated_lufs(&pcm.samples, pcm.sample_rate, pcm.channels)
}

/// Result of a live-preview loudness landing measurement.
pub struct PreviewLanding {
    /// Linear gain to apply after the chain so the master lands near target.
    pub gain_lin: f32,
    /// Estimated integrated LUFS of the mastered track after the landing gain —
    /// used for audition Volume Match. `f32::NEG_INFINITY` when unavailable
    /// (gated/short/silent audio). No-target audio can still have usable LUFS.
    pub mastered_lufs: f32,
}

/// Owned raw response plus whole-file facts. Construction and delivery are
/// worker-only; the audio thread receives only the resulting scalar plan.
pub(crate) struct PreparedPreviewAudio {
    samples: Arc<Vec<f32>>,
    source_samples: Arc<Vec<f32>>,
    source_rate: u32,
    file_rate: u32,
    channels: u16,
    measurements: crate::output_protection::PreparedMeasurements,
}

impl PreparedPreviewAudio {
    pub(crate) fn raw_pcm(&self) -> &[f32] {
        &self.samples
    }

    /// The delivery-rate response itself, for consumers that need the same
    /// immutable samples rather than a copy.
    pub(crate) fn raw_shared(&self) -> Arc<Vec<f32>> {
        Arc::clone(&self.samples)
    }

    pub(crate) fn delivery_rate(&self) -> u32 {
        self.file_rate
    }

    pub(crate) fn measurements(&self) -> &crate::output_protection::PreparedMeasurements {
        &self.measurements
    }

    /// The gain `finish` applies and reports, decided before its whole-file
    /// verification. `finish` recomputes it from the same immutable facts.
    pub(crate) fn planned_gain(&self, settings: &MasteringSettings) -> CommandResult<f32> {
        crate::output_protection::planned_prepared_gain(
            &self.measurements,
            settings.effective_bit_depth(),
            settings.effective_target_lufs(),
            settings.effective_ceiling_dbtp(),
        )
    }

    pub(crate) fn pcm_bytes(&self) -> usize {
        let source_bytes = if Arc::ptr_eq(&self.samples, &self.source_samples) {
            0
        } else {
            self.source_samples.capacity() * std::mem::size_of::<f32>()
        };
        source_bytes + self.samples.capacity() * std::mem::size_of::<f32>()
    }

    /// Apply the existing source-rate landing rule and run both actual SRCs.
    /// Raw DSP is reused; converter rounding is subsequently verified in full.
    pub(crate) fn device_pcm_with_landing(
        &self,
        gain: f32,
        device_rate: u32,
        cancel: Option<&AtomicBool>,
    ) -> CommandResult<Vec<f32>> {
        check_preview_cancel(cancel)?;
        let mut samples = self.source_samples.as_ref().clone();
        for chunk in samples.chunks_mut(8192 * usize::from(self.channels)) {
            check_preview_cancel(cancel)?;
            for value in chunk {
                *value *= gain;
            }
        }
        for (from, to) in [
            (self.source_rate, self.file_rate),
            (self.file_rate, device_rate),
        ] {
            if from != to {
                samples = crate::sample_rate::convert_interleaved_cancellable(
                    &samples,
                    from,
                    to,
                    self.channels,
                    || cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)),
                )?;
            }
        }
        check_preview_cancel(cancel)?;
        Ok(samples)
    }

    pub(crate) fn finish(
        &self,
        settings: &MasteringSettings,
        cancel: Option<&AtomicBool>,
    ) -> CommandResult<PreviewLanding> {
        check_preview_cancel(cancel)?;
        // Keep the cached raw response immutable. The copy and every delivery
        // scan stay on the background worker, outside any cache lock.
        let mut delivered = self.samples.as_ref().clone();
        let result = crate::output_protection::finalize_prepared(
            &mut delivered,
            &self.measurements,
            settings.effective_bit_depth(),
            settings.effective_target_lufs(),
            settings.effective_ceiling_dbtp(),
            cancel,
        )?;
        Ok(PreviewLanding {
            gain_lin: result.gain_lin,
            mastered_lufs: result.lufs,
        })
    }

    pub(crate) fn finish_owned(
        self,
        settings: &MasteringSettings,
        cancel: Option<&AtomicBool>,
    ) -> CommandResult<PreviewLanding> {
        drop(self.source_samples);
        let mut samples =
            Arc::try_unwrap(self.samples).unwrap_or_else(|shared| shared.as_ref().clone());
        let result = crate::output_protection::finalize_prepared(
            &mut samples,
            &self.measurements,
            settings.effective_bit_depth(),
            settings.effective_target_lufs(),
            settings.effective_ceiling_dbtp(),
            cancel,
        )?;
        Ok(PreviewLanding {
            gain_lin: result.gain_lin,
            mastered_lufs: result.lufs,
        })
    }
}

pub(crate) fn prepare_preview_audio(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    cancel: Option<&AtomicBool>,
) -> CommandResult<PreparedPreviewAudio> {
    check_preview_cancel(cancel)?;
    let mut render_settings = settings.clone();
    render_settings.volume_match = false;
    let source_samples = Arc::new(render_preview_source(
        samples,
        sample_rate,
        channels,
        &render_settings,
        cancel,
    )?);
    let rate = settings.effective_sample_rate(sample_rate);
    let samples = if rate == sample_rate {
        source_samples.clone()
    } else {
        Arc::new(crate::sample_rate::convert_interleaved_cancellable(
            &source_samples,
            sample_rate,
            rate,
            channels,
            || cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)),
        )?)
    };
    let measurements = crate::output_protection::prepare(&samples, rate, channels, cancel)?;
    Ok(PreparedPreviewAudio {
        samples,
        source_samples,
        source_rate: sample_rate,
        file_rate: rate,
        channels,
        measurements,
    })
}

/// Compute the background preview's PCM delivery plan: process the whole track
/// and use the same qualified finalizer as WAV export. Its requested rate/bits
/// are those of the settings; device/codec-rate differences require separate
/// coverage. Mirrors the desktop preview path (`audio.rs`). Peak attenuation
/// remains available without a loudness target or usable LUFS. This is
/// the off-audio-thread measurement the iPhone bridge calls on settings changes.
pub fn preview_landing(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
) -> CommandResult<PreviewLanding> {
    preview_landing_with_cancel(samples, sample_rate, channels, settings, None)
}

/// Desktop background work may stop between blocks when its source is obsolete.
/// Cancellation never produces a measurement that can enter a preview cache.
pub(crate) fn preview_landing_with_cancel(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    cancel: Option<&AtomicBool>,
) -> CommandResult<PreviewLanding> {
    check_preview_cancel(cancel)?;
    let mut render_settings = settings.clone();
    render_settings.volume_match = false;
    let (mut rendered, rendered_sample_rate) =
        render_preview_landing_window(samples, sample_rate, channels, &render_settings, cancel)?;
    let measured = measure_and_apply_ceiling_bounded_landing(
        &mut rendered,
        rendered_sample_rate,
        channels,
        &render_settings,
        render_settings.effective_bit_depth(),
        cancel,
    )?;
    Ok(PreviewLanding {
        gain_lin: measured.gain_lin,
        mastered_lufs: measured.lufs,
    })
}

/// Compute audition-only Volume Match for live preview by measuring the same
/// representative window before and after the mastering chain. The gain is
/// attenuation-only: if the mastered side is not louder than the source, it
/// returns unity rather than boosting.
pub(crate) fn preview_volume_match_gain(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
) -> CommandResult<f32> {
    let mut render_settings = settings.clone();
    render_settings.volume_match = false;
    let source_window = volume_match_window(samples, sample_rate, channels);
    let source_lufs = sanitize_lufs(measure_integrated_lufs(
        &source_window,
        sample_rate,
        channels,
    )?);
    if !source_lufs.is_finite() || source_lufs <= -70.0 {
        return Ok(1.0);
    }

    let mut mastered_window = source_window.clone();
    let channels_usize = channels.max(1) as usize;
    let mut chain = crate::dsp::MasteringChain::new(sample_rate, channels_usize, &render_settings);
    chain.process_interleaved(&mut mastered_window, channels_usize);
    let mastered_lufs = sanitize_lufs(measure_integrated_lufs(
        &mastered_window,
        sample_rate,
        channels,
    )?);
    if !mastered_lufs.is_finite() || mastered_lufs <= source_lufs {
        return Ok(1.0);
    }

    let attenuation_db = (source_lufs - mastered_lufs).clamp(-24.0, 0.0);
    Ok(10.0_f32.powf(attenuation_db / 20.0))
}

/// The representative ~8 s middle window the optional Volume Match measures, instead
/// of the full track (≈15-20× cheaper, within ~0.5 dB of full-track for normal
/// music). Same centering math as the desktop preview path.
pub(crate) fn volume_match_window(samples: &[f32], sample_rate: u32, channels: u16) -> Vec<f32> {
    const PREVIEW_WINDOW_SECS: f32 = 8.0;
    let channels_usize = channels.max(1) as usize;
    let total_frames = samples.len() / channels_usize;
    let window_frames = ((PREVIEW_WINDOW_SECS * sample_rate as f32) as usize).min(total_frames);
    let start_frame = total_frames.saturating_sub(window_frames) / 2;
    let start = start_frame * channels_usize;
    let end = ((start_frame + window_frames) * channels_usize).min(samples.len());
    samples[start..end].to_vec()
}

fn render_preview_landing_window(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    cancel: Option<&AtomicBool>,
) -> CommandResult<(Vec<f32>, u32)> {
    let mut rendered = render_preview_source(samples, sample_rate, channels, settings, cancel)?;
    let rendered_sample_rate = settings.effective_sample_rate(sample_rate);
    if rendered_sample_rate != sample_rate {
        check_preview_cancel(cancel)?;
        rendered = convert_interleaved(&rendered, sample_rate, rendered_sample_rate, channels)?;
    }
    check_preview_cancel(cancel)?;
    Ok((rendered, rendered_sample_rate))
}

fn render_preview_source(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    cancel: Option<&AtomicBool>,
) -> CommandResult<Vec<f32>> {
    let channels_usize = channels.max(1) as usize;
    // A quiet middle window cannot bound peaks or loudness elsewhere. This
    // runs on the landing worker; mirror export's processing and tail flush.
    // The offline render may run chain stages on budgeted helper threads; its
    // output is bit-identical to `process_interleaved` (dsp.rs tests).
    let mut rendered = samples.to_vec();
    let mut chain = crate::dsp::MasteringChain::new(sample_rate, channels_usize, settings);
    let cancelled = || cancel.is_some_and(|flag| flag.load(Ordering::Relaxed));
    // Up to two spare threads from the shared offline budget, held for the
    // render: the dynamics stages and the limiter run beside the EQ.
    let workers = crate::peak_meter::lease_offline_workers(2);
    if !chain.process_interleaved_offline(
        &mut rendered,
        channels_usize,
        8192,
        &cancelled,
        workers.extra(),
    ) {
        return Err(CommandError::Render("preview measurement cancelled".into()));
    }
    check_preview_cancel(cancel)?;
    chain.flush_render_tail(&mut rendered, channels_usize);

    check_preview_cancel(cancel)?;
    Ok(rendered)
}

fn check_preview_cancel(cancel: Option<&AtomicBool>) -> CommandResult<()> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        Err(CommandError::Render("preview measurement cancelled".into()))
    } else {
        Ok(())
    }
}

#[tauri::command]
pub async fn render_track_preview(
    track_id: TrackId,
    track_path: String,
    mut settings: MasteringSettings,
    app: tauri::AppHandle,
    profile_store: tauri::State<'_, std::sync::Arc<crate::profile_store::SourceProfileStore>>,
    render_jobs: tauri::State<'_, RenderJobRegistry>,
) -> CommandResult<RenderJob> {
    // B2: the backend owns the adaptive profile. Track Master is the adaptive
    // surface (album renders via render_album_plan), so album = false; any
    // FE-supplied profile is honored as an override.
    let profile_store =
        analysis_store_for_render_blocking(profile_store.inner(), &track_id, &track_path).await?;
    let cached_deep = profile_store.get_deep(&track_id);
    crate::profile_store::apply_resolved_profile(
        &mut settings,
        profile_store.get(&track_id),
        false,
    );
    crate::profile_store::apply_resolved_confidence(&mut settings, cached_deep.clone(), false);
    crate::profile_store::apply_resolved_compression_guards(
        &mut settings,
        cached_deep,
        profile_store.get_stand_down(&track_id),
        false,
    );
    let out_dir = render_output_dir(&app, RenderKind::Preview)?;
    let job_id = uuid::Uuid::new_v4().to_string();
    let cancel_flag = render_jobs.register(job_id.clone());
    let track_id_for_progress = track_id.clone();
    let job_id_for_progress = job_id.clone();
    let app_for_progress = app.clone();
    let on_progress = move |fraction: f32| {
        let _ = app_for_progress.emit(
            "render:progress",
            RenderProgress {
                job_id: job_id_for_progress.clone(),
                track_id: track_id_for_progress.clone(),
                kind: RenderKind::Preview,
                fraction,
            },
        );
    };
    let job_id_for_render = job_id.clone();
    let join_result = tauri::async_runtime::spawn_blocking(move || {
        mastering_render_with_cancel(
            track_id,
            Path::new(&track_path),
            &settings,
            &out_dir,
            RenderKind::Preview,
            RenderJobOptions {
                on_progress: Some(&on_progress),
                output_path: None,
                job_id: Some(&job_id_for_render),
                cancel_flag: Some(cancel_flag.as_ref()),
            },
        )
    })
    .await;
    render_jobs.remove(&job_id);
    join_result.map_err(|e| CommandError::Other(format!("preview render task: {e}")))?
}

// Tauri injects three application states alongside the explicit export inputs.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn render_track_master(
    track_id: TrackId,
    track_path: String,
    mut settings: MasteringSettings,
    output_path: Option<String>,
    mp3_bitrate: Option<u16>,
    encoding: Option<crate::export_format::ExportEncoding>,
    app: tauri::AppHandle,
    profile_store: tauri::State<'_, std::sync::Arc<crate::profile_store::SourceProfileStore>>,
    render_jobs: tauri::State<'_, RenderJobRegistry>,
) -> CommandResult<RenderJob> {
    let encoding = crate::export_format::ExportEncoding::resolve(encoding, mp3_bitrate)?;
    // B2: backend-owned profile (override > backend-derived cache; album = false
    // because album exports go through render_album_plan, which strips it).
    let profile_store =
        analysis_store_for_render_blocking(profile_store.inner(), &track_id, &track_path).await?;
    let cached_deep = profile_store.get_deep(&track_id);
    crate::profile_store::apply_resolved_profile(
        &mut settings,
        profile_store.get(&track_id),
        false,
    );
    crate::profile_store::apply_resolved_confidence(&mut settings, cached_deep.clone(), false);
    crate::profile_store::apply_resolved_compression_guards(
        &mut settings,
        cached_deep,
        profile_store.get_stand_down(&track_id),
        false,
    );
    let out_dir = render_output_dir(&app, RenderKind::Master)?;
    let job_id = uuid::Uuid::new_v4().to_string();
    let cancel_flag = render_jobs.register(job_id.clone());
    let explicit_output_path = output_path.map(PathBuf::from);
    let track_id_for_progress = track_id.clone();
    let job_id_for_progress = job_id.clone();
    let app_for_progress = app.clone();
    let on_progress = move |fraction: f32| {
        let _ = app_for_progress.emit(
            "render:progress",
            RenderProgress {
                job_id: job_id_for_progress.clone(),
                track_id: track_id_for_progress.clone(),
                kind: RenderKind::Master,
                fraction,
            },
        );
    };
    let job_id_for_render = job_id.clone();
    let join_result = tauri::async_runtime::spawn_blocking(move || {
        mastering_render_format_with_cancel(
            track_id,
            Path::new(&track_path),
            &settings,
            &out_dir,
            RenderKind::Master,
            RenderJobOptions {
                on_progress: Some(&on_progress),
                output_path: explicit_output_path.as_deref(),
                job_id: Some(&job_id_for_render),
                cancel_flag: Some(cancel_flag.as_ref()),
            },
            encoding,
        )
    })
    .await;
    render_jobs.remove(&job_id);
    let outcome =
        join_result.map_err(|e| CommandError::Other(format!("master render task: {e}")))?;
    match &outcome {
        Ok(job) => crate::diagnostics::info(format!(
            "render master finished: job {job_id} status {:?} -> {:?}",
            job.status, job.output_paths
        )),
        Err(e) => crate::diagnostics::error(format!("render master failed: job {job_id}: {e}")),
    }
    outcome
}

// ============================================================================
// Phase B Step 3: AlbumPlan-driven render path.
//
// Consumes an AlbumPlan + per-track settings + per-track source paths and
// produces:
//   1. NN per-track WAVs named NN-<sanitized SOURCE-FILE stem>_mastered.wav (no
//      per-track title field exists in the album model; the album title
//      reaches only manifest.json — owner smoke F13, naming scheme decision
//      tracked in docs/OPEN_THREADS_AND_DECISIONS.md Q25)
//   2. one continuous album.wav with TransitionSpec silence between tracks
//   3. manifest.json documenting the plan + per-track output paths +
//      post-render measured integrated LUFS for each track
//
// Each track's `MasteringSettings` is shadowed by the plan's
// `arc_lufs_offset_db` (added to the effective LUFS target) and
// `intensity_scale` (multiplied onto `settings.intensity`).
//
// Album export resolves one delivery sample rate and channel count up front;
// mixed-rate tracks are resampled, and mono/stereo/above-stereo sources are
// converted or folded into that album delivery shape.
// ============================================================================

// `Serialize` is added so the Rust↔TS wire-drift gate (tests/wire_shape.rs)
// can emit a canonical sample of this album-render input; production only ever
// deserializes it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumTrackRenderInput {
    pub track_id: TrackId,
    pub source_path: String,
    pub settings: MasteringSettings,
    /// Owner decision 2026-07-03 D9 — "full sound exemption": when true this
    /// track renders with its own settings and its own loudness target (no
    /// arc offset, no character bias, no album intensity scale). The album
    /// delivery format (sample rate / bit depth / channel count) still
    /// applies so the record stays one coherent deliverable. Serde-default
    /// so older payloads deserialize as "follows album intent."
    #[serde(default)]
    pub override_album: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AlbumPlanRenderRequest {
    pub plan: AlbumPlan,
    pub tracks: Vec<AlbumTrackRenderInput>,
}

/// Reject empty or `..`-bearing per-track source paths before any album render
/// decodes them, mirroring the guard `mastering_render_with_progress` applies to
/// single-track sources. Album rendering decodes each `source_path` directly, so
/// without this the album path was the one place a traversal path slipped through.
pub(crate) fn validate_album_source_paths(tracks: &[AlbumTrackRenderInput]) -> CommandResult<()> {
    for input in tracks {
        if input.source_path.is_empty() {
            return Err(CommandError::InvalidPath("empty path".to_string()));
        }
        if crate::files::has_parent_dir_component(Path::new(&input.source_path)) {
            return Err(CommandError::InvalidPath(format!(
                "path traversal not allowed: {}",
                input.source_path
            )));
        }
    }
    Ok(())
}

#[derive(Debug, Serialize, Clone)]
pub struct AlbumTrackRenderRecord {
    pub track_id: TrackId,
    pub position: u32,
    pub output_path: String,
    pub measured_lufs: f32,
    pub target_lufs: Option<f32>,
    pub true_peak_dbtp: f32,
    pub ceiling_dbtp: f32,
    pub source_sample_rate: u32,
    pub rendered_sample_rate: u32,
    pub source_channels: u16,
    pub rendered_channels: u16,
    /// True when the track rendered with its own settings/target instead of
    /// the album intent (D9 full sound exemption) — surfaced in the manifest
    /// and export report so the receipt never hides it.
    pub override_album: bool,
}

#[derive(Debug, Serialize, Clone)]
pub struct AlbumPeakResult {
    pub true_peak_dbtp: f32,
    pub ceiling_dbtp: f32,
}

#[derive(Debug, Serialize, Clone)]
pub struct AlbumRenderReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continuous_peak: Option<AlbumPeakResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivered_format: Option<crate::export_format::DeliveredFormat>,
    pub mp3_bitrate_kbps: Option<u16>,
    pub job_id: String,
    pub status: JobStatus,
    pub album_wav_path: String,
    pub manifest_path: String,
    pub requested_sample_rate: Option<u32>,
    pub rendered_sample_rate: u32,
    pub source_sample_rates: Vec<u32>,
    pub bit_depth: u16,
    pub rendered_channels: u16,
    pub source_channels: Vec<u16>,
    pub tracks: Vec<AlbumTrackRenderRecord>,
}

#[derive(Debug, Deserialize)]
pub struct PlanAlbumRequest {
    pub title: String,
    pub analyses: Vec<AnalysisResult>,
    pub durations: Vec<f64>,
    pub arc: AlbumArc,
    pub intensity: f32,
    #[serde(default)]
    pub delivery_sample_rate: Option<u32>,
    #[serde(default)]
    pub delivery_bit_depth: Option<u16>,
}

/// Phase B Step 4: thin Tauri wrapper around `album::build_album_plan`.
/// Lets the frontend pick (arc, intensity) and immediately receive the
/// per-track plan without duplicating the math in TypeScript.
#[tauri::command]
pub async fn plan_album(request: PlanAlbumRequest) -> CommandResult<AlbumPlan> {
    let refs: Vec<&AnalysisResult> = request.analyses.iter().collect();
    let mut plan = crate::album::build_album_plan(
        request.title,
        &refs,
        &request.durations,
        request.arc,
        request.intensity,
    );
    plan.delivery_sample_rate = request.delivery_sample_rate;
    plan.delivery_bit_depth = request.delivery_bit_depth;
    Ok(plan)
}

#[tauri::command]
pub async fn render_album_plan(
    request: AlbumPlanRenderRequest,
    output_dir: Option<String>,
    mp3_bitrate: Option<u16>,
    encoding: Option<crate::export_format::ExportEncoding>,
    app: tauri::AppHandle,
    render_jobs: tauri::State<'_, RenderJobRegistry>,
) -> CommandResult<AlbumRenderReport> {
    let encoding = crate::export_format::ExportEncoding::resolve(encoding, mp3_bitrate)?;
    let out_dir = match output_dir {
        Some(path) => explicit_output_dir(Path::new(&path))?,
        None => render_output_dir(&app, RenderKind::Album)?,
    };
    let job_id = uuid::Uuid::new_v4().to_string();
    let cancel_flag = render_jobs.register(job_id.clone());
    let job_id_for_progress = job_id.clone();
    let app_for_progress = app.clone();
    let on_progress = move |fraction: f32| {
        let _ = app_for_progress.emit(
            "render:progress",
            RenderProgress {
                job_id: job_id_for_progress.clone(),
                track_id: TrackId(String::new()),
                kind: RenderKind::Album,
                fraction,
            },
        );
    };
    let job_id_for_render = job_id.clone();
    let join_result = tauri::async_runtime::spawn_blocking(move || {
        crate::album_encoding::render_album(
            &request,
            &out_dir,
            Some(&on_progress),
            Some(cancel_flag.as_ref()),
            Some(&job_id_for_render),
            encoding,
        )
    })
    .await;
    render_jobs.remove(&job_id);
    let outcome =
        join_result.map_err(|e| CommandError::Other(format!("album render task: {e}")))?;
    match &outcome {
        Ok(report) => crate::diagnostics::info(format!(
            "render album finished: job {job_id} status {:?}, {} track(s)",
            report.status,
            report.tracks.len()
        )),
        Err(e) => crate::diagnostics::error(format!("render album failed: job {job_id}: {e}")),
    }
    outcome
}

pub fn render_output_dir(app: &tauri::AppHandle, kind: RenderKind) -> CommandResult<PathBuf> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| CommandError::Other(format!("app_data_dir: {e}")))?;
    let leaf = match kind {
        RenderKind::Preview => "previews",
        RenderKind::Master => "masters",
        RenderKind::Album => "albums",
    };
    let dir = app_data.join("renders").join(leaf);
    std::fs::create_dir_all(&dir).map_err(|e| CommandError::Io(e.to_string()))?;
    Ok(dir)
}

/// Startup sweep for orphaned render temp files (D5 runtime-abuse review).
/// Every render writes through a `{name}.{uuid}.tmp` sibling and renames on
/// success; the in-process error paths remove their own tmp, but a process
/// kill / OS shutdown mid-render bypasses destructors and strands the file
/// forever — nothing else ever touches it. At launch no render is running,
/// so any `.tmp` under the app's own `renders/` tree is guaranteed orphaned.
/// Only files whose name ends in `.tmp` inside the three render leaf dirs
/// are considered; user-chosen export locations are never swept.
pub fn sweep_orphaned_render_tmp(app_data: &Path) -> usize {
    let mut removed = 0;
    for leaf in ["previews", "masters", "albums"] {
        let dir = app_data.join("renders").join(leaf);
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let is_tmp = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(".tmp"));
            if is_tmp && path.is_file() && std::fs::remove_file(&path).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

pub fn mastering_render(
    track_id: TrackId,
    source_path: &Path,
    settings: &MasteringSettings,
    out_dir: &Path,
    kind: RenderKind,
) -> CommandResult<RenderJob> {
    mastering_render_with_progress(track_id, source_path, settings, out_dir, kind, None, None)
}

pub fn mastering_render_to_path(
    track_id: TrackId,
    source_path: &Path,
    settings: &MasteringSettings,
    out_dir: &Path,
    kind: RenderKind,
    output_path: &Path,
) -> CommandResult<RenderJob> {
    mastering_render_with_progress(
        track_id,
        source_path,
        settings,
        out_dir,
        kind,
        None,
        Some(output_path),
    )
}

/// Same as `mastering_render` but accepts an optional progress callback that
/// fires after each ~4096-frame chunk with the current 0.0–1.0 fraction.
/// Phase 12.1 perf — `render_track_master` / `render_track_preview` thread an
/// AppHandle-emitting closure through here so
/// the frontend can render a real progress bar instead of an indeterminate
/// "Rendering…" message. Contract tests pass `None` and ignore progress.
pub fn mastering_render_with_progress(
    track_id: TrackId,
    source_path: &Path,
    settings: &MasteringSettings,
    out_dir: &Path,
    kind: RenderKind,
    on_progress: Option<&dyn Fn(f32)>,
    output_path: Option<&Path>,
) -> CommandResult<RenderJob> {
    mastering_render_with_cancel(
        track_id,
        source_path,
        settings,
        out_dir,
        kind,
        RenderJobOptions {
            on_progress,
            output_path,
            job_id: None,
            cancel_flag: None,
        },
    )
}

#[derive(Default)]
pub struct RenderJobOptions<'a> {
    pub on_progress: Option<&'a dyn Fn(f32)>,
    pub output_path: Option<&'a Path>,
    pub job_id: Option<&'a str>,
    pub cancel_flag: Option<&'a AtomicBool>,
}

pub fn mastering_render_with_cancel(
    track_id: TrackId,
    source_path: &Path,
    settings: &MasteringSettings,
    out_dir: &Path,
    kind: RenderKind,
    options: RenderJobOptions<'_>,
) -> CommandResult<RenderJob> {
    mastering_render_encoded_with_cancel(
        track_id,
        source_path,
        settings,
        out_dir,
        kind,
        options,
        None,
    )
}

pub fn mastering_render_encoded_with_cancel(
    track_id: TrackId,
    source_path: &Path,
    settings: &MasteringSettings,
    out_dir: &Path,
    kind: RenderKind,
    options: RenderJobOptions<'_>,
    mp3_bitrate: Option<u16>,
) -> CommandResult<RenderJob> {
    mastering_render_format_with_cancel(
        track_id,
        source_path,
        settings,
        out_dir,
        kind,
        options,
        crate::export_format::ExportEncoding::resolve(None, mp3_bitrate)?,
    )
}

/// The points in a render where a cancel request is honoured (beta-fix S7).
/// Production renders pass a no-op observer; the cancellation tests use it to
/// raise the cancel flag at exactly one stage.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderStage {
    Decode,
    Dsp,
    Tail,
    SampleRate,
    Verify,
    Write,
    AlbumAssembly,
}

pub fn mastering_render_format_with_cancel(
    track_id: TrackId,
    source_path: &Path,
    settings: &MasteringSettings,
    out_dir: &Path,
    kind: RenderKind,
    options: RenderJobOptions<'_>,
    encoding: crate::export_format::ExportEncoding,
) -> CommandResult<RenderJob> {
    mastering_render_format_staged(
        track_id,
        source_path,
        settings,
        out_dir,
        kind,
        options,
        encoding,
        &|_| {},
    )
}

/// `mastering_render_format_with_cancel` with a stage observer (tests only).
#[doc(hidden)]
#[allow(clippy::too_many_arguments)]
pub fn mastering_render_format_staged(
    track_id: TrackId,
    source_path: &Path,
    settings: &MasteringSettings,
    out_dir: &Path,
    kind: RenderKind,
    options: RenderJobOptions<'_>,
    encoding: crate::export_format::ExportEncoding,
    on_stage: &dyn Fn(RenderStage),
) -> CommandResult<RenderJob> {
    encoding.validate()?;
    if encoding.needs_sidecar() && !matches!(settings.effective_bit_depth(), 16 | 24 | 32) {
        return Err(CommandError::Render(
            "Unsupported requested precision".into(),
        ));
    }
    let encoder = if encoding.needs_sidecar() {
        Some(crate::export_encoding::Encoder::packaged()?)
    } else {
        None
    };
    let mp3_bitrate = match encoding {
        crate::export_format::ExportEncoding::Mp3 { bitrate_kbps } => Some(bitrate_kbps),
        _ => None,
    };
    let job_id = options
        .job_id
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let started_at_iso = now_iso();
    let source_path_str = source_path.to_string_lossy().to_string();
    if source_path_str.is_empty() {
        return Err(CommandError::InvalidPath("empty path".to_string()));
    }
    if crate::files::has_parent_dir_component(source_path) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {source_path_str}"
        )));
    }
    if !source_path.exists() {
        return Err(CommandError::Io(format!(
            "source file not found: {source_path_str}"
        )));
    }
    let out_path = match options.output_path {
        Some(path) => explicit_output_path(path, source_path)?,
        None => {
            let path = unique_output_path(out_dir, source_path, &track_id, kind)?;
            explicit_output_path(
                &if mp3_bitrate.is_some() {
                    path.with_extension("mp3")
                } else {
                    path
                },
                source_path,
            )?
        }
    };
    let out_path = if encoding.needs_sidecar() {
        explicit_output_path(&out_path.with_extension(encoding.extension()), source_path)?
    } else {
        out_path
    };

    // Per-stage wall-clock markers, logged at the end of the render. F9/F11
    // (owner smoke): a "15-minute export" report is undiagnosable without
    // knowing WHICH stage ate the time — decode vs chain vs SRC vs measure
    // vs the write to the chosen destination.
    let t_render_start = std::time::Instant::now();
    let stage_ms = |t: std::time::Instant| t.elapsed().as_millis();

    // Beta-fix S7: publish the job before the source decode. The first
    // progress event is what carries the job identity to the interface, and it
    // used to come only after the decode, so Cancel could not reach a job that
    // was still decoding a long source.
    if let Some(cb) = options.on_progress {
        cb(0.0);
    }
    let cancelled_at = |progress: f32| {
        cancelled_render_job(
            job_id.clone(),
            kind,
            vec![track_id.clone()],
            progress,
            started_at_iso.clone(),
        )
    };
    let t_stage = std::time::Instant::now();
    on_stage(RenderStage::Decode);
    // The file version this render decodes, read on both sides of the decode
    // (used only to accept audition's auto gain staging resolution below).
    let version_before = crate::profile_store::SourceStamp::of(source_path);
    let pcm = crate::decode::decode_full(source_path)?;
    let decode_ms = stage_ms(t_stage);
    if render_cancelled(options.cancel_flag) {
        return Ok(cancelled_at(0.0));
    }
    if pcm.samples.is_empty() {
        return Err(CommandError::Decode(
            "no samples decoded from source".to_string(),
        ));
    }
    let channels = pcm.channels as usize;
    let channels_max = channels.max(1);
    let mut samples = pcm.samples;
    let mut render_settings = settings.clone();
    render_settings.volume_match = false;
    // Auto gain staging resolves from this render's own measurement. A value
    // arriving with the settings is never used (it is not on the wire).
    render_settings.advanced.gain_staging_resolved = None;
    let requested_rate = render_settings.effective_sample_rate(pcm.sample_rate);
    let rendered_sample_rate = encoding.delivery_rate(requested_rate);
    let bit_depth = encoding.delivery_bits(render_settings.effective_bit_depth());

    on_stage(RenderStage::Dsp);
    if render_cancelled(options.cancel_flag) {
        return Ok(cancelled_render_job(
            job_id,
            kind,
            vec![track_id],
            0.0,
            started_at_iso,
        ));
    }

    // Auto gain staging (Beta): when active it resolves level in and the
    // limiter drive on the delivered loudness and returns the delivered,
    // protected PCM. Inert (switch off, no target, no usable measurement)
    // falls through to the unchanged render below.
    //
    // When audition has already resolved exactly these settings for exactly
    // this audio (the Advanced line shows its numbers), the export takes
    // those gains and the plain render below, which delivers the same file.
    // "This audio" is the file version, by path and modification time, and
    // the decoded samples themselves: a new mix written over the file can
    // keep its modification time, and must not get the old mix's gains
    // (`an_export_resolves_for_itself_when_a_replacement_keeps_the_timestamp`).
    // Why the file is the same: the search here would arrive at the same
    // gains bit for bit, and its delivered pass is the chain built from them
    // (rule 9, pinned by
    // `the_export_equals_a_chain_built_from_the_resolved_gains`). That saves
    // the search and uses the three-lane renderer and its cancel checks.
    let reused_gains = (render_settings.auto_gain_staging_enabled()
        && render_settings.album.is_none()
        && version_before.mtime.is_some()
        && version_before == crate::profile_store::SourceStamp::of(source_path))
    .then(|| {
        crate::audio::resolved_gain_staging_for_export(
            &version_before.path,
            version_before.mtime,
            &render_settings,
            &samples,
            pcm.sample_rate,
            pcm.channels,
            encoding,
        )
    })
    .flatten();
    if let Some(gains) = reused_gains {
        crate::diagnostics::info(format!(
            "render {kind:?} job {job_id}: auto gain staging already resolved in audition              (level in {:+.2} dB, drive {:+.2} dB)",
            gains.level_in_db, gains.limiter_drive_db
        ));
        render_settings.advanced.gain_staging_resolved = Some(gains);
    }
    let staged = if reused_gains.is_none() && render_settings.auto_gain_staging_enabled() {
        let t_stage = std::time::Instant::now();
        let last_emitted = std::cell::Cell::new(0.0_f32);
        let progress = |fraction: f32| {
            if let Some(cb) = options.on_progress {
                let fraction = fraction.clamp(0.0, 1.0);
                if fraction >= 1.0 || fraction - last_emitted.get() >= 0.01 {
                    last_emitted.set(fraction);
                    cb(fraction);
                }
            }
        };
        match crate::gain_staging::render_export(
            &samples,
            pcm.sample_rate,
            pcm.channels,
            &mut render_settings,
            rendered_sample_rate,
            bit_depth,
            options.cancel_flag,
            &progress,
        ) {
            Ok(Some(outcome)) => Some((outcome, stage_ms(t_stage))),
            Ok(None) => None,
            Err(_) if render_cancelled(options.cancel_flag) => {
                return Ok(cancelled_render_job(
                    job_id,
                    kind,
                    vec![track_id],
                    last_emitted.get(),
                    started_at_iso,
                ));
            }
            Err(error) => return Err(error),
        }
    } else {
        None
    };
    let (measured, chain_ms, tail_and_src_ms, measure_ms) = if let Some((outcome, ms)) = staged {
        samples = outcome.samples;
        (outcome.measured, ms, 0, 0)
    } else {
        let mut chain =
            crate::dsp::MasteringChain::new(pcm.sample_rate, channels_max, &render_settings);
        let t_stage = std::time::Instant::now();
        // Speed hunt 2026-12-08: the chain renders like the Preview LUFS render,
        // on up to two spare threads from the shared offline budget: the EQ here,
        // the dynamics stages and the limiter one block behind on helpers. Each
        // stage keeps its own state and sees the same frames in the same order,
        // so every output sample is bit-identical to rendering on one thread
        // (dsp.rs tests), which is what happens when no thread is spare. The
        // chain's per-frame state flows through block boundaries, so the block
        // size does not change the output either.
        let rendered = render_chain_offline(
            &mut chain,
            &mut samples,
            channels_max,
            options.cancel_flag,
            |fraction| {
                if let Some(cb) = options.on_progress {
                    cb(fraction);
                }
            },
        );
        if let Err(fraction) = rendered {
            return Ok(cancelled_render_job(
                job_id,
                kind,
                vec![track_id],
                fraction,
                started_at_iso,
            ));
        }
        let chain_ms = stage_ms(t_stage);
        if render_cancelled(options.cancel_flag) {
            return Ok(cancelled_render_job(
                job_id,
                kind,
                vec![track_id],
                1.0,
                started_at_iso,
            ));
        }
        // RS-09 fix (2026-07-03): drain the limiter's lookahead so the final
        // ~3 ms of the master isn't dropped and the output stays sample-aligned
        // with the source. Must run BEFORE sample-rate conversion/measurement.
        let t_stage = std::time::Instant::now();
        on_stage(RenderStage::Tail);
        chain.flush_render_tail(&mut samples, channels_max);
        // Beta-fix S7: the final DSP chunk reports 100%, but sample-rate
        // conversion, verification and the write still follow. Each of them
        // honours a cancel request now, not only the DSP loop.
        if render_cancelled(options.cancel_flag) {
            return Ok(cancelled_at(1.0));
        }

        on_stage(RenderStage::SampleRate);
        if rendered_sample_rate != pcm.sample_rate {
            samples = match crate::sample_rate::convert_interleaved_cancellable(
                &samples,
                pcm.sample_rate,
                rendered_sample_rate,
                pcm.channels,
                || render_cancelled(options.cancel_flag),
            ) {
                Ok(converted) => converted,
                Err(_) if render_cancelled(options.cancel_flag) => return Ok(cancelled_at(1.0)),
                Err(error) => return Err(error),
            };
        }
        if render_cancelled(options.cancel_flag) {
            return Ok(cancelled_at(1.0));
        }
        let tail_and_src_ms = stage_ms(t_stage);
        let t_stage = std::time::Instant::now();
        on_stage(RenderStage::Verify);

        // Final-rate qualified peak preparation, optional LUFS landing, then exact
        // deterministic delivery verification. Every delivered sample is scanned;
        // loudness absolute gating is remeasured rather than shifted arithmetically.
        let measured = match measure_and_apply_ceiling_bounded_landing(
            &mut samples,
            rendered_sample_rate,
            pcm.channels,
            &render_settings,
            bit_depth,
            options.cancel_flag,
        ) {
            Ok(measured) => measured,
            Err(_) if render_cancelled(options.cancel_flag) => {
                return Ok(cancelled_render_job(
                    job_id,
                    kind,
                    vec![track_id],
                    1.0,
                    started_at_iso,
                ));
            }
            Err(error) => return Err(error),
        };
        let measure_ms = stage_ms(t_stage);
        (measured, chain_ms, tail_and_src_ms, measure_ms)
    };

    let (delivered_lufs, delivered_tp, lra) =
        (measured.lufs, measured.true_peak_dbtp, measured.lra);
    // B5 — record what adaptation actually produced this master. `render_settings`
    // already carries the backend-resolved profile (B2), so this mirrors the
    // chain's own gating: a digest is recorded only when a profile was present AND
    // the strength was non-zero (otherwise the guardrails were inert).
    let effective_adaptive_strength = render_settings
        .advanced
        .adaptive_strength
        .unwrap_or(crate::guardrails::ADAPTIVE_STRENGTH_DEFAULT)
        .clamp(0.0, 1.0);
    let source_profile_digest = render_settings
        .advanced
        .source_profile
        .as_ref()
        .filter(|_| effective_adaptive_strength > 0.0)
        .map(|p| p.digest());
    // Tier-2 Phase B traceability: record the per-axis confidence that gated the
    // trims (present only when confidence resolved — gate on + deep + strength > 0).
    let confidence_digest = render_settings
        .advanced
        .source_confidence
        .as_ref()
        .filter(|_| render_settings.advanced.source_profile.is_some())
        .filter(|_| effective_adaptive_strength > 0.0)
        .map(|c| c.digest());
    let compression_digest =
        crate::guardrails::compression_plan_for_resolved_settings(&render_settings).digest;
    // Smart Match: the receipt line, from the same decision the chain used.
    let smart_match_digest = crate::smart_match::receipt_digest(&render_settings);
    let lufs_integrated = sanitize_lufs(delivered_lufs);
    let mut measurements = RenderedMeasurements {
        mp3_bitrate_kbps: mp3_bitrate,
        lufs_integrated,
        true_peak_dbtp: delivered_tp,
        dynamic_range_lu: if lra.is_finite() { lra } else { 0.0 },
        sample_rate: rendered_sample_rate,
        bit_depth,
        effective_adaptive_strength,
        source_profile_digest,
        confidence_digest,
        compression_digest,
        smart_match_digest,
        // Auto gain staging: the receipt line and, when the render fell
        // short of the target, the target, from the gains this render used
        // and the delivered loudness above.
        auto_gain_staging_digest: crate::gain_staging::receipt_digest(&render_settings),
        auto_gain_staging_target_lufs: crate::gain_staging::receipt_target_lufs(
            &render_settings,
            lufs_integrated,
        ),
    };
    if render_cancelled(options.cancel_flag) {
        return Ok(cancelled_render_job(
            job_id,
            kind,
            vec![track_id],
            1.0,
            started_at_iso,
        ));
    }
    // If the chosen path gained a file while we rendered (overlapping
    // export), the write diverts to a `__{n}` sibling — report where the
    // render actually landed.
    let t_stage = std::time::Instant::now();
    on_stage(RenderStage::Write);
    let actual_out_path = if let Some(encoder) = encoder.as_ref() {
        crate::export_encoding::write(
            encoder,
            &out_path,
            &samples,
            rendered_sample_rate,
            pcm.channels,
            bit_depth,
            encoding,
            options.cancel_flag,
        )
        .map(|delivered| {
            measurements.lufs_integrated = delivered.measurements.0;
            measurements.true_peak_dbtp = delivered.measurements.1;
            measurements.dynamic_range_lu = delivered.measurements.2;
            measurements.bit_depth = if encoding.is_lossy() { 0 } else { bit_depth };
            delivered.path
        })
    } else if let Some(kbps) = mp3_bitrate {
        crate::mp3::write(
            &out_path,
            samples.iter().copied().map(Ok),
            rendered_sample_rate,
            pcm.channels,
            kbps,
            options.cancel_flag,
        )
    } else {
        // Beta-fix S7: the same writer with its cancel check, so a long WAV
        // write stops (and removes its temporary file) when cancelled.
        crate::wav_writer::write_wav_with_cancel(
            &out_path,
            &samples,
            rendered_sample_rate,
            pcm.channels,
            bit_depth,
            options.cancel_flag,
        )
    };
    let actual_out_path = match actual_out_path {
        Ok(path) => path,
        Err(_) if render_cancelled(options.cancel_flag) => {
            return Ok(cancelled_render_job(
                job_id,
                kind,
                vec![track_id],
                1.0,
                started_at_iso,
            ))
        }
        Err(error) => return Err(error),
    };
    if mp3_bitrate.is_some() {
        match crate::mp3::measure(&actual_out_path, options.cancel_flag) {
            Ok((lufs, tp, lra)) => {
                measurements.lufs_integrated = lufs;
                measurements.true_peak_dbtp = tp;
                measurements.dynamic_range_lu = lra;
                measurements.bit_depth = 0;
            }
            Err(error) => {
                let _ = std::fs::remove_file(&actual_out_path);
                if render_cancelled(options.cancel_flag) {
                    return Ok(cancelled_render_job(
                        job_id,
                        kind,
                        vec![track_id],
                        1.0,
                        started_at_iso,
                    ));
                }
                return Err(error);
            }
        }
    }
    // F11: the receipt reports the delivered file, and an encoder (a lossy
    // one above all) moves the loudness a little. Whether the render "fell
    // short of the target" is judged on that delivered loudness, the value
    // the export's own "target not reached" check compares, not on the
    // loudness before encoding, so the receipt's "Reached ... of ..." line
    // and that check can never disagree. For a WAV this is the value
    // already set.
    measurements.auto_gain_staging_target_lufs =
        crate::gain_staging::receipt_target_lufs(&render_settings, measurements.lufs_integrated);
    let write_ms = stage_ms(t_stage);
    if render_cancelled(options.cancel_flag) {
        let _ = std::fs::remove_file(&actual_out_path);
        return Ok(cancelled_render_job(
            job_id,
            kind,
            vec![track_id],
            1.0,
            started_at_iso,
        ));
    }
    if let Some(cb) = options.on_progress {
        cb(1.0);
    }
    // One line per render; names the slow stage AND the destination so a
    // diagnostics report alone can answer "why did this export take 15
    // minutes" (write time is where OneDrive/USB destinations show up).
    crate::diagnostics::info(format!(
        "render {kind:?} job {job_id}: decode {decode_ms}ms, chain {chain_ms}ms, \
         tail+src {tail_and_src_ms}ms, measure {measure_ms}ms, write {write_ms}ms, \
         total {}ms -> {}",
        t_render_start.elapsed().as_millis(),
        actual_out_path
            .parent()
            .unwrap_or(&actual_out_path)
            .display()
    ));

    Ok(RenderJob {
        delivered_format: Some(encoding.delivered(
            rendered_sample_rate,
            pcm.channels,
            bit_depth,
            settings.requested_delivery_sample_rate(),
            settings.effective_bit_depth(),
        )),
        id: job_id.clone(),
        job_id,
        kind,
        target_tracks: vec![track_id],
        status: JobStatus::Done,
        progress: 1.0,
        started_at_iso,
        output_paths: vec![actual_out_path.to_string_lossy().to_string()],
        measurements: Some(measurements),
    })
}

/// Frames per block of an offline chain render (export, Album, preview).
pub(crate) const OFFLINE_RENDER_BLOCK_FRAMES: usize = 8192;

/// Render `samples` through `chain` with `process_interleaved_offline` on the
/// shared offline budget, reporting progress before each block in at least
/// 1% steps and 1.0 at the end. `Err(fraction rendered)` when cancelled; the
/// buffer must then be discarded.
pub(crate) fn render_chain_offline(
    chain: &mut crate::dsp::MasteringChain,
    samples: &mut [f32],
    channels: usize,
    cancel_flag: Option<&AtomicBool>,
    mut progress: impl FnMut(f32),
) -> Result<(), f32> {
    let frames = samples.len() / channels.max(1);
    let blocks = frames.div_ceil(OFFLINE_RENDER_BLOCK_FRAMES).max(1);
    let started = std::cell::Cell::new(0_usize);
    let last_reported = std::cell::Cell::new(0.0_f32);
    let progress = std::cell::RefCell::new(&mut progress);
    let before_block = || {
        if render_cancelled(cancel_flag) {
            return true;
        }
        let fraction = (started.get() as f32 / blocks as f32).min(1.0);
        if fraction - last_reported.get() >= 0.01 {
            last_reported.set(fraction);
            (progress.borrow_mut())(fraction);
        }
        started.set(started.get() + 1);
        false
    };
    let workers = crate::peak_meter::lease_offline_workers(2);
    let completed = chain.process_interleaved_offline(
        samples,
        channels,
        OFFLINE_RENDER_BLOCK_FRAMES,
        &before_block,
        workers.extra(),
    );
    drop(workers);
    if !completed {
        // `started` counts the blocks the stages finished before the check
        // that stopped the render, as the old loop's `processed` fraction did.
        return Err((started.get() as f32 / blocks as f32).min(1.0));
    }
    (progress.borrow_mut())(1.0);
    Ok(())
}

pub fn render_cancelled(cancel_flag: Option<&AtomicBool>) -> bool {
    cancel_flag.is_some_and(|flag| flag.load(Ordering::SeqCst))
}

pub fn cancelled_render_job(
    job_id: String,
    kind: RenderKind,
    target_tracks: Vec<TrackId>,
    progress: f32,
    started_at_iso: String,
) -> RenderJob {
    RenderJob {
        delivered_format: None,
        id: job_id.clone(),
        job_id,
        kind,
        target_tracks,
        status: JobStatus::Cancelled,
        progress: progress.clamp(0.0, 1.0),
        started_at_iso,
        output_paths: Vec::new(),
        measurements: None,
    }
}

pub(crate) fn comparable_existing_or_parent_path(path: &Path) -> PathBuf {
    if let Ok(canonical) = path.canonicalize() {
        return canonical;
    }

    let Some(file_name) = path.file_name() else {
        return path.to_path_buf();
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    parent
        .canonicalize()
        .map(|p| p.join(file_name))
        .unwrap_or_else(|_| path.to_path_buf())
}

fn explicit_output_path(path: &Path, source_path: &Path) -> CommandResult<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(CommandError::InvalidPath("empty output path".to_string()));
    }
    if crate::files::has_parent_dir_component(path) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {}",
            path.to_string_lossy()
        )));
    }
    if path.file_name().is_none() {
        return Err(CommandError::InvalidPath(format!(
            "output path must include a file name: {}",
            path.to_string_lossy()
        )));
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| CommandError::Io(e.to_string()))?;
        }
    }
    if comparable_existing_or_parent_path(path) == comparable_existing_or_parent_path(source_path) {
        return Err(CommandError::InvalidPath(
            "output path would overwrite the source file".to_string(),
        ));
    }
    // Non-negotiable: never overwrite a prior render by default. If the
    // chosen path already exists (and isn't the source, handled above —
    // e.g. the user accepted "Replace" in the save dialog), save to a
    // unique sibling instead. Same `__{n}` collision suffix as
    // `unique_output_path` so the two render paths stay consistent.
    if path.exists() {
        // Same `__{n}` sibling convention the finalize step uses — the
        // user's chosen stem/extension stay recognizable.
        return crate::wav_writer::unique_sibling(path);
    }
    Ok(path.to_path_buf())
}

fn explicit_output_dir(path: &Path) -> CommandResult<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(CommandError::InvalidPath(
            "empty output directory".to_string(),
        ));
    }
    if crate::files::has_parent_dir_component(path) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {}",
            path.to_string_lossy()
        )));
    }
    std::fs::create_dir_all(path).map_err(|e| CommandError::Io(e.to_string()))?;
    Ok(path.to_path_buf())
}

pub(crate) fn unique_output_path(
    out_dir: &Path,
    source: &Path,
    track_id: &TrackId,
    kind: RenderKind,
) -> CommandResult<PathBuf> {
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("track");
    let kind_tag = match kind {
        RenderKind::Preview => "preview",
        RenderKind::Master => "master",
        RenderKind::Album => "album",
    };
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let id_short = track_id.as_str().chars().take(8).collect::<String>();
    let filename = format!("{stem}__{kind_tag}__{id_short}__{ts}.wav");
    let candidate = out_dir.join(&filename);
    if !candidate.exists() {
        return Ok(candidate);
    }
    for n in 1..1000 {
        let alt = out_dir.join(format!("{stem}__{kind_tag}__{id_short}__{ts}__{n}.wav"));
        if !alt.exists() {
            return Ok(alt);
        }
    }
    Err(CommandError::Io(
        "could not generate unique output path".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_output_dir_creates_selected_album_folder() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let chosen = tmp.path().join("Album Masters").join("Round 1");

        let out_dir = explicit_output_dir(&chosen).expect("explicit output dir");

        assert_eq!(out_dir, chosen);
        assert!(out_dir.is_dir(), "selected album folder should be created");
    }

    #[test]
    fn explicit_output_dir_rejects_empty_path() {
        let err = explicit_output_dir(Path::new("")).expect_err("empty dir should fail");

        assert!(
            matches!(err, CommandError::InvalidPath(ref message) if message == "empty output directory"),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn explicit_output_dir_rejects_path_traversal() {
        let err = explicit_output_dir(Path::new("../escape/Album"))
            .expect_err("traversal dir should fail");

        assert!(
            matches!(err, CommandError::InvalidPath(ref m) if m.contains("path traversal not allowed")),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn explicit_output_path_rejects_path_traversal() {
        let err = explicit_output_path(Path::new("../escape/out.wav"), Path::new("source.wav"))
            .expect_err("traversal output path should fail");

        assert!(
            matches!(err, CommandError::InvalidPath(ref m) if m.contains("path traversal not allowed")),
            "unexpected error: {err:?}"
        );
    }

    #[test]
    fn explicit_output_path_creates_parent_for_native_path() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let source = tmp.path().join("source.wav");
        std::fs::write(&source, b"source").expect("write source");
        let chosen = tmp.path().join("Masters").join("track master.wav");

        let out_path = explicit_output_path(&chosen, &source).expect("explicit output path");

        assert_eq!(out_path, chosen);
        assert!(
            chosen.parent().expect("parent").is_dir(),
            "selected output parent should be created"
        );
    }

    /// L15 regression: an explicit output path that collides with an
    /// existing prior render must NOT overwrite it. The function returns a
    /// unique sibling in the same directory that does not yet exist, so a
    /// user accepting "Replace" in the save dialog never clobbers a prior
    /// master.
    #[test]
    fn explicit_output_path_uniquifies_when_target_already_exists() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let source = tmp.path().join("source.wav");
        std::fs::write(&source, b"source").expect("write source");
        let chosen = tmp.path().join("track master.wav");
        std::fs::write(&chosen, b"prior render").expect("write prior render");

        let out_path = explicit_output_path(&chosen, &source).expect("explicit output path");

        assert_ne!(
            out_path, chosen,
            "must not return the colliding path that holds a prior render"
        );
        assert_eq!(
            out_path.parent(),
            chosen.parent(),
            "unique sibling must live in the same directory"
        );
        assert!(
            !out_path.exists(),
            "returned path must not yet exist (it was uniquified)"
        );
        assert!(
            chosen.exists(),
            "the prior render must be left intact, not overwritten"
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn explicit_output_path_creates_parent_for_windows_backslash_path() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let source = tmp.path().join("source.wav");
        std::fs::write(&source, b"source").expect("write source");
        let chosen = format!(
            "{}\\Masters\\track master.wav",
            tmp.path().to_string_lossy()
        );
        let chosen = PathBuf::from(chosen);

        let out_path = explicit_output_path(&chosen, &source).expect("explicit output path");

        assert_eq!(out_path, chosen);
        assert!(
            out_path.parent().expect("parent").is_dir(),
            "Windows backslash output parent should be created"
        );
    }

    /// Speed hunt 2026-12-08: Track and Album export render their chain with
    /// `render_chain_offline` (the threaded offline render) instead of the
    /// one-thread 4096-frame loop. Same samples and final chain state as that
    /// loop, for every preset, rate and channel shape here; progress starts
    /// above 0, never goes back, ends at 1.0; a cancel returns no audio.
    #[test]
    fn export_chain_render_matches_the_one_thread_export_loop_exactly() {
        let mut variants = Vec::new();
        for (preset, intensity, width) in [
            (Preset::Universal, 0.5, None),
            (Preset::Punch, 0.9, Some(1.3)),
            (Preset::Warmth, 0.3, None),
            (Preset::Clarity, 1.0, Some(0.8)),
        ] {
            let mut settings = MasteringSettings {
                preset,
                intensity,
                eq_sub_db: 0.0,
                eq_low_db: 1.5,
                eq_low_mid_db: 0.0,
                eq_mid_db: -1.0,
                eq_high_mid_db: 0.0,
                eq_high_db: 2.0,
                eq_sparkle_db: 0.0,
                eq_bands: crate::types::EqBandFrequencies::default(),
                volume_match: false,
                source_lufs_integrated: None,
                input_gain_db: 3.0,
                output_gain_db: 0.0,
                delivery_profile: DeliveryProfile::Custom,
                album: None,
                advanced: AdvancedSettings {
                    lufs_offset_db: Some(-14.0),
                    ceiling_dbtp: Some(-1.0),
                    ..Default::default()
                },
            };
            settings.advanced.width = width;
            variants.push(settings);
        }
        for (index, settings) in variants.iter().enumerate() {
            for (rate, channels) in [(44_100_u32, 2_usize), (48_000, 1), (96_000, 2)] {
                for frames in [0_usize, 1, 4_095, 8_192, 3 * 8_192 + 513, rate as usize * 2] {
                    let input: Vec<f32> = (0..frames * channels)
                        .map(|i| {
                            let t = (i / channels) as f32 / rate as f32;
                            let burst = if (t * 4.0).fract() < 0.03 { 0.9 } else { 0.0 };
                            1.1 * (std::f32::consts::TAU * 70.0 * t).sin()
                                + 0.3 * (std::f32::consts::TAU * 5_000.0 * t).sin()
                                + burst
                        })
                        .collect();
                    // The export loop as it was: 4096-frame chunks, one thread.
                    let mut reference = input.clone();
                    let mut reference_chain =
                        crate::dsp::MasteringChain::new(rate, channels, settings);
                    for chunk in reference.chunks_mut(4096 * channels) {
                        reference_chain.process_interleaved(chunk, channels);
                    }
                    reference_chain.flush_render_tail(&mut reference, channels);

                    let mut rendered = input;
                    let mut chain = crate::dsp::MasteringChain::new(rate, channels, settings);
                    let mut reported = Vec::new();
                    render_chain_offline(&mut chain, &mut rendered, channels, None, |f| {
                        reported.push(f)
                    })
                    .expect("not cancelled");
                    chain.flush_render_tail(&mut rendered, channels);
                    let what =
                        format!("variant {index}, {rate} Hz, {channels} ch, {frames} frames");
                    assert_eq!(
                        rendered.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        reference.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        "{what}"
                    );
                    // The next render after this one starts from the same state.
                    let mut next = vec![0.25_f32; 64 * channels];
                    let mut reference_next = next.clone();
                    chain.process_interleaved(&mut next, channels);
                    reference_chain.process_interleaved(&mut reference_next, channels);
                    assert_eq!(next, reference_next, "{what}: chain state");
                    assert_eq!(reported.last(), Some(&1.0), "{what}: {reported:?}");
                    assert!(
                        reported.windows(2).all(|w| w[1] >= w[0]) && reported[0] > 0.0,
                        "{what}: {reported:?}"
                    );
                }
            }
        }
        // Cancelled before any block, and part-way through.
        let settings = &variants[0];
        let mut samples = vec![0.3_f32; 48_000 * 2 * 3];
        let mut chain = crate::dsp::MasteringChain::new(48_000, 2, settings);
        let cancel = AtomicBool::new(true);
        assert_eq!(
            render_chain_offline(&mut chain, &mut samples, 2, Some(&cancel), |_| {}),
            Err(0.0)
        );
        let cancel = AtomicBool::new(false);
        let mut chain = crate::dsp::MasteringChain::new(48_000, 2, settings);
        let result = render_chain_offline(&mut chain, &mut samples, 2, Some(&cancel), |f| {
            if f > 0.2 {
                cancel.store(true, Ordering::SeqCst);
            }
        });
        let fraction = result.expect_err("cancelled part-way");
        assert!(fraction > 0.2 && fraction < 1.0, "{fraction}");
    }

    #[test]
    fn preview_landing_window_uses_effective_render_sample_rate() {
        let source_rate = 48_000u32;
        let render_rate = 44_100u32;
        let channels = 2u16;
        let frames = source_rate as usize * 8;
        let omega = std::f32::consts::TAU * 440.0 / source_rate as f32;
        let mut samples = Vec::with_capacity(frames * channels as usize);
        for i in 0..frames {
            let sample = 0.25 * (omega * i as f32).sin();
            for _ in 0..channels {
                samples.push(sample);
            }
        }
        let settings = MasteringSettings {
            preset: Preset::Universal,
            intensity: 0.5,
            eq_sub_db: 0.0,
            eq_low_db: 0.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: 0.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 0.0,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: DeliveryProfile::Custom,
            album: None,
            advanced: AdvancedSettings {
                lufs_offset_db: Some(-14.0),
                ceiling_dbtp: Some(-1.0),
                target_sample_rate: Some(render_rate),
                ..Default::default()
            },
        };

        let (rendered, measured_rate) =
            render_preview_landing_window(&samples, source_rate, channels, &settings, None)
                .expect("render preview landing window");

        assert_eq!(measured_rate, render_rate);
        // The cancellation block boundaries must not reset any filter/limiter
        // state or change tail/SRC output compared with the former whole slice.
        let mut reference = samples.clone();
        let mut reference_chain =
            crate::dsp::MasteringChain::new(source_rate, channels as usize, &settings);
        reference_chain.process_interleaved(&mut reference, channels as usize);
        reference_chain.flush_render_tail(&mut reference, channels as usize);
        let reference =
            convert_interleaved(&reference, source_rate, render_rate, channels).unwrap();
        assert_eq!(
            rendered, reference,
            "blocked render remains sample-identical"
        );
        let cancelled = AtomicBool::new(true);
        assert!(preview_landing_with_cancel(
            &samples,
            source_rate,
            channels,
            &settings,
            Some(&cancelled)
        )
        .is_err());
        let rendered_frames = rendered.len() / channels as usize;
        let expected_frames = render_rate as usize * 8;
        assert!(
            rendered_frames.abs_diff(expected_frames) <= 1,
            "landing measurement window should be resampled to render rate; \
             got {rendered_frames} frames, expected {expected_frames}"
        );
        let landing =
            preview_landing(&samples, source_rate, channels, &settings).expect("preview landing");
        assert!(landing.gain_lin.is_finite());
        assert!(landing.mastered_lufs.is_finite());

        // A real background cancellation interrupts a longer render; cancelled
        // work must return no LUFS/gain that the controller could cache.
        let long_source = samples.repeat(8);
        let cancelled = Arc::new(AtomicBool::new(false));
        let trigger = cancelled.clone();
        let cancel_thread = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1));
            trigger.store(true, Ordering::Relaxed);
        });
        let outcome = preview_landing_with_cancel(
            &long_source,
            source_rate,
            channels,
            &settings,
            Some(&cancelled),
        );
        cancel_thread.join().unwrap();
        assert!(
            matches!(outcome, Err(CommandError::Render(message)) if message == "preview measurement cancelled")
        );
    }

    // ========================================================================
    // ceiling_bounded_landing_delta_db — mechanical gates for the shared
    // landing math now used by all four render/preview paths. Tests
    // exercise the pure math via input/output pairs so a future change
    // to the formula can't silently shift behavior on any single caller.
    // ========================================================================

    /// Downward delta applies in full (the limiter has already capped
    /// peaks at ceiling, so attenuating only moves them further away).
    #[test]
    fn ceiling_bounded_landing_downward_applies_full_delta() {
        // measured -10 LUFS, peak -1 dBTP, target -14 LUFS, ceiling -1.
        // delta = target - measured = -4. Should apply in full.
        let applied = ceiling_bounded_landing_delta_db(Some(-10.0), Some(-1.0), Some(-14.0), -1.0);
        assert!(
            (applied - -4.0).abs() < 1.0e-6,
            "downward delta should apply in full; got {applied}"
        );
    }

    /// Upward delta applies in full when there's headroom below ceiling.
    /// Verifies the post-B6 "let the slider push upward when safe"
    /// behavior is preserved through the extraction.
    #[test]
    fn ceiling_bounded_landing_upward_uses_full_headroom_when_available() {
        // measured -23 LUFS, peak -15 dBTP, target -14, ceiling -1.
        // delta = +9; headroom = 14. Push the full +9.
        let applied = ceiling_bounded_landing_delta_db(Some(-23.0), Some(-15.0), Some(-14.0), -1.0);
        assert!(
            (applied - 9.0).abs() < 1.0e-6,
            "upward delta should apply in full when headroom > delta; got {applied}"
        );
    }

    /// Upward delta is clamped by ceiling headroom — verifies the cap
    /// fires when the chain already pushed peaks near the ceiling.
    #[test]
    fn ceiling_bounded_landing_upward_clamped_by_ceiling_headroom() {
        // measured -10 LUFS, peak -3 dBTP, target -6, ceiling -1.
        // delta = +4; headroom = 2. Push only +2.
        let applied = ceiling_bounded_landing_delta_db(Some(-10.0), Some(-3.0), Some(-6.0), -1.0);
        assert!(
            (applied - 2.0).abs() < 1.0e-6,
            "upward delta should clamp to ceiling headroom; got {applied}"
        );
    }

    /// Upward delta with zero headroom (post-chain peak already at
    /// ceiling) clamps to zero — no push, no change. This is the
    /// "slider feels inert on already-limiter-slammed material" case,
    /// which is the spec-correct behavior.
    #[test]
    fn ceiling_bounded_landing_upward_zero_when_no_headroom() {
        // measured -10 LUFS, peak -1 dBTP (at ceiling), target -6.
        // delta = +4; headroom = 0. Push zero.
        let applied = ceiling_bounded_landing_delta_db(Some(-10.0), Some(-1.0), Some(-6.0), -1.0);
        assert_eq!(
            applied, 0.0,
            "no headroom should produce zero applied delta; got {applied}"
        );
    }

    /// Silence supplies neither usable integrated loudness nor a finite dB peak.
    #[test]
    fn ceiling_bounded_landing_skips_silent_signal() {
        let applied = ceiling_bounded_landing_delta_db(None, None, Some(-14.0), -1.0);
        assert_eq!(
            applied, 0.0,
            "silent signal (-70 LUFS gate) should produce zero delta; got {applied}"
        );
    }

    #[test]
    fn peak_attenuation_is_independent_of_loudness_availability() {
        for lufs in [
            None,
            Some(f32::NEG_INFINITY),
            Some(f32::NAN),
            Some(-80.0),
            Some(-14.0),
        ] {
            for target in [None, Some(f32::NAN), Some(-14.0)] {
                assert_eq!(
                    ceiling_bounded_landing_delta_db(lufs, Some(1.0), target, -1.0),
                    -2.0
                );
            }
        }
        assert_eq!(
            ceiling_bounded_landing_delta_db(Some(-24.0), None, Some(-14.0), -1.0),
            0.0
        );
        assert_eq!(
            ceiling_bounded_landing_delta_db(Some(-10.0), None, Some(-14.0), -1.0),
            -4.0
        );
    }

    #[test]
    fn landing_keeps_short_peak_and_silence_distinct_from_invalid_audio() {
        let settings: MasteringSettings = serde_json::from_value(serde_json::json!({
            "preset": { "kind": "universal" }, "intensity": 0.5,
            "eq_low_db": 0.0, "eq_mid_db": 0.0, "eq_high_db": 0.0,
            "volume_match": false, "delivery_profile": "custom",
            "advanced": { "ceiling_dbtp": -1.0 }
        }))
        .unwrap();
        // No integrated block exists, but a known sample peak must be reduced.
        for frames in [1, 17, 2400] {
            let mut short = vec![1.25; frames];
            assert!(!measure_integrated_lufs(&short, 48_000, 1)
                .unwrap()
                .is_finite());
            assert!(
                crate::peak_meter::measure(&short, 1, || false)
                    .unwrap()
                    .upper_dbtp()
                    .unwrap()
                    > 0.
            );
            measure_and_apply_ceiling_bounded_landing(&mut short, 48_000, 1, &settings, 32, None)
                .unwrap();
            assert!(short
                .iter()
                .all(|v| *v <= 10.0_f32.powf(-1.0 / 20.0) + 1e-7));
        }
        let mut silence = vec![0.0; 96000];
        measure_and_apply_ceiling_bounded_landing(&mut silence, 48_000, 1, &settings, 32, None)
            .unwrap();
        assert!(silence.iter().all(|v| *v == 0.0));
        for sample in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(measure_and_apply_ceiling_bounded_landing(
                &mut [sample],
                48_000,
                1,
                &settings,
                32,
                None
            )
            .is_err());
        }
    }

    /// Non-finite target or measurement bypasses landing — silent
    /// guard against NaN propagation into the gain stage.
    #[test]
    fn ceiling_bounded_landing_skips_non_finite_inputs() {
        assert_eq!(
            ceiling_bounded_landing_delta_db(Some(f32::NAN), Some(-1.0), Some(-14.0), -1.0),
            0.0,
            "NaN measured_lufs should produce zero delta"
        );
        assert_eq!(
            ceiling_bounded_landing_delta_db(Some(-10.0), Some(-1.0), Some(f32::NAN), -1.0),
            0.0,
            "NaN target should produce zero delta"
        );
        assert_eq!(
            ceiling_bounded_landing_delta_db(Some(-10.0), Some(-1.0), Some(f32::INFINITY), -1.0),
            0.0,
            "infinite target should produce zero delta"
        );
    }

    /// Near-zero delta (chain already lands at target within 1e-4 dB)
    /// produces zero so the gain multiply is skipped entirely.
    /// Prevents tiny floating-point noise from triggering a
    /// near-identity gain pass over every sample.
    #[test]
    fn sweep_orphaned_render_tmp_removes_only_tmp_files_in_render_dirs() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let app_data = tmp.path();
        let masters = app_data.join("renders").join("masters");
        let albums = app_data.join("renders").join("albums");
        std::fs::create_dir_all(&masters).expect("masters dir");
        std::fs::create_dir_all(&albums).expect("albums dir");

        let orphan1 = masters.join("song.wav.5a3e.tmp");
        let orphan2 = albums.join("album.wav.9f01.tmp");
        let keeper_wav = masters.join("song.wav");
        let keeper_elsewhere = app_data.join("not-renders.tmp");
        for p in [&orphan1, &orphan2, &keeper_wav, &keeper_elsewhere] {
            std::fs::write(p, b"x").expect("write fixture");
        }

        let removed = sweep_orphaned_render_tmp(app_data);

        assert_eq!(removed, 2, "exactly the two orphans are swept");
        assert!(!orphan1.exists() && !orphan2.exists());
        assert!(keeper_wav.exists(), "finished renders must survive");
        assert!(
            keeper_elsewhere.exists(),
            "files outside the render dirs are never touched",
        );
    }

    #[test]
    fn ceiling_bounded_landing_skips_negligible_delta() {
        // measured -14.00005, target -14. Delta = -5e-5, abs < 1e-4.
        let applied =
            ceiling_bounded_landing_delta_db(Some(-14.00005), Some(-1.0), Some(-14.0), -1.0);
        assert_eq!(
            applied, 0.0,
            "delta below the ±1e-4 dB noise threshold should produce zero; got {applied}"
        );
    }

    /// B2 landing-matrix fix (2026-07-03): when the chain output's true
    /// peak already exceeds the ceiling (inter-sample overshoot on
    /// transient material — the limiter caps sample peaks only), the
    /// landing must apply a NEGATIVE safety trim down to the ceiling,
    /// even when the loudness target is asking for a boost.
    #[test]
    fn ceiling_bounded_landing_trims_down_when_true_peak_exceeds_ceiling() {
        // Boost wanted (+3.5 dB toward target) but TP is 1.68 dB OVER
        // the ceiling: the applied delta must be −1.68 (trim), not 0.
        let applied = ceiling_bounded_landing_delta_db(Some(-14.0), Some(0.68), Some(-10.5), -1.0);
        assert!(
            (applied - -1.68).abs() < 1.0e-4,
            "expected a −1.68 dB safety trim; got {applied}"
        );

        // Pull-down case that STILL leaves TP over the ceiling: the trim
        // must go past the target delta to honor the ceiling.
        let applied = ceiling_bounded_landing_delta_db(Some(-13.5), Some(0.5), Some(-14.0), -1.0);
        assert!(
            (applied - -1.5).abs() < 1.0e-4,
            "ceiling outranks target: expected −1.5 dB, got {applied}"
        );

        // TP safely under the ceiling: boosts remain headroom-bounded
        // exactly as before.
        let applied = ceiling_bounded_landing_delta_db(Some(-20.0), Some(-4.0), Some(-14.0), -1.0);
        assert!(
            (applied - 3.0).abs() < 1.0e-4,
            "boost must cap at TP headroom (3 dB); got {applied}"
        );
    }

    /// Apply-in-place returns the same delta the math core would
    /// compute and ALSO mutates the sample buffer by the corresponding
    /// linear gain. Wraps the math core's contract plus the in-place
    /// step the render paths depend on.
    #[test]
    fn apply_with_measurements_mutates_samples_and_returns_delta() {
        // Construct a sample buffer at uniform amplitude 0.5. Apply
        // a -6 dB landing (measured -10 LUFS, target -16, plenty of
        // headroom — but delta is downward so headroom doesn't bind).
        let mut samples = vec![0.5_f32; 1024];
        let applied = apply_ceiling_bounded_landing_with_measurements(
            &mut samples,
            Some(-10.0),
            Some(-1.0),
            Some(-16.0),
            -1.0,
        );
        assert!(
            (applied - -6.0).abs() < 1.0e-6,
            "expected -6 dB applied delta; got {applied}"
        );
        // -6 dB linear ≈ 0.501. Each sample = 0.5 * 0.501 ≈ 0.2506.
        let expected_lin = 10.0_f32.powf(-6.0 / 20.0);
        let expected_sample = 0.5_f32 * expected_lin;
        for s in &samples {
            assert!(
                (s - expected_sample).abs() < 1.0e-5,
                "sample mutation should match the linear-gain of applied delta; \
                 got {s}, expected {expected_sample}"
            );
        }
    }

    /// Apply-in-place returns 0.0 and leaves samples untouched when
    /// the math core would no-op. Verifies the contract: callers can
    /// use `if applied != 0.0` to decide whether to mutate downstream
    /// state (e.g. the track-export receipt's tracked LUFS).
    #[test]
    fn apply_with_measurements_is_a_noop_when_delta_is_zero() {
        let mut samples = vec![0.5_f32; 32];
        let original = samples.clone();
        // Silent signal → math returns 0.
        let applied = apply_ceiling_bounded_landing_with_measurements(
            &mut samples,
            None,
            None,
            Some(-14.0),
            -1.0,
        );
        assert_eq!(applied, 0.0);
        assert_eq!(samples, original, "samples must not be mutated on no-op");
    }

    /// B4: every production *_iso field now reads from `now_iso()` instead
    /// of the frozen `ISO_PLACEHOLDER`. Verifies the helper returns a
    /// real RFC 3339 timestamp near the current time, and explicitly
    /// confirms it does NOT return the placeholder. Test fixtures still
    /// use `ISO_PLACEHOLDER` for deterministic AnalysisResult construction.
    #[test]
    fn now_iso_returns_current_rfc3339_timestamp_not_placeholder() {
        let ts = now_iso();
        let parsed = chrono::DateTime::parse_from_rfc3339(&ts)
            .expect("now_iso must return a valid RFC 3339 timestamp");
        let now = chrono::Utc::now();
        let diff_seconds = (now - parsed.with_timezone(&chrono::Utc))
            .num_seconds()
            .abs();
        assert!(
            diff_seconds < 5,
            "now_iso timestamp ({ts}) should be near now (within 5 s), got {diff_seconds}s drift"
        );
        assert_ne!(
            ts, ISO_PLACEHOLDER,
            "now_iso must return a real current timestamp, not the frozen test placeholder"
        );
    }
}
