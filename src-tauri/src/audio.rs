use crate::export_format::ExportEncoding;
use crate::types::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

#[cfg(test)]
mod delivery_rate_probe;
mod gain_stage;
mod gain_staging_live;
#[cfg(test)]
mod gain_transition_probe;
mod output_route;
mod preparation_cache;
#[cfg(test)]
pub(crate) use preparation_cache::bench_settings_for_speed;

/// For the speed benches (`crate::speed_bench`): one decoded song, and what
/// audition does for its settings with auto gain staging on. Each method is
/// the production code path, called as the app calls it.
#[cfg(test)]
pub(crate) struct BenchSong {
    pcm: PlaybackPcm,
    canonical: std::path::PathBuf,
    mtime: Option<std::time::SystemTime>,
    prewarm: SharedDecodedCache,
}

#[cfg(test)]
impl BenchSong {
    pub(crate) fn load(path: &Path) -> Self {
        let canonical = path.canonicalize().unwrap();
        let mtime = std::fs::metadata(&canonical)
            .ok()
            .and_then(|m| m.modified().ok());
        let pcm: PlaybackPcm = decode_full(&canonical).unwrap().into();
        let prewarm: SharedDecodedCache = Arc::new(Mutex::new(Some(DecodedCacheEntry {
            canonical_path: canonical.clone(),
            mtime,
            pcm: pcm.clone(),
        })));
        Self {
            pcm,
            canonical,
            mtime,
            prewarm,
        }
    }

    /// Audition's exact resolution for these settings, kept in the shared
    /// cache: the state once the Advanced line shows its numbers. Returns the
    /// exact gains.
    pub(crate) fn resolve_exact(
        &self,
        settings: &MasteringSettings,
        encoding: ExportEncoding,
    ) -> ResolvedGainStaging {
        self.resolve(settings, encoding).exact.gains
    }

    /// The export's content check on this song: the fingerprint of the
    /// whole decode, which an export takes once before it accepts audition's
    /// gains, and audition takes once for each answer it works out.
    pub(crate) fn content_check(&self) {
        std::hint::black_box(gain_staging_live::AudioFingerprint::of(
            &self.pcm.samples,
            self.pcm.sample_rate,
            self.pcm.channels,
        ));
    }

    /// Audition's fast estimate for these settings (priority Clean), as the
    /// worker computes it before the exact result. Never cached.
    pub(crate) fn estimate(
        &self,
        settings: &MasteringSettings,
        encoding: ExportEncoding,
    ) -> Option<crate::gain_staging::Estimate> {
        let preview = output_route::preview_settings(settings, self.pcm.sample_rate, encoding);
        crate::gain_staging::estimate_preview(
            &self.pcm.samples,
            self.pcm.sample_rate,
            self.pcm.channels,
            &preview,
            None,
            None,
        )
        .unwrap()
    }

    fn resolve(
        &self,
        settings: &MasteringSettings,
        encoding: ExportEncoding,
    ) -> gain_staging_live::LiveEntry {
        let preview = output_route::preview_settings(settings, self.pcm.sample_rate, encoding);
        let key = gain_staging_live::Key::new(&self.canonical, self.mtime, &preview).unwrap();
        gain_staging_live::resolve_cached(&key, &self.pcm, &preview, None, &AtomicBool::new(false))
            .unwrap()
            .expect("auto gain staging is active for these settings")
    }

    /// What the audition worker leaves behind once it has settled these
    /// settings with `Preview LUFS` on: the resolution, the level of the
    /// chain it plays, and that level kept as the prepared one.
    pub(crate) fn worker_settles(&self, settings: &MasteringSettings, encoding: ExportEncoding) {
        let entry = self.resolve(settings, encoding);
        let mut playing = output_route::preview_settings(settings, self.pcm.sample_rate, encoding);
        playing.advanced.gain_staging_resolved = Some(entry.audition);
        let measured = preparation_cache::measure_for_device(
            &self.pcm,
            &playing,
            48_000,
            &AtomicBool::new(false),
        )
        .unwrap();
        prepared_preview().lock().unwrap().result = Some((
            self.canonical.clone(),
            self.mtime,
            playing,
            measured.file_gain,
            self.pcm.sample_rate,
        ));
    }

    /// The Advanced line's request for these settings, as the command runs
    /// it on its blocking thread (it takes the preview-worker permit itself).
    pub(crate) fn advanced_line(
        &self,
        settings: &MasteringSettings,
        encoding: ExportEncoding,
    ) -> Option<AutoGainStagingReadout> {
        self.advanced_line_with(settings, encoding, &self.prewarm)
    }

    /// The same request before this song's audio is in the prewarmed slot:
    /// the state just after the song is selected, while it is still being
    /// decoded ahead of play.
    pub(crate) fn advanced_line_before_prewarm(
        &self,
        settings: &MasteringSettings,
        encoding: ExportEncoding,
    ) -> Option<AutoGainStagingReadout> {
        self.advanced_line_with(settings, encoding, &Arc::new(Mutex::new(None)))
    }

    fn advanced_line_with(
        &self,
        settings: &MasteringSettings,
        encoding: ExportEncoding,
        prewarm: &SharedDecodedCache,
    ) -> Option<AutoGainStagingReadout> {
        gain_staging_readout_blocking(
            &TrackId("bench".into()),
            self.canonical.clone(),
            self.mtime,
            settings.clone(),
            encoding,
            prewarm,
            &AtomicBool::new(false),
        )
        .unwrap()
    }

    /// Hold the preview-worker permit while measuring the level of these
    /// settings' chain, as the audition worker does after an edit. Returns
    /// once the permit is held; the measurement goes on in the thread.
    pub(crate) fn worker_measures_in_background(
        &self,
        settings: &MasteringSettings,
        encoding: ExportEncoding,
    ) -> std::thread::JoinHandle<()> {
        let pcm = self.pcm.clone();
        let playing = output_route::preview_settings(settings, pcm.sample_rate, encoding);
        let (held_tx, held_rx) = std::sync::mpsc::channel();
        let handle = std::thread::spawn(move || {
            let budget = preview_worker_budget();
            let _permit = loop {
                if let Some(permit) = PreviewWorkerPermit::acquire(&budget) {
                    break permit;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            };
            let _ = held_tx.send(());
            let _ = preparation_cache::measure_for_device(
                &pcm,
                &playing,
                48_000,
                &AtomicBool::new(false),
            );
        });
        held_rx.recv().unwrap();
        handle
    }

    /// One run of the prepare job for these settings, as the app starts it
    /// after an edit, holding the permit.
    pub(crate) fn prepare_level(&self, settings: &MasteringSettings, encoding: ExportEncoding) {
        let request = format!("bench-{:p}", settings);
        let cancelled = Arc::new(AtomicBool::new(false));
        {
            let mut cache = prepared_preview().lock().unwrap();
            cache.cancelled = cancelled.clone();
            cache.request = request.clone();
        }
        prepare_level_with_permit(
            &request,
            &TrackId("bench".into()),
            self.canonical.clone(),
            self.mtime,
            settings.clone(),
            false,
            encoding,
            &self.prewarm,
            &cancelled,
        )
        .unwrap();
    }
}

/// Sentinel dBFS value reported when the peak window saw no signal. JSON can't
/// round-trip -inf, so we use a finite "well below audible" floor instead.
pub const SILENCE_DBFS: f32 = -120.0;
/// Edge-triggered auto gain staging line for the loaded song.
pub const AUTO_GAIN_STAGING_STATUS_EVENT: &str = "auto-gain-staging:status";
const INTERNAL_STATE_POISONED: &str = "internal state poisoned; restart the app";

/// Convert a non-negative linear sample magnitude to dBFS, with a silence
/// sentinel for inputs at or below 0. Caller is responsible for ensuring the
/// input is finite (filter NaN/inf before calling).
fn linear_to_dbfs(linear: f32) -> f32 {
    if linear > 0.0 {
        20.0 * linear.log10()
    } else {
        SILENCE_DBFS
    }
}

use std::collections::HashMap;

use crate::decode::{clamp_waveform_target_pixels, decode_full, decode_to_peaks, DecodedPcm};
use crate::sources::{LiveCoeffUpdate, MasteringSource, MeteredPcmSource, MeteredSource};

#[cfg(test)]
#[path = "listening_bench.rs"]
mod listening_bench;
#[cfg(test)]
#[path = "native_callback_bench.rs"]
mod native_callback_bench;

/// Local opt-in lifecycle diagnostics mute after source DSP/meters. This hook
/// is absent from application builds and never changes a system device volume.
#[cfg(test)]
fn mute_diagnostic_sink(sink: &rodio::Sink) {
    if std::env::var_os("YES_MASTER_BENCH_MUTE").is_some() {
        sink.set_volume(0.0);
    }
}
use crate::spectrum::{SpectrumAnalyzer, SpectrumRing};
use rodio::cpal::traits::{DeviceTrait, HostTrait};

const DEFAULT_TARGET_PIXELS: u32 = 1000;
const SYSTEM_DEFAULT_OUTPUT_DEVICE_ID: &str = "system-default";

#[derive(Debug, Clone, serde::Serialize)]
pub struct AudioOutputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub is_selected: bool,
}

#[tauri::command]
pub async fn prepare_waveform(
    track_id: TrackId,
    track_path: String,
    target_pixels: Option<u32>,
) -> CommandResult<WaveformPeaks> {
    if track_path.is_empty() {
        return Err(CommandError::InvalidPath("empty path".to_string()));
    }
    let path = Path::new(&track_path);
    if crate::files::has_parent_dir_component(path) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {track_path}"
        )));
    }
    let pixels = clamp_waveform_target_pixels(target_pixels.unwrap_or(DEFAULT_TARGET_PIXELS));
    // Decode must not occupy a Tauri async executor thread while new ready
    // tracks are becoming usable and playback commands are arriving.
    let decoded = tauri::async_runtime::spawn_blocking(move || {
        decode_to_peaks(Path::new(&track_path), pixels)
    })
    .await
    .map_err(|e| CommandError::Other(format!("waveform task: {e}")))??;
    Ok(WaveformPeaks {
        track_id,
        channels: decoded.channels,
        samples_per_pixel: decoded.samples_per_pixel,
        total_samples: decoded.total_samples,
        sample_rate: decoded.sample_rate,
    })
}

#[tauri::command]
pub async fn play_track(
    track_id: TrackId,
    track_path: String,
    start_position_sec: Option<f64>,
    player: tauri::State<'_, Arc<AudioPlayer>>,
) -> CommandResult<()> {
    if track_path.is_empty() {
        return Err(CommandError::InvalidPath("empty path".to_string()));
    }
    let path = Path::new(&track_path);
    if crate::files::has_parent_dir_component(path) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {track_path}"
        )));
    }
    player.play_track(track_id, path, start_position_sec.unwrap_or(0.0))
}

#[tauri::command]
pub async fn list_audio_output_devices(
    player: tauri::State<'_, Arc<AudioPlayer>>,
) -> CommandResult<Vec<AudioOutputDevice>> {
    player.list_output_devices()
}

#[tauri::command]
pub async fn set_audio_output_device(
    device_id: Option<String>,
    player: tauri::State<'_, Arc<AudioPlayer>>,
) -> CommandResult<()> {
    player
        .set_output_device(device_id)
        .inspect_err(|e| crate::diagnostics::error(format!("output device selection failed: {e}")))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)] // Keep the existing flat IPC arguments compatible.
pub async fn play_master(
    track_id: TrackId,
    track_path: String,
    settings: MasteringSettings,
    start_position_sec: Option<f64>,
    preview_lufs_landing: Option<bool>,
    album: Option<bool>,
    encoding: Option<ExportEncoding>,
    player: tauri::State<'_, Arc<AudioPlayer>>,
) -> CommandResult<()> {
    if track_path.is_empty() {
        return Err(CommandError::InvalidPath("empty path".to_string()));
    }
    let path = Path::new(&track_path);
    if crate::files::has_parent_dir_component(path) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {track_path}"
        )));
    }
    player.play_master_encoded(
        track_id,
        path,
        settings,
        start_position_sec.unwrap_or(0.0),
        preview_lufs_landing.unwrap_or(true),
        // B2: album mode is non-adaptive; default false when the FE omits it.
        album.unwrap_or(false),
        encoding.unwrap_or_default(),
    )
}

#[tauri::command]
pub async fn update_chain(
    settings: MasteringSettings,
    preview_lufs_landing: Option<bool>,
    album: Option<bool>,
    encoding: Option<ExportEncoding>,
    player: tauri::State<'_, Arc<AudioPlayer>>,
) -> CommandResult<()> {
    player.update_chain_encoded(
        settings,
        preview_lufs_landing.unwrap_or(true),
        album.unwrap_or(false),
        encoding.unwrap_or_default(),
    )
}

/// Prewarm the decode cache for `track_path` in the background.
/// Intended to be called from the frontend the moment the user
/// selects a track in the UI — by the time they click Play / Mastered,
/// the PCM is already in the shared prewarm cache and
/// `handle_play_master` skips the synchronous `decode_full` call.
/// Eliminates the ~1-2 s freeze on first Mastered click for long
/// WAVs (Codex audit May 15, item 7).
///
/// Idempotent: re-prewarming the same `(canonical_path, mtime)`
/// returns immediately without decoding. The decode runs on
/// `tokio::task::spawn_blocking` so the Tauri async worker isn't
/// held for the decode duration and the audio thread is never
/// touched — playback / knob tweaks remain responsive during a
/// prewarm in flight.
/// A prepared preview level: the file version, the settings it was measured
/// with (the export format and any resolved gains included), the landing gain
/// and the source rate.
type PreparedResult = (
    std::path::PathBuf,
    Option<std::time::SystemTime>,
    MasteringSettings,
    f32,
    u32,
);

#[derive(Default)]
struct PreparedPreview {
    request: String,
    cancelled: Arc<AtomicBool>,
    result: Option<PreparedResult>,
}

fn prepared_preview() -> &'static Mutex<PreparedPreview> {
    static CACHE: std::sync::OnceLock<Mutex<PreparedPreview>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(PreparedPreview::default()))
}

fn preview_worker_budget() -> Arc<AtomicBool> {
    static BUDGET: std::sync::OnceLock<Arc<AtomicBool>> = std::sync::OnceLock::new();
    BUDGET
        .get_or_init(|| Arc::new(AtomicBool::new(false)))
        .clone()
}

#[tauri::command]
pub fn cancel_preview_preparation(request_id: String) {
    if let Ok(cache) = prepared_preview().lock() {
        if cache.request == request_id {
            cache.cancelled.store(true, Ordering::Relaxed);
        }
    }
}

/// Prepare only the selected, analyzed track. Shares the live measurement
/// budget, never loads a sink or changes playback, and drops obsolete results.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // Includes injected Tauri state and optional encoding.
pub async fn prepare_preview_level(
    request_id: String,
    track_id: TrackId,
    track_path: String,
    mut settings: MasteringSettings,
    album: bool,
    encoding: Option<ExportEncoding>,
    player: tauri::State<'_, Arc<AudioPlayer>>,
    profile_store: tauri::State<'_, Arc<crate::profile_store::SourceProfileStore>>,
) -> CommandResult<()> {
    let encoding = encoding.unwrap_or_default();
    encoding.validate()?;
    let path = std::path::PathBuf::from(&track_path);
    if track_path.is_empty() || crate::files::has_parent_dir_component(&path) {
        return Err(CommandError::InvalidPath(track_path));
    }
    let canonical = path
        .canonicalize()
        .map_err(|e| CommandError::Io(e.to_string()))?;
    let mtime = std::fs::metadata(&canonical)
        .ok()
        .and_then(|m| m.modified().ok());
    let deep = profile_store.get_deep(&track_id);
    crate::profile_store::apply_resolved_profile(
        &mut settings,
        profile_store.get(&track_id),
        album,
    );
    crate::profile_store::apply_resolved_confidence(&mut settings, deep.clone(), album);
    crate::profile_store::apply_resolved_compression_guards(
        &mut settings,
        deep,
        profile_store.get_stand_down(&track_id),
        album,
    );
    let cancelled = Arc::new(AtomicBool::new(false));
    {
        let mut cache = prepared_preview()
            .lock()
            .map_err(|e| CommandError::Other(e.to_string()))?;
        cache.cancelled.store(true, Ordering::Relaxed);
        cache.cancelled = cancelled.clone();
        cache.request = request_id.clone();
        if prepared_result_matches(&cache.result, &canonical, mtime, &settings, album, encoding) {
            return Ok(());
        }
    }
    let prewarm = player.prewarm_cache.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let budget = preview_worker_budget();
        let _permit = loop {
            if cancelled.load(Ordering::Relaxed) {
                return Ok(());
            }
            if let Some(permit) = PreviewWorkerPermit::acquire(&budget) {
                break permit;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        prepare_level_with_permit(
            &request_id,
            &track_id,
            canonical,
            mtime,
            settings,
            album,
            encoding,
            &prewarm,
            &cancelled,
        )
    })
    .await
    .map_err(|e| CommandError::Other(format!("preview preparation: {e}")))?
}

/// The exact auto gain staging gains audition already holds for this file
/// version and these settings, when it holds them: the Advanced line has shown
/// its numbers, or the song has played Mastered with the switch on. They are
/// the gains an export of the same file and settings resolves for itself
/// (audition runs the export's own search on the same decoded audio, pinned
/// bit for bit by `audition_resolves_exactly_what_the_export_resolves`), so
/// the export can skip its search. `None` on any difference in the file
/// version, the settings or the export format: the export then resolves for
/// itself, as before.
///
/// `samples` is the audio the export decoded. The gains are handed over only
/// when they were worked out on that very audio (2026-12-14): a new mix
/// written over the file can keep its modification time, and would otherwise
/// be exported with the old mix's level in and drive.
pub(crate) fn resolved_gain_staging_for_export(
    canonical: &Path,
    mtime: Option<std::time::SystemTime>,
    settings: &MasteringSettings,
    samples: &[f32],
    source_rate: u32,
    channels: u16,
    encoding: ExportEncoding,
) -> Option<ResolvedGainStaging> {
    let preview = output_route::preview_settings(settings, source_rate, encoding);
    let key = gain_staging_live::Key::new(canonical, mtime, &preview)?;
    gain_staging_live::lookup_for_audio(&key, || {
        gain_staging_live::AudioFingerprint::of(samples, source_rate, channels)
    })
    .map(|entry| entry.exact.gains)
}

/// Whether the prepared preview level already held is the one these settings
/// would prepare for this file version: the "already done?" check of
/// `prepare_preview_level`, before it queues and again once it holds the
/// preview-worker permit.
///
/// With auto gain staging on, the level held was measured for the chain with
/// its resolved gains, and the settings arriving here never carry any (they
/// are not on the wire). Compared as they arrive, the two never matched, so
/// every edit measured the same level again after the audition worker had
/// just measured it. The gains these settings resolve to are in the shared
/// cache once anyone has resolved them; with those filled in, the comparison
/// is of like with like. Nothing resolved yet: no match, and the job
/// resolves and measures as before.
fn prepared_result_matches(
    result: &Option<PreparedResult>,
    canonical: &Path,
    mtime: Option<std::time::SystemTime>,
    settings: &MasteringSettings,
    album: bool,
    encoding: ExportEncoding,
) -> bool {
    let Some((cached_path, cached_mtime, cached_settings, _, source_rate)) = result else {
        return false;
    };
    if *cached_path != canonical || *cached_mtime != mtime {
        return false;
    }
    let mut wanted = output_route::preview_settings(settings, *source_rate, encoding);
    if wanted.auto_gain_staging_enabled()
        && crate::gain_staging::inert_readout(&wanted, album).is_none()
    {
        let resolved = gain_staging_live::Key::new(canonical, mtime, &wanted)
            .and_then(|key| gain_staging_live::lookup(&key));
        match resolved {
            Some(entry) => wanted.advanced.gain_staging_resolved = Some(entry.audition),
            None => return false,
        }
    }
    matching_landing_settings(cached_settings, &wanted)
}

/// `prepare_preview_level`'s work, on a blocking thread that holds the
/// preview-worker permit: decode (or reuse the prewarmed audio), resolve auto
/// gain staging from the shared cache, measure the level and keep it for the
/// request that is still the latest.
#[allow(clippy::too_many_arguments)]
fn prepare_level_with_permit(
    request_id: &str,
    track_id: &TrackId,
    canonical: std::path::PathBuf,
    mtime: Option<std::time::SystemTime>,
    settings: MasteringSettings,
    album: bool,
    encoding: ExportEncoding,
    prewarm: &SharedDecodedCache,
    cancelled: &AtomicBool,
) -> CommandResult<()> {
    // A live worker may have completed this same measurement while we
    // waited for its permit. Reuse it rather than rendering the track twice.
    if let Ok(cache) = prepared_preview().lock() {
        if prepared_result_matches(&cache.result, &canonical, mtime, &settings, album, encoding) {
            return Ok(());
        }
    }
    let started = std::time::Instant::now();
    let cached = prewarm.lock().ok().and_then(|cache| {
        cache
            .as_ref()
            .filter(|entry| entry.canonical_path == canonical && entry.mtime == mtime)
            .map(|entry| entry.pcm.clone())
    });
    let pcm = match cached {
        Some(pcm) => pcm,
        None => decode_full(&canonical)?.into(),
    };
    if cancelled.load(Ordering::Relaxed) {
        return Ok(());
    }
    let mut settings = output_route::preview_settings(&settings, pcm.sample_rate, encoding);
    // Auto gain staging: prepare the level of the chain audition will
    // play, with the resolved gains (shared cache with the live worker).
    if settings.auto_gain_staging_enabled()
        && crate::gain_staging::inert_readout(&settings, album).is_none()
    {
        if let Some(key) = gain_staging_live::Key::new(&canonical, mtime, &settings) {
            match gain_staging_live::resolve_cached(&key, &pcm, &settings, None, cancelled) {
                Ok(entry) => {
                    settings.advanced.gain_staging_resolved = entry.map(|e| e.audition);
                }
                Err(_) if cancelled.load(Ordering::Relaxed) => return Ok(()),
                Err(error) => return Err(error),
            }
        }
    }
    let measured = preparation_cache::measure(&pcm, &settings, cancelled);
    if cancelled.load(Ordering::Relaxed) {
        return Ok(());
    }
    let gain = measured?.gain_lin;
    crate::diagnostics::info(format!(
        "preview level prepared {} in {:.3}s",
        track_id.as_str(),
        started.elapsed().as_secs_f64()
    ));
    let mut cache = prepared_preview()
        .lock()
        .map_err(|e| CommandError::Other(e.to_string()))?;
    if cache.request == request_id && !cancelled.load(Ordering::Relaxed) {
        cache.result = Some((canonical, mtime, settings, gain, pcm.sample_rate));
    }
    Ok(())
}

/// The latest auto gain staging readout request; a newer one cancels it.
fn readout_request() -> &'static Mutex<(String, Arc<AtomicBool>)> {
    static REQUEST: std::sync::OnceLock<Mutex<(String, Arc<AtomicBool>)>> =
        std::sync::OnceLock::new();
    REQUEST.get_or_init(|| Mutex::new((String::new(), Arc::new(AtomicBool::new(false)))))
}

#[tauri::command]
pub fn cancel_auto_gain_staging_readout(request_id: String) {
    if let Ok(request) = readout_request().lock() {
        if request.0 == request_id {
            request.1.store(true, Ordering::Relaxed);
        }
    }
}

/// Auto gain staging (Slice 5/6): the Advanced line for the selected song,
/// whether or not it is playing. Resolves on the shared preview-worker
/// permit with the same function and cache the live chain uses, so the line
/// shows exactly the gains audition applies and an export resolves (A9).
/// `None` while the switch is off, or when the request was superseded.
#[tauri::command]
#[allow(clippy::too_many_arguments)] // Includes injected Tauri state and optional encoding.
pub async fn auto_gain_staging_readout(
    request_id: String,
    track_id: TrackId,
    track_path: String,
    mut settings: MasteringSettings,
    album: bool,
    encoding: Option<ExportEncoding>,
    player: tauri::State<'_, Arc<AudioPlayer>>,
    profile_store: tauri::State<'_, Arc<crate::profile_store::SourceProfileStore>>,
) -> CommandResult<Option<AutoGainStagingReadout>> {
    if !settings.auto_gain_staging_enabled() {
        return Ok(None);
    }
    if let Some(readout) = crate::gain_staging::inert_readout(&settings, album) {
        return Ok(Some(readout));
    }
    let encoding = encoding.unwrap_or_default();
    encoding.validate()?;
    let path = std::path::PathBuf::from(&track_path);
    if track_path.is_empty() || crate::files::has_parent_dir_component(&path) {
        return Err(CommandError::InvalidPath(track_path));
    }
    let canonical = path
        .canonicalize()
        .map_err(|e| CommandError::Io(e.to_string()))?;
    let mtime = std::fs::metadata(&canonical)
        .ok()
        .and_then(|m| m.modified().ok());
    // The analysis's "no usable loudness" holds only for the file version it
    // measured. A song analysed while silent and then bounced over with real
    // audio is measured from the new file below.
    if profile_store
        .get_level_of(&track_id, &canonical, mtime)
        .is_some_and(|level| crate::gain_staging::level_in_for(&level).is_none())
    {
        return Ok(Some(AutoGainStagingReadout::Unusable));
    }
    let deep = profile_store.get_deep(&track_id);
    crate::profile_store::apply_resolved_profile(
        &mut settings,
        profile_store.get(&track_id),
        album,
    );
    crate::profile_store::apply_resolved_confidence(&mut settings, deep.clone(), album);
    crate::profile_store::apply_resolved_compression_guards(
        &mut settings,
        deep,
        profile_store.get_stand_down(&track_id),
        album,
    );
    settings.advanced.gain_staging_resolved = None;
    let cancelled = Arc::new(AtomicBool::new(false));
    {
        let mut request = readout_request()
            .lock()
            .map_err(|e| CommandError::Other(e.to_string()))?;
        request.1.store(true, Ordering::Relaxed);
        *request = (request_id, cancelled.clone());
    }
    let prewarm = player.prewarm_cache.clone();
    tauri::async_runtime::spawn_blocking(move || {
        gain_staging_readout_blocking(
            &track_id, canonical, mtime, settings, encoding, &prewarm, &cancelled,
        )
    })
    .await
    .map_err(|e| CommandError::Other(format!("auto gain staging readout: {e}")))?
}

/// `auto_gain_staging_readout`'s work on a blocking thread: wait for the
/// preview-worker permit, decode (or reuse the prewarmed audio) and resolve
/// with the shared cache. `settings` carry the resolved profile and no
/// resolved gains. `Ok(None)`: the request was superseded.
///
/// An answer that is already resolved is read without the permit (the
/// 2026-12-08 review's `perf-5`): the permit bounds heavy background work,
/// and a cache read is not that. Naming the answer needs the file's decoded
/// rate: from the prewarmed audio when this file version is there, else the
/// rate the shared cache remembers for a file version it has resolved. So
/// the read needs neither the permit nor a decode, also just after the song
/// is selected, before its audio is prewarmed.
fn gain_staging_readout_blocking(
    track_id: &TrackId,
    canonical: std::path::PathBuf,
    mtime: Option<std::time::SystemTime>,
    settings: MasteringSettings,
    encoding: ExportEncoding,
    prewarm: &SharedDecodedCache,
    cancelled: &AtomicBool,
) -> CommandResult<Option<AutoGainStagingReadout>> {
    let prewarmed = || {
        prewarm.lock().ok().and_then(|cache| {
            cache
                .as_ref()
                .filter(|entry| entry.canonical_path == canonical && entry.mtime == mtime)
                .map(|entry| entry.pcm.clone())
        })
    };
    let ahead = prewarmed();
    let known_rate = ahead
        .as_ref()
        .map(|pcm| pcm.sample_rate)
        .or_else(|| gain_staging_live::source_rate(&canonical, mtime));
    if let Some(rate) = known_rate {
        let preview = output_route::preview_settings(&settings, rate, encoding);
        let Some(key) = gain_staging_live::Key::new(&canonical, mtime, &preview) else {
            return Ok(Some(AutoGainStagingReadout::Unusable));
        };
        if let Some(entry) = gain_staging_live::lookup(&key) {
            return Ok(Some(entry.exact.readout()));
        }
    }
    let budget = preview_worker_budget();
    let _permit = loop {
        if cancelled.load(Ordering::Relaxed) {
            return Ok(None);
        }
        if let Some(permit) = PreviewWorkerPermit::acquire(&budget) {
            break permit;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    let started = std::time::Instant::now();
    let pcm = match ahead.or_else(prewarmed) {
        Some(pcm) => pcm,
        None => decode_full(&canonical)?.into(),
    };
    if cancelled.load(Ordering::Relaxed) {
        return Ok(None);
    }
    let settings = output_route::preview_settings(&settings, pcm.sample_rate, encoding);
    let Some(key) = gain_staging_live::Key::new(&canonical, mtime, &settings) else {
        return Ok(Some(AutoGainStagingReadout::Unusable));
    };
    match gain_staging_live::resolve_cached(&key, &pcm, &settings, None, cancelled) {
        Ok(resolution) => {
            crate::diagnostics::info(format!(
                "auto gain staging resolved {} in {:.3}s",
                track_id.as_str(),
                started.elapsed().as_secs_f64()
            ));
            Ok(Some(
                resolution.map_or(AutoGainStagingReadout::Unusable, |e| e.exact.readout()),
            ))
        }
        Err(_) if cancelled.load(Ordering::Relaxed) => Ok(None),
        Err(error) => Err(error),
    }
}

fn matching_landing_settings(a: &MasteringSettings, b: &MasteringSettings) -> bool {
    matches!((settings_landing_hash(a),settings_landing_hash(b)),(LandingSettingsHash::Stable(a),LandingSettingsHash::Stable(b)) if a==b)
}

fn seed_prepared_preview(s: &mut AudioThreadState, settings: &MasteringSettings) {
    let Some(entry) = &s.decoded_cache else {
        return;
    };
    // Never wait for a background cache lock on the command thread.
    let Ok(cache) = prepared_preview().try_lock() else {
        return;
    };
    if let Some((path, mtime, cached_settings, gain, _)) = &cache.result {
        if *path == entry.canonical_path
            && *mtime == entry.mtime
            && matching_landing_settings(cached_settings, settings)
        {
            s.song.landing_gain_cache.insert(settings, *gain);
        }
    }
}

#[tauri::command]
pub async fn prewarm_decode(
    track_path: String,
    player: tauri::State<'_, Arc<AudioPlayer>>,
) -> CommandResult<()> {
    if track_path.is_empty() {
        return Err(CommandError::InvalidPath("empty path".to_string()));
    }
    let path = std::path::PathBuf::from(&track_path);
    if crate::files::has_parent_dir_component(&path) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {track_path}"
        )));
    }

    let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
    let mtime = std::fs::metadata(&canonical)
        .ok()
        .and_then(|m| m.modified().ok());

    // Declare this canonical path as the currently-requested prewarm
    // target. After the decode below finishes, the same call will
    // check the target still matches before writing — so a slow
    // prewarm that resolves AFTER a newer selection silently drops
    // its result instead of evicting the newer cache entry.
    player.set_prewarm_target(canonical.clone())?;

    // Idempotency guard: if the prewarm cache already holds this
    // entry, skip the decode entirely. The frontend can safely call
    // prewarm_decode on every track-select without thrashing.
    if player.prewarm_cache_hit(&canonical, mtime)? {
        return Ok(());
    }

    // Decode on the blocking pool so the async Tauri worker thread
    // isn't held for ~1-2 s. The PCM lands in the shared cache; the
    // audio thread reads from there on the next play_master.
    // `tauri::async_runtime::spawn_blocking` delegates to the same
    // tokio runtime Tauri runs its commands on, no extra crate
    // dependency.
    let decode_path = path.clone();
    let join_result = tauri::async_runtime::spawn_blocking(move || decode_full(&decode_path))
        .await
        .map_err(|e| CommandError::Other(format!("prewarm decode task: {e}")))?;
    let decoded = join_result?;
    if decoded.samples.is_empty() {
        return Err(CommandError::Decode(format!(
            "no samples decoded from {track_path}"
        )));
    }

    // Stale-prewarm guard: if a newer selection set a different
    // target while this decode was running, drop the result rather
    // than evict the newer cache entry. The race that motivates
    // this: user selects A (slow), 200 ms later selects B (fast);
    // B's prewarm finishes and writes B; A's prewarm finishes and
    // would overwrite B with A. Without the guard, the user clicks
    // Mastered on B and pays a cold decode again.
    if !player.prewarm_target_matches(&canonical)? {
        return Ok(());
    }

    player.set_prewarm_cache(DecodedCacheEntry {
        canonical_path: canonical,
        mtime,
        pcm: decoded.into(),
    })?;
    Ok(())
}

#[tauri::command]
pub async fn pause_playback(player: tauri::State<'_, Arc<AudioPlayer>>) -> CommandResult<()> {
    player.pause();
    Ok(())
}

#[tauri::command]
pub async fn resume_playback(player: tauri::State<'_, Arc<AudioPlayer>>) -> CommandResult<()> {
    player.resume();
    Ok(())
}

/// Dismiss the device-loss banner: clear the backend latch so playback
/// ticks stop re-arming it. The sink stays paused; Play/space resumes.
#[tauri::command]
pub async fn clear_device_lost(player: tauri::State<'_, Arc<AudioPlayer>>) -> CommandResult<()> {
    player.clear_device_lost();
    Ok(())
}

#[tauri::command]
pub async fn stop_playback(player: tauri::State<'_, Arc<AudioPlayer>>) -> CommandResult<()> {
    player.stop();
    Ok(())
}

#[tauri::command]
pub async fn seek_playback(
    position_sec: f64,
    player: tauri::State<'_, Arc<AudioPlayer>>,
) -> CommandResult<()> {
    if !position_sec.is_finite() || position_sec < 0.0 {
        return Err(CommandError::Other(format!(
            "invalid seek position: {position_sec}"
        )));
    }
    player.seek(position_sec)
}

#[tauri::command]
pub async fn set_loop_region(
    region: Option<LoopRegion>,
    player: tauri::State<'_, Arc<AudioPlayer>>,
) -> CommandResult<()> {
    if let Some(r) = region {
        if !r.start_sec.is_finite() || !r.end_sec.is_finite() {
            return Err(CommandError::Other(
                "loop region must be finite".to_string(),
            ));
        }
        if r.start_sec < 0.0 {
            return Err(CommandError::Other(format!(
                "loop start must be >= 0, got {}",
                r.start_sec
            )));
        }
        if r.end_sec <= r.start_sec {
            return Err(CommandError::Other(format!(
                "loop end ({}) must be > start ({})",
                r.end_sec, r.start_sec
            )));
        }
    }
    player.set_loop(region)
}

// ============================================================================
// AudioPlayer — a Send + Sync handle to a dedicated audio thread that owns
// the rodio OutputStream + Sink (which are !Send). Commands flow over an
// mpsc channel; the current playback snapshot is shared via Arc<RwLock<_>>.
// ============================================================================

enum AudioCommand {
    Play {
        request_epoch: u64,
        track_id: TrackId,
        path: PathBuf,
        start_position_sec: f64,
        reply: Sender<Result<(), String>>,
    },
    PlayMaster {
        request_epoch: u64,
        track_id: TrackId,
        path: PathBuf,
        settings: MasteringSettings,
        start_position_sec: f64,
        preview_lufs_landing: bool,
        /// B2: album mode is non-adaptive. Carried so the audio thread skips
        /// profile resolution and caches `live_album` for the subsequent
        /// settings-only `update_chain` dispatches.
        album: bool,
        encoding: ExportEncoding,
        reply: Sender<Result<(), String>>,
    },
    UpdateChain {
        settings: MasteringSettings,
        preview_lufs_landing: bool,
        /// Album-ness of the CURRENT mode, sent with every live edit so a
        /// Track<->Album switch mid-Mastered-audition is reflected immediately
        /// (album stays byte-flat / non-adaptive; track stays adaptive) instead
        /// of reusing the flag cached at the last `play_master`.
        album: bool,
        encoding: ExportEncoding,
    },
    PreviewLandingReady {
        /// Captured at worker spawn time. Rejected by the audio thread if
        /// the current track epoch has moved on — guards the landing-gain
        /// cache against poisoning from a worker that started against a
        /// prior track's PCM.
        track_epoch: u64,
        generation: u64,
        settings: MasteringSettings,
        gain: Option<f32>,
        device_gain: Option<f32>,
        error: Option<String>,
        vm_gain: Option<f32>,
        finished: bool,
        /// Auto gain staging: this worker's resolution, when it made one.
        gain_staging: Option<GainStagingOutcome>,
    },
    SetOutputDevice {
        device_name: Option<String>,
        reply: Sender<Result<(), String>>,
    },
    #[cfg(any(feature = "app-runner", test))]
    MarkDeviceLost,
    /// Frontend "Dismiss" on the device-loss banner. Clears the latched
    /// `device_lost` bit WITHOUT resuming the paused sink — the user decides
    /// when to press Play. Without this, the FE-only dismiss was a no-op:
    /// the next 50 ms tick re-carried `device_lost: true` and revived the
    /// banner (owner smoke F7, "the dialogue didn't go away").
    ClearDeviceLost,
    Pause,
    Resume,
    Stop,
    Seek {
        position_sec: f64,
        reply: Sender<Result<(), String>>,
    },
    SetLoop(Option<LoopRegion>),
    Shutdown,
}

#[derive(Debug, Clone)]
pub struct PlaybackSnapshot {
    pub track_id: Option<TrackId>,
    pub position_sec: f64,
    pub is_playing: bool,
    pub is_loaded: bool,
    /// Post-output-gain peak across all channels since the last snapshot tick.
    /// `SILENCE_DBFS` when there was no signal in the window (e.g. source
    /// playback, idle, or pure silence). Computed inside the audio thread by
    /// swap-and-converting the shared peak atomic.
    pub peak_dbfs: f32,
    /// Post-output-gain per-channel peak since the last snapshot tick, in
    /// dBFS. Left/right measured separately for the stereo MASTER OUT meter;
    /// mono sources report the same value on both. `SILENCE_DBFS` when idle.
    pub peak_left_dbfs: f32,
    pub peak_right_dbfs: f32,
    /// Phase 12.2 — per-band compressor gain reduction (in dB, negative)
    /// since the last snapshot tick. `SILENCE_DBFS` when the window had no
    /// reduction or no signal.
    pub gr_low_db: f32,
    pub gr_mid_db: f32,
    pub gr_high_db: f32,
    /// Phase 12.2 P3 — BS.1770 momentary LUFS readout (400 ms window).
    /// Computed inside MasteringSource by the K-weighted prefilter +
    /// 400 ms sliding mean-square. `SILENCE_DBFS` while the meter is
    /// still priming or when input is silent.
    pub lufs_momentary: f32,
    /// Phase 12.2 P3+ — BS.1770-4 integrated LUFS over the current playback
    /// session. Updates every 100 ms as new 400 ms blocks complete. Resets
    /// to `SILENCE_DBFS` on each new `play_master`.
    pub lufs_integrated: f32,
    /// L4b — live FFT spectrum, log-binned to `SPECTRUM_N_BINS` dB
    /// values from `SPECTRUM_FLOOR_DB` (~-60) to `SPECTRUM_CEIL_DB`
    /// (~+6). Populated by both Original's pass-through metered source
    /// and Mastered's DSP source so A/B metering compares like with like.
    /// Idle states return all-floor. The frontend draws the bins as a
    /// filled area under the EQ response curve.
    pub spectrum_db: Vec<f32>,
    /// True while requested preview landing or Volume Match is being measured.
    /// Cached correction fades into the live chain when ready. Also valid while
    /// paused; drives the UI's "Measuring preview level…" status.
    pub landing_pending: bool,
    /// Auto gain staging's line for the loaded Mastered song: `None` while the
    /// switch is off, for Original, or with nothing loaded.
    pub auto_gain_staging: Option<AutoGainStagingReadout>,
    /// Diagnostic publication tokens, independent of worker/settings generations.
    /// Applied changes only after the DSP crossfade, converter overlap/buffers
    /// and swap fade have emitted the revision. This is application output,
    /// not a timestamp at the DAC or speaker. Zero is mixed/not yet emitted.
    pub requested_output_revision: u64,
    pub applied_output_revision: u64,
    /// True after the app-level stall detector decides a playing sink stopped
    /// advancing while still reporting "playing". The audio thread pauses the
    /// loaded sink but keeps the track/playhead loaded for a retry.
    pub device_lost: bool,
    /// Failed audio conversion ends the source; retain a visible error instead
    /// of presenting a truncated stream as normal completion.
    pub playback_error: Option<PlaybackError>,
    /// True while a loop region is active. The device-loss detector treats loop
    /// mode as intentionally discontinuous and will not infer a frozen device.
    pub loop_active: bool,
    /// Bumped by the audio thread at the end of every `play` / `play_master`.
    /// The device-loss detector treats a generation change like a track
    /// change (full reset): the position discontinuity of a sink swap — and
    /// any frozen ticks observed while the play command occupied the audio
    /// thread — must not count as evidence of a dead device.
    pub play_generation: u64,
    /// Bumped when the audio thread skips a stale device-loss mark (a play
    /// completed within the stall window). The tick thread logs the skip on
    /// change — keeping diagnostics file I/O off the audio thread.
    pub device_loss_skips: u64,
}

impl Default for PlaybackSnapshot {
    fn default() -> Self {
        Self {
            track_id: None,
            position_sec: 0.0,
            is_playing: false,
            is_loaded: false,
            peak_dbfs: SILENCE_DBFS,
            peak_left_dbfs: SILENCE_DBFS,
            peak_right_dbfs: SILENCE_DBFS,
            gr_low_db: SILENCE_DBFS,
            gr_mid_db: SILENCE_DBFS,
            gr_high_db: SILENCE_DBFS,
            lufs_momentary: SILENCE_DBFS,
            lufs_integrated: SILENCE_DBFS,
            spectrum_db: SpectrumAnalyzer::silent(),
            landing_pending: false,
            auto_gain_staging: None,
            requested_output_revision: 0,
            applied_output_revision: 0,
            device_lost: false,
            playback_error: None,
            loop_active: false,
            play_generation: 0,
            device_loss_skips: 0,
        }
    }
}

#[cfg(any(feature = "app-runner", test))]
const DEVICE_LOSS_POSITION_EPSILON_SEC: f64 = 0.001;
/// 40 ticks × 50 ms = 2 s of frozen-but-playing playhead before the loss
/// fires. The tier-3 cold-decode path on the audio thread is documented at
/// 1–2 s for long sources, and the snapshot writer starves for the whole
/// command — a 1 s threshold fired *inside* that legitimate window (owner
/// smoke finding F7, 2026-07-05 plan).
#[cfg(any(feature = "app-runner", test))]
pub(crate) const DEVICE_LOSS_STALL_TICKS: u8 = 40;
/// How recently a play/play_master must have completed for a MarkDeviceLost
/// to be treated as stale evidence and skipped: the detector's frozen-tick
/// window is at most this old, so any freeze it saw is explained by the
/// play command itself having occupied the audio thread.
#[cfg(any(feature = "app-runner", test))]
const DEVICE_LOSS_MARK_GRACE: Duration = Duration::from_millis(50 * DEVICE_LOSS_STALL_TICKS as u64);
#[cfg(any(feature = "app-runner", test))]
pub(crate) const PLAYBACK_DEVICE_LOST_EVENT: &str = "playback:device-lost";

#[cfg(any(feature = "app-runner", test))]
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PlaybackDeviceLossDecision {
    Healthy,
    DeviceLost(crate::types::PlaybackDeviceLost),
    SuppressStalledTick,
}

#[cfg(any(feature = "app-runner", test))]
#[derive(Debug, Clone)]
pub(crate) struct PlaybackDeviceLossDetector {
    last_track_id: Option<TrackId>,
    last_position_sec: Option<f64>,
    last_play_generation: Option<u64>,
    frozen_ticks: u8,
    emitted_for_stall: bool,
}

#[cfg(any(feature = "app-runner", test))]
impl PlaybackDeviceLossDetector {
    pub(crate) fn new() -> Self {
        Self {
            last_track_id: None,
            last_position_sec: None,
            last_play_generation: None,
            frozen_ticks: 0,
            emitted_for_stall: false,
        }
    }

    pub(crate) fn observe(&mut self, snap: &PlaybackSnapshot) -> PlaybackDeviceLossDecision {
        if !snap.is_loaded
            || !snap.is_playing
            || snap.device_lost
            || snap.loop_active
            || snap.track_id.is_none()
            || !snap.position_sec.is_finite()
        {
            self.reset();
            return PlaybackDeviceLossDecision::Healthy;
        }

        // A sink swap (Original<->Mastered toggle) or fresh play is the same
        // kind of intentional discontinuity as a track change: any frozen
        // ticks accumulated while the play command held the audio thread are
        // explained, and the swapped sink's position restarts the baseline.
        if self.last_play_generation != Some(snap.play_generation)
            || self.last_track_id.as_ref() != snap.track_id.as_ref()
        {
            self.last_play_generation = Some(snap.play_generation);
            self.last_track_id = snap.track_id.clone();
            self.last_position_sec = Some(snap.position_sec);
            self.frozen_ticks = 0;
            self.emitted_for_stall = false;
            return PlaybackDeviceLossDecision::Healthy;
        }

        let Some(last_position_sec) = self.last_position_sec else {
            self.last_position_sec = Some(snap.position_sec);
            return PlaybackDeviceLossDecision::Healthy;
        };

        if (snap.position_sec - last_position_sec).abs() > DEVICE_LOSS_POSITION_EPSILON_SEC {
            self.last_position_sec = Some(snap.position_sec);
            self.frozen_ticks = 0;
            self.emitted_for_stall = false;
            return PlaybackDeviceLossDecision::Healthy;
        }

        self.frozen_ticks = self.frozen_ticks.saturating_add(1);
        if self.frozen_ticks < DEVICE_LOSS_STALL_TICKS {
            return PlaybackDeviceLossDecision::Healthy;
        }

        if self.emitted_for_stall {
            return PlaybackDeviceLossDecision::SuppressStalledTick;
        }

        self.emitted_for_stall = true;
        PlaybackDeviceLossDecision::DeviceLost(crate::types::PlaybackDeviceLost {
            track_id: snap.track_id.clone(),
            position_sec: snap.position_sec,
        })
    }

    fn reset(&mut self) {
        self.last_track_id = None;
        self.last_position_sec = None;
        self.last_play_generation = None;
        self.frozen_ticks = 0;
        self.emitted_for_stall = false;
    }
}

/// Whether a MarkDeviceLost should be honored, given when the last
/// play/play_master finished. The detector's evidence is at most
/// `DEVICE_LOSS_MARK_GRACE` old, so a play that completed inside that window
/// explains the freeze the detector saw — the mark is stale and must be
/// skipped, or it pauses the sink the play just started (owner smoke F7:
/// "audio was playing fine but the dialog stayed").
#[cfg(any(feature = "app-runner", test))]
fn mark_device_lost_applies(
    last_play_completed_at: Option<std::time::Instant>,
    now: std::time::Instant,
) -> bool {
    match last_play_completed_at {
        Some(completed_at) => now.saturating_duration_since(completed_at) >= DEVICE_LOSS_MARK_GRACE,
        None => true,
    }
}

/// Single-slot opportunistic decode cache shared between the audio
/// thread and Tauri prewarm commands. Distinct from
/// `AudioThreadState.decoded_cache` (which represents the
/// currently-playing PCM and is consulted by `UpdateChain` for live-
/// preview measurements). Splitting the two:
///
///   * UpdateChain never reads this shared cache — it always uses the
///     currently-playing PCM. Prewarm of a different track can't
///     poison live-preview measurements.
///   * `handle_play_master` consults both: local first (zero-cost
///     same-track replay), then this shared cache (prewarm hit), then
///     fresh decode (cold miss).
///   * `prewarm_decode` writes here from off-thread, so a 1–2 s
///     decode can run while the user is still browsing tracks. By the
///     time they click Mastered, the PCM is already in the slot.
type SharedDecodedCache = Arc<Mutex<Option<DecodedCacheEntry>>>;

fn normalize_output_device_id(device_id: Option<String>) -> Option<String> {
    device_id
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty() && id != SYSTEM_DEFAULT_OUTPUT_DEVICE_ID)
}

fn default_output_device_name() -> Option<String> {
    rodio::cpal::default_host()
        .default_output_device()
        .and_then(|device| device.name().ok())
}

fn output_device_by_name(name: &str) -> Result<rodio::Device, String> {
    let host = rodio::cpal::default_host();
    let mut devices = host
        .output_devices()
        .map_err(|e| format!("audio output devices unavailable: {e}"))?;
    devices
        .find(|device| device.name().ok().as_deref() == Some(name))
        .ok_or_else(|| format!("audio output device not found: {name}"))
}

fn output_devices_for_selection(
    selected_device_name: Option<&str>,
) -> Result<Vec<AudioOutputDevice>, String> {
    let host = rodio::cpal::default_host();
    let default_name = default_output_device_name();
    let devices = host
        .output_devices()
        .map_err(|e| format!("audio output devices unavailable: {e}"))?;
    let mut seen = std::collections::HashSet::new();
    let mut output = Vec::new();

    for device in devices {
        let name = device
            .name()
            .unwrap_or_else(|_| "Unknown output device".to_string());
        if !seen.insert(name.clone()) {
            continue;
        }
        output.push(AudioOutputDevice {
            id: name.clone(),
            is_default: default_name.as_deref() == Some(name.as_str()),
            is_selected: selected_device_name == Some(name.as_str()),
            name,
        });
    }

    Ok(output)
}

fn open_output_stream(
    selected_device_name: Option<&str>,
) -> Result<output_route::OpenedOutput, String> {
    match selected_device_name {
        Some(name) => {
            let device = output_device_by_name(name)?;
            output_route::open_device(&device)
                .map_err(|e| format!("audio output device unavailable ({name}): {e}"))
        }
        None => {
            let host = rodio::cpal::default_host();
            let device = host.default_output_device().ok_or_else(|| {
                format!("audio device unavailable: {}", rodio::StreamError::NoDevice)
            })?;
            output_route::with_fallback(&device, output_route::open_device, || {
                host.output_devices().ok()
            })
            .map_err(|e| format!("audio device unavailable: {e}"))
        }
    }
}

fn read_selected_output_device_name(
    selected_output_device_name: &Arc<RwLock<Option<String>>>,
) -> Result<Option<String>, String> {
    selected_output_device_name
        .read()
        .map_err(|_| INTERNAL_STATE_POISONED.to_string())
        .map(|guard| guard.clone())
}

pub struct AudioPlayer {
    tx: Mutex<Option<Sender<AudioCommand>>>,
    snapshot: Arc<RwLock<PlaybackSnapshot>>,
    selected_output_device_name: Arc<RwLock<Option<String>>>,
    /// Shared opportunistic decode cache. Populated by `prewarm_decode`
    /// and read (with fallback to fresh decode) by `handle_play_master`
    /// / `handle_play`. Wrapped in a Mutex rather than RwLock because
    /// reads are paired with writes (cache miss → decode → write), so
    /// the lock contention is negligible.
    prewarm_cache: SharedDecodedCache,
    /// Most-recently-requested prewarm target (canonical path).
    /// Every `prewarm_decode` call sets this at the start; after its
    /// decode finishes, the same call checks the target still matches
    /// before writing to `prewarm_cache`. Without this guard, a SLOW
    /// prewarm could finish AFTER a NEWER selection's prewarm and
    /// evict the newer entry from the single-slot cache (Codex review).
    /// Stale prewarms drop their result silently.
    prewarm_target: Arc<Mutex<Option<PathBuf>>>,
    /// Monotonic cancellation token for play commands. Each Play/PlayMaster
    /// captures the current value; timeouts and Stop advance it so a slow stale
    /// decode cannot start playback after the caller has given up or moved on.
    play_request_epoch: Arc<AtomicU64>,
    /// B2: backend-owned cache of derived adaptive source profiles, keyed by
    /// track. Populated by `analyze_tracks`; read by the render / readout
    /// commands and (cloned into the audio thread) by the live `update_chain`
    /// path, which has no track id and resolves via the currently-loaded track.
    profile_store: Arc<crate::profile_store::SourceProfileStore>,
}

impl AudioPlayer {
    pub fn new() -> Self {
        let snapshot = Arc::new(RwLock::new(PlaybackSnapshot::default()));
        let selected_output_device_name: Arc<RwLock<Option<String>>> = Arc::new(RwLock::new(None));
        let prewarm_cache: SharedDecodedCache = Arc::new(Mutex::new(None));
        let prewarm_target: Arc<Mutex<Option<PathBuf>>> = Arc::new(Mutex::new(None));
        let play_request_epoch = Arc::new(AtomicU64::new(0));
        let profile_store = Arc::new(crate::profile_store::SourceProfileStore::default());
        let (tx, rx) = mpsc::channel::<AudioCommand>();
        let snap_for_thread = snapshot.clone();
        let selected_output_for_thread = selected_output_device_name.clone();
        let prewarm_for_thread = prewarm_cache.clone();
        let play_epoch_for_thread = play_request_epoch.clone();
        let tx_for_thread = tx.clone();
        // B2: the audio thread resolves the adaptive profile from the same store
        // for the settings-only `update_chain` path (which has no track id and
        // resolves via the currently-loaded track instead).
        let store_for_thread = profile_store.clone();
        std::thread::Builder::new()
            .name("audio-player".to_string())
            .spawn(move || {
                audio_thread(
                    rx,
                    tx_for_thread,
                    snap_for_thread,
                    selected_output_for_thread,
                    prewarm_for_thread,
                    play_epoch_for_thread,
                    store_for_thread,
                )
            })
            .expect("spawn audio thread");
        Self {
            tx: Mutex::new(Some(tx)),
            snapshot,
            selected_output_device_name,
            prewarm_cache,
            prewarm_target,
            play_request_epoch,
            profile_store,
        }
    }

    /// Shared handle to the backend-owned adaptive source-profile store (B2).
    /// `lib.rs` `.manage`s this clone so the analysis / render / readout commands
    /// resolve from the same instance the audio thread will use for the live
    /// `update_chain` path.
    pub fn profile_store(&self) -> Arc<crate::profile_store::SourceProfileStore> {
        self.profile_store.clone()
    }

    /// Declare the canonical path this player should consider the
    /// "currently-requested" prewarm target. Called at the start of
    /// `prewarm_decode` so a slow decode can check whether its target
    /// has been superseded before it commits a stale entry to the
    /// shared cache.
    pub(crate) fn set_prewarm_target(&self, canonical: PathBuf) -> CommandResult<()> {
        let mut guard = self
            .prewarm_target
            .lock()
            .map_err(|_| CommandError::Other(INTERNAL_STATE_POISONED.to_string()))?;
        *guard = Some(canonical);
        Ok(())
    }

    /// Returns true when `canonical` matches the most-recently-set
    /// prewarm target. False when no target has been set or the
    /// target has moved on to a different path. Called by
    /// `prewarm_decode` after its decode finishes to decide whether
    /// to write to the cache or drop the stale result.
    pub(crate) fn prewarm_target_matches(&self, canonical: &Path) -> CommandResult<bool> {
        let guard = self
            .prewarm_target
            .lock()
            .map_err(|_| CommandError::Other(INTERNAL_STATE_POISONED.to_string()))?;
        Ok(match guard.as_ref() {
            Some(target) => target == canonical,
            None => false,
        })
    }

    /// Returns true when the prewarm cache already holds an entry
    /// matching `(canonical_path, mtime)`. Used by `prewarm_decode`
    /// to skip redundant decodes when the user re-selects the same
    /// track in the UI.
    pub(crate) fn prewarm_cache_hit(
        &self,
        canonical_path: &Path,
        mtime: Option<std::time::SystemTime>,
    ) -> CommandResult<bool> {
        let guard = self
            .prewarm_cache
            .lock()
            .map_err(|_| CommandError::Other(INTERNAL_STATE_POISONED.to_string()))?;
        Ok(match guard.as_ref() {
            Some(entry) => entry.canonical_path == canonical_path && entry.mtime == mtime,
            None => false,
        })
    }

    /// Replace the prewarm cache entry. Single-slot LRU: any prior
    /// entry is dropped. Called by `prewarm_decode` after a successful
    /// off-thread decode.
    pub(crate) fn set_prewarm_cache(&self, entry: DecodedCacheEntry) -> CommandResult<()> {
        let mut guard = self
            .prewarm_cache
            .lock()
            .map_err(|_| CommandError::Other(INTERNAL_STATE_POISONED.to_string()))?;
        *guard = Some(entry);
        Ok(())
    }

    /// Shared deadline for an audio-thread play reply. Source (`play_track`)
    /// and Mastered (`play_master`) preparation can both stall on a slow decode
    /// of a long file, so they wait the same amount before surfacing a
    /// recoverable message — Original used to give up 3x sooner with a raw
    /// error string. The message text derives its seconds from this constant.
    const PLAYBACK_REPLY_TIMEOUT: Duration = Duration::from_secs(15);

    pub fn play_track(
        &self,
        track_id: TrackId,
        path: &Path,
        start_position_sec: f64,
    ) -> CommandResult<()> {
        let (reply_tx, reply_rx) = mpsc::channel();
        let request_epoch = issue_play_request_epoch(&self.play_request_epoch);
        self.send(AudioCommand::Play {
            request_epoch,
            track_id: track_id.clone(),
            path: path.to_path_buf(),
            start_position_sec: start_position_sec.max(0.0),
            reply: reply_tx,
        })
        .map_err(CommandError::Other)?;
        let outcome = match reply_rx.recv_timeout(Self::PLAYBACK_REPLY_TIMEOUT) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(CommandError::Other(e)),
            Err(_) => {
                cancel_play_request_epoch(&self.play_request_epoch, request_epoch);
                Err(CommandError::Other(format!(
                    "Original preview did not become ready within {} seconds; the file may still be decoding",
                    Self::PLAYBACK_REPLY_TIMEOUT.as_secs()
                )))
            }
        };
        outcome.inspect_err(|error| {
            self.log_playback_failure(
                error,
                &track_id,
                path,
                request_epoch,
                "original",
                false,
                false,
            )
        })
    }

    pub fn play_master(
        &self,
        track_id: TrackId,
        path: &Path,
        settings: MasteringSettings,
        start_position_sec: f64,
        preview_lufs_landing: bool,
        album: bool,
    ) -> CommandResult<()> {
        self.play_master_encoded(
            track_id,
            path,
            settings,
            start_position_sec,
            preview_lufs_landing,
            album,
            ExportEncoding::Wav,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn play_master_encoded(
        &self,
        track_id: TrackId,
        path: &Path,
        settings: MasteringSettings,
        start_position_sec: f64,
        preview_lufs_landing: bool,
        album: bool,
        encoding: ExportEncoding,
    ) -> CommandResult<()> {
        encoding.validate()?;
        let (reply_tx, reply_rx) = mpsc::channel();
        let request_epoch = issue_play_request_epoch(&self.play_request_epoch);
        let volume_match = settings.volume_match;
        self.send(AudioCommand::PlayMaster {
            request_epoch,
            track_id: track_id.clone(),
            path: path.to_path_buf(),
            settings,
            start_position_sec: start_position_sec.max(0.0),
            preview_lufs_landing,
            album,
            encoding,
            reply: reply_tx,
        })
        .map_err(CommandError::Other)?;
        let outcome = match reply_rx.recv_timeout(Self::PLAYBACK_REPLY_TIMEOUT) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(CommandError::Other(e)),
            Err(_) => {
                cancel_play_request_epoch(&self.play_request_epoch, request_epoch);
                Err(CommandError::Other(format!(
                    "Mastered preview did not become ready within {} seconds; the file may still be decoding",
                    Self::PLAYBACK_REPLY_TIMEOUT.as_secs()
                )))
            }
        };
        outcome.inspect_err(|error| {
            self.log_playback_failure(
                error,
                &track_id,
                path,
                request_epoch,
                "master",
                volume_match,
                preview_lufs_landing,
            )
        })
    }

    /// Called on the command caller, never on the audio callback/controller.
    /// Preserve the original error after the UI toast clears or playback recovers.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn log_playback_failure(
        &self,
        error: &CommandError,
        requested: &TrackId,
        path: &Path,
        epoch: u64,
        mode: &str,
        volume_match: bool,
        preview_lufs: bool,
    ) {
        let format = crate::decode::probe_audio_format(path).ok();
        let snapshot = self.snapshot().ok();
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let duration = self.prewarm_cache.try_lock().ok().and_then(|cache| {
            cache
                .as_ref()
                .filter(|entry| entry.canonical_path == canonical)
                .map(|entry| {
                    entry.pcm.samples.len() as f64
                        / entry.pcm.channels.max(1) as f64
                        / entry.pcm.sample_rate as f64
                })
        });
        let record = serde_json::json!({
            "event": "playback_request_failed", "error": error.to_string(),
            "cause": format!("{error:?}"), "requested_track": requested,
            "requested_path": path, "request_epoch": epoch,
            "latest_request_epoch": self.play_request_epoch.load(Ordering::SeqCst),
            "source_rate": format.map(|f| f.sample_rate),
            "source_channels": format.map(|f| f.channels),
            "source_duration_seconds": duration,
            "mode": mode, "volume_match": volume_match, "preview_lufs": preview_lufs,
            "playback_snapshot": format!("{snapshot:?}"),
        });
        crate::diagnostics::error(record.to_string());
    }

    pub fn update_chain(
        &self,
        settings: MasteringSettings,
        preview_lufs_landing: bool,
        album: bool,
    ) -> CommandResult<()> {
        self.update_chain_encoded(settings, preview_lufs_landing, album, ExportEncoding::Wav)
    }

    pub fn update_chain_encoded(
        &self,
        settings: MasteringSettings,
        preview_lufs_landing: bool,
        album: bool,
        encoding: ExportEncoding,
    ) -> CommandResult<()> {
        encoding.validate()?;
        self.send(AudioCommand::UpdateChain {
            settings,
            preview_lufs_landing,
            album,
            encoding,
        })
        .map_err(CommandError::Other)
    }

    pub fn list_output_devices(&self) -> CommandResult<Vec<AudioOutputDevice>> {
        let selected = self
            .selected_output_device_name
            .read()
            .map_err(|_| CommandError::Other(INTERNAL_STATE_POISONED.to_string()))?
            .clone();
        output_devices_for_selection(selected.as_deref()).map_err(CommandError::Other)
    }

    pub fn set_output_device(&self, device_id: Option<String>) -> CommandResult<()> {
        let normalized = normalize_output_device_id(device_id);
        let previous = {
            let mut guard = self
                .selected_output_device_name
                .write()
                .map_err(|_| CommandError::Other(INTERNAL_STATE_POISONED.to_string()))?;
            let previous = guard.clone();
            *guard = normalized.clone();
            previous
        };

        let (reply_tx, reply_rx) = mpsc::channel();
        if let Err(e) = self.send(AudioCommand::SetOutputDevice {
            device_name: normalized,
            reply: reply_tx,
        }) {
            if let Ok(mut guard) = self.selected_output_device_name.write() {
                *guard = previous;
            }
            return Err(CommandError::Other(e));
        }

        match reply_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => {
                if let Ok(mut guard) = self.selected_output_device_name.write() {
                    *guard = previous;
                }
                Err(CommandError::Other(e))
            }
            Err(_) => {
                if let Ok(mut guard) = self.selected_output_device_name.write() {
                    *guard = previous;
                }
                Err(CommandError::Other(
                    "audio output device selection reply timeout".to_string(),
                ))
            }
        }
    }

    pub fn pause(&self) {
        let _ = self.send(AudioCommand::Pause);
    }

    pub fn resume(&self) {
        let _ = self.send(AudioCommand::Resume);
    }

    #[cfg(any(feature = "app-runner", test))]
    pub(crate) fn mark_device_lost(&self) {
        let _ = self.send(AudioCommand::MarkDeviceLost);
    }

    pub fn clear_device_lost(&self) {
        let _ = self.send(AudioCommand::ClearDeviceLost);
    }

    pub fn stop(&self) {
        cancel_any_play_request_epoch(&self.play_request_epoch);
        let _ = self.send(AudioCommand::Stop);
    }

    pub fn seek(&self, position_sec: f64) -> CommandResult<()> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.send(AudioCommand::Seek {
            position_sec,
            reply: reply_tx,
        })
        .map_err(CommandError::Other)?;
        match reply_rx.recv_timeout(Duration::from_secs(2)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(CommandError::Other(e)),
            Err(_) => Err(CommandError::Other("audio seek reply timeout".to_string())),
        }
    }

    pub fn set_loop(&self, region: Option<LoopRegion>) -> CommandResult<()> {
        self.send(AudioCommand::SetLoop(region))
            .map_err(CommandError::Other)
    }

    pub fn snapshot(&self) -> CommandResult<PlaybackSnapshot> {
        self.snapshot
            .read()
            .map_err(|_| CommandError::Other(INTERNAL_STATE_POISONED.to_string()))
            .map(|snapshot| snapshot.clone())
    }

    fn send(&self, cmd: AudioCommand) -> Result<(), String> {
        let guard = self
            .tx
            .lock()
            .map_err(|_| "audio tx mutex poisoned".to_string())?;
        let tx = guard
            .as_ref()
            .ok_or_else(|| "audio thread offline".to_string())?;
        tx.send(cmd)
            .map_err(|_| "audio thread disconnected".to_string())
    }
}

impl Default for AudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AudioPlayer {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.tx.lock() {
            if let Some(tx) = guard.take() {
                let _ = tx.send(AudioCommand::Shutdown);
            }
        }
    }
}

/// What the audio thread has learned about the loaded song: what its preview
/// measurements found and what auto gain staging applies for it. All of it
/// belongs to one source (canonical path and modification time). A value
/// learned per song belongs here, so that it is forgotten with the rest when
/// a play loads another source (F13).
struct SongMemory {
    /// Export-landing-gain cache, keyed by settings hash.
    landing_gain_cache: PreviewLandingCache,
    /// Final-device gain is qualified separately from the file/prewarm result.
    device_gain_cache: PreviewLandingCache,
    /// 14b — memoized Volume Match gains, same key discipline (and
    /// therefore the same struct) as `landing_gain_cache`.
    vm_gain_cache: PreviewLandingCache,
    /// Last applied same-source VM gain, independent of stale worker results.
    live_vm_gain_lin: f32,
    /// V2: the landing audition's fast estimate predicts for the settings it
    /// plays, used for exactly those settings while their real landing is
    /// not yet measured. Never stored as a measurement.
    provisional_landing: Option<ProvisionalLanding>,
    /// Auto gain staging: the gains the live chain applies for this source,
    /// and the line for them (`Measuring` while pending, rule 8). A pending
    /// value holds or falls from these, so another song's must never be
    /// here.
    live_gain_staging_applied: Option<ResolvedGainStaging>,
    live_gain_staging_readout: Option<AutoGainStagingReadout>,
}

impl SongMemory {
    fn new() -> Self {
        Self {
            landing_gain_cache: PreviewLandingCache::new(),
            device_gain_cache: PreviewLandingCache::new(),
            vm_gain_cache: PreviewLandingCache::new(),
            live_vm_gain_lin: 1.0,
            provisional_landing: None,
            live_gain_staging_applied: None,
            live_gain_staging_readout: None,
        }
    }

    /// Track change. When `canonical` at `mtime` is not the `loaded` song
    /// (another file, or the same file re-saved), forget everything learned
    /// about the loaded one and return true. Work still in flight for it is
    /// retired in the same step (a new source epoch), so none of it can
    /// report into the new song's memory, even when the play then fails
    /// before its own `begin_playback`. The same source (the
    /// Original/Mastered toggle) keeps it all.
    fn enter(
        &mut self,
        work: &mut PreviewWorkerGate,
        loaded: Option<&DecodedCacheEntry>,
        canonical: &Path,
        mtime: Option<std::time::SystemTime>,
    ) -> bool {
        let changed = should_invalidate_landing_cache(loaded, canonical, mtime);
        if changed {
            *self = Self::new();
            work.begin_playback(true);
        }
        changed
    }
}

/// The one track-change step for every play, Original and Mastered, before
/// it replaces the decoded cache. Returns whether the source changed. No
/// state yet: the one about to open starts fresh.
fn enter_source(
    state: &mut Option<AudioThreadState>,
    canonical: &Path,
    mtime: Option<std::time::SystemTime>,
) -> bool {
    match state.as_mut() {
        Some(s) => s.song.enter(
            &mut s.preview_work,
            s.decoded_cache.as_ref(),
            canonical,
            mtime,
        ),
        None => true,
    }
}

struct AudioThreadState {
    _stream: rodio::cpal::Stream,
    /// Exactly the configuration passed to the successfully opened stream,
    /// including fallback. Never infer device rate from a requested file rate.
    _output_config: rodio::cpal::SupportedStreamConfig,
    handle: output_route::OutputHandle,
    stream_failed: Arc<AtomicBool>,
    source_failure: Option<Arc<AtomicU8>>,
    playback_error: Option<PlaybackError>,
    sink: rodio::Sink,
    current_track: Option<TrackId>,
    /// L10 — fade-out trigger shared with the currently-playing source. On an
    /// Original<->Mastered swap the audio thread sets this so the outgoing
    /// source ramps to silence and ends (its sink is detached to drain), then
    /// re-points this at the incoming source's own trigger for the next toggle.
    live_fade_out: Arc<AtomicBool>,
    /// B2: whether the currently-loaded Mastered playback is album mode (which is
    /// non-adaptive). Set on `play_master`; read by the settings-only
    /// `update_chain` path to keep album audition byte-flat without re-sending the
    /// flag on every live edit.
    live_album: bool,
    loop_region: Option<LoopRegion>,
    live_coeffs_tx: Option<Sender<LiveCoeffUpdate>>,
    live_coeff_generation: u64,
    live_coeff_revision: u64,
    live_raw_revision: u64,
    live_raw_coeffs: Option<crate::dsp::ChainCoeffs>,
    live_gain_mailbox: Option<Arc<gain_stage::GainMailbox>>,
    applied_coeff_revision: Option<Arc<AtomicU64>>,
    live_landing_gain_lin: f32,
    live_device_correction_lin: f32,
    live_preview_lufs_landing: bool,
    live_sample_rate: u32,
    /// Fixed intermediate rate of the current Mastered source. A rate edit
    /// reconstructs the converters while preserving the playhead/pause state.
    live_file_rate: u32,
    preview_work: PreviewWorkerGate,
    /// Phase 12.1 decode cache — keyed by canonical path + mtime. Speeds up
    /// repeated `play_master` calls on the same file (e.g. Original/Mastered
    /// toggles) from ~1–2 s on a multi-minute WAV down to a sub-100 ms swap.
    /// Single-entry LRU is sufficient because the typical Track Master flow
    /// hammers one fixture; album mode keeps the most-recently-played track.
    decoded_cache: Option<DecodedCacheEntry>,
    /// Everything learned about the song in `decoded_cache`. Forgotten as a
    /// whole when a play loads another source (`enter_source`).
    song: SongMemory,
    /// Shared post-output-gain peak slot. `MasteringSource` writes via
    /// `fetch_max` per frame; the audio thread `swap`s to 0 each snapshot
    /// cycle to compute "peak since last tick." Bits are an f32 magnitude;
    /// valid because we only ever store non-negative finite values, where
    /// IEEE 754 bit ordering matches numeric ordering.
    peak_linear: Arc<AtomicU32>,
    /// Per-channel post-output-gain peak slots, same swap-and-reset pattern as
    /// `peak_linear`. Written per frame by the active source; the audio thread
    /// swaps each to 0 per tick. Drives the stereo MASTER OUT meter.
    peak_left_linear: Arc<AtomicU32>,
    peak_right_linear: Arc<AtomicU32>,
    /// Phase 12.2 — per-band GR snapshot slots. Mirror of `peak_linear`'s
    /// pattern: `MasteringSource` (via the contained `MasteringChain`)
    /// fetch_max's |reduction_db| * 100 as u32 per frame; the audio thread
    /// swaps to 0 each tick and converts to negative dB. 0 = no reduction in
    /// the window.
    gr_low: Arc<AtomicU32>,
    gr_mid: Arc<AtomicU32>,
    gr_high: Arc<AtomicU32>,
    /// Phase 12.2 P3 — live BS.1770 momentary LUFS, stored as LUFS×100 in
    /// AtomicI32 (signed for negative LUFS).  `i32::MIN` = silence sentinel.
    /// MasteringSource overwrites per frame; the audio thread reads (no swap
    /// — we want the current value, not a since-last-tick aggregate).
    lufs_x100: Arc<AtomicI32>,
    /// Phase 12.2 P3+ — live BS.1770-4 integrated LUFS over the current
    /// listen-through. Same storage convention as `lufs_x100`.  Resets to
    /// `i32::MIN` on each `handle_play` / `handle_play_master` so each new
    /// playback session integrates from zero.
    integrated_lufs_x100: Arc<AtomicI32>,
    /// L4b — lock-free ring of mono samples shared with both metered
    /// playback sources. Original feeds source PCM; Mastered feeds
    /// post-chain output.
    spectrum_ring: Arc<SpectrumRing>,
    /// L4b — FFT analyzer that runs once per snapshot tick and turns
    /// the ring into 32 log-binned dB values for the EQ panel.
    spectrum_analyzer: SpectrumAnalyzer,
    /// Mirrors `PlaybackSnapshot::landing_pending` for the current generation's
    /// requested landing and Volume Match measurements.
    landing_pending: bool,
    device_lost: bool,
    /// Mirrored into `PlaybackSnapshot::play_generation`; bumped at the end
    /// of every `handle_play` / `handle_play_master` so the device-loss
    /// detector resets across sink swaps.
    play_generation: u64,
    /// Count of stale device-loss marks skipped (a play completed within the
    /// stall window, so the frozen-playhead evidence predated it). Mirrored
    /// into `PlaybackSnapshot::device_loss_skips` so the TICK thread emits
    /// the diagnostics line — the audio thread must not do log file I/O
    /// itself (diagnostics.rs discipline).
    device_loss_skips: u64,
    /// When the last `handle_play` / `handle_play_master` finished. A
    /// `MarkDeviceLost` that arrives within `DEVICE_LOSS_MARK_GRACE` of this
    /// is stale evidence (the freeze it saw was the play command itself
    /// holding the audio thread) and is skipped.
    #[cfg(any(feature = "app-runner", test))]
    last_play_completed_at: Option<std::time::Instant>,
}

impl AudioThreadState {
    fn fail_playback(&mut self, diagnostic: String) {
        self.sink.pause();
        self.landing_pending = false;
        self.live_coeffs_tx = None;
        self.preview_work.begin_playback(true);
        crate::diagnostics::error(diagnostic);
        self.playback_error = Some(PlaybackError {
            generation: self.preview_work.epoch,
            message: "Playback stopped while processing audio. Start playback again; if it fails again, re-import the source.".into(),
        });
    }

    fn observe_source_failure(&mut self) {
        let code = self
            .source_failure
            .as_ref()
            .map_or(0, |slot| slot.load(Ordering::Acquire));
        if code == 0 || self.playback_error.is_some() {
            return;
        }
        // Invalidate failed-source work and renew the cancellation token, so
        // a same-source retry cannot inherit an already-cancelled worker slot.
        self.fail_playback(format!(
            "Playback conversion failed (generation {}): {}",
            self.play_generation,
            crate::quality_source::failure_description(code)
        ));
    }

    fn open(selected_device_name: Option<&str>, initial_sample_rate: u32) -> Result<Self, String> {
        let output_route::OpenedOutput {
            stream,
            handle,
            config,
            failed,
        } = open_output_stream(selected_device_name)?;
        let sink = handle.sink();
        #[cfg(test)]
        mute_diagnostic_sink(&sink);
        Ok(Self {
            _stream: stream,
            _output_config: config,
            handle,
            stream_failed: failed,
            source_failure: None,
            playback_error: None,
            sink,
            current_track: None,
            live_fade_out: Arc::new(AtomicBool::new(false)),
            live_album: false,
            loop_region: None,
            live_coeffs_tx: None,
            live_coeff_generation: 0,
            live_coeff_revision: 0,
            live_raw_revision: 0,
            live_raw_coeffs: None,
            live_gain_mailbox: None,
            applied_coeff_revision: None,
            live_landing_gain_lin: 1.0,
            live_device_correction_lin: 1.0,
            live_preview_lufs_landing: false,
            live_sample_rate: initial_sample_rate,
            live_file_rate: initial_sample_rate,
            preview_work: PreviewWorkerGate::default(),
            decoded_cache: None,
            song: SongMemory::new(),
            peak_linear: Arc::new(AtomicU32::new(0)),
            peak_left_linear: Arc::new(AtomicU32::new(0)),
            peak_right_linear: Arc::new(AtomicU32::new(0)),
            gr_low: Arc::new(AtomicU32::new(0)),
            gr_mid: Arc::new(AtomicU32::new(0)),
            gr_high: Arc::new(AtomicU32::new(0)),
            lufs_x100: Arc::new(AtomicI32::new(i32::MIN)),
            integrated_lufs_x100: Arc::new(AtomicI32::new(i32::MIN)),
            spectrum_ring: Arc::new(SpectrumRing::new()),
            spectrum_analyzer: SpectrumAnalyzer::new(initial_sample_rate),
            landing_pending: false,
            device_lost: false,
            play_generation: 0,
            device_loss_skips: 0,
            #[cfg(any(feature = "app-runner", test))]
            last_play_completed_at: None,
        })
    }
}

#[derive(Clone)]
pub(crate) struct DecodedCacheEntry {
    pub(crate) canonical_path: PathBuf,
    pub(crate) mtime: Option<std::time::SystemTime>,
    pub(crate) pcm: PlaybackPcm,
}

/// Playback and measurement share immutable decoded samples. Cloning a cache
/// hit must never copy an hour of PCM on the command thread (or under its lock).
#[derive(Debug, Clone)]
pub(crate) struct PlaybackPcm {
    samples: Arc<Vec<f32>>,
    sample_rate: u32,
    channels: u16,
}

impl From<DecodedPcm> for PlaybackPcm {
    fn from(pcm: DecodedPcm) -> Self {
        Self {
            samples: Arc::new(pcm.samples),
            sample_rate: pcm.sample_rate,
            channels: pcm.channels,
        }
    }
}

/// Returns the cached PCM if the entry's key matches the given canonical
/// path + mtime. Extracted from handle_play_master so the cache logic is
/// testable without spinning up a real audio device.
fn decode_cache_lookup(
    cache: Option<&DecodedCacheEntry>,
    canonical: &Path,
    mtime: Option<std::time::SystemTime>,
) -> Option<PlaybackPcm> {
    cache
        .filter(|entry| entry.canonical_path == canonical && entry.mtime == mtime)
        .map(|entry| entry.pcm.clone())
}

/// Cache of computed export-landing-gain values, keyed by a hash of
/// the settings fields that affect the chain output and the LUFS
/// target. Lifetime is tied to the currently-loaded decoded PCM —
/// when `handle_play_master` swaps in a different track, the cache
/// is cleared because the cached per-setting values were computed
/// against the OLD PCM and are now stale. Original/Mastered toggles
/// on the SAME track preserve the cache because the PCM is unchanged.
///
/// Compounds with the audio-command-loop coalescing: coalescing drops
/// redundant intermediate UpdateChains so only the survivor pays a
/// measurement; caching makes that survivor free when its settings
/// hash has already been seen for this PCM. Typical knob-twiddle
/// A → B → A goes from 3 measurements to 2.
#[derive(Debug, Default)]
struct PreviewLandingCache {
    by_hash: HashMap<u64, f32>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LandingSettingsHash {
    Stable(u64),
    AlwaysMiss,
}

impl PreviewLandingCache {
    fn new() -> Self {
        Self {
            by_hash: HashMap::new(),
        }
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.by_hash.len()
    }

    /// Test convenience mirroring the production call pattern (see the
    /// `update_chain` path): try `get`, compute on miss, `insert`.
    /// Deliberately a thin composition of the REAL `get`/`insert` — an
    /// earlier version re-implemented the hash dispatch and therefore
    /// tested a copy of the logic instead of the shipped one (audit
    /// 2026-06-23, Batch H tail).
    #[cfg(test)]
    fn get_or_compute<F>(&mut self, settings: &MasteringSettings, compute: F) -> f32
    where
        F: FnOnce(&MasteringSettings) -> f32,
    {
        if let Some(cached) = self.get(settings) {
            return cached;
        }
        let result = compute(settings);
        self.insert(settings, result);
        result
    }

    fn get(&self, settings: &MasteringSettings) -> Option<f32> {
        match played_chain_hash(settings) {
            LandingSettingsHash::Stable(hash) => self.by_hash.get(&hash).copied(),
            LandingSettingsHash::AlwaysMiss => None,
        }
    }

    fn insert(&mut self, settings: &MasteringSettings, gain: f32) {
        if let LandingSettingsHash::Stable(hash) = played_chain_hash(settings) {
            self.by_hash.insert(hash, gain);
        }
    }
}

/// The key of the per-song measurement caches (landing, device correction,
/// Volume Match): the landing hash with auto gain staging reduced to the
/// gains the chain applies.
///
/// The switch and the priority change no coefficient by themselves, and
/// gains of zero build exactly the coefficients of the switch being off
/// (`ChainCoeffs::from_settings` adds nothing for them). So settings that
/// differ only in the switch, or that carry a pending plan holding gains of
/// zero, build the chain the switch-off settings build: the same
/// coefficients, target and ceiling, and therefore the same measurements.
/// Keyed by the raw landing hash, the first switch-on missed all three caches
/// for a chain that had not changed, and the "never carry a boost into
/// unmeasured settings" rule then dropped the landing boost that was playing:
/// the level stepped before anything was measured.
fn played_chain_hash(settings: &MasteringSettings) -> LandingSettingsHash {
    let mut played = settings.clone();
    played.advanced.gain_staging_resolved = settings
        .active_gain_staging()
        .filter(|g| g.level_in_db != 0.0 || g.limiter_drive_db != 0.0);
    played.advanced.auto_gain_staging = None;
    settings_landing_hash(&played)
}

struct PlayMasterPreviewLandingPlan {
    initial_gain: f32,
    needs_measurement: bool,
}

struct UpdateChainPreviewLandingPlan {
    coeff_gain: f32,
    remembered_gain: f32,
    needs_measurement: bool,
}

fn play_master_preview_landing_plan(
    cache: &PreviewLandingCache,
    settings: &MasteringSettings,
    preview_lufs_landing: bool,
) -> PlayMasterPreviewLandingPlan {
    if !preview_lufs_landing {
        return PlayMasterPreviewLandingPlan {
            initial_gain: 1.0,
            needs_measurement: false,
        };
    }

    if let Some(cached) = cache.get(settings) {
        return PlayMasterPreviewLandingPlan {
            initial_gain: cached,
            needs_measurement: false,
        };
    }

    PlayMasterPreviewLandingPlan {
        initial_gain: 1.0,
        needs_measurement: true,
    }
}

/// When a completed worker drains a pending measurement whose result is
/// ALREADY cached, the landing window is over only if that pending
/// measurement is still the live setting. Mirrors the
/// `generation == s.live_coeff_generation` test in the normal worker-
/// completion branch: a generation mismatch leaves `landing_pending` to
/// the newer UpdateChain that owns it.
fn drain_clears_landing_pending(pending_generation: u64, live_generation: u64) -> bool {
    pending_generation == live_generation
}

/// The landing audition's fast estimate predicts for one combination of
/// settings (V2): the file landing and the post-device correction, as the
/// real measurement splits them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ProvisionalLanding {
    settings: u64,
    file_gain: f32,
    device_gain: f32,
}

impl ProvisionalLanding {
    /// The estimate's predicted landing for `settings`, split as
    /// `measure_for_device` splits a real one (the chain's landing shortcut,
    /// then the remainder after the device); no device-rate correction is
    /// known yet. `None` for settings that never cache.
    fn new(settings: &MasteringSettings, gain: f32) -> Option<Self> {
        let LandingSettingsHash::Stable(hash) = settings_landing_hash(settings) else {
            return None;
        };
        let file_gain = preparation_cache::applied_source_landing(gain);
        Some(Self {
            settings: hash,
            file_gain,
            device_gain: if file_gain == 1.0 { gain } else { 1.0 },
        })
    }

    /// This prediction, when it is for `settings`.
    fn for_settings(this: Option<Self>, settings: &MasteringSettings) -> Option<Self> {
        this.filter(|p| settings_landing_hash(settings) == LandingSettingsHash::Stable(p.settings))
    }
}

fn update_chain_preview_landing_plan(
    cache: &PreviewLandingCache,
    settings: &MasteringSettings,
    preview_lufs_landing: bool,
    current_live_gain: f32,
    provisional: Option<f32>,
) -> UpdateChainPreviewLandingPlan {
    if !preview_lufs_landing {
        return UpdateChainPreviewLandingPlan {
            coeff_gain: 1.0,
            remembered_gain: 1.0,
            needs_measurement: false,
        };
    }

    if let Some(cached) = cache.get(settings) {
        return UpdateChainPreviewLandingPlan {
            coeff_gain: cached,
            remembered_gain: cached,
            needs_measurement: false,
        };
    }

    // An old boost was measured against a different chain. Retain only
    // attenuation while the new whole-track measurement is pending, unless
    // audition's fast estimate predicted a landing for these very settings
    // (V2): that is not a leftover, so it applies, boost included. Either
    // way the measurement is still pending.
    let gain = provisional
        .filter(|g| g.is_finite() && *g > 0.0)
        .unwrap_or(current_live_gain.min(1.0));
    UpdateChainPreviewLandingPlan {
        coeff_gain: gain,
        remembered_gain: gain,
        needs_measurement: true,
    }
}

/// Hash of the `MasteringSettings` fields that affect the export
/// landing gain. Uses serde_json for ergonomic correctness — every
/// f32 / enum / Option boundary is handled by serde without bespoke
/// bit-twiddling — at ~50–100 μs per call vs the ~20 ms measurement
/// the cache prevents, the hash cost is negligible.
///
/// Two fields are STRIPPED before hashing so they don't bust the
/// cache when they change without affecting the landing gain:
///
///   * `volume_match` — the measurement always runs with VM off
///     (see `export_landing_gain_lin_for_preview`), so toggling VM
///     in the UI doesn't invalidate the cached value.
///   * `source_lufs_integrated` — affects the VM cap downstream of
///     the chain measurement but not the measurement itself. Stripped
///     so analysis updates (which inject this field) don't bust the
///     cache.
fn option_f32_is_finite(value: Option<f32>) -> bool {
    value.is_none_or(f32::is_finite)
}

fn source_profile_is_finite(profile: SourceProfile) -> bool {
    [
        profile.spectral_6.sub,
        profile.spectral_6.low,
        profile.spectral_6.low_mid,
        profile.spectral_6.mid,
        profile.spectral_6.presence,
        profile.spectral_6.air,
        profile.dynamic_range_p95_p10_db,
        profile.dynamic_range_lu,
        profile.stereo_width,
    ]
    .into_iter()
    .all(f32::is_finite)
        && option_f32_is_finite(profile.stereo_correlation)
}

fn album_plan_is_finite(plan: &AlbumPlan) -> bool {
    plan.intensity.is_finite()
        && plan
            .tracks
            .iter()
            .all(|track| track.arc_lufs_offset_db.is_finite() && track.intensity_scale.is_finite())
        && plan
            .transitions
            .iter()
            .all(|transition| transition.duration_seconds.is_finite())
}

fn settings_landing_values_are_finite(settings: &MasteringSettings) -> bool {
    [
        settings.intensity,
        settings.eq_sub_db,
        settings.eq_low_db,
        settings.eq_low_mid_db,
        settings.eq_mid_db,
        settings.eq_high_mid_db,
        settings.eq_high_db,
        settings.eq_sparkle_db,
        settings.input_gain_db,
        settings.output_gain_db,
    ]
    .into_iter()
    .all(f32::is_finite)
        && settings.album.as_ref().is_none_or(album_plan_is_finite)
        && option_f32_is_finite(settings.advanced.lufs_offset_db)
        && settings
            .advanced
            .gain_staging_resolved
            .is_none_or(|g| g.level_in_db.is_finite() && g.limiter_drive_db.is_finite())
        && option_f32_is_finite(settings.advanced.ceiling_dbtp)
        && option_f32_is_finite(settings.advanced.width)
        && option_f32_is_finite(settings.advanced.warmth)
        && option_f32_is_finite(settings.advanced.presence_air)
        && option_f32_is_finite(settings.advanced.compression_density)
        && option_f32_is_finite(settings.advanced.compression_low_threshold_db)
        && option_f32_is_finite(settings.advanced.compression_low_ratio)
        && option_f32_is_finite(settings.advanced.compression_low_attack_ms)
        && option_f32_is_finite(settings.advanced.compression_low_release_ms)
        && option_f32_is_finite(settings.advanced.compression_mid_threshold_db)
        && option_f32_is_finite(settings.advanced.compression_mid_ratio)
        && option_f32_is_finite(settings.advanced.compression_mid_attack_ms)
        && option_f32_is_finite(settings.advanced.compression_mid_release_ms)
        && option_f32_is_finite(settings.advanced.compression_high_threshold_db)
        && option_f32_is_finite(settings.advanced.compression_high_ratio)
        && option_f32_is_finite(settings.advanced.compression_high_attack_ms)
        && option_f32_is_finite(settings.advanced.compression_high_release_ms)
        && option_f32_is_finite(settings.advanced.adaptive_strength)
        && settings
            .advanced
            .source_profile
            .is_none_or(source_profile_is_finite)
        && settings
            .advanced
            .smart_match
            .as_ref()
            .is_none_or(smart_match_is_finite)
}

/// Smart Match values serialize into the landing hash; a non-finite one would
/// serialize as `null` and could collide with another state, so treat it like
/// any other non-finite setting: always measure.
fn smart_match_is_finite(state: &crate::types::SmartMatchSettings) -> bool {
    state.amount.is_finite()
        && state.reference.as_ref().is_none_or(|r| {
            let s = r.spectral_6;
            [s.sub, s.low, s.low_mid, s.mid, s.presence, s.air]
                .into_iter()
                .all(f32::is_finite)
        })
}

fn settings_landing_hash(settings: &MasteringSettings) -> LandingSettingsHash {
    use std::hash::{Hash, Hasher};
    let mut to_hash = settings.clone();
    to_hash.volume_match = false;
    to_hash.source_lufs_integrated = None;
    if !settings_landing_values_are_finite(&to_hash) {
        return LandingSettingsHash::AlwaysMiss;
    }
    let Ok(json) = serde_json::to_string(&to_hash) else {
        return LandingSettingsHash::AlwaysMiss;
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    json.hash(&mut hasher);
    // Auto gain staging's resolved gains are `serde(skip)`, so the JSON above
    // cannot see them; they change the chain, so they must change the key
    // (plan Slice 2 cache invariant). Absent, the hash is exactly as before.
    if let Some(g) = to_hash.advanced.gain_staging_resolved {
        g.level_in_db.to_bits().hash(&mut hasher);
        g.limiter_drive_db.to_bits().hash(&mut hasher);
    }
    LandingSettingsHash::Stable(hasher.finish())
}

#[cfg(test)]
fn export_landing_gain_lin_for_preview(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
) -> Result<f32, String> {
    crate::engine::preview_landing(samples, sample_rate, channels, settings)
        .map(|landing| landing.gain_lin)
        .map_err(|e| e.to_string())
}

/// Synchronous reference helper. Production uses the cache and background
/// preview worker; this survives only for
/// the `live_preview_coeffs` test composition helper.
#[cfg(test)]
fn apply_preview_volume_match_gain(
    coeffs: &mut crate::dsp::ChainCoeffs,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
) {
    if !settings.volume_match {
        return;
    }
    if let Ok(gain) =
        crate::engine::preview_volume_match_gain(samples, sample_rate, channels, settings)
    {
        if gain.is_finite() && gain > 0.0 {
            coeffs.volume_match_gain_lin = gain;
        }
    }
}

/// Cache-only by construction: this command-thread path has no PCM to render.
fn apply_preview_volume_match_gain_cached(
    coeffs: &mut crate::dsp::ChainCoeffs,
    cache: &PreviewLandingCache,
    settings: &MasteringSettings,
    remembered_gain: &mut f32,
) {
    if settings.volume_match {
        // An edit must not remove established attenuation while its worker
        // measures. Never carry a boost into unmeasured settings. The live
        // source crossfades this coefficient update just like other edits.
        coeffs.volume_match_gain_lin = cache.get(settings).unwrap_or_else(|| {
            if remembered_gain.is_finite() && *remembered_gain > 0.0 {
                remembered_gain.min(1.0)
            } else {
                1.0
            }
        });
        *remembered_gain = coeffs.volume_match_gain_lin;
    } else {
        coeffs.volume_match_gain_lin = 1.0;
    }
}

#[derive(Clone)]
struct PreviewWorkRequest {
    settings: MasteringSettings,
    generation: u64,
    track_epoch: u64,
    landing_enabled: bool,
    device_rate: u32,
    /// Auto gain staging: resolve these settings first (Slice 5). `settings`
    /// then carry the pending gains the chain plays meanwhile (rule 8).
    gain_staging: Option<GainStagingWork>,
}

/// Auto gain staging work for the preview worker: the settings to resolve,
/// and the track analysis's level when audition has it (the fast estimate
/// uses it rather than measuring the song again).
#[derive(Clone, Debug, PartialEq)]
struct GainStagingWork {
    key: gain_staging_live::Key,
    analysis: Option<crate::analysis::SourceLevel>,
}

/// The line after a worker result: only the live generation's resolution
/// changes it; a superseded one is discarded (Slice 5).
fn worker_readout(
    current: Option<AutoGainStagingReadout>,
    generation: u64,
    live_generation: u64,
    outcome: Option<GainStagingOutcome>,
) -> Option<AutoGainStagingReadout> {
    if generation != live_generation {
        return current;
    }
    match outcome {
        Some(GainStagingOutcome::Estimated(estimate, _)) => Some(estimate.estimated_readout()),
        Some(GainStagingOutcome::Resolved(entry)) => Some(entry.exact.readout()),
        Some(GainStagingOutcome::Inert) => Some(AutoGainStagingReadout::Unusable),
        None => current,
    }
}

/// What the worker learned about auto gain staging for its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
enum GainStagingOutcome {
    /// Slice 8: the fast estimate audition plays until the exact result,
    /// with the landing it predicts when `Preview LUFS` lands audition (V2).
    Estimated(crate::gain_staging::Resolution, Option<f32>),
    Resolved(gain_staging_live::LiveEntry),
    /// No usable measurement: the feature is inert for this song.
    Inert,
}

/// Source lifetime is independent of Original/Mastered playback generations.
/// Reuse an in-flight measurement on the same PCM, with one latest pending edit.
struct PreviewWorkerGate {
    epoch: u64,
    in_flight: bool,
    active: Option<PreviewWorkRequest>,
    pending: Option<PreviewWorkRequest>,
    cancelled: Arc<AtomicBool>,
    budget: Arc<AtomicBool>,
}

impl Default for PreviewWorkerGate {
    fn default() -> Self {
        // One heavy preview worker across source and output-device lifetimes.
        Self {
            epoch: 0,
            in_flight: false,
            active: None,
            pending: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            budget: preview_worker_budget(),
        }
    }
}

impl Drop for PreviewWorkerGate {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

struct PreviewWorkerPermit(Arc<AtomicBool>);
impl PreviewWorkerPermit {
    fn acquire(budget: &Arc<AtomicBool>) -> Option<Self> {
        budget
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self(budget.clone()))
    }
}
impl Drop for PreviewWorkerPermit {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl PreviewWorkerGate {
    fn begin_playback(&mut self, source_changed: bool) {
        self.pending = None;
        if source_changed {
            self.cancelled.store(true, Ordering::Relaxed);
            self.cancelled = Arc::new(AtomicBool::new(false));
            // Device changes recreate AudioThreadState while detached workers
            // may still finish. Never reuse their source epoch in a new state.
            static NEXT_SOURCE_EPOCH: AtomicU64 = AtomicU64::new(1);
            self.epoch = NEXT_SOURCE_EPOCH.fetch_add(1, Ordering::Relaxed);
            self.in_flight = false;
            self.active = None;
        }
    }
}

impl PreviewWorkerGate {
    /// Auto gain staging: an in-flight resolution for other settings is
    /// superseded. Cancel it, so its result is discarded (Slice 5).
    fn cancel_superseded_gain_staging(&self, requested: Option<&gain_staging_live::Key>) {
        if self
            .active
            .as_ref()
            .and_then(|active| active.gain_staging.as_ref())
            .is_some_and(|active| Some(&active.key) != requested)
        {
            self.cancelled.store(true, Ordering::Relaxed);
        }
    }

    fn cancel_obsolete_response(&self, rate: u32, requested: &MasteringSettings) {
        if self.active.as_ref().is_some_and(|active| {
            !preparation_cache::same_response(rate, &active.settings, requested)
        }) {
            self.cancelled.store(true, Ordering::Relaxed);
        }
    }
}

fn preview_measurement_needed(
    landing: &PreviewLandingCache,
    vm: &PreviewLandingCache,
    settings: &MasteringSettings,
    landing_enabled: bool,
) -> bool {
    (landing_enabled && landing.get(settings).is_none())
        || (settings.volume_match && vm.get(settings).is_none())
}

fn pending_can_use_preview_result(
    pending: &PreviewWorkRequest,
    measured: &MasteringSettings,
    live_generation: u64,
) -> bool {
    pending.generation == live_generation
        && matches!(
            (settings_landing_hash(&pending.settings), settings_landing_hash(measured)),
            (LandingSettingsHash::Stable(a), LandingSettingsHash::Stable(b)) if a == b
        )
}

/// The landing (file gain, device correction) the worker has just measured
/// for the estimate's chain, when the settled settings build that very chain.
///
/// With priority Clean the worker measures the estimate chain's real landing
/// before the exact search. When the exact result keeps the estimate's gains
/// (their drives are within the refine threshold), the settled chain has the
/// same coefficients, target and ceiling, so measuring it again reads every
/// sample of the song a second time to arrive at the same two numbers. Any
/// difference in the settings (the exact result replaced the gains) and the
/// settled chain is measured for itself, as before.
fn landing_measured_for(
    estimate_landing: Option<(MasteringSettings, (f32, f32))>,
    settled: &MasteringSettings,
) -> Option<(f32, f32)> {
    estimate_landing
        .filter(|(measured_for, _)| matching_landing_settings(measured_for, settled))
        .map(|(_, landing)| landing)
}

/// One worker per current track, with latest-pending settings. Volume Match is
/// returned first so a cold toggle need not wait for whole-track landing.
fn try_spawn_lufs_preview_worker(
    decoded_cache: Option<&DecodedCacheEntry>,
    request: PreviewWorkRequest,
    command_tx: &Sender<AudioCommand>,
    budget: &Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
) -> bool {
    let Some(entry) = decoded_cache else {
        return false;
    };
    let Some(permit) = PreviewWorkerPermit::acquire(budget) else {
        return false;
    };
    // Even the eight-second VM window belongs on the worker: at 768 kHz,
    // copying it here would allocate 49 MB on the audio command thread.
    let pcm = entry.pcm.clone();
    let canonical_path = entry.canonical_path.clone();
    let mtime = entry.mtime;
    let command_tx = command_tx.clone();
    std::thread::Builder::new()
        .name("lufs-preview-landing".into())
        .spawn(move || {
            // The job's last message is built here and sent by
            // `finish_preview_work`, after the permit is released.
            let report_tx = command_tx.clone();
            let last = (move || -> AudioCommand {
                let PreviewWorkRequest {
                    mut settings,
                    generation,
                    track_epoch,
                    landing_enabled,
                    device_rate,
                    gain_staging: gain_staging_key,
                } = request;
                if cancelled.load(Ordering::Relaxed) {
                    return AudioCommand::PreviewLandingReady {
                        track_epoch,
                        generation,
                        settings,
                        gain: None,
                        device_gain: None,
                        error: None,
                        vm_gain: None,
                        finished: true,
                        gain_staging: None,
                    };
                }
                // Auto gain staging (Slice 5): resolve on this worker before the
                // Volume Match and landing measurements, which then measure the
                // chain with the resolved gains.
                let mut gain_staging = None;
                // The estimate chain's real landing, once measured, with the
                // settings it was measured for (see `landing_measured_for`).
                let mut estimate_landing = None;
                // Whether audition already plays a fast estimate of these
                // settings (see `hold_for_level` below).
                let mut played_estimate = false;
                if let Some(GainStagingWork { key, analysis }) = gain_staging_key {
                    // Slice 8: with priority Clean, a fast estimate first, played
                    // at once (it may raise the drive: it is for these very
                    // settings and passed F1), then the exact resolution, which
                    // replaces it only when the two differ by the refine
                    // threshold or more. Reach target has no estimate: audition
                    // stays pending (rule 8 as written) until the exact result.
                    let mut estimate = None;
                    if gain_staging_live::lookup(&key).is_none() {
                        match gain_staging_live::estimate(
                            &key, &pcm, &settings, analysis, &cancelled,
                        ) {
                            Ok(Some(found)) if !cancelled.load(Ordering::Relaxed) => {
                                let crate::gain_staging::Estimate {
                                    resolution: found,
                                    landing_gain_lin,
                                } = found;
                                let mut playing = settings.clone();
                                playing.advanced.gain_staging_resolved = Some(found.gains);
                                // V2: Volume Match for the chain the estimate
                                // plays, measured now (an eight-second window),
                                // so audition is matched from the start and
                                // nothing steps when the exact result agrees.
                                // A gain for these very settings is not a
                                // leftover (rule 8).
                                let vm_gain = playing
                                    .volume_match
                                    .then(|| {
                                        crate::engine::preview_volume_match_gain(
                                            &pcm.samples,
                                            pcm.sample_rate,
                                            pcm.channels,
                                            &playing,
                                        )
                                        .unwrap_or(1.0)
                                    })
                                    .filter(|_| !cancelled.load(Ordering::Relaxed));
                                // V2: with `Preview LUFS` on it plays at once with
                                // the landing it predicts (not a measurement), ...
                                let _ = command_tx.send(AudioCommand::PreviewLandingReady {
                                    track_epoch,
                                    generation,
                                    settings: playing.clone(),
                                    gain: None,
                                    device_gain: None,
                                    error: None,
                                    vm_gain,
                                    finished: false,
                                    gain_staging: Some(GainStagingOutcome::Estimated(
                                        found,
                                        landing_enabled.then_some(landing_gain_lin),
                                    )),
                                });
                                // ... then its chain's real landing, measured
                                // before the exact search so it always reaches
                                // the audio thread before the exact result (it
                                // renders the whole song again: about 6.5 s
                                // after the estimate on the 4-minute reference
                                // song, release build). When the exact result
                                // keeps these gains, settle then reuses this
                                // measurement: no step.
                                if landing_enabled && !cancelled.load(Ordering::Relaxed) {
                                    let measured = preparation_cache::measure_for_device(
                                        &pcm,
                                        &playing,
                                        device_rate,
                                        &cancelled,
                                    );
                                    let error = measured
                                        .as_ref()
                                        .err()
                                        .map(ToString::to_string)
                                        .filter(|_| !cancelled.load(Ordering::Relaxed));
                                    let measured = measured
                                        .ok()
                                        .filter(|_| !cancelled.load(Ordering::Relaxed));
                                    estimate_landing = measured
                                        .as_ref()
                                        .map(|m| (playing.clone(), (m.file_gain, m.device_gain)));
                                    let _ = command_tx.send(AudioCommand::PreviewLandingReady {
                                        track_epoch,
                                        generation,
                                        settings: playing,
                                        gain: measured.as_ref().map(|m| m.file_gain),
                                        device_gain: measured.as_ref().map(|m| m.device_gain),
                                        error,
                                        vm_gain: None,
                                        finished: false,
                                        gain_staging: None,
                                    });
                                }
                                estimate = Some(found);
                                played_estimate = true;
                            }
                            Ok(_) => {}
                            // A failed estimate only means audition waits for the
                            // exact result, as before Slice 8.
                            Err(_) => {}
                        }
                    }
                    match gain_staging_live::resolve_cached(
                        &key,
                        &pcm,
                        &settings,
                        estimate.as_ref(),
                        &cancelled,
                    ) {
                        Ok(Some(entry)) => {
                            settings.advanced.gain_staging_resolved = Some(entry.audition);
                            gain_staging = Some(GainStagingOutcome::Resolved(entry));
                        }
                        Ok(None) => {
                            settings.advanced.gain_staging_resolved = None;
                            gain_staging = Some(GainStagingOutcome::Inert);
                        }
                        Err(error) => {
                            // A superseded resolution is discarded: nothing
                            // reaches the caches or the chain.
                            let cancelled_now = cancelled.load(Ordering::Relaxed);
                            return AudioCommand::PreviewLandingReady {
                                track_epoch,
                                generation,
                                settings,
                                gain: None,
                                device_gain: None,
                                error: (!cancelled_now)
                                    .then(|| format!("auto gain staging: {error}")),
                                vm_gain: None,
                                finished: true,
                                gain_staging: None,
                            };
                        }
                    }
                }
                let gain_staging = gain_staging.filter(|_| !cancelled.load(Ordering::Relaxed));
                let vm_gain = crate::engine::preview_volume_match_gain(
                    &pcm.samples,
                    pcm.sample_rate,
                    pcm.channels,
                    &settings,
                )
                .unwrap_or(1.0);
                let early = AudioCommand::PreviewLandingReady {
                    track_epoch,
                    generation,
                    settings: settings.clone(),
                    gain: None,
                    device_gain: None,
                    error: None,
                    vm_gain: (!cancelled.load(Ordering::Relaxed)).then_some(vm_gain),
                    finished: !landing_enabled,
                    gain_staging,
                };
                if !landing_enabled {
                    return early;
                }
                // With `Preview LUFS` on, an exact result that no estimate has
                // been playing (Reach target has none; Clean has none when the
                // resolution was already in the cache) is held until its own
                // level is measured, and the two reach the audio thread in
                // one message. Sent at once, the new gains played for the
                // seconds of that measurement with only the attenuating part
                // of the previous chain's level: a second change, at a level
                // that was neither the old sound nor the new one. Until the
                // one message, audition keeps the chain it was playing and
                // the line keeps reading "Measuring" (rule 8). With an
                // estimate playing, the exact result goes out at once as
                // before: its level was predicted, then measured, for it.
                let hold_for_level = !played_estimate
                    && matches!(gain_staging, Some(GainStagingOutcome::Resolved(_)));
                if !hold_for_level {
                    let _ = command_tx.send(early);
                }
                if !cancelled.load(Ordering::Relaxed) {
                    let measured = match landing_measured_for(estimate_landing.take(), &settings) {
                        Some((file_gain, device_gain)) => Ok(preparation_cache::DeviceLanding {
                            file_gain,
                            device_gain,
                        }),
                        None => preparation_cache::measure_for_device(
                            &pcm,
                            &settings,
                            device_rate,
                            &cancelled,
                        ),
                    };
                    let error = measured
                        .as_ref()
                        .err()
                        .map(ToString::to_string)
                        .filter(|_| !cancelled.load(Ordering::Relaxed));
                    let measured = measured.ok();
                    let gain = measured.as_ref().map(|result| result.file_gain);
                    if let Some(gain) = gain {
                        if !cancelled.load(Ordering::Relaxed) {
                            if let Ok(mut cache) = prepared_preview().lock() {
                                cache.result = Some((
                                    canonical_path,
                                    mtime,
                                    settings.clone(),
                                    gain,
                                    pcm.sample_rate,
                                ));
                            }
                        }
                    }
                    AudioCommand::PreviewLandingReady {
                        track_epoch,
                        generation,
                        settings,
                        gain: gain.filter(|_| !cancelled.load(Ordering::Relaxed)),
                        device_gain: measured
                            .map(|result| result.device_gain)
                            .filter(|_| !cancelled.load(Ordering::Relaxed)),
                        error,
                        // Held: Volume Match for this chain arrives with it.
                        vm_gain: hold_for_level
                            .then_some(vm_gain)
                            .filter(|_| !cancelled.load(Ordering::Relaxed)),
                        finished: true,
                        gain_staging: gain_staging.filter(|_| !cancelled.load(Ordering::Relaxed)),
                    }
                } else {
                    // Cancellation can arrive immediately after the early VM
                    // message. Always release the logical job as well as its permit.
                    AudioCommand::PreviewLandingReady {
                        track_epoch,
                        generation,
                        settings,
                        gain: None,
                        device_gain: None,
                        error: None,
                        vm_gain: None,
                        finished: true,
                        gain_staging: None,
                    }
                }
            })();
            finish_preview_work(permit, || {
                let _ = report_tx.send(last);
            });
        })
        .is_ok()
}

/// The end of a preview-worker job: release the permit, then report. The
/// audio thread starts the next queued job the moment it hears "finished",
/// and that needs the permit; told first, it could find the permit still
/// held and leave the song waiting for the next 50 ms tick (the 2026-12-08
/// review's `rob-1`).
fn finish_preview_work(permit: PreviewWorkerPermit, report: impl FnOnce()) {
    drop(permit);
    report();
}

fn publish_preview_coeffs(s: &mut AudioThreadState, settings: &MasteringSettings, generation: u64) {
    if s.playback_error.is_some() {
        s.landing_pending = false;
        return;
    }
    if s.live_coeffs_tx.is_some() {
        // What the chain applies from now on; a later pending value holds or
        // falls from here (rule 8).
        s.song.live_gain_staging_applied = settings.active_gain_staging();
    }
    let mut coeffs = crate::dsp::ChainCoeffs::from_settings(s.live_sample_rate, settings);
    apply_preview_volume_match_gain_cached(
        &mut coeffs,
        &s.song.vm_gain_cache,
        settings,
        &mut s.song.live_vm_gain_lin,
    );
    let provisional = ProvisionalLanding::for_settings(s.song.provisional_landing, settings);
    let landing = update_chain_preview_landing_plan(
        &s.song.landing_gain_cache,
        settings,
        s.live_preview_lufs_landing,
        s.live_landing_gain_lin,
        provisional.map(|p| p.file_gain),
    );
    coeffs.export_landing_gain_lin = landing.coeff_gain;
    s.live_landing_gain_lin = landing.remembered_gain;
    let device = update_chain_preview_landing_plan(
        &s.song.device_gain_cache,
        settings,
        s.live_preview_lufs_landing,
        s.live_device_correction_lin,
        provisional.map(|p| p.device_gain),
    );
    s.live_device_correction_lin = device.remembered_gain;
    s.landing_pending = landing.needs_measurement
        || device.needs_measurement
        || (settings.volume_match && s.song.vm_gain_cache.get(settings).is_none());
    if let Some(tx) = &s.live_coeffs_tx {
        debug_assert_eq!(generation, s.live_coeff_generation);
        // Early VM and final landing can publish within one settings generation.
        // Distinct tokens prevent an earlier output from acknowledging the final
        // coefficients just because their logical settings generation matches.
        s.live_coeff_revision = s.live_coeff_revision.wrapping_add(1).max(1);
        let (landing, volume_match) = (device.coeff_gain, coeffs.volume_match_gain_lin);
        coeffs.volume_match_gain_lin = 1.;
        let raw_changed = s.live_raw_coeffs.as_ref() != Some(&coeffs);
        if raw_changed {
            s.live_raw_revision = s.live_raw_revision.wrapping_add(1).max(1);
            s.live_raw_coeffs = Some(coeffs);
        }
        if let Some(mailbox) = &s.live_gain_mailbox {
            mailbox.publish(gain_stage::GainPlan {
                revision: s.live_coeff_revision,
                raw_revision: s.live_raw_revision,
                landing,
                volume_match,
            });
        }
        if raw_changed {
            let _ = tx.send(LiveCoeffUpdate {
                generation: s.live_raw_revision,
                coeffs,
            });
        }
    }
}

fn queue_preview_work(
    s: &mut AudioThreadState,
    mut request: PreviewWorkRequest,
    tx: &Sender<AudioCommand>,
) {
    // Auto gain staging: a resolution made meanwhile (by an earlier worker or
    // the readout command) applies at once. Only once the source owns its
    // coefficient channel; during a play the worker reuses it instead.
    if s.live_coeffs_tx.is_some() {
        if let Some(hit) = request
            .gain_staging
            .as_ref()
            .and_then(|work| gain_staging_live::try_lookup(&work.key))
        {
            request.settings.advanced.gain_staging_resolved = Some(hit.audition);
            request.gain_staging = None;
            if request.generation == s.live_coeff_generation {
                s.song.live_gain_staging_readout = Some(hit.exact.readout());
                publish_preview_coeffs(s, &request.settings, request.generation);
            }
        }
    }
    seed_prepared_preview(s, &request.settings);
    s.preview_work
        .cancel_superseded_gain_staging(request.gain_staging.as_ref().map(|work| &work.key));
    s.preview_work
        .cancel_obsolete_response(s.live_sample_rate, &request.settings);
    if !(request.gain_staging.is_some()
        || preview_measurement_needed(
            &s.song.device_gain_cache,
            &s.song.vm_gain_cache,
            &request.settings,
            request.landing_enabled,
        )
        || (request.landing_enabled && s.song.landing_gain_cache.get(&request.settings).is_none()))
    {
        s.preview_work.pending = None;
        publish_preview_coeffs(s, &request.settings, request.generation);
    } else if s.preview_work.in_flight {
        s.preview_work.pending = Some(request);
    } else if try_spawn_lufs_preview_worker(
        s.decoded_cache.as_ref(),
        request.clone(),
        tx,
        &s.preview_work.budget,
        s.preview_work.cancelled.clone(),
    ) {
        s.preview_work.in_flight = true;
        s.preview_work.active = Some(request);
        s.preview_work.pending = None;
    } else {
        // A cancelled old-source worker may still be releasing its resources.
        // Keep only the current request; the existing 50 ms tick retries it.
        s.preview_work.pending = Some(request);
    }
}

/// Cache-less variant of the audio thread's UpdateChain coefficient
/// build. The audio thread itself routes through `PreviewLandingCache`
/// now (see the `UpdateChain` branch in `process_audio_command`), but
/// this helper is preserved for tests that want to exercise the raw
/// chain-coefficient + landing-gain composition without setting up a
/// full cache + AudioThreadState.
#[cfg(test)]
fn live_preview_coeffs(
    sample_rate: u32,
    channels: u16,
    samples: &[f32],
    settings: &MasteringSettings,
    preview_lufs_landing: bool,
) -> Result<crate::dsp::ChainCoeffs, String> {
    let mut coeffs = crate::dsp::ChainCoeffs::from_settings(sample_rate, settings);
    apply_preview_volume_match_gain(&mut coeffs, samples, sample_rate, channels, settings);
    if preview_lufs_landing {
        coeffs.export_landing_gain_lin =
            export_landing_gain_lin_for_preview(samples, sample_rate, channels, settings)?;
    }
    Ok(coeffs)
}

/// Resolve PCM for `path` via the three-tier cache hierarchy used by
/// `handle_play` / `handle_play_master`:
///
///   1. Local AudioThreadState `decoded_cache` (currently-playing PCM).
///      Matches the Original/Mastered toggle case where the user is
///      replaying the same track — zero cost.
///   2. Shared `prewarm_cache` populated off the audio thread by
///      `prewarm_decode` (Tauri command, runs on tokio's blocking
///      pool). Hits when the user selected the track in the UI and
///      prewarm finished before they clicked Play / Mastered.
///   3. Fresh `decode_full` — synchronous on the audio thread, the
///      cold case prewarm exists to avoid. 1-2 s for long WAVs.
///
/// Returns the resolved PCM or an error string suitable for forwarding
/// through the caller's `Result<(), String>` reply path.
fn resolve_pcm_with_caches(
    state: Option<&AudioThreadState>,
    prewarm_cache: &SharedDecodedCache,
    path: &Path,
    canonical: &Path,
    mtime: Option<std::time::SystemTime>,
) -> Result<PlaybackPcm, String> {
    // Tier 1: local same-track cache (no lock, fastest path).
    if let Some(p) = decode_cache_lookup(
        state.and_then(|s| s.decoded_cache.as_ref()),
        canonical,
        mtime,
    ) {
        return Ok(p);
    }
    // Tier 2: shared prewarm cache. Briefly locked for the lookup; if
    // the lock is contended the prewarm task is mid-write and we fall
    // through to fresh decode (rare, acceptable — the next play_master
    // would hit the now-populated shared cache).
    {
        let guard = prewarm_cache
            .lock()
            .map_err(|e| format!("prewarm cache lock: {e}"))?;
        if let Some(p) = decode_cache_lookup(guard.as_ref(), canonical, mtime) {
            return Ok(p);
        }
    }
    // Tier 3: cold path. Decode synchronously.
    let decoded = crate::decode::decode_full(path).map_err(|e| format!("{e}"))?;
    if decoded.samples.is_empty() {
        return Err("no samples decoded for playback".to_string());
    }
    Ok(decoded.into())
}

fn issue_play_request_epoch(epoch: &AtomicU64) -> u64 {
    epoch.fetch_add(1, Ordering::AcqRel).wrapping_add(1)
}

fn cancel_play_request_epoch(epoch: &AtomicU64, request_epoch: u64) {
    let _ = epoch.compare_exchange(
        request_epoch,
        request_epoch.wrapping_add(1),
        Ordering::AcqRel,
        Ordering::Acquire,
    );
}

fn cancel_any_play_request_epoch(epoch: &AtomicU64) {
    epoch.fetch_add(1, Ordering::AcqRel);
}

fn ensure_play_request_current(epoch: &AtomicU64, request_epoch: u64) -> Result<(), String> {
    if epoch.load(Ordering::Acquire) == request_epoch {
        Ok(())
    } else {
        Err("play request cancelled".to_string())
    }
}

/// True for commands that change which track is loaded into the audio
/// thread. UpdateChain coalescing MUST NOT cross these — a stale
/// UpdateChain queued before a track switch would otherwise apply old
/// settings to the new master once the coalescer reorders it after the
/// barrier (Codex review, the playback-boundary bug).
fn is_playback_barrier(cmd: &AudioCommand) -> bool {
    matches!(
        cmd,
        AudioCommand::Play { .. }
            | AudioCommand::PlayMaster { .. }
            | AudioCommand::SetOutputDevice { .. }
            | AudioCommand::Stop
    )
}

/// Coalesce a buffered batch of audio commands into the sequence the
/// audio thread should actually dispatch.
///
/// The audio command loop drains every command currently waiting on the
/// channel before processing, so a knob-spam burst typically arrives
/// as multiple UpdateChains alongside one or two latency-sensitive
/// commands (Seek / Pause / Resume). Inside each "segment" — a stretch
/// of buffered commands bounded by `is_playback_barrier` — the
/// coalescer keeps the LATEST UpdateChain and drops the older
/// intermediates (their payloads are stale; the user has already moved
/// past them). Non-UpdateChain commands retain their submission order
/// within the segment, with the surviving UpdateChain dispatched LAST
/// so live playback ends up reflecting the freshest settings.
///
/// **Playback-barrier semantic.** Play / PlayMaster / Stop split the
/// buffer into segments. UpdateChains never cross a barrier: a stale
/// pre-barrier UpdateChain applies to the OLD track (or harmlessly
/// drops into a soon-to-be-replaced live_coeffs_tx), and a fresh
/// post-barrier UpdateChain applies to the NEW track. Without this
/// split the reorder rule "non-UpdateChain first, latest UpdateChain
/// last" would carry stale pre-switch settings across the boundary and
/// apply them to the wrong track.
///
/// Pause / Resume / Seek / SetLoop are NOT barriers — they don't
/// change the loaded track, so UpdateChains can safely coalesce across
/// them.
///
/// Empty input yields an empty vec.
fn coalesced_command_sequence(buffered: Vec<AudioCommand>) -> Vec<AudioCommand> {
    let mut result: Vec<AudioCommand> = Vec::with_capacity(buffered.len());
    let mut segment_in_order: Vec<AudioCommand> = Vec::new();
    let mut segment_latest_update: Option<AudioCommand> = None;

    for cmd in buffered {
        if is_playback_barrier(&cmd) {
            // Flush current segment, then the barrier itself. The
            // barrier MUST stay between the segments to preserve
            // submission-time ordering relative to other commands.
            result.append(&mut segment_in_order);
            if let Some(c) = segment_latest_update.take() {
                result.push(c);
            }
            result.push(cmd);
        } else if matches!(cmd, AudioCommand::UpdateChain { .. }) {
            segment_latest_update = Some(cmd);
        } else {
            segment_in_order.push(cmd);
        }
    }

    // Flush trailing segment (everything after the last barrier, or the
    // entire buffer if no barriers were present).
    result.extend(segment_in_order);
    if let Some(c) = segment_latest_update {
        result.push(c);
    }

    result
}

/// True when the landing-gain cache must be cleared before processing
/// a new play_master / play call. The cache is scoped to the
/// currently-loaded decoded PCM, so it goes stale on:
///   * canonical-path change (different track),
///   * mtime change (same path but the file was re-saved or replaced),
///   * no prior cache entry (first load — empty cache anyway, but
///     the predicate returns `true` so callers don't have to special-case).
fn should_invalidate_landing_cache(
    prior_entry: Option<&DecodedCacheEntry>,
    new_canonical: &Path,
    new_mtime: Option<std::time::SystemTime>,
) -> bool {
    match prior_entry {
        Some(entry) => entry.canonical_path != new_canonical || entry.mtime != new_mtime,
        None => true,
    }
}

/// Dispatch a single audio command. Returns `true` when Shutdown is
/// received so the caller can break the loop. Extracted from the
/// original inline match so the command loop can buffer + coalesce
/// queued commands before dispatching (see `audio_thread` for the
/// drain pattern).
#[allow(clippy::too_many_arguments)]
fn process_audio_command(
    cmd: AudioCommand,
    state: &mut Option<AudioThreadState>,
    pending_loop_region: &mut Option<LoopRegion>,
    selected_output_device_name: &Arc<RwLock<Option<String>>>,
    prewarm_cache: &SharedDecodedCache,
    play_request_epoch: &Arc<AtomicU64>,
    command_tx: &Sender<AudioCommand>,
    profile_store: &Arc<crate::profile_store::SourceProfileStore>,
) -> bool {
    match cmd {
        AudioCommand::Play {
            request_epoch,
            track_id,
            path,
            start_position_sec,
            reply,
        } => {
            let outcome =
                ensure_play_request_current(play_request_epoch, request_epoch).and_then(|_| {
                    handle_play(
                        state,
                        pending_loop_region,
                        track_id,
                        &path,
                        start_position_sec,
                        selected_output_device_name,
                        prewarm_cache,
                        play_request_epoch,
                        request_epoch,
                    )
                });
            let _ = reply.send(outcome);
        }
        AudioCommand::PlayMaster {
            request_epoch,
            track_id,
            path,
            settings,
            start_position_sec,
            preview_lufs_landing,
            album,
            encoding,
            reply,
        } => {
            let outcome =
                ensure_play_request_current(play_request_epoch, request_epoch).and_then(|_| {
                    handle_play_master(
                        state,
                        pending_loop_region,
                        track_id,
                        &path,
                        &settings,
                        start_position_sec,
                        preview_lufs_landing,
                        album,
                        false,
                        encoding,
                        selected_output_device_name,
                        prewarm_cache,
                        play_request_epoch,
                        request_epoch,
                        command_tx,
                        profile_store,
                    )
                });
            let _ = reply.send(outcome);
        }
        AudioCommand::UpdateChain {
            mut settings,
            preview_lufs_landing,
            album,
            encoding,
        } => {
            if let Some(s) = state.as_ref() {
                settings = output_route::preview_settings(&settings, s.live_sample_rate, encoding);
            }
            // Converters have a fixed rate. Rebuild from the cached PCM with
            // the same playhead/fade rules; never briefly resume a paused edit.
            let rate_edit = state.as_ref().and_then(|s| {
                if s.live_coeffs_tx.is_none()
                    || s.live_file_rate == settings.effective_sample_rate(s.live_sample_rate)
                {
                    return None;
                }
                Some((
                    s.current_track.clone()?,
                    s.decoded_cache.as_ref()?.canonical_path.clone(),
                    s.sink.get_pos().as_secs_f64(),
                    s.sink.is_paused(),
                ))
            });
            if let Some((track, path, position, paused)) = rate_edit {
                let epoch = play_request_epoch.load(Ordering::Acquire);
                let outcome = handle_play_master(
                    state,
                    pending_loop_region,
                    track,
                    &path,
                    &settings,
                    position,
                    preview_lufs_landing,
                    album,
                    paused,
                    encoding,
                    selected_output_device_name,
                    prewarm_cache,
                    play_request_epoch,
                    epoch,
                    command_tx,
                    profile_store,
                );
                if let (Some(s), Err(error)) = (state.as_mut(), outcome) {
                    s.fail_playback(format!("Playback rate change failed: {error}"));
                }
                return false;
            }
            if let Some(s) = state.as_mut() {
                // B2: the settings-only live path carries no track id, so resolve
                // the backend-owned adaptive profile via the currently-loaded
                // track. Read fresh from the store so a late-arriving analysis is
                // picked up by the next live edit. Refresh `live_album` from THIS
                // edit's mode so a Track<->Album switch mid-audition resolves
                // correctly immediately, rather than reusing the flag cached at
                // the last play_master (album mode stays byte-flat / non-adaptive).
                s.live_album = album;
                let cached = s.current_track.as_ref().and_then(|t| profile_store.get(t));
                let cached_deep = s
                    .current_track
                    .as_ref()
                    .and_then(|t| profile_store.get_deep(t));
                let cached_stand_down = s
                    .current_track
                    .as_ref()
                    .and_then(|t| profile_store.get_stand_down(t));
                crate::profile_store::apply_resolved_profile(&mut settings, cached, s.live_album);
                crate::profile_store::apply_resolved_confidence(
                    &mut settings,
                    cached_deep.clone(),
                    s.live_album,
                );
                crate::profile_store::apply_resolved_compression_guards(
                    &mut settings,
                    cached_deep,
                    cached_stand_down,
                    s.live_album,
                );
                // Auto gain staging (Slice 5): a verified resolution, or level
                // in now with the drive held while the worker resolves. The
                // analysed level counts only for the file version that is
                // loaded.
                let analysis = s.current_track.as_ref().and_then(|t| {
                    analysed_level(
                        profile_store,
                        t,
                        s.decoded_cache
                            .as_ref()
                            .map(|e| (e.canonical_path.as_path(), e.mtime)),
                    )
                });
                let gain_plan = gain_staging_live::plan(
                    &settings,
                    s.live_album,
                    analysis,
                    s.decoded_cache
                        .as_ref()
                        .map(|e| (e.canonical_path.as_path(), e.mtime)),
                    s.song.live_gain_staging_applied,
                );
                s.song.live_gain_staging_readout =
                    gain_staging_live::apply(&gain_plan, &mut settings);
                let generation = s.live_coeff_generation.wrapping_add(1);
                s.live_coeff_generation = generation;
                s.live_preview_lufs_landing = preview_lufs_landing;
                if s.live_coeffs_tx.is_some() {
                    publish_preview_coeffs(s, &settings, generation);
                    let request = PreviewWorkRequest {
                        settings,
                        generation,
                        track_epoch: s.preview_work.epoch,
                        landing_enabled: preview_lufs_landing,
                        device_rate: s._output_config.sample_rate().0,
                        gain_staging: gain_plan.key().map(|key| GainStagingWork { key, analysis }),
                    };
                    queue_preview_work(s, request, command_tx);
                }
            }
        }
        AudioCommand::PreviewLandingReady {
            track_epoch,
            generation,
            settings,
            gain,
            device_gain,
            error,
            vm_gain,
            finished,
            gain_staging,
        } => {
            if let Some(s) = state.as_mut() {
                // A stale-track result must neither poison caches nor release
                // the slot held by a worker for the current track.
                if track_epoch == s.preview_work.epoch {
                    // Auto gain staging: only the live generation's resolution
                    // changes what plays; a superseded one is discarded.
                    s.song.live_gain_staging_readout = worker_readout(
                        s.song.live_gain_staging_readout,
                        generation,
                        s.live_coeff_generation,
                        gain_staging,
                    );
                    // V2: the estimate's predicted landing, for the settings
                    // it plays only, until their real landing arrives.
                    if let Some(GainStagingOutcome::Estimated(_, Some(gain))) = gain_staging {
                        s.song.provisional_landing = ProvisionalLanding::new(&settings, gain);
                    }
                    if let Some(error) = error {
                        if generation == s.live_coeff_generation
                            || s.preview_work.pending.as_ref().is_some_and(|pending| {
                                pending_can_use_preview_result(
                                    pending,
                                    &settings,
                                    s.live_coeff_generation,
                                )
                            })
                        {
                            s.fail_playback(format!("Preview device protection failed: {error}"));
                            return false;
                        }
                    }
                    if let Some(gain) = gain {
                        s.song.landing_gain_cache.insert(&settings, gain);
                    }
                    if let Some(gain) = device_gain {
                        s.song.device_gain_cache.insert(&settings, gain);
                    }
                    if let Some(gain) = vm_gain {
                        s.song.vm_gain_cache.insert(&settings, gain);
                    }
                    if generation == s.live_coeff_generation {
                        publish_preview_coeffs(s, &settings, generation);
                    } else if let Some(pending) = s.preview_work.pending.clone() {
                        // A VM toggle changes generation but not measured DSP.
                        // Promote the early VM result without waiting for landing.
                        if pending_can_use_preview_result(
                            &pending,
                            &settings,
                            s.live_coeff_generation,
                        ) {
                            publish_preview_coeffs(s, &pending.settings, pending.generation);
                        }
                    }
                    if finished {
                        s.preview_work.in_flight = false;
                        s.preview_work.active = None;
                        s.preview_work.cancelled = Arc::new(AtomicBool::new(false));
                        if let Some(pending) = s.preview_work.pending.take() {
                            if drain_clears_landing_pending(
                                pending.generation,
                                s.live_coeff_generation,
                            ) {
                                publish_preview_coeffs(s, &pending.settings, pending.generation);
                                queue_preview_work(s, pending, command_tx);
                            }
                        }
                    }
                }
            }
        }
        AudioCommand::SetOutputDevice { device_name, reply } => {
            let outcome = read_selected_output_device_name(selected_output_device_name).and_then(
                |current_device_name| {
                    if current_device_name != device_name {
                        return Ok(());
                    }
                    AudioThreadState::open(device_name.as_deref(), 44_100).map(|new_state| {
                        if let Some(s) = state.as_mut() {
                            s.sink.stop();
                        }
                        *state = Some(new_state);
                    })
                },
            );
            let _ = reply.send(outcome);
        }
        #[cfg(any(feature = "app-runner", test))]
        AudioCommand::MarkDeviceLost => {
            if let Some(s) = state.as_mut() {
                if s.current_track.is_some() {
                    if mark_device_lost_applies(s.last_play_completed_at, std::time::Instant::now())
                    {
                        s.sink.pause();
                        s.device_lost = true;
                        s.landing_pending = false;
                    } else {
                        // The freeze the detector saw predates a play that
                        // has since completed (e.g. a cold-decode
                        // Original<->Mastered swap held the audio thread
                        // past the stall window). Pausing now would stop the
                        // sink that play just started. Skip, and bump the
                        // generation so the detector re-arms fresh — a
                        // genuinely dead device re-fires one stall window
                        // later and the mark then applies.
                        s.play_generation = s.play_generation.wrapping_add(1);
                        // Logged by the TICK thread via the snapshot mirror —
                        // no diagnostics file I/O on the audio thread.
                        s.device_loss_skips = s.device_loss_skips.wrapping_add(1);
                    }
                }
            }
        }
        AudioCommand::ClearDeviceLost => {
            // Dismiss on the FE banner: clear ONLY the latch — the sink stays
            // paused and Play/space resumes it. Adding a sink.play() here
            // would regress the owner-observed F7b behavior. The invariant
            // ("tick after dismiss doesn't revive the banner") is pinned by
            // useTrackMaster.integration.test.tsx; there is no Rust-side pin
            // because the handler needs a live output device to construct.
            if let Some(s) = state.as_mut() {
                s.device_lost = false;
            }
        }
        AudioCommand::Pause => {
            if let Some(s) = state.as_ref() {
                s.sink.pause();
            }
        }
        AudioCommand::Resume => {
            if let Some(s) = state.as_mut() {
                s.device_lost = false;
                s.sink.play();
            }
        }
        AudioCommand::Stop => {
            if let Some(s) = state.as_mut() {
                s.sink.stop();
                s.current_track = None;
                s.device_lost = false;
                // Nothing is audible — there is no landing window to report.
                // Without this, a stop mid-measurement leaks a stale
                // "landing loudness…" note onto the next/idle state.
                s.landing_pending = false;
                // Nothing is loaded — there is no timeline the region can
                // refer to. The frontend pairs every stop with a
                // set_loop_region(null), but that clear is a separate IPC
                // message that can race (or be lost); disarming here keeps
                // a stale region from outliving the track it was set on.
                s.loop_region = None;
            }
        }
        AudioCommand::Seek {
            position_sec,
            reply,
        } => {
            let outcome = match state.as_ref() {
                Some(s) => s
                    .sink
                    .try_seek(Duration::from_secs_f64(position_sec.max(0.0)))
                    .map_err(|e| e.to_string()),
                None => Err("no track loaded".to_string()),
            };
            let _ = reply.send(outcome);
        }
        AudioCommand::SetLoop(region) => {
            let filtered = region.filter(|r| r.end_sec > r.start_sec);
            match state.as_mut() {
                Some(s) => s.loop_region = filtered,
                // Cold thread — no play has ever created the state. Buffer
                // the armed region so the first play installs it; dropping
                // it here silently broke "arm loop, then press Play" on a
                // fresh launch (2026-07-06 audit).
                None => *pending_loop_region = filtered,
            }
        }
        AudioCommand::Shutdown => return true,
    }
    false
}

fn audio_thread(
    rx: mpsc::Receiver<AudioCommand>,
    command_tx: Sender<AudioCommand>,
    snapshot: Arc<RwLock<PlaybackSnapshot>>,
    selected_output_device_name: Arc<RwLock<Option<String>>>,
    prewarm_cache: SharedDecodedCache,
    play_request_epoch: Arc<AtomicU64>,
    profile_store: Arc<crate::profile_store::SourceProfileStore>,
) {
    let mut state: Option<AudioThreadState> = None;
    // A loop region armed before the first-ever play (state still None) is
    // buffered here and installed by the play that creates the state.
    let mut pending_loop_region: Option<LoopRegion> = None;
    loop {
        // Wait for at least one command (50 ms tick matches the prior
        // poll cadence so loop-region / snapshot housekeeping below
        // still runs every ~50 ms even when no commands arrive).
        let first_cmd: Option<AudioCommand> = match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };

        let mut shutdown_requested = false;

        if let Some(first) = first_cmd {
            // Drain any additional immediately-available commands so
            // we can coalesce UpdateChain dispatches in front of
            // latency-sensitive commands like Seek / Pause / Resume.
            //
            // Each UpdateChain costs ~20 ms even after the 8 s preview
            // window perf fix (full chain over the window + BS.1770
            // measurement when Export LUFS preview is on). Knob spam
            // can pile 5-10 of these into the queue, and any one of
            // them sitting in front of a Seek delays the seek-reply
            // past the frontend's 2 s timeout (Dan: "audio seek reply
            // timeout" toast; Codex pinpointed this loop as the
            // bottleneck).
            //
            // Strategy: pull every command currently in the queue,
            // separate the LATEST UpdateChain from everything else,
            // process the in-order non-UpdateChain commands FIRST
            // (so seeks land immediately), then process the single
            // coalesced UpdateChain last (so live playback ends up at
            // the freshest settings rather than an intermediate
            // state). Intermediate UpdateChains are dropped — the
            // user has already moved past them, their coefficient
            // payloads are obsolete.
            let mut buffered: Vec<AudioCommand> = Vec::with_capacity(4);
            buffered.push(first);
            while let Ok(more) = rx.try_recv() {
                buffered.push(more);
            }

            let sequenced = coalesced_command_sequence(buffered);
            for c in sequenced {
                if process_audio_command(
                    c,
                    &mut state,
                    &mut pending_loop_region,
                    &selected_output_device_name,
                    &prewarm_cache,
                    &play_request_epoch,
                    &command_tx,
                    &profile_store,
                ) {
                    shutdown_requested = true;
                }
            }
        }

        if shutdown_requested {
            break;
        }

        if let Some(s) = state.as_mut() {
            s.observe_source_failure();
            if s.stream_failed.swap(false, Ordering::Acquire) {
                s.sink.pause();
                s.device_lost = true;
                crate::diagnostics::error("Native output stream failed; playback paused");
            }
            if !s.preview_work.in_flight {
                if let Some(request) = s.preview_work.pending.take() {
                    queue_preview_work(s, request, &command_tx);
                }
            }
        }

        // Loop enforcement: an armed region confines the playhead. Crossing
        // the end wraps to start, and a playhead BEFORE the region snaps
        // forward into it (owner smoke F1 — clicking past the region already
        // snapped back in, clicking before it played straight through; the
        // asymmetry read as "loop won't happen"). ~50 ms poll latency is
        // acceptable for region listening.
        if let Some(s) = state.as_ref() {
            if let Some(region) = s.loop_region {
                let pos = s.sink.get_pos().as_secs_f64();
                if let Some(target_sec) =
                    loop_seek_target(pos, &region).filter(|_| s.playback_error.is_none())
                {
                    let _ = s.sink.try_seek(Duration::from_secs_f64(target_sec));
                }
            }
        }

        let next_snap = match state.as_mut() {
            Some(s) if s.current_track.is_some() => {
                // Atomic swap consumes the "peak since last tick" and resets
                // the slot to 0 in one step — the writer (MasteringSource) and
                // reader can't race to drop a sample's peak. NaN-poisoned bits
                // (which the source-side guard already filters) would only
                // surface as a one-tick anomaly here, never persistent state.
                let swap_peak_dbfs = |a: &Arc<AtomicU32>| -> f32 {
                    let linear = f32::from_bits(a.swap(0, Ordering::Relaxed));
                    if linear.is_finite() {
                        linear_to_dbfs(linear)
                    } else {
                        SILENCE_DBFS
                    }
                };
                let peak_dbfs = swap_peak_dbfs(&s.peak_linear);
                let peak_left_dbfs = swap_peak_dbfs(&s.peak_left_linear);
                let peak_right_dbfs = swap_peak_dbfs(&s.peak_right_linear);
                // Phase 12.2 — per-band GR snapshot conversion. Atomics hold
                // |reduction_db| * 100 as u32; 0 = no reduction. Convert to
                // negative dB (reduction direction); 0 maps to SILENCE_DBFS
                // so the UI's GR meter reads as idle when nothing is fighting
                // the compressor.
                let gr_u = |a: &Arc<AtomicU32>| a.swap(0, Ordering::Relaxed);
                let to_gr_db = |u: u32| -> f32 {
                    if u == 0 {
                        SILENCE_DBFS
                    } else {
                        -(u as f32) / 100.0
                    }
                };
                let to_lufs = |raw: i32| -> f32 {
                    if raw == i32::MIN {
                        SILENCE_DBFS
                    } else {
                        (raw as f32) / 100.0
                    }
                };
                let lufs_momentary = to_lufs(s.lufs_x100.load(Ordering::Relaxed));
                let lufs_integrated = to_lufs(s.integrated_lufs_x100.load(Ordering::Relaxed));
                let is_playing = !s.device_lost && !s.sink.is_paused() && !s.sink.empty();
                // L4b — run the FFT analyzer over the ring's current
                // contents. When idle / paused / playing Original (no
                // MasteringSource pushing), the ring still holds the
                // last batch of samples but the FFT reads them as
                // stale; we return the floor instead so the EQ
                // panel's bars decay to silence rather than freezing.
                let spectrum_db = if is_playing {
                    s.spectrum_analyzer.compute(&s.spectrum_ring)
                } else {
                    SpectrumAnalyzer::silent()
                };
                PlaybackSnapshot {
                    track_id: s.current_track.clone(),
                    position_sec: s.sink.get_pos().as_secs_f64(),
                    is_playing,
                    is_loaded: s.playback_error.is_none(),
                    peak_dbfs,
                    peak_left_dbfs,
                    peak_right_dbfs,
                    gr_low_db: to_gr_db(gr_u(&s.gr_low)),
                    gr_mid_db: to_gr_db(gr_u(&s.gr_mid)),
                    gr_high_db: to_gr_db(gr_u(&s.gr_high)),
                    lufs_momentary,
                    lufs_integrated,
                    spectrum_db,
                    landing_pending: s.landing_pending,
                    auto_gain_staging: if s.current_track.is_some() && s.live_coeffs_tx.is_some() {
                        s.song.live_gain_staging_readout
                    } else {
                        None
                    },
                    requested_output_revision: if s.live_coeffs_tx.is_some() {
                        s.live_coeff_revision
                    } else {
                        0
                    },
                    applied_output_revision: s
                        .applied_coeff_revision
                        .as_ref()
                        .map_or(0, |r| r.load(Ordering::Acquire)),
                    device_lost: s.device_lost,
                    playback_error: s.playback_error.clone(),
                    loop_active: s.loop_region.is_some(),
                    play_generation: s.play_generation,
                    device_loss_skips: s.device_loss_skips,
                }
            }
            _ => PlaybackSnapshot::default(),
        };
        // Recover a poisoned snapshot lock instead of silently skipping the
        // update — PlaybackSnapshot is plain data, so a panic elsewhere must not
        // freeze the frontend on stale state.
        let mut w = snapshot
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *w = next_snap;
    }
}

/// The seek offset to apply when (re)starting playback at a saved playhead
/// (e.g. an Original<->Mastered switch passing the prior position). Returns
/// `None` — start from 0 — for any non-positive or non-finite request, so a bad
/// position can never seek backwards or panic `Duration::from_secs_f64`. For any
/// finite `> 0.0` value this is identical to the previous inline guard.
fn seek_target(start_position_sec: f64) -> Option<Duration> {
    (start_position_sec.is_finite() && start_position_sec > 0.0)
        .then(|| Duration::from_secs_f64(start_position_sec))
}

/// F4 (owner smoke): the seek target for the incoming sink of a mid-play
/// Original<->Mastered swap. The frontend estimates the playhead BEFORE the
/// IPC hop, and the outgoing sink keeps advancing while the swap command
/// runs — seeking the incoming sink to the raw estimate lands BEHIND the
/// audible position, so the timeline visibly/audibly runs backwards ("jumps
/// backward in time / stutters"). Floor the request at the outgoing sink's
/// current position. Fresh (non-swap) plays must NOT use this: an explicit
/// play-from-position request has to be honored exactly.
fn effective_swap_start_position(requested_sec: f64, outgoing_sink_pos_sec: f64) -> f64 {
    if !outgoing_sink_pos_sec.is_finite() {
        return requested_sec;
    }
    if !requested_sec.is_finite() {
        return outgoing_sink_pos_sec;
    }
    requested_sec.max(outgoing_sink_pos_sec)
}

/// The single decision point for where a play command starts the incoming
/// sink. Both `handle_play` and `handle_play_master` MUST resolve their start
/// position through this function — the F4 floor applies only to swaps, and
/// hand-inlining the branch is how the whole suite stays green while either
/// arm regresses (2026-07-06 audit).
///
/// - Non-swap plays are honored exactly (an explicit play-from-position or
///   play-from-zero request must not inherit the old sink's position).
/// - Swaps floor at the outgoing sink's position (F4 — it kept advancing
///   while the command ran; seeking behind it runs the timeline backwards).
/// - Swaps with an armed loop trust the outgoing sink outright and confine
///   through `loop_seek_target`: a wrap legitimately moves the sink BACKWARD,
///   so the F4 `max()` would pick the stale pre-wrap FE estimate and replay
///   the region tail on an Original<->Mastered flip near the wrap.
fn start_position_for_play(
    is_swap: bool,
    requested_sec: f64,
    outgoing_sink_pos_sec: f64,
    loop_region: Option<&LoopRegion>,
) -> f64 {
    if !is_swap {
        return requested_sec;
    }
    match loop_region {
        Some(region) => {
            let base = if outgoing_sink_pos_sec.is_finite() {
                outgoing_sink_pos_sec
            } else {
                requested_sec
            };
            loop_seek_target(base, region).unwrap_or(base)
        }
        None => effective_swap_start_position(requested_sec, outgoing_sink_pos_sec),
    }
}

trait PlaybackSink {
    fn try_seek_position(&self, offset: Duration);
    fn play_from_current_position(&self);
}

impl PlaybackSink for rodio::Sink {
    fn try_seek_position(&self, offset: Duration) {
        let _ = self.try_seek(offset);
    }

    fn play_from_current_position(&self) {
        self.play();
    }
}

fn play_sink_from_start_position(sink: &impl PlaybackSink, start_position_sec: f64) {
    if let Some(offset) = seek_target(start_position_sec) {
        sink.try_seek_position(offset);
    }
    sink.play_from_current_position();
}

/// L10 — build the swap fade envelope for an incoming source.
///
/// `is_swap` is true only for a mid-play Original<->Mastered toggle (same track,
/// already audible). A swap is a true crossfade: the incoming source fades in
/// with NO silent lead while the outgoing one fades out over the same window
/// (the old sink is detached and drains concurrently, so overlap is already
/// how the machinery works). The original L10 design inserted a one-fade
/// silent lead-in between the two, which the owner heard as a "whoosh /
/// backing up" dip on every A/B toggle (2026-07-08) — the switch is the
/// product's hero interaction, so the dip had to go. Overlapping is safe
/// here precisely because both sources are the SAME track at the same
/// position: linear crossfade of correlated signals sums to ~unity (an
/// equal-power curve would bump correlated audio ~+3 dB mid-fade).
/// A fresh play gets no audible ramp (`0/0`) so the track's start is
/// untouched. Either way the source carries `fade_out_trigger` so a *later*
/// toggle can fade *it* out.
fn build_swap_fade(
    sample_rate: u32,
    is_swap: bool,
    fade_out_trigger: Arc<AtomicBool>,
) -> crate::sources::FadeEnvelope {
    let frames = crate::sources::swap_fade_frames(sample_rate);
    let (lead_in, fade_in) = if is_swap { (0, frames) } else { (0, 0) };
    crate::sources::FadeEnvelope::new(lead_in, fade_in, frames, fade_out_trigger)
}

fn rebuild_spectrum_analyzer_for_playback(analyzer: &mut SpectrumAnalyzer, sample_rate: u32) {
    *analyzer = SpectrumAnalyzer::new(sample_rate);
}

/// D5 hostile-IPC hardening: whether an armed loop region survives an
/// incoming play request. The frontend does send `set_loop_region(null)`
/// on every track switch, but that clear is a separate fire-and-forget
/// IPC message racing the play on the async runtime — so the audio
/// thread disarms a stale region itself whenever the play targets a
/// DIFFERENT track than the loaded one (the region was authored against
/// the outgoing track's timeline). Same-track requests keep the region
/// (loop must survive an Original<->Mastered swap), and an unloaded
/// player keeps it too ("arm the loop, then press Play" arrives as
/// SetLoop before Play with nothing loaded).
fn loop_region_survives_play(current_track: Option<&TrackId>, incoming: &TrackId) -> bool {
    match current_track {
        Some(current) => current == incoming,
        None => true,
    }
}

/// F1 (owner smoke): where the loop tick must seek, if anywhere. An armed
/// region CONFINES the playhead: at/past the end wraps to start (existing
/// behavior — this is also what snapped a click PAST the region back in),
/// and before the start snaps forward into the region (new — previously a
/// playhead before the region played straight through, an asymmetry the
/// owner read as "loop won't happen until it reaches the region").
fn loop_seek_target(pos_sec: f64, region: &LoopRegion) -> Option<f64> {
    if !pos_sec.is_finite() {
        return None;
    }
    let start = region.start_sec.max(0.0);
    if pos_sec >= region.end_sec || pos_sec < start {
        Some(start)
    } else {
        None
    }
}

/// A loop armed while the audio-thread state didn't exist yet (before the
/// first-ever play of the process) is buffered by `SetLoop`; the next play
/// installs it here. A region already on the state wins — the buffer is only
/// meaningful before the first state creation, and it is consumed either way
/// so a stale pre-first-play arm can never resurface later.
fn install_pending_loop_region(
    state_loop_region: &mut Option<LoopRegion>,
    pending: &mut Option<LoopRegion>,
) {
    if let Some(region) = pending.take() {
        if state_loop_region.is_none() {
            *state_loop_region = Some(region);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_play(
    state: &mut Option<AudioThreadState>,
    pending_loop_region: &mut Option<LoopRegion>,
    track_id: TrackId,
    path: &Path,
    start_position_sec: f64,
    selected_output_device_name: &Arc<RwLock<Option<String>>>,
    prewarm_cache: &SharedDecodedCache,
    play_request_epoch: &AtomicU64,
    request_epoch: u64,
) -> Result<(), String> {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mtime = std::fs::metadata(&canonical)
        .ok()
        .and_then(|m| m.modified().ok());
    let pcm = resolve_pcm_with_caches(state.as_ref(), prewarm_cache, path, &canonical, mtime)?;
    ensure_play_request_current(play_request_epoch, request_epoch)?;

    // Track change. The decoded_cache write a few lines below makes the next
    // play_master see this song as already loaded, so it will not forget the
    // previous song itself: the same step it uses runs here (F13).
    let cache_stale = enter_source(state, &canonical, mtime);

    if state.is_none() {
        let selected = read_selected_output_device_name(selected_output_device_name)?;
        *state = Some(AudioThreadState::open(
            selected.as_deref(),
            pcm.sample_rate,
        )?);
    }
    let s = state.as_mut().expect("state just inserted");
    // A loop armed before the first-ever play was buffered by SetLoop (the
    // thread state didn't exist yet); install it so Play honors the armed UI.
    install_pending_loop_region(&mut s.loop_region, pending_loop_region);
    // L10 — a mid-play Original<->Mastered toggle on the SAME track is a "swap":
    // fade the outgoing source out (it ends, and its detached sink drains) and
    // fade the incoming one in. A fresh play / track switch hard-stops as before.
    let is_swap =
        s.current_track.as_ref() == Some(&track_id) && !s.sink.empty() && !s.sink.is_paused();
    if is_swap {
        s.live_fade_out.store(true, Ordering::Relaxed);
    } else {
        s.sink.stop();
    }
    if !loop_region_survives_play(s.current_track.as_ref(), &track_id) {
        s.loop_region = None;
    }
    s.decoded_cache = Some(DecodedCacheEntry {
        canonical_path: canonical,
        mtime,
        pcm: pcm.clone(),
    });

    s.peak_linear.store(0, Ordering::Relaxed);
    s.peak_left_linear.store(0, Ordering::Relaxed);
    s.peak_right_linear.store(0, Ordering::Relaxed);
    s.gr_low.store(0, Ordering::Relaxed);
    s.gr_mid.store(0, Ordering::Relaxed);
    s.gr_high.store(0, Ordering::Relaxed);
    s.lufs_x100.store(i32::MIN, Ordering::Relaxed);
    s.integrated_lufs_x100.store(i32::MIN, Ordering::Relaxed);
    let device_rate = s._output_config.sample_rate().0;
    rebuild_spectrum_analyzer_for_playback(&mut s.spectrum_analyzer, device_rate);

    let sample_rate = pcm.sample_rate;
    // L10 — the incoming source carries its own fade-out trigger so the *next*
    // toggle can fade it out; on a swap it also fades in behind a silent lead-in.
    let new_fade_out = Arc::new(AtomicBool::new(false));
    let fade = build_swap_fade(device_rate, is_swap, new_fade_out.clone());
    let mut source = MeteredPcmSource::new(
        pcm.samples,
        pcm.channels,
        sample_rate,
        s.peak_linear.clone(),
        s.peak_left_linear.clone(),
        s.peak_right_linear.clone(),
        s.lufs_x100.clone(),
        s.integrated_lufs_x100.clone(),
        s.spectrum_ring.clone(),
    );
    let meters = source.take_meter_slots();
    let source = crate::quality_source::QualitySource::new(source, device_rate)?;
    s.source_failure = Some(source.error_slot());
    s.playback_error = None;
    let source = MeteredSource::new(source, meters, fade);

    // F4 — the outgoing sink kept advancing while this command ran; resolve
    // the start through the shared decision point (swap floor + loop-wrap
    // confinement live there, pinned by unit tests).
    let start_position_sec = start_position_for_play(
        is_swap,
        start_position_sec,
        s.sink.get_pos().as_secs_f64(),
        s.loop_region.as_ref(),
    );
    let new_sink = s.handle.sink();
    #[cfg(test)]
    mute_diagnostic_sink(&new_sink);
    new_sink.append(source);
    play_sink_from_start_position(&new_sink, start_position_sec);
    // L10 — swap in the new sink. On a swap, detach the old one so Drop doesn't
    // hard-stop the outgoing source mid-fade; its triggered fade-out ends the
    // source, draining the detached sink. (Non-swap was already stopped above.)
    let old_sink = std::mem::replace(&mut s.sink, new_sink);
    if is_swap {
        old_sink.detach();
    }
    s.live_fade_out = new_fade_out;
    s.current_track = Some(track_id);
    s.device_lost = false;
    s.live_coeffs_tx = None;
    s.applied_coeff_revision = None;
    s.live_gain_mailbox = None;
    s.live_raw_coeffs = None;
    s.live_coeff_generation = s.live_coeff_generation.wrapping_add(1);
    s.live_landing_gain_lin = 1.0;
    s.live_device_correction_lin = 1.0;
    // Original playback has no mastering chain — no landing to wait on.
    s.landing_pending = false;
    s.live_sample_rate = sample_rate;
    s.live_preview_lufs_landing = false;
    s.preview_work.begin_playback(cache_stale);
    s.play_generation = s.play_generation.wrapping_add(1);
    #[cfg(any(feature = "app-runner", test))]
    {
        s.last_play_completed_at = Some(std::time::Instant::now());
    }
    Ok(())
}

/// The track analysis's own level for the file version that is loaded.
/// `None` when the analysis measured another version (a new bounce over the
/// same name): audition then measures the loaded audio itself, exactly as it
/// does while an analysis has not arrived, so a level in, or a "no usable
/// loudness", from the old mix never reaches the new one.
fn analysed_level(
    profile_store: &crate::profile_store::SourceProfileStore,
    track_id: &TrackId,
    loaded: Option<(&Path, Option<std::time::SystemTime>)>,
) -> Option<crate::analysis::SourceLevel> {
    match loaded {
        Some((path, mtime)) => profile_store.get_level_of(track_id, path, mtime),
        None => profile_store.get_level(track_id),
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_play_master(
    state: &mut Option<AudioThreadState>,
    pending_loop_region: &mut Option<LoopRegion>,
    track_id: TrackId,
    path: &Path,
    settings: &MasteringSettings,
    start_position_sec: f64,
    preview_lufs_landing: bool,
    album: bool,
    paused: bool,
    encoding: ExportEncoding,
    selected_output_device_name: &Arc<RwLock<Option<String>>>,
    prewarm_cache: &SharedDecodedCache,
    play_request_epoch: &AtomicU64,
    request_epoch: u64,
    command_tx: &Sender<AudioCommand>,
    profile_store: &Arc<crate::profile_store::SourceProfileStore>,
) -> Result<(), String> {
    // B2: resolve the backend-owned adaptive profile for this track (None in
    // album mode; an FE-supplied profile is honored as an override). The resolved
    // settings drive the chain build AND the preview-landing measurement, so live
    // audition stays WYSIWYG with export.
    let mut settings = settings.clone();
    let cached_deep = profile_store.get_deep(&track_id);
    crate::profile_store::apply_resolved_profile(
        &mut settings,
        profile_store.get(&track_id),
        album,
    );
    crate::profile_store::apply_resolved_confidence(&mut settings, cached_deep.clone(), album);
    crate::profile_store::apply_resolved_compression_guards(
        &mut settings,
        cached_deep,
        profile_store.get_stand_down(&track_id),
        album,
    );
    let settings = &settings;
    // Three-tier PCM resolution (fastest to slowest):
    //   1. Local "currently-playing" cache on AudioThreadState —
    //      same-track replay (Original/Mastered toggle).
    //   2. Shared prewarm cache — populated off the audio thread by
    //      `prewarm_decode` when the user selects a track in the UI.
    //      The 1-2 s freeze on first Mastered click for long WAVs is
    //      what motivates this tier.
    //   3. Fresh `decode_full` — synchronous on the audio thread, the
    //      cold case prewarm exists to avoid.
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mtime = std::fs::metadata(&canonical)
        .ok()
        .and_then(|m| m.modified().ok());
    let pcm = resolve_pcm_with_caches(state.as_ref(), prewarm_cache, path, &canonical, mtime)?;
    ensure_play_request_current(play_request_epoch, request_epoch)?;

    let mut settings = output_route::preview_settings(settings, pcm.sample_rate, encoding);

    // Track change: a new track OR a re-saved file forgets what was learned
    // about the old PCM, which would mis-land the new one and hand it the
    // old song's gains. Same-path replays at the same mtime
    // (Original/Mastered toggle, repeated play_master on the same track)
    // keep it, because the PCM is unchanged.
    let cache_stale = enter_source(state, &canonical, mtime);
    // Auto gain staging (Slice 5): a verified resolution, or level in now
    // with the drive held while the worker resolves (rule 8).
    let analysis = analysed_level(profile_store, &track_id, Some((canonical.as_path(), mtime)));
    let gain_plan = gain_staging_live::plan(
        &settings,
        album,
        analysis,
        Some((canonical.as_path(), mtime)),
        state
            .as_ref()
            .and_then(|s| s.song.live_gain_staging_applied),
    );
    let gain_readout = gain_staging_live::apply(&gain_plan, &mut settings);
    let settings = &settings;

    if state.is_none() {
        let selected = read_selected_output_device_name(selected_output_device_name)?;
        *state = Some(AudioThreadState::open(
            selected.as_deref(),
            pcm.sample_rate,
        )?);
    }
    let s = state.as_mut().expect("state just inserted");
    s.playback_error = None;
    s.source_failure = None;
    s.song.live_gain_staging_readout = gain_readout;
    s.song.live_gain_staging_applied = settings.active_gain_staging();
    // A loop armed before the first-ever play was buffered by SetLoop (the
    // thread state didn't exist yet); install it so Play honors the armed UI.
    install_pending_loop_region(&mut s.loop_region, pending_loop_region);
    // L10 — a mid-play Original<->Mastered toggle on the SAME track is a "swap":
    // fade the outgoing source out (it ends, and its detached sink drains) and
    // fade the incoming one in. A fresh play / track switch hard-stops as before.
    let is_swap =
        s.current_track.as_ref() == Some(&track_id) && !s.sink.empty() && !s.sink.is_paused();
    if is_swap {
        s.live_fade_out.store(true, Ordering::Relaxed);
    } else {
        s.sink.stop();
    }
    if !loop_region_survives_play(s.current_track.as_ref(), &track_id) {
        s.loop_region = None;
    }
    let device_rate = s._output_config.sample_rate().0;
    let file_rate = settings.effective_sample_rate(pcm.sample_rate);
    s.live_sample_rate = pcm.sample_rate;
    s.live_file_rate = file_rate;
    rebuild_spectrum_analyzer_for_playback(&mut s.spectrum_analyzer, device_rate);

    // Update the cache (replace any prior entry — single-slot LRU is fine
    // for the typical "one or two fixtures" Track Master workflow).
    s.decoded_cache = Some(DecodedCacheEntry {
        canonical_path: canonical,
        mtime,
        pcm: pcm.clone(),
    });

    // Reset the peak slot so the meter starts fresh for this playback. Without
    // this, a swap from a prior session would leak its tail peak into the
    // first tick of the new one.
    s.peak_linear.store(0, Ordering::Relaxed);
    s.peak_left_linear.store(0, Ordering::Relaxed);
    s.peak_right_linear.store(0, Ordering::Relaxed);
    s.gr_low.store(0, Ordering::Relaxed);
    s.gr_mid.store(0, Ordering::Relaxed);
    s.gr_high.store(0, Ordering::Relaxed);
    s.lufs_x100.store(i32::MIN, Ordering::Relaxed);
    s.integrated_lufs_x100.store(i32::MIN, Ordering::Relaxed);

    let (coeffs_tx, coeffs_rx) = mpsc::channel::<LiveCoeffUpdate>();
    let gr_slots = crate::dsp::GrSnapshotSlots {
        low: s.gr_low.clone(),
        mid: s.gr_mid.clone(),
        high: s.gr_high.clone(),
    };
    let mut chain = crate::dsp::MasteringChain::new_with_gr_snapshots(
        pcm.sample_rate,
        pcm.channels as usize,
        settings,
        gr_slots,
    );
    s.live_coeff_generation = s.live_coeff_generation.wrapping_add(1);
    let generation = s.live_coeff_generation;
    s.preview_work.begin_playback(cache_stale);
    let track_epoch = s.preview_work.epoch;

    seed_prepared_preview(s, settings);
    let landing_plan = play_master_preview_landing_plan(
        &s.song.landing_gain_cache,
        settings,
        preview_lufs_landing,
    );
    let device_plan =
        play_master_preview_landing_plan(&s.song.device_gain_cache, settings, preview_lufs_landing);
    chain.coeffs.export_landing_gain_lin = landing_plan.initial_gain;
    apply_preview_volume_match_gain_cached(
        &mut chain.coeffs,
        &s.song.vm_gain_cache,
        settings,
        &mut s.song.live_vm_gain_lin,
    );
    s.live_landing_gain_lin = chain.coeffs.export_landing_gain_lin;
    s.live_device_correction_lin = device_plan.initial_gain;
    s.live_preview_lufs_landing = preview_lufs_landing;
    s.landing_pending = landing_plan.needs_measurement
        || device_plan.needs_measurement
        || (settings.volume_match && s.song.vm_gain_cache.get(settings).is_none());
    // The old source may still be fading out. New-play preparation must not
    // publish into its coefficient channel.
    s.live_coeffs_tx = None;
    s.live_gain_mailbox = None;
    queue_preview_work(
        s,
        PreviewWorkRequest {
            settings: settings.clone(),
            generation,
            track_epoch,
            landing_enabled: preview_lufs_landing,
            device_rate,
            gain_staging: gain_plan.key().map(|key| GainStagingWork { key, analysis }),
        },
        command_tx,
    );
    // L10 — the incoming source carries its own fade-out trigger so the *next*
    // toggle can fade it out; on a swap it also fades in behind a silent lead-in.
    let new_fade_out = Arc::new(AtomicBool::new(false));
    let fade = build_swap_fade(device_rate, is_swap, new_fade_out.clone());
    s.live_coeff_revision = s.live_coeff_revision.wrapping_add(1).max(1);
    s.live_raw_revision = s.live_raw_revision.wrapping_add(1).max(1);
    let gains = gain_stage::GainMailbox::new(gain_stage::GainPlan {
        revision: s.live_coeff_revision,
        raw_revision: s.live_raw_revision,
        landing: device_plan.initial_gain,
        volume_match: chain.coeffs.volume_match_gain_lin,
    });
    chain.coeffs.volume_match_gain_lin = 1.;
    s.live_raw_coeffs = Some(chain.coeffs);
    let mastering_source = MasteringSource::new(
        pcm.samples,
        pcm.channels,
        pcm.sample_rate,
        chain,
        coeffs_rx,
        s.peak_linear.clone(),
        s.peak_left_linear.clone(),
        s.peak_right_linear.clone(),
        s.lufs_x100.clone(),
        s.integrated_lufs_x100.clone(),
        s.spectrum_ring.clone(),
    )
    .with_initial_revision(s.live_raw_revision);
    let (mastering_source, failure) = output_route::mastered_source(
        mastering_source,
        file_rate,
        device_rate,
        fade,
        gains.clone(),
    )?;
    s.live_gain_mailbox = Some(gains);
    s.source_failure = Some(failure);
    s.applied_coeff_revision = Some(mastering_source.revision_slot());

    // F4 — same resolution as handle_play: the outgoing sink kept advancing
    // during this command (which can run long on a cold decode); the shared
    // decision point owns the swap floor + loop-wrap confinement.
    let start_position_sec = start_position_for_play(
        is_swap,
        start_position_sec,
        s.sink.get_pos().as_secs_f64(),
        s.loop_region.as_ref(),
    );
    let new_sink = s.handle.sink();
    #[cfg(test)]
    mute_diagnostic_sink(&new_sink);
    if paused {
        new_sink.pause();
    }
    new_sink.append(mastering_source);
    if paused {
        if let Some(position) = seek_target(start_position_sec) {
            new_sink
                .try_seek(position)
                .map_err(|e| format!("paused playback seek: {e}"))?;
        }
    } else {
        play_sink_from_start_position(&new_sink, start_position_sec);
    }
    // L10 — swap in the new sink. On a swap, detach the old one so Drop doesn't
    // hard-stop the outgoing source mid-fade; its triggered fade-out ends the
    // source, draining the detached sink. (Non-swap was already stopped above.)
    let old_sink = std::mem::replace(&mut s.sink, new_sink);
    if is_swap {
        old_sink.detach();
    }
    s.live_fade_out = new_fade_out;
    s.current_track = Some(track_id);
    s.device_lost = false;
    // B2: remember album-ness so the settings-only update_chain path stays flat
    // for album audition without re-sending the flag on every live edit.
    s.live_album = album;
    s.live_coeffs_tx = Some(coeffs_tx);
    s.live_sample_rate = pcm.sample_rate;
    s.live_file_rate = file_rate;
    s.play_generation = s.play_generation.wrapping_add(1);
    #[cfg(any(feature = "app-runner", test))]
    {
        s.last_play_completed_at = Some(std::time::Instant::now());
    }
    Ok(())
}

// ============================================================================
// MeteredPcmSource + MasteringSource live in `crate::sources` — both are
// pub(crate) so this module + its tests construct them; the rest of the
// crate doesn't see them.
// ============================================================================

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{ChainCoeffs, MasteringChain};

    fn playing_device_loss_snapshot(track_id: &str, position_sec: f64) -> PlaybackSnapshot {
        PlaybackSnapshot {
            track_id: Some(TrackId(track_id.to_string())),
            position_sec,
            is_playing: true,
            is_loaded: true,
            ..PlaybackSnapshot::default()
        }
    }

    #[test]
    fn reopened_audio_state_cannot_accept_a_previous_workers_source_epoch() {
        let mut before_device_change = PreviewWorkerGate::default();
        before_device_change.begin_playback(true);
        let mut after_device_change = PreviewWorkerGate::default();
        after_device_change.begin_playback(true);
        assert_ne!(before_device_change.epoch, after_device_change.epoch);
    }

    #[test]
    fn preview_worker_survives_same_source_ab_switches() {
        let mut gate = PreviewWorkerGate::default();
        gate.begin_playback(true);
        let source_epoch = gate.epoch;
        let old_cancel = gate.cancelled.clone();
        gate.in_flight = true;
        for _ in 0..20 {
            gate.begin_playback(false);
            assert_eq!(gate.epoch, source_epoch, "A/B keeps the same PCM lifetime");
            assert!(gate.in_flight, "A/B must not allow a duplicate worker");
            assert!(!old_cancel.load(Ordering::Relaxed));
        }
        gate.begin_playback(true);
        assert_ne!(
            gate.epoch, source_epoch,
            "changed PCM rejects stale results"
        );
        assert!(!gate.in_flight);
        assert!(gate.pending.is_none());
        assert!(old_cancel.load(Ordering::Relaxed));
        assert!(!gate.cancelled.load(Ordering::Relaxed));
        let new_cancel = gate.cancelled.clone();
        drop(gate);
        assert!(
            new_cancel.load(Ordering::Relaxed),
            "device teardown cancels work"
        );
    }

    #[test]
    fn new_processing_cancels_obsolete_preparation_but_target_edits_keep_reusable_work() {
        let mut gate = PreviewWorkerGate::default();
        let settings = settings_with_intensity(0.7);
        gate.active = Some(PreviewWorkRequest {
            settings: settings.clone(),
            generation: 1,
            track_epoch: gate.epoch,
            landing_enabled: true,
            device_rate: 48000,
            gain_staging: None,
        });
        let mut next = settings.clone();
        next.advanced.lufs_offset_db = Some(-23.);
        gate.cancel_obsolete_response(48000, &next);
        assert!(!gate.cancelled.load(Ordering::Relaxed));
        next.volume_match = true;
        gate.cancel_obsolete_response(48000, &next);
        assert!(!gate.cancelled.load(Ordering::Relaxed));
        next.eq_high_db = 2.;
        gate.cancel_obsolete_response(48000, &next);
        assert!(gate.cancelled.load(Ordering::Relaxed));
        assert!(
            gate.active.is_some(),
            "terminal worker message still owns completion"
        );
    }

    #[test]
    fn preview_budget_stays_held_until_the_cancelled_worker_exits() {
        let budget = Arc::new(AtomicBool::new(false));
        let active = PreviewWorkerPermit::acquire(&budget).unwrap();
        for _ in 0..20 {
            let mut source = PreviewWorkerGate::default();
            source.budget = budget.clone();
            source.begin_playback(true);
            // Changing/dropping a source cannot free another worker's permit.
            drop(source);
            assert!(PreviewWorkerPermit::acquire(&budget).is_none());
        }
        drop(active);
        let next = PreviewWorkerPermit::acquire(&budget).expect("next source can start after exit");
        assert!(PreviewWorkerPermit::acquire(&budget).is_none());
        drop(next);
        assert!(!budget.load(Ordering::Acquire));
    }

    #[test]
    fn loop_region_is_disarmed_by_a_track_switch() {
        // D5 hostile-IPC pin: the frontend's set_loop_region(null) races the
        // play command as a separate IPC message, so the audio thread must
        // disarm a stale region on the play itself when the track changes.
        let a = TrackId("track-a".to_string());
        let b = TrackId("track-b".to_string());
        assert!(
            !loop_region_survives_play(Some(&a), &b),
            "a play targeting a different track must disarm the loop region"
        );
    }

    #[test]
    fn loop_region_survives_same_track_replays_and_om_swaps() {
        // Loop must survive an Original<->Mastered swap (same track id) —
        // the region still refers to the same timeline.
        let a = TrackId("track-a".to_string());
        assert!(
            loop_region_survives_play(Some(&a), &a),
            "same-track play (O/M swap, replay) must keep the armed region"
        );
    }

    #[test]
    fn loop_region_survives_play_from_unloaded_state() {
        // "Arm the loop, then press Play": SetLoop arrives while nothing is
        // loaded, so the subsequent play must not clear it. (A stale region
        // can't hide here — Stop disarms the region when it unloads.)
        let b = TrackId("track-b".to_string());
        assert!(
            loop_region_survives_play(None, &b),
            "play from an unloaded player must keep a pre-armed region"
        );
    }

    #[test]
    fn loop_seek_target_confines_the_playhead_to_the_region() {
        let region = LoopRegion {
            start_sec: 10.0,
            end_sec: 20.0,
        };
        // Inside the region: no seek.
        assert_eq!(loop_seek_target(10.0, &region), None);
        assert_eq!(loop_seek_target(15.0, &region), None);
        assert_eq!(loop_seek_target(19.99, &region), None);
        // At/past the end: wrap to start (pre-existing behavior).
        assert_eq!(loop_seek_target(20.0, &region), Some(10.0));
        assert_eq!(loop_seek_target(25.0, &region), Some(10.0));
        // Before the region: snap forward into it (owner smoke F1).
        assert_eq!(loop_seek_target(0.0, &region), Some(10.0));
        assert_eq!(loop_seek_target(9.99, &region), Some(10.0));
        // Junk positions never seek; negative region starts clamp to 0.
        assert_eq!(loop_seek_target(f64::NAN, &region), None);
        let negative_start = LoopRegion {
            start_sec: -2.0,
            end_sec: 5.0,
        };
        assert_eq!(loop_seek_target(6.0, &negative_start), Some(0.0));
    }

    #[test]
    fn swap_start_position_never_seeks_behind_the_outgoing_sink() {
        // Owner smoke F4: the FE captures its playhead estimate before the
        // IPC hop; the outgoing sink keeps advancing while the swap command
        // runs. The incoming sink must start at whichever is further along.
        assert_eq!(effective_swap_start_position(10.0, 10.6), 10.6);
        // An estimate slightly ahead of the sink (extrapolation overshoot)
        // is kept — continuity forward is fine, backwards is the bug.
        assert_eq!(effective_swap_start_position(11.2, 10.6), 11.2);
        // Non-finite inputs fall back to the other side rather than panic.
        assert_eq!(effective_swap_start_position(f64::NAN, 10.6), 10.6);
        assert_eq!(effective_swap_start_position(10.0, f64::NAN), 10.0);
        // A fresh sink at 0 never drags a valid request back to 0.
        assert_eq!(effective_swap_start_position(42.0, 0.0), 42.0);
    }

    #[test]
    fn swap_is_a_true_crossfade_with_no_silent_lead() {
        // Owner finding 2026-07-08: the original swap design put a one-fade
        // silent lead on the incoming source, producing a ~45-65 ms dip to
        // silence on every Original<->Mastered toggle — audible as a
        // "whoosh / backing up" on the product's hero interaction. A swap
        // must now crossfade: incoming gain starts ramping IMMEDIATELY, and
        // the concurrent outgoing fade-out + incoming fade-in must sum to
        // ~unity at every frame (correlated same-track signals, linear law).
        use crate::sources::FrameFade;
        let sr = 48_000u32;
        let frames = crate::sources::swap_fade_frames(sr);

        // Incoming swap envelope: no silent lead — first frame is audible.
        let mut incoming = build_swap_fade(sr, true, Arc::new(AtomicBool::new(false)));
        // Outgoing envelope: a fresh-play source (unity) whose fade-out we
        // trigger, exactly like handle_play does on a swap.
        let out_trigger = Arc::new(AtomicBool::new(true));
        let mut outgoing = build_swap_fade(sr, false, out_trigger);

        let mut first_incoming_gain = None;
        for _ in 0..frames {
            let inc = match incoming.advance_frame() {
                FrameFade::Gain(g) => g,
                FrameFade::End => panic!("incoming source must not end mid-crossfade"),
            };
            let out = match outgoing.advance_frame() {
                FrameFade::Gain(g) => g,
                FrameFade::End => break, // outgoing done — incoming carries on
            };
            first_incoming_gain.get_or_insert(inc);
            let sum = inc + out;
            assert!(
                (0.9..=1.1).contains(&sum),
                "crossfade must sum to ~unity, got {sum} (in {inc} + out {out})"
            );
        }
        let first = first_incoming_gain.expect("crossfade produced frames");
        assert!(
            first > 0.0,
            "incoming swap source must be audible on its FIRST frame (no silent lead), got {first}"
        );
        // A fresh (non-swap) play stays untouched: unity from frame one.
        let mut fresh = build_swap_fade(sr, false, Arc::new(AtomicBool::new(false)));
        assert_eq!(fresh.advance_frame(), FrameFade::Gain(1.0));
    }

    #[test]
    fn start_position_for_play_pins_both_arms_and_the_loop_wrap_case() {
        let region = LoopRegion {
            start_sec: 10.0,
            end_sec: 20.0,
        };
        // Non-swap plays are honored EXACTLY — including requests behind the
        // outgoing sink (explicit play-from-earlier / play-from-zero) and
        // with a loop armed. Applying the floor here is the regression this
        // test exists to catch (2026-07-06 audit).
        assert_eq!(start_position_for_play(false, 3.0, 10.6, None), 3.0);
        assert_eq!(start_position_for_play(false, 0.0, 42.0, None), 0.0);
        assert_eq!(
            start_position_for_play(false, 3.0, 10.6, Some(&region)),
            3.0
        );
        // Swap, no loop: floored at the outgoing position (F4); requests
        // ahead of the sink are kept. Dropping this arm resurrects the
        // owner-smoke backwards-seek stutter.
        assert_eq!(start_position_for_play(true, 10.0, 10.6, None), 10.6);
        assert_eq!(start_position_for_play(true, 11.2, 10.6, None), 11.2);
        // Swap with an armed loop: the outgoing sink is ground truth — a
        // wrap legitimately moved it BACKWARD past the stale FE estimate,
        // so max() would replay the region tail (loop-wrap flip stutter).
        assert_eq!(
            start_position_for_play(true, 19.9, 10.02, Some(&region)),
            10.02
        );
        // ...and a sink at/past the region end confines straight to start
        // instead of double-playing the tail until the next 50 ms tick.
        assert_eq!(
            start_position_for_play(true, 19.0, 20.4, Some(&region)),
            10.0
        );
        // Junk outgoing position falls back to the request, still confined.
        assert_eq!(
            start_position_for_play(true, 25.0, f64::NAN, Some(&region)),
            10.0
        );
    }

    #[test]
    fn seek_target_honors_positive_offsets_and_gates_the_rest() {
        // Playhead preservation on an Original<->Mastered switch sends the prior
        // position as start_position_sec; a positive finite offset must seek there.
        assert_eq!(
            seek_target(2.5),
            Some(Duration::from_secs_f64(2.5)),
            "a positive offset must be honored"
        );
        // Start-from-zero / invalid requests must not seek (and must not panic).
        assert_eq!(seek_target(0.0), None);
        assert_eq!(seek_target(-3.0), None);
        assert_eq!(seek_target(f64::NAN), None);
        assert_eq!(seek_target(f64::INFINITY), None);
    }

    #[test]
    fn device_loss_detector_ignores_advancing_playback() {
        let mut detector = PlaybackDeviceLossDetector::new();
        for i in 0..(DEVICE_LOSS_STALL_TICKS as usize * 2) {
            let snap = playing_device_loss_snapshot("advancing", i as f64 * 0.05);
            assert_eq!(detector.observe(&snap), PlaybackDeviceLossDecision::Healthy);
        }
    }

    #[test]
    fn device_loss_detector_ignores_paused_playback() {
        let mut detector = PlaybackDeviceLossDetector::new();
        let mut snap = playing_device_loss_snapshot("paused", 8.0);
        snap.is_playing = false;
        for _ in 0..(DEVICE_LOSS_STALL_TICKS as usize * 2) {
            assert_eq!(detector.observe(&snap), PlaybackDeviceLossDecision::Healthy);
        }
    }

    #[test]
    fn device_loss_detector_ignores_seek_discontinuities() {
        let mut detector = PlaybackDeviceLossDetector::new();
        let positions = [1.0, 12.0, 3.5, 48.0, 6.0, 71.0, 8.5];
        for position_sec in positions {
            let snap = playing_device_loss_snapshot("seeking", position_sec);
            assert_eq!(detector.observe(&snap), PlaybackDeviceLossDecision::Healthy);
        }
    }

    #[test]
    fn device_loss_detector_ignores_looping_playback() {
        let mut detector = PlaybackDeviceLossDetector::new();
        let mut snap = playing_device_loss_snapshot("looping", 4.0);
        snap.loop_active = true;
        for _ in 0..(DEVICE_LOSS_STALL_TICKS as usize * 2) {
            assert_eq!(detector.observe(&snap), PlaybackDeviceLossDecision::Healthy);
        }
    }

    #[test]
    fn device_loss_detector_fires_once_for_frozen_playing_snapshot() {
        let mut detector = PlaybackDeviceLossDetector::new();
        let snap = playing_device_loss_snapshot("frozen", 11.25);
        assert_eq!(detector.observe(&snap), PlaybackDeviceLossDecision::Healthy);
        for _ in 0..(DEVICE_LOSS_STALL_TICKS - 1) {
            assert_eq!(detector.observe(&snap), PlaybackDeviceLossDecision::Healthy);
        }
        assert_eq!(
            detector.observe(&snap),
            PlaybackDeviceLossDecision::DeviceLost(crate::types::PlaybackDeviceLost {
                track_id: Some(TrackId("frozen".to_string())),
                position_sec: 11.25,
            })
        );
        for _ in 0..3 {
            assert_eq!(
                detector.observe(&snap),
                PlaybackDeviceLossDecision::SuppressStalledTick
            );
        }
    }

    #[test]
    fn device_loss_detector_resets_after_output_device_recovery() {
        let mut detector = PlaybackDeviceLossDetector::new();
        let frozen = playing_device_loss_snapshot("recovered", 2.0);
        assert_eq!(
            detector.observe(&frozen),
            PlaybackDeviceLossDecision::Healthy
        );
        for _ in 0..DEVICE_LOSS_STALL_TICKS {
            let _ = detector.observe(&frozen);
        }
        assert_eq!(
            detector.observe(&PlaybackSnapshot::default()),
            PlaybackDeviceLossDecision::Healthy,
            "set_output_device reopens the stream to an unloaded snapshot"
        );
        for i in 0..(DEVICE_LOSS_STALL_TICKS as usize * 2) {
            let snap = playing_device_loss_snapshot("recovered", 2.0 + i as f64 * 0.05);
            assert_eq!(detector.observe(&snap), PlaybackDeviceLossDecision::Healthy);
        }
    }

    #[test]
    fn device_loss_detector_resets_on_play_generation_bump() {
        // Owner smoke F7: an Original<->Mastered swap freezes the snapshot
        // for the length of the play command (cold decode: 1-2 s). The
        // completed play bumps play_generation; the detector must treat that
        // like a track change and forget the frozen ticks it accumulated.
        let mut detector = PlaybackDeviceLossDetector::new();
        let frozen = playing_device_loss_snapshot("swap", 11.25);
        for _ in 0..(DEVICE_LOSS_STALL_TICKS - 1) {
            assert_eq!(
                detector.observe(&frozen),
                PlaybackDeviceLossDecision::Healthy
            );
        }
        // One tick before firing, the swap completes: same track, same
        // (clamped) position, but a new play generation.
        let mut swapped = playing_device_loss_snapshot("swap", 11.25);
        swapped.play_generation = frozen.play_generation + 1;
        assert_eq!(
            detector.observe(&swapped),
            PlaybackDeviceLossDecision::Healthy,
            "a play-generation bump must reset the frozen-tick count"
        );
        // The stall evidence must restart from zero: another full window of
        // frozen ticks is required before the detector may fire again.
        for _ in 0..(DEVICE_LOSS_STALL_TICKS - 1) {
            assert_eq!(
                detector.observe(&swapped),
                PlaybackDeviceLossDecision::Healthy
            );
        }
        assert!(matches!(
            detector.observe(&swapped),
            PlaybackDeviceLossDecision::DeviceLost(_)
        ));
    }

    #[test]
    fn mark_device_lost_is_skipped_inside_the_play_grace_window() {
        let now = std::time::Instant::now();
        // Drain-order race: PlayMaster ran in the same drain, finishing just
        // before the MarkDeviceLost queued by the tick thread — the mark
        // must not pause the sink that play just started.
        assert!(!mark_device_lost_applies(Some(now), now));
        assert!(!mark_device_lost_applies(
            Some(now - DEVICE_LOSS_MARK_GRACE / 2),
            now
        ));
        // Stale timestamp (no recent play): a real device loss applies.
        assert!(mark_device_lost_applies(
            Some(now - DEVICE_LOSS_MARK_GRACE * 2),
            now
        ));
        // No play ever completed: nothing explains the freeze — applies.
        assert!(mark_device_lost_applies(None, now));
    }

    #[test]
    fn device_loss_event_channel_is_stable() {
        assert_eq!(PLAYBACK_DEVICE_LOST_EVENT, "playback:device-lost");
    }

    #[test]
    fn play_sink_from_start_position_seeks_new_sink_before_play() {
        struct RecordingSink {
            events: Mutex<Vec<&'static str>>,
            seek: Mutex<Option<Duration>>,
        }

        impl PlaybackSink for RecordingSink {
            fn try_seek_position(&self, offset: Duration) {
                self.events.lock().expect("events").push("seek");
                *self.seek.lock().expect("seek") = Some(offset);
            }

            fn play_from_current_position(&self) {
                self.events.lock().expect("events").push("play");
            }
        }

        let sink = RecordingSink {
            events: Mutex::new(Vec::new()),
            seek: Mutex::new(None),
        };

        play_sink_from_start_position(&sink, 2.5);

        assert_eq!(*sink.seek.lock().expect("seek"), seek_target(2.5));
        assert_eq!(
            sink.events.lock().expect("events").as_slice(),
            ["seek", "play"],
            "new live sinks must seek to the preserved playhead before starting"
        );
    }

    #[test]
    fn spectrum_analyzer_rebuild_uses_playback_sample_rate() {
        let mut analyzer = SpectrumAnalyzer::new(44_100);
        assert_eq!(analyzer.sample_rate(), 44_100);

        rebuild_spectrum_analyzer_for_playback(&mut analyzer, 96_000);

        assert_eq!(analyzer.sample_rate(), 96_000);
    }

    pub(super) fn settings_with_intensity(intensity: f32) -> MasteringSettings {
        // Phase A4: with the preset compressor wired in (engaged by
        // default at density 0.5), the live-coeff RMS jump test would
        // see the compressor eat part of the input-gain delta when
        // intensity climbs. The test is grading the live-coeff plumbing,
        // not the compressor, so we explicitly bypass compression here
        // (density 0) to keep the RMS comparison clean.
        let advanced = AdvancedSettings {
            compression_density: Some(0.0),
            ..Default::default()
        };
        MasteringSettings {
            preset: Preset::Universal,
            intensity,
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
            advanced,
        }
    }

    fn sine_signal(frames: usize, sample_rate: u32, channels: u16) -> Vec<f32> {
        sine_signal_at(frames, sample_rate, channels, 1000.0, 0.3)
    }

    fn sine_signal_at(
        frames: usize,
        sample_rate: u32,
        channels: u16,
        freq_hz: f32,
        amp_lin: f32,
    ) -> Vec<f32> {
        let mut samples = Vec::with_capacity(frames * channels as usize);
        let omega = std::f32::consts::TAU * freq_hz / sample_rate as f32;
        for n in 0..frames {
            let v = amp_lin * (omega * n as f32).sin();
            for _ in 0..channels {
                samples.push(v);
            }
        }
        samples
    }

    fn high_band_mismatch_signal(frames: usize, sample_rate: u32, channels: u16) -> Vec<f32> {
        let mut samples = Vec::with_capacity(frames * channels as usize);
        let low_omega = std::f32::consts::TAU * 1000.0 / sample_rate as f32;
        let high_omega = std::f32::consts::TAU * 23_000.0 / sample_rate as f32;
        for n in 0..frames {
            let v = 0.05 * (low_omega * n as f32).sin() + 0.3 * (high_omega * n as f32).sin();
            for _ in 0..channels {
                samples.push(v);
            }
        }
        samples
    }

    fn rms(samples: &[f32]) -> f32 {
        if samples.is_empty() {
            return 0.0;
        }
        let sum_sq: f32 = samples.iter().map(|s| s * s).sum();
        (sum_sq / samples.len() as f32).sqrt()
    }

    #[test]
    fn live_preview_coeffs_apply_export_lufs_landing_gain() {
        let sample_rate = 48_000;
        let channels: u16 = 2;
        let samples = sine_signal(sample_rate as usize * 2, sample_rate, channels);
        let mut settings = settings_with_intensity(1.0);
        settings.delivery_profile = DeliveryProfile::BroadcastEu;

        let coeffs = live_preview_coeffs(sample_rate, channels, &samples, &settings, true)
            .expect("preview coeffs");
        assert!(
            coeffs.export_landing_gain_lin < 1.0,
            "expected live export preview to trim a loud render, got {}",
            coeffs.export_landing_gain_lin
        );

        let mut rendered = samples.clone();
        let mut chain = MasteringChain::new(sample_rate, channels as usize, &settings);
        chain.coeffs.export_landing_gain_lin = coeffs.export_landing_gain_lin;
        chain.process_interleaved(&mut rendered, channels as usize);
        let measured = crate::engine::measure_integrated_lufs(&rendered, sample_rate, channels)
            .expect("measure preview");
        assert!(
            (measured - -23.0).abs() < 0.25,
            "expected preview near -23 LUFS export target, got {measured}"
        );

        let raw_coeffs = live_preview_coeffs(sample_rate, channels, &samples, &settings, false)
            .expect("raw preview coeffs");
        assert_eq!(raw_coeffs.export_landing_gain_lin, 1.0);
    }

    #[test]
    fn live_preview_volume_match_measures_advanced_eq_loudness() {
        let sample_rate = 48_000;
        let channels: u16 = 2;
        let samples = sine_signal_at(
            sample_rate as usize * 8,
            sample_rate,
            channels,
            400.0,
            10.0_f32.powf(-30.0 / 20.0),
        );
        let source_lufs = crate::engine::measure_integrated_lufs(&samples, sample_rate, channels)
            .expect("source lufs");
        let mut settings = settings_with_intensity(0.0);
        settings.eq_low_mid_db = 12.0;
        settings.volume_match = true;
        settings.source_lufs_integrated = Some(source_lufs);

        let coeffs = live_preview_coeffs(sample_rate, channels, &samples, &settings, false)
            .expect("preview coeffs");
        let mut rendered = samples.clone();
        let mut chain = MasteringChain::new(sample_rate, channels as usize, &settings);
        chain.coeffs.volume_match_gain_lin = coeffs.volume_match_gain_lin;
        chain.process_interleaved(&mut rendered, channels as usize);
        let matched_lufs = crate::engine::measure_integrated_lufs(&rendered, sample_rate, channels)
            .expect("matched lufs");

        assert!(
            (matched_lufs - source_lufs).abs() <= 1.0,
            "Volume Match should measure Advanced EQ moves instead of relying on \
             the static gain-stage estimate; source={source_lufs:.2} LUFS, \
             matched={matched_lufs:.2} LUFS"
        );
    }

    #[test]
    fn live_preview_coeffs_match_engine_preview_landing_at_render_rate() {
        let source_rate = 48_000;
        let render_rate = 44_100;
        let channels: u16 = 2;
        let samples = high_band_mismatch_signal(source_rate as usize * 8, source_rate, channels);
        let mut settings = settings_with_intensity(0.5);
        settings.advanced.lufs_offset_db = Some(-18.0);
        settings.advanced.ceiling_dbtp = Some(-1.0);
        settings.advanced.target_sample_rate = Some(render_rate);

        let coeffs = live_preview_coeffs(source_rate, channels, &samples, &settings, true)
            .expect("preview coeffs");
        let landing = crate::engine::preview_landing(&samples, source_rate, channels, &settings)
            .expect("engine preview landing");

        assert!(
            (coeffs.export_landing_gain_lin - landing.gain_lin).abs() < 1.0e-6,
            "desktop live preview must use the render-rate landing path; live={}, engine={}",
            coeffs.export_landing_gain_lin,
            landing.gain_lin
        );
    }

    // ========================================================================
    // Prewarm decode cache — mechanical gates for the off-thread decode
    // cache that eliminates the 1-2 s freeze on first Mastered click
    // for long WAVs. The cache stores a single entry keyed by
    // (canonical_path, mtime) and is consulted by handle_play_master as
    // tier 2 of the three-tier resolve_pcm_with_caches hierarchy.
    // ========================================================================

    /// Fresh AudioPlayer reports no cache hit — the prewarm cache
    /// starts empty.
    #[test]
    fn prewarm_cache_empty_after_construction() {
        let player = AudioPlayer::new();
        let path = std::path::PathBuf::from("/tmp/a.wav");
        assert!(!player.prewarm_cache_hit(&path, None).unwrap());
    }

    /// After set, the same (path, mtime) reports a hit. The whole
    /// point of the cache.
    #[test]
    fn prewarm_cache_hit_after_set() {
        let player = AudioPlayer::new();
        let path = std::path::PathBuf::from("/tmp/a.wav");
        let mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        player
            .set_prewarm_cache(DecodedCacheEntry {
                canonical_path: path.clone(),
                mtime,
                pcm: DecodedPcm {
                    samples: vec![0.0, 0.0],
                    sample_rate: 48_000,
                    channels: 2,
                }
                .into(),
            })
            .unwrap();
        assert!(player.prewarm_cache_hit(&path, mtime).unwrap());
    }

    /// Different path → miss. Cache distinguishes by canonical path.
    #[test]
    fn prewarm_cache_miss_on_different_path() {
        let player = AudioPlayer::new();
        let path_a = std::path::PathBuf::from("/tmp/a.wav");
        let path_b = std::path::PathBuf::from("/tmp/b.wav");
        let mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        player
            .set_prewarm_cache(DecodedCacheEntry {
                canonical_path: path_a,
                mtime,
                pcm: DecodedPcm {
                    samples: vec![],
                    sample_rate: 48_000,
                    channels: 2,
                }
                .into(),
            })
            .unwrap();
        assert!(!player.prewarm_cache_hit(&path_b, mtime).unwrap());
    }

    /// Same path, different mtime → miss. The file was re-saved /
    /// replaced; cached PCM is stale. This is the same predicate
    /// shape that protects the landing_gain_cache.
    #[test]
    fn prewarm_cache_miss_on_mtime_change() {
        let player = AudioPlayer::new();
        let path = std::path::PathBuf::from("/tmp/a.wav");
        let old_mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        let new_mtime =
            Some(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(60));
        player
            .set_prewarm_cache(DecodedCacheEntry {
                canonical_path: path.clone(),
                mtime: old_mtime,
                pcm: DecodedPcm {
                    samples: vec![],
                    sample_rate: 48_000,
                    channels: 2,
                }
                .into(),
            })
            .unwrap();
        assert!(!player.prewarm_cache_hit(&path, new_mtime).unwrap());
    }

    /// set_prewarm_cache replaces the prior entry — single-slot LRU.
    /// After setting B, A's path no longer reports a hit.
    #[test]
    fn prewarm_cache_set_replaces_prior_entry() {
        let player = AudioPlayer::new();
        let path_a = std::path::PathBuf::from("/tmp/a.wav");
        let path_b = std::path::PathBuf::from("/tmp/b.wav");
        let mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        player
            .set_prewarm_cache(DecodedCacheEntry {
                canonical_path: path_a.clone(),
                mtime,
                pcm: DecodedPcm {
                    samples: vec![],
                    sample_rate: 48_000,
                    channels: 2,
                }
                .into(),
            })
            .unwrap();
        assert!(player.prewarm_cache_hit(&path_a, mtime).unwrap());
        player
            .set_prewarm_cache(DecodedCacheEntry {
                canonical_path: path_b.clone(),
                mtime,
                pcm: DecodedPcm {
                    samples: vec![],
                    sample_rate: 48_000,
                    channels: 2,
                }
                .into(),
            })
            .unwrap();
        assert!(!player.prewarm_cache_hit(&path_a, mtime).unwrap());
        assert!(player.prewarm_cache_hit(&path_b, mtime).unwrap());
    }

    // ----- Prewarm target guard (stale-prewarm-evicts-newer fix) ----

    /// Fresh AudioPlayer reports no target match (target is None).
    /// Future-Claude pitfall: don't change this to "matches whatever
    /// you ask" — the prewarm command relies on the None case
    /// returning false so the very first prewarm always has to
    /// declare its target via set_prewarm_target first.
    #[test]
    fn prewarm_target_unset_matches_nothing() {
        let player = AudioPlayer::new();
        let path = std::path::PathBuf::from("/tmp/a.wav");
        assert!(!player.prewarm_target_matches(&path).unwrap());
    }

    /// set + check on the same path → match. Trivial pass-through
    /// but gates the basic happy path: a single prewarm declares
    /// its target and recognizes its own result.
    #[test]
    fn prewarm_target_matches_after_set_with_same_path() {
        let player = AudioPlayer::new();
        let path = std::path::PathBuf::from("/tmp/a.wav");
        player.set_prewarm_target(path.clone()).unwrap();
        assert!(player.prewarm_target_matches(&path).unwrap());
    }

    /// set A → check B reports false. The discriminator: a slow
    /// prewarm of A that wakes up after B was selected sees its
    /// target is no longer A and should drop its result.
    #[test]
    fn prewarm_target_mismatch_on_different_path() {
        let player = AudioPlayer::new();
        let path_a = std::path::PathBuf::from("/tmp/a.wav");
        let path_b = std::path::PathBuf::from("/tmp/b.wav");
        player.set_prewarm_target(path_a).unwrap();
        assert!(!player.prewarm_target_matches(&path_b).unwrap());
    }

    /// set A → set B → check A reports false (LIFO replacement).
    /// This is the actual race that the guard fixes: user selects
    /// A, then B; A's slow decode finishes; A's check against the
    /// now-current target (B) returns false; A's result is dropped
    /// so B's cache entry stays.
    #[test]
    fn prewarm_target_set_replaces_prior_target() {
        let player = AudioPlayer::new();
        let path_a = std::path::PathBuf::from("/tmp/a.wav");
        let path_b = std::path::PathBuf::from("/tmp/b.wav");
        player.set_prewarm_target(path_a.clone()).unwrap();
        player.set_prewarm_target(path_b.clone()).unwrap();
        assert!(
            !player.prewarm_target_matches(&path_a).unwrap(),
            "slow prewarm A must NOT match after newer set B — \
             this is the stale-prewarm-evicts-newer guard"
        );
        assert!(
            player.prewarm_target_matches(&path_b).unwrap(),
            "current target B should still match itself"
        );
    }

    fn assert_internal_state_poisoned<T>(result: CommandResult<T>) {
        match result {
            Err(CommandError::Other(message)) => assert_eq!(message, INTERNAL_STATE_POISONED),
            _ => panic!("expected internal-state poison error"),
        }
    }

    #[test]
    fn prewarm_and_snapshot_poisoned_locks_return_command_errors() {
        let player = AudioPlayer::new();
        let target = player.prewarm_target.clone();
        let _ = std::panic::catch_unwind(move || {
            let _guard = target.lock().unwrap();
            panic!("poison prewarm target");
        });
        assert_internal_state_poisoned(
            player.set_prewarm_target(std::path::PathBuf::from("/tmp/a.wav")),
        );
        assert_internal_state_poisoned(
            player.prewarm_target_matches(&std::path::PathBuf::from("/tmp/a.wav")),
        );

        let player = AudioPlayer::new();
        let cache = player.prewarm_cache.clone();
        let _ = std::panic::catch_unwind(move || {
            let _guard = cache.lock().unwrap();
            panic!("poison prewarm cache");
        });
        let entry = DecodedCacheEntry {
            canonical_path: std::path::PathBuf::from("/tmp/a.wav"),
            mtime: None,
            pcm: DecodedPcm {
                samples: vec![0.0, 0.0],
                sample_rate: 48_000,
                channels: 2,
            }
            .into(),
        };
        assert_internal_state_poisoned(player.set_prewarm_cache(entry));
        assert_internal_state_poisoned(
            player.prewarm_cache_hit(&std::path::PathBuf::from("/tmp/a.wav"), None),
        );

        let player = AudioPlayer::new();
        let snapshot = player.snapshot.clone();
        let _ = std::panic::catch_unwind(move || {
            let _guard = snapshot.write().unwrap();
            panic!("poison snapshot");
        });
        assert_internal_state_poisoned(player.snapshot());
    }

    /// resolve_pcm_with_caches: tier-2 hit returns the prewarmed PCM
    /// without falling through to decode_full. Verifies the central
    /// promise of the prewarm feature: when the shared cache holds
    /// the right entry, the audio thread skips the synchronous decode.
    #[test]
    fn resolve_pcm_with_caches_tier_2_hit_short_circuits() {
        let prewarm: SharedDecodedCache = Arc::new(Mutex::new(None));
        let path = std::path::PathBuf::from("/tmp/prewarmed.wav");
        let canonical = path.clone();
        let mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        // Pre-populate the shared cache with a distinctive sample
        // payload so we can verify the function returned THE PREWARMED
        // PCM (not a fresh decode).
        let distinctive_samples = vec![0.42_f32, 0.42_f32, 0.42_f32, 0.42_f32];
        {
            let mut guard = prewarm.lock().expect("lock");
            *guard = Some(DecodedCacheEntry {
                canonical_path: canonical.clone(),
                mtime,
                pcm: DecodedPcm {
                    samples: distinctive_samples.clone(),
                    sample_rate: 48_000,
                    channels: 2,
                }
                .into(),
            });
        }
        let result = resolve_pcm_with_caches(None, &prewarm, &path, &canonical, mtime)
            .expect("tier-2 hit must resolve without decode_full");
        assert_eq!(
            *result.samples, distinctive_samples,
            "resolve must return the PREWARMED PCM, not a fresh decode"
        );
    }

    /// resolve_pcm_with_caches: tier-2 miss (different path) falls
    /// through to decode_full. With a bogus path the decode_full call
    /// errors — verifies the fall-through path is wired (decode_full
    /// is actually invoked when both cache tiers miss).
    #[test]
    fn resolve_pcm_with_caches_falls_through_on_double_miss() {
        let prewarm: SharedDecodedCache = Arc::new(Mutex::new(None));
        let path = std::path::PathBuf::from("/tmp/does-not-exist-rust-test.wav");
        let canonical = path.clone();
        // No state, no shared cache entry → both tiers miss → tier 3
        // (decode_full) runs, fails on the bogus path. The Err result
        // is the proof that tier 3 was reached (any unhandled fall-
        // through would short-circuit before this).
        let result = resolve_pcm_with_caches(None, &prewarm, &path, &canonical, None);
        assert!(
            result.is_err(),
            "double cache miss must fall through to decode_full, which errors on bogus path"
        );
    }

    // ========================================================================
    // PreviewLandingCache — mechanical gates for the cache that prevents
    // repeat measurements when the user nudges back to a settings hash
    // they've already paid for. Together with command-loop coalescing,
    // this is the cost-floor enforcement layer for live-preview perf.
    // ========================================================================

    /// Identical settings hash to the same u64. Two callers that build
    /// the same MasteringSettings independently should land in the same
    /// cache slot — otherwise a knob-nudge-and-back doesn't reuse the
    /// prior result and the cache is doing nothing.
    #[test]
    fn settings_landing_hash_is_stable_across_identical_settings() {
        let a = settings_with_intensity(0.5);
        let b = settings_with_intensity(0.5);
        assert_eq!(
            settings_landing_hash(&a),
            settings_landing_hash(&b),
            "two structurally-identical settings must hash to the same value"
        );
    }

    /// Different intensity → different hash. Settings fields that affect
    /// chain output MUST bust the cache, otherwise stale gains would
    /// apply across legitimate edits.
    #[test]
    fn settings_landing_hash_differs_on_intensity_change() {
        let a = settings_with_intensity(0.5);
        let b = settings_with_intensity(0.6);
        assert_ne!(
            settings_landing_hash(&a),
            settings_landing_hash(&b),
            "intensity change must produce a different hash"
        );
    }

    /// Smart Match plan, Slice 4 cache invariant: every Smart Match change
    /// that can change the chain (a reference picked, its numbers, the amount,
    /// the switch) must miss the preview-loudness cache, or Mastered would
    /// play at a level measured for a different tone.
    #[test]
    fn changing_the_smart_match_reference_invalidates_the_preview_loudness() {
        use crate::types::{SmartMatchReference, SmartMatchSettings, SpectralBalance6};
        let shares = |air: f32| SpectralBalance6 {
            sub: 0.2,
            low: 0.25,
            low_mid: 0.2,
            mid: 0.15,
            presence: 0.15 - air,
            air: 0.05 + air,
        };
        let with = |air: f32, amount: f32, enabled: bool| {
            let mut s = settings_with_intensity(0.5);
            s.advanced.smart_match = Some(SmartMatchSettings {
                reference: Some(SmartMatchReference {
                    name: "Ref".into(),
                    spectral_6: shares(air),
                    loudness_lufs: None,
                }),
                enabled,
                amount,
            });
            s
        };
        let mut cache = PreviewLandingCache::new();
        let base = with(0.0, 0.5, true);
        cache.insert(&base, 0.8);
        assert_eq!(cache.get(&base), Some(0.8), "the same state must hit");
        let none = settings_with_intensity(0.5);
        for (label, changed) in [
            ("no Smart Match", none),
            ("another reference", with(0.02, 0.5, true)),
            ("another amount", with(0.0, 0.75, true)),
            ("switched off", with(0.0, 0.5, false)),
        ] {
            assert_eq!(cache.get(&changed), None, "{label} must miss the cache");
        }
        // A non-finite stored value always re-measures rather than risking a
        // collision through JSON `null`.
        assert_eq!(
            settings_landing_hash(&with(0.0, f32::NAN, true)),
            LandingSettingsHash::AlwaysMiss
        );
    }

    /// VM toggle MUST NOT bust the cache. The measurement always runs
    /// with VM stripped (see `export_landing_gain_lin_for_preview`), so
    /// the landing gain is independent of VM state. If toggling VM
    /// busts the cache, every Volume Match click pays for a re-measure
    /// that returns the identical value.
    /// Auto gain staging plan, Slice 2 cache invariant: the switch, the
    /// priority and the resolved gains each miss the preview-loudness cache.
    #[test]
    fn auto_gain_staging_changes_invalidate_the_preview_loudness() {
        use crate::types::{AutoGainStagingSettings, LoudnessPriority, ResolvedGainStaging};
        let base = settings_with_intensity(0.5);
        let with = |enabled: bool, priority: LoudnessPriority, resolved: Option<(f32, f32)>| {
            let mut s = base.clone();
            s.advanced.auto_gain_staging = Some(AutoGainStagingSettings { enabled, priority });
            s.advanced.gain_staging_resolved =
                resolved.map(|(level_in_db, limiter_drive_db)| ResolvedGainStaging {
                    level_in_db,
                    limiter_drive_db,
                    ..Default::default()
                });
            s
        };
        let keys = [
            settings_landing_hash(&base),
            settings_landing_hash(&with(false, LoudnessPriority::Clean, None)),
            settings_landing_hash(&with(true, LoudnessPriority::Clean, None)),
            settings_landing_hash(&with(true, LoudnessPriority::ReachTarget, None)),
            settings_landing_hash(&with(true, LoudnessPriority::Clean, Some((-2.0, 0.0)))),
            settings_landing_hash(&with(true, LoudnessPriority::Clean, Some((-2.0, 1.5)))),
            settings_landing_hash(&with(true, LoudnessPriority::Clean, Some((-1.0, 1.5)))),
        ];
        for i in 0..keys.len() {
            for j in (i + 1)..keys.len() {
                assert_ne!(keys[i], keys[j], "cases {i} and {j} share a cache key");
            }
        }
        // Non-finite resolved gains never hit the cache.
        assert_eq!(
            settings_landing_hash(&with(true, LoudnessPriority::Clean, Some((f32::NAN, 0.0)))),
            LandingSettingsHash::AlwaysMiss
        );
    }

    #[test]
    fn settings_landing_hash_ignores_volume_match_toggle() {
        let mut a = settings_with_intensity(0.5);
        a.volume_match = false;
        let mut b = a.clone();
        b.volume_match = true;
        assert_eq!(
            settings_landing_hash(&a),
            settings_landing_hash(&b),
            "VM toggle must not invalidate the cache — the measurement \
             always runs VM-stripped"
        );
    }

    /// Source LUFS injection MUST NOT bust the cache either. Analysis
    /// completes asynchronously and injects `source_lufs_integrated`
    /// into settings after the playback chain has already been
    /// built — busting the cache on that injection would force a
    /// re-measure of a landing gain that doesn't depend on source LUFS.
    #[test]
    fn settings_landing_hash_ignores_source_lufs_injection() {
        let mut a = settings_with_intensity(0.5);
        a.source_lufs_integrated = None;
        let mut b = a.clone();
        b.source_lufs_integrated = Some(-13.4);
        assert_eq!(
            settings_landing_hash(&a),
            settings_landing_hash(&b),
            "source LUFS injection must not invalidate the cache"
        );
    }

    #[test]
    fn vm_cache_applies_measured_gain_only_when_enabled() {
        let mut remembered = 1.0;
        let mut settings = settings_with_intensity(0.8);
        let mut cache = PreviewLandingCache::new();
        cache.insert(&settings, 0.4);
        for enabled in [true, false, true] {
            settings.volume_match = enabled;
            let mut coeffs = crate::dsp::ChainCoeffs::from_settings(48000, &settings);
            apply_preview_volume_match_gain_cached(&mut coeffs, &cache, &settings, &mut remembered);
            assert_eq!(
                coeffs.volume_match_gain_lin,
                if enabled { 0.4 } else { 1.0 }
            );
        }
    }

    #[test]
    fn landing_cache_always_misses_when_settings_do_not_serialize() {
        let settings = settings_with_intensity(f32::NAN);
        assert_eq!(
            settings_landing_hash(&settings),
            LandingSettingsHash::AlwaysMiss
        );

        let mut cache = PreviewLandingCache::new();
        let mut compute_calls = 0usize;
        let first = cache.get_or_compute(&settings, |_| {
            compute_calls += 1;
            0.1
        });
        let second = cache.get_or_compute(&settings, |_| {
            compute_calls += 1;
            0.2
        });

        assert_eq!(first, 0.1);
        assert_eq!(second, 0.2);
        assert_eq!(compute_calls, 2, "non-serializable settings must not cache");
        assert_eq!(cache.len(), 0, "AlwaysMiss settings must not be stored");
        assert!(cache.get(&settings).is_none());
        cache.insert(&settings, 0.3);
        assert_eq!(cache.len(), 0, "direct insert must also skip AlwaysMiss");
    }

    /// Cache miss invokes `compute` and stores the result; cache hit
    /// returns the stored value without invoking `compute`. This is
    /// the core perf property: a repeat call on identical settings
    /// must skip the expensive measurement.
    #[test]
    fn landing_cache_skips_compute_on_repeat_settings() {
        let mut cache = PreviewLandingCache::new();
        let settings = settings_with_intensity(0.5);

        let mut compute_calls = 0usize;
        let result_a = cache.get_or_compute(&settings, |_| {
            compute_calls += 1;
            0.42_f32
        });
        assert_eq!(compute_calls, 1, "first call must run compute");
        assert!((result_a - 0.42).abs() < f32::EPSILON);

        // Second call with IDENTICAL settings → compute MUST NOT run.
        let result_b = cache.get_or_compute(&settings, |_| {
            compute_calls += 1;
            0.99_f32 // would-be result; should never be observed
        });
        assert_eq!(
            compute_calls, 1,
            "second call with identical settings must hit the cache (got {} compute invocations)",
            compute_calls
        );
        assert!(
            (result_b - 0.42).abs() < f32::EPSILON,
            "cache hit must return the stored value, not the new closure's result"
        );
    }

    /// Different settings hash → cache miss → compute runs again with
    /// a fresh result. Verifies the cache discriminates between
    /// settings, not just collapses everything to the first stored
    /// value.
    #[test]
    fn landing_cache_recomputes_on_different_settings() {
        let mut cache = PreviewLandingCache::new();
        let a = settings_with_intensity(0.5);
        let b = settings_with_intensity(0.6);
        let _ = cache.get_or_compute(&a, |_| 0.42_f32);
        let mut compute_calls = 0usize;
        let r = cache.get_or_compute(&b, |_| {
            compute_calls += 1;
            0.84_f32
        });
        assert_eq!(compute_calls, 1, "different settings must invoke compute");
        assert!((r - 0.84).abs() < f32::EPSILON);
        assert_eq!(cache.len(), 2, "cache must hold both entries");
    }

    /// The track change (`SongMemory::enter`, shared by both plays) drops
    /// every cached entry, so the next UpdateChain re-measures against the
    /// new PCM.
    #[test]
    fn a_track_change_drops_all_cached_entries() {
        let mut song = SongMemory::new();
        for intensity in [0.4_f32, 0.5, 0.6] {
            let settings = settings_with_intensity(intensity);
            let _ = song
                .landing_gain_cache
                .get_or_compute(&settings, |_| intensity);
            song.device_gain_cache.insert(&settings, intensity);
            song.vm_gain_cache.insert(&settings, intensity);
        }
        assert_eq!(song.landing_gain_cache.len(), 3);
        let mut work = PreviewWorkerGate::default();
        assert!(song.enter(&mut work, None, std::path::Path::new("/tmp/b.wav"), None));
        assert_eq!(song.landing_gain_cache.len(), 0);
        assert_eq!(song.device_gain_cache.len(), 0);
        assert_eq!(song.vm_gain_cache.len(), 0);

        // Afterwards, a previously-cached settings hash must invoke
        // compute again (the cache was honestly wiped, not just
        // marked dirty).
        let mut compute_calls = 0usize;
        let _ = song
            .landing_gain_cache
            .get_or_compute(&settings_with_intensity(0.5), |_| {
                compute_calls += 1;
                0.5_f32
            });
        assert_eq!(
            compute_calls, 1,
            "a track change must force the next call to re-compute"
        );
    }

    #[test]
    fn play_master_preview_landing_defers_cache_miss() {
        let cache = PreviewLandingCache::new();
        let settings = settings_with_intensity(0.5);

        let plan = play_master_preview_landing_plan(&cache, &settings, true);

        assert!((plan.initial_gain - 1.0).abs() < f32::EPSILON);
        assert!(
            plan.needs_measurement,
            "PlayMaster must not synchronously measure a cache miss before audio starts"
        );
    }

    #[test]
    fn play_master_preview_landing_uses_cached_gain_without_measurement() {
        let mut cache = PreviewLandingCache::new();
        let settings = settings_with_intensity(0.5);
        cache.insert(&settings, 0.42);

        let plan = play_master_preview_landing_plan(&cache, &settings, true);

        assert!((plan.initial_gain - 0.42).abs() < f32::EPSILON);
        assert!(!plan.needs_measurement);
    }

    /// L2 regression: a worker completes and drains a pending measurement
    /// whose result is ALREADY cached and whose generation is still the
    /// live one. The cached gain covers the live settings, so the
    /// "landing loudness…" window is over — `landing_pending` must clear.
    /// Before the fix this branch did nothing and the flag stuck true
    /// until the next settings change.
    #[test]
    fn drain_already_cached_clears_landing_pending_when_generation_is_live() {
        // Model the handler's cached-pending drain: the pending settings
        // hash hit the cache and the pending generation equals the live
        // generation captured on the last UpdateChain.
        let mut cache = PreviewLandingCache::new();
        let pending_settings = settings_with_intensity(0.5);
        cache.insert(&pending_settings, 0.42);
        let live_generation: u64 = 7;
        let pending_generation: u64 = live_generation;

        assert!(
            cache.get(&pending_settings).is_some(),
            "scenario precondition: pending result must already be cached",
        );
        let mut landing_pending = true;
        if cache.get(&pending_settings).is_some()
            && drain_clears_landing_pending(pending_generation, live_generation)
        {
            landing_pending = false;
        }

        assert!(
            !landing_pending,
            "cached-pending drain at the live generation must end the landing window",
        );
    }

    /// Counterpart: the drained pending measurement is for a generation
    /// the user has already moved past. The newer UpdateChain owns the
    /// flag, so the drain must NOT clear it here.
    #[test]
    fn drain_already_cached_leaves_landing_pending_when_generation_is_stale() {
        assert!(
            !drain_clears_landing_pending(5, 7),
            "a stale pending generation must not clear the live landing window",
        );
    }

    #[test]
    fn update_chain_preview_off_restores_loud_unity_gain() {
        let cache = PreviewLandingCache::new();
        let settings = settings_with_intensity(0.5);

        let plan = update_chain_preview_landing_plan(&cache, &settings, false, 0.42, None);

        assert!((plan.coeff_gain - 1.0).abs() < f32::EPSILON);
        assert!((plan.remembered_gain - 1.0).abs() < f32::EPSILON);
        assert!(!plan.needs_measurement);
    }

    #[test]
    fn pending_vm_toggle_can_use_early_measurement_but_different_dsp_cannot() {
        let measured = settings_with_intensity(0.5);
        let mut pending = PreviewWorkRequest {
            settings: measured.clone(),
            generation: 12,
            track_epoch: 4,
            landing_enabled: true,
            device_rate: 48000,
            gain_staging: None,
        };
        pending.settings.volume_match = true;
        assert!(pending_can_use_preview_result(&pending, &measured, 12));
        assert!(!pending_can_use_preview_result(&pending, &measured, 13));
        pending.settings.intensity = 0.9;
        assert!(!pending_can_use_preview_result(&pending, &measured, 12));
    }

    #[test]
    fn cold_volume_match_lookup_defers_audio_work() {
        let mut remembered = 1.0;
        let mut settings = settings_with_intensity(0.8);
        settings.volume_match = true;
        let cache = PreviewLandingCache::new();
        let mut coeffs = crate::dsp::ChainCoeffs::from_settings(48000, &settings);
        apply_preview_volume_match_gain_cached(&mut coeffs, &cache, &settings, &mut remembered);
        assert_eq!(cache.len(), 0);
        assert_eq!(coeffs.volume_match_gain_lin, 1.0);
        assert!(preview_measurement_needed(
            &PreviewLandingCache::new(),
            &cache,
            &settings,
            false
        ));
    }

    #[test]
    fn warm_vm_settings_edit_preserves_audible_attenuation() {
        let mut remembered = 1.0;
        let rate = 48_000;
        let mut settings = settings_with_intensity(0.5);
        settings.volume_match = true;
        settings.input_gain_db = 12.0;
        let samples: Vec<f32> = sine_signal(rate as usize * 2, rate, 2)
            .into_iter()
            .map(|s| s * 0.05)
            .collect();
        let gain = crate::engine::preview_volume_match_gain(&samples, rate, 2, &settings).unwrap();
        assert!(gain < 0.5, "fixture needs significant attenuation: {gain}");
        let mut cache = PreviewLandingCache::new();
        cache.insert(&settings, gain);
        let mut chain = MasteringChain::new(rate, 2, &settings);
        apply_preview_volume_match_gain_cached(
            &mut chain.coeffs,
            &cache,
            &settings,
            &mut remembered,
        );
        let (tx, rx) = mpsc::channel();
        let mut source = MasteringSource::new(
            samples,
            2,
            rate,
            chain,
            rx,
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicI32::new(i32::MIN)),
            Arc::new(AtomicI32::new(i32::MIN)),
            Arc::new(SpectrumRing::new()),
        );
        let before: Vec<_> = source.by_ref().take(rate as usize).collect();
        // An almost inaudible real EQ edit misses the measured-settings cache.
        settings.eq_high_db = 0.01;
        let mut coeffs = ChainCoeffs::from_settings(rate, &settings);
        apply_preview_volume_match_gain_cached(&mut coeffs, &cache, &settings, &mut remembered);
        tx.send(LiveCoeffUpdate {
            generation: 1,
            coeffs,
        })
        .unwrap();
        let pending: Vec<_> = source.by_ref().take(rate as usize).collect();
        let jump_db = 20.0 * (rms(&pending[8192..]) / rms(&before[8192..])).log10();
        assert!(
            jump_db.abs() < 0.1,
            "uncached edit caused {jump_db:.2} dB audible jump"
        );
        let measured = crate::engine::preview_volume_match_gain(
            &sine_signal(rate as usize * 2, rate, 2)
                .into_iter()
                .map(|s| s * 0.05)
                .collect::<Vec<_>>(),
            rate,
            2,
            &settings,
        )
        .unwrap();
        cache.insert(&settings, measured);
        let mut coeffs = ChainCoeffs::from_settings(rate, &settings);
        apply_preview_volume_match_gain_cached(&mut coeffs, &cache, &settings, &mut remembered);
        tx.send(LiveCoeffUpdate {
            generation: 2,
            coeffs,
        })
        .unwrap();
        let settled: Vec<_> = source.by_ref().take(rate as usize).collect();
        let settle_db = 20.0 * (rms(&settled[8192..]) / rms(&pending[8192..])).log10();
        assert!(
            settle_db.abs() < 0.1,
            "settled VM changed by {settle_db:.2} dB"
        );
    }

    #[test]
    fn vm_pending_edits_ignore_stale_cache_results_and_never_retain_boosts() {
        let mut settings = settings_with_intensity(0.5);
        settings.volume_match = true;
        let mut cache = PreviewLandingCache::new();
        let mut remembered = 0.25;
        let mut old_settings = settings.clone();
        old_settings.intensity = 0.1;
        cache.insert(&old_settings, 0.9); // obsolete worker; not applied live
        for edit in 1..=20 {
            settings.eq_high_db = edit as f32 * 0.1;
            let mut coeffs = ChainCoeffs::from_settings(48_000, &settings);
            apply_preview_volume_match_gain_cached(&mut coeffs, &cache, &settings, &mut remembered);
            assert_eq!(coeffs.volume_match_gain_lin, 0.25);
        }
        for prior in [2.0, f32::NAN, f32::INFINITY, -0.5, 0.0, 1.0] {
            remembered = prior;
            let mut coeffs = ChainCoeffs::from_settings(48_000, &settings);
            apply_preview_volume_match_gain_cached(&mut coeffs, &cache, &settings, &mut remembered);
            assert_eq!(coeffs.volume_match_gain_lin, 1.0);
        }
    }

    #[test]
    fn pending_preview_never_reuses_boost_from_different_settings() {
        let cache = PreviewLandingCache::new();
        let settings = settings_with_intensity(0.5);
        let plan = update_chain_preview_landing_plan(&cache, &settings, true, 4.0, None);
        assert!(
            plan.coeff_gain <= 1.0,
            "unmeasured settings inherited an unsafe boost"
        );
        assert!(plan.needs_measurement);
    }

    /// V2: the landing audition's fast estimate predicts applies to exactly
    /// the settings it was predicted for, boost included (it is not a
    /// leftover), while their measurement stays pending. Other settings
    /// keep the old rule, and a real measurement always wins.
    #[test]
    fn a_predicted_landing_applies_only_to_its_own_settings() {
        let mut cache = PreviewLandingCache::new();
        let playing = settings_with_intensity(0.5);
        let other = settings_with_intensity(0.6);
        let boost = ProvisionalLanding::new(&playing, 1.3).unwrap();
        assert_eq!((boost.file_gain, boost.device_gain), (1.3, 1.0));
        // Within the chain's landing shortcut, the device stage carries it,
        // as a real measurement splits it.
        let tiny = ProvisionalLanding::new(&playing, 1.000_05).unwrap();
        assert_eq!((tiny.file_gain, tiny.device_gain), (1.0, 1.000_05));

        let own = ProvisionalLanding::for_settings(Some(boost), &playing);
        assert_eq!(own, Some(boost));
        let plan = update_chain_preview_landing_plan(
            &cache,
            &playing,
            true,
            0.5,
            own.map(|p| p.file_gain),
        );
        assert_eq!((plan.coeff_gain, plan.remembered_gain), (1.3, 1.3));
        assert!(plan.needs_measurement, "a prediction is not a measurement");

        let elsewhere = ProvisionalLanding::for_settings(Some(boost), &other);
        assert_eq!(elsewhere, None);
        let plan = update_chain_preview_landing_plan(
            &cache,
            &other,
            true,
            4.0,
            elsewhere.map(|p| p.file_gain),
        );
        assert_eq!(plan.coeff_gain, 1.0, "never a boost carried over");

        cache.insert(&playing, 0.9);
        let plan = update_chain_preview_landing_plan(&cache, &playing, true, 0.5, Some(1.3));
        assert_eq!(plan.coeff_gain, 0.9);
        assert!(!plan.needs_measurement);
    }

    #[test]
    fn play_request_timeout_cancel_rejects_that_epoch() {
        let epoch = AtomicU64::new(0);
        let request_epoch = issue_play_request_epoch(&epoch);
        assert!(ensure_play_request_current(&epoch, request_epoch).is_ok());

        cancel_play_request_epoch(&epoch, request_epoch);

        assert!(ensure_play_request_current(&epoch, request_epoch).is_err());
    }

    #[test]
    fn play_request_timeout_cancel_does_not_cancel_newer_epoch() {
        let epoch = AtomicU64::new(0);
        let stale_epoch = issue_play_request_epoch(&epoch);
        let newer_epoch = issue_play_request_epoch(&epoch);

        cancel_play_request_epoch(&epoch, stale_epoch);

        assert!(ensure_play_request_current(&epoch, stale_epoch).is_err());
        assert!(ensure_play_request_current(&epoch, newer_epoch).is_ok());
    }

    #[test]
    fn stop_cancels_any_pending_play_request_epoch() {
        let epoch = AtomicU64::new(0);
        let request_epoch = issue_play_request_epoch(&epoch);

        cancel_any_play_request_epoch(&epoch);

        assert!(ensure_play_request_current(&epoch, request_epoch).is_err());
    }

    // ========================================================================
    // Coalescing — mechanical gates for the knob-spam-protection layer.
    // coalesced_command_sequence() is the entire flow. If it stops
    // dropping intermediate UpdateChains, Seeks stall behind expensive
    // preview-LUFS measurements again. If it lets UpdateChains CROSS
    // playback barriers (Play / PlayMaster / Stop), stale settings
    // apply to the newly-loaded master. These tests gate both.
    // ========================================================================

    // ----- Test helpers ----------------------------------------------------

    fn dummy_play_master(track_id: &str) -> AudioCommand {
        let (reply, _rx) = mpsc::channel();
        AudioCommand::PlayMaster {
            request_epoch: 1,
            track_id: TrackId(track_id.to_string()),
            path: std::path::PathBuf::from(format!("/tmp/{track_id}.wav")),
            settings: settings_with_intensity(0.5),
            start_position_sec: 0.0,
            preview_lufs_landing: true,
            album: false,
            encoding: ExportEncoding::Wav,
            reply,
        }
    }

    fn dummy_play(track_id: &str) -> AudioCommand {
        let (reply, _rx) = mpsc::channel();
        AudioCommand::Play {
            request_epoch: 1,
            track_id: TrackId(track_id.to_string()),
            path: std::path::PathBuf::from(format!("/tmp/{track_id}.wav")),
            start_position_sec: 0.0,
            reply,
        }
    }

    fn dummy_set_output_device(name: Option<&str>) -> AudioCommand {
        let (reply, _rx) = mpsc::channel();
        AudioCommand::SetOutputDevice {
            device_name: name.map(str::to_string),
            reply,
        }
    }

    fn update_chain_with_intensity(intensity: f32, preview: bool) -> AudioCommand {
        AudioCommand::UpdateChain {
            settings: settings_with_intensity(intensity),
            preview_lufs_landing: preview,
            album: false,
            encoding: ExportEncoding::Wav,
        }
    }

    fn update_chain_intensity(cmd: &AudioCommand) -> Option<f32> {
        match cmd {
            AudioCommand::UpdateChain { settings, .. } => Some(settings.intensity),
            _ => None,
        }
    }

    // ----- Basic coalescing properties -------------------------------------

    /// Empty input never panics and yields an empty sequence.
    #[test]
    fn coalesce_handles_empty_buffer() {
        let result = coalesced_command_sequence(vec![]);
        assert!(result.is_empty());
    }

    #[test]
    fn normalize_output_device_id_treats_system_default_as_none() {
        assert_eq!(normalize_output_device_id(None), None);
        assert_eq!(normalize_output_device_id(Some("".to_string())), None);
        assert_eq!(
            normalize_output_device_id(Some(SYSTEM_DEFAULT_OUTPUT_DEVICE_ID.to_string())),
            None
        );
        assert_eq!(
            normalize_output_device_id(Some("  Studio Monitor  ".to_string())),
            Some("Studio Monitor".to_string())
        );
    }

    #[test]
    fn lufs_preview_worker_returns_false_without_decoded_cache() {
        // No decoded PCM → nothing to measure. Helper must report
        // false so the caller doesn't mark in_flight.
        let (tx, rx) = mpsc::channel::<AudioCommand>();
        let spawned = try_spawn_lufs_preview_worker(
            None,
            PreviewWorkRequest {
                settings: settings_with_intensity(0.5),
                generation: 42,
                track_epoch: 7,
                landing_enabled: true,
                device_rate: 48000,
                gain_staging: None,
            },
            &tx,
            &Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );
        assert!(!spawned, "spawn must report false when no PCM is cached");
        // No PreviewLandingReady should ever arrive on the channel.
        assert!(
            rx.recv_timeout(std::time::Duration::from_millis(50))
                .is_err(),
            "no worker started ⇒ no PreviewLandingReady should be sent"
        );
    }

    #[test]
    fn lufs_preview_worker_echoes_epoch_and_generation() {
        // With a real decoded cache, the worker must spawn, measure,
        // and report back with the SAME (track_epoch, generation) it
        // was handed. The handler relies on those round-trip values to
        // gate cache pollution from prior tracks and to know whether
        // the live setting has moved on.
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let samples = sine_signal(sample_rate as usize, sample_rate, channels);
        let entry = DecodedCacheEntry {
            canonical_path: PathBuf::from("/fake/canonical/a.wav"),
            mtime: Some(std::time::SystemTime::UNIX_EPOCH),
            pcm: DecodedPcm {
                samples,
                sample_rate,
                channels,
            }
            .into(),
        };
        for landing_enabled in [true, false] {
            let (tx, rx) = mpsc::channel::<AudioCommand>();
            let mut settings = settings_with_intensity(0.5);
            settings.volume_match = true;
            settings.output_gain_db = 6.0;
            assert!(try_spawn_lufs_preview_worker(
                Some(&entry),
                PreviewWorkRequest {
                    settings,
                    generation: 9001,
                    track_epoch: 17,
                    landing_enabled,
                    device_rate: 48000,
                    gain_staging: None,
                },
                &tx,
                &Arc::new(AtomicBool::new(false)),
                Arc::new(AtomicBool::new(false)),
            ));
            let count = if landing_enabled { 2 } else { 1 };
            for stage in 0..count {
                match rx.recv_timeout(std::time::Duration::from_secs(2)).unwrap() {
                    AudioCommand::PreviewLandingReady {
                        track_epoch,
                        generation,
                        gain,
                        vm_gain,
                        finished,
                        ..
                    } => {
                        assert_eq!((track_epoch, generation), (17, 9001));
                        assert_eq!(finished, stage + 1 == count);
                        if stage == 0 {
                            assert!(gain.is_none(), "VM is delivered before whole-track landing");
                            let vm = vm_gain.unwrap();
                            assert!(vm.is_finite() && vm > 0.0 && vm < 1.0);
                        } else {
                            assert!(vm_gain.is_none());
                            assert!(gain.is_some_and(|g| g.is_finite() && g > 0.0));
                        }
                    }
                    _ => panic!("unexpected command"),
                }
            }
            assert!(rx.try_recv().is_err());
        }
    }

    /// `rob-1`. The audio thread starts the next queued job the moment it
    /// hears "finished", and that takes the permit. So the permit is
    /// released first, on every way a job can end.
    #[test]
    fn the_worker_releases_the_permit_before_it_reports_finished() {
        // The order itself.
        let budget = Arc::new(AtomicBool::new(false));
        let permit = PreviewWorkerPermit::acquire(&budget).unwrap();
        let mut free_when_reported = false;
        finish_preview_work(permit, || {
            free_when_reported = PreviewWorkerPermit::acquire(&budget).is_some();
        });
        assert!(
            free_when_reported,
            "the permit is free by the time the job reports"
        );

        // A real worker on each of its endings: with the whole-track
        // landing, without it, and superseded before it starts.
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let entry = DecodedCacheEntry {
            canonical_path: PathBuf::from("/fake/canonical/permit.wav"),
            mtime: Some(std::time::SystemTime::UNIX_EPOCH),
            pcm: DecodedPcm {
                samples: sine_signal(sample_rate as usize, sample_rate, channels),
                sample_rate,
                channels,
            }
            .into(),
        };
        for (landing_enabled, superseded) in [(true, false), (false, false), (true, true)] {
            let budget = Arc::new(AtomicBool::new(false));
            let (tx, rx) = mpsc::channel::<AudioCommand>();
            assert!(try_spawn_lufs_preview_worker(
                Some(&entry),
                PreviewWorkRequest {
                    settings: settings_with_intensity(0.5),
                    generation: 3,
                    track_epoch: 5,
                    landing_enabled,
                    device_rate: 48000,
                    gain_staging: None,
                },
                &tx,
                &budget,
                Arc::new(AtomicBool::new(superseded)),
            ));
            loop {
                match rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap() {
                    AudioCommand::PreviewLandingReady { finished: true, .. } => break,
                    AudioCommand::PreviewLandingReady { .. } => assert!(
                        PreviewWorkerPermit::acquire(&budget).is_none(),
                        "the permit is held while the job runs"
                    ),
                    _ => panic!("unexpected command"),
                }
            }
            assert!(
                PreviewWorkerPermit::acquire(&budget).is_some(),
                "landing {landing_enabled}, superseded {superseded}: the next job can start"
            );
        }
    }

    /// A single non-UpdateChain command passes through unmodified.
    #[test]
    fn coalesce_single_non_update_chain_passes_through() {
        let result = coalesced_command_sequence(vec![AudioCommand::Pause]);
        assert_eq!(result.len(), 1);
        assert!(matches!(result[0], AudioCommand::Pause));
    }

    /// A single UpdateChain survives at the tail of the sequence.
    #[test]
    fn coalesce_single_update_chain_survives_at_end() {
        let result = coalesced_command_sequence(vec![update_chain_with_intensity(0.42, true)]);
        assert_eq!(result.len(), 1);
        assert_eq!(update_chain_intensity(&result[0]), Some(0.42));
    }

    /// Within a segment (no barrier), intermediate UpdateChains are
    /// dropped, the latest survives, and non-UpdateChain commands keep
    /// their submission order with the UpdateChain dispatched LAST.
    /// This is Dan's original knob-spam repro shape.
    #[test]
    fn coalesce_drops_intermediates_and_keeps_seeks_before_latest_update() {
        let (seek_reply, _rx) = mpsc::channel();
        let buffered = vec![
            update_chain_with_intensity(0.1, false),
            AudioCommand::Pause,
            update_chain_with_intensity(0.5, false),
            AudioCommand::Seek {
                position_sec: 42.0,
                reply: seek_reply,
            },
            update_chain_with_intensity(0.9, true),
        ];
        let result = coalesced_command_sequence(buffered);

        // Pause, Seek (in submission order), then the latest UpdateChain.
        assert_eq!(result.len(), 3);
        assert!(matches!(result[0], AudioCommand::Pause));
        match &result[1] {
            AudioCommand::Seek { position_sec, .. } => {
                assert!((*position_sec - 42.0).abs() < 1e-9);
            }
            _ => panic!("expected Seek at position 1"),
        }
        match &result[2] {
            AudioCommand::UpdateChain {
                settings,
                preview_lufs_landing,
                ..
            } => {
                assert!((settings.intensity - 0.9).abs() < 1e-6);
                assert!(*preview_lufs_landing);
            }
            _ => panic!("expected latest UpdateChain at position 2"),
        }
    }

    /// Long run of UpdateChains collapses to the last one.
    #[test]
    fn coalesce_collapses_long_run_of_update_chains_to_last() {
        let buffered: Vec<AudioCommand> = (0..20)
            .map(|i| update_chain_with_intensity(i as f32 / 20.0, i % 2 == 0))
            .collect();
        let result = coalesced_command_sequence(buffered);
        assert_eq!(result.len(), 1);
        assert_eq!(update_chain_intensity(&result[0]), Some(0.95)); // i=19
    }

    // ----- Playback-barrier semantics (Codex review fix) -------------------

    /// PlayMaster is a barrier — UpdateChains do NOT cross it. A stale
    /// UpdateChain queued before PlayMaster must apply BEFORE the track
    /// switch (so it lands on the soon-to-be-replaced live_coeffs_tx),
    /// and a fresh UpdateChain queued after PlayMaster must apply to
    /// the newly-loaded master. This is the killer test: pre-fix, the
    /// "latest UpdateChain wins" rule was global across the entire
    /// drained batch, so a pre-PlayMaster UpdateChain could be reordered
    /// to dispatch AFTER PlayMaster and clobber the new track's chain
    /// with stale settings from the OLD track.
    #[test]
    fn coalesce_does_not_cross_play_master_barrier() {
        let buffered = vec![
            update_chain_with_intensity(0.1, false), // OLD track
            dummy_play_master("new-track"),
            update_chain_with_intensity(0.9, true), // NEW track
        ];
        let result = coalesced_command_sequence(buffered);
        assert_eq!(result.len(), 3);
        assert_eq!(
            update_chain_intensity(&result[0]),
            Some(0.1),
            "pre-barrier UpdateChain must stay BEFORE PlayMaster"
        );
        assert!(
            matches!(result[1], AudioCommand::PlayMaster { .. }),
            "PlayMaster must stay between the two segments"
        );
        assert_eq!(
            update_chain_intensity(&result[2]),
            Some(0.9),
            "post-barrier UpdateChain must stay AFTER PlayMaster"
        );
    }

    /// Play is a barrier too (Source playback can be started on a new
    /// track; UpdateChains shouldn't carry across).
    #[test]
    fn coalesce_does_not_cross_play_barrier() {
        let buffered = vec![
            update_chain_with_intensity(0.1, false),
            dummy_play("new-track"),
            update_chain_with_intensity(0.9, true),
        ];
        let result = coalesced_command_sequence(buffered);
        assert_eq!(result.len(), 3);
        assert_eq!(update_chain_intensity(&result[0]), Some(0.1));
        assert!(matches!(result[1], AudioCommand::Play { .. }));
        assert_eq!(update_chain_intensity(&result[2]), Some(0.9));
    }

    /// Changing output devices reopens the stream and stops current
    /// playback, so it is a barrier too. UpdateChains on either side
    /// must not be coalesced across that device reset.
    #[test]
    fn coalesce_does_not_cross_set_output_device_barrier() {
        let buffered = vec![
            update_chain_with_intensity(0.1, false),
            dummy_set_output_device(Some("Studio Monitor")),
            update_chain_with_intensity(0.9, true),
        ];
        let result = coalesced_command_sequence(buffered);
        assert_eq!(result.len(), 3);
        assert_eq!(update_chain_intensity(&result[0]), Some(0.1));
        assert!(matches!(result[1], AudioCommand::SetOutputDevice { .. }));
        assert_eq!(update_chain_intensity(&result[2]), Some(0.9));
    }

    #[test]
    fn stale_set_output_device_command_does_not_open_state() {
        let mut state = None;
        let selected_output_device_name = Arc::new(RwLock::new(Some("Current Output".to_string())));
        let prewarm_cache = Arc::new(Mutex::new(None));
        let play_request_epoch = Arc::new(AtomicU64::new(0));
        let (command_tx, _command_rx) = mpsc::channel();
        let profile_store = Arc::new(crate::profile_store::SourceProfileStore::default());
        let (reply, reply_rx) = mpsc::channel();

        let mut pending_loop_region = None;
        let should_shutdown = process_audio_command(
            AudioCommand::SetOutputDevice {
                device_name: Some("Stale Output".to_string()),
                reply,
            },
            &mut state,
            &mut pending_loop_region,
            &selected_output_device_name,
            &prewarm_cache,
            &play_request_epoch,
            &command_tx,
            &profile_store,
        );

        assert!(!should_shutdown);
        assert!(state.is_none());
        assert_eq!(reply_rx.recv().expect("reply"), Ok(()));
    }

    /// Owner smoke F3 follow-up (2026-07-06 audit): a loop armed BEFORE the
    /// first-ever play of the process arrives as SetLoop while the thread
    /// state is still None. It must be buffered — not silently dropped — so
    /// the play that creates the state installs it.
    #[test]
    fn set_loop_on_a_cold_thread_buffers_until_first_play() {
        let mut state = None;
        let mut pending_loop_region = None;
        let selected_output_device_name = Arc::new(RwLock::new(None));
        let prewarm_cache = Arc::new(Mutex::new(None));
        let play_request_epoch = Arc::new(AtomicU64::new(0));
        let (command_tx, _command_rx) = mpsc::channel();
        let profile_store = Arc::new(crate::profile_store::SourceProfileStore::default());

        let region = LoopRegion {
            start_sec: 10.0,
            end_sec: 20.0,
        };
        let should_shutdown = process_audio_command(
            AudioCommand::SetLoop(Some(region)),
            &mut state,
            &mut pending_loop_region,
            &selected_output_device_name,
            &prewarm_cache,
            &play_request_epoch,
            &command_tx,
            &profile_store,
        );
        assert!(!should_shutdown);
        assert!(state.is_none(), "SetLoop must not open a device");
        assert_eq!(
            pending_loop_region
                .as_ref()
                .map(|r| (r.start_sec, r.end_sec)),
            Some((10.0, 20.0)),
            "a cold-thread arm must be buffered, not dropped"
        );

        // Disarming on a cold thread clears the buffer the same way.
        process_audio_command(
            AudioCommand::SetLoop(None),
            &mut state,
            &mut pending_loop_region,
            &selected_output_device_name,
            &prewarm_cache,
            &play_request_epoch,
            &command_tx,
            &profile_store,
        );
        assert!(
            pending_loop_region.is_none(),
            "cold-thread disarm must clear the buffer"
        );

        // Degenerate regions are filtered exactly like the warm path.
        process_audio_command(
            AudioCommand::SetLoop(Some(LoopRegion {
                start_sec: 5.0,
                end_sec: 5.0,
            })),
            &mut state,
            &mut pending_loop_region,
            &selected_output_device_name,
            &prewarm_cache,
            &play_request_epoch,
            &command_tx,
            &profile_store,
        );
        assert!(
            pending_loop_region.is_none(),
            "degenerate regions are filtered"
        );
    }

    /// The install half of the cold-arm flow: play consumes the buffer into
    /// the freshly created state; an armed state region wins over the buffer.
    #[test]
    fn install_pending_loop_region_consumes_the_buffer_once() {
        let region = LoopRegion {
            start_sec: 1.0,
            end_sec: 2.0,
        };
        // Fresh state (loop_region None): the buffered arm installs and the
        // buffer empties, so it can never resurface on a later play.
        let mut state_region = None;
        let mut pending = Some(region);
        install_pending_loop_region(&mut state_region, &mut pending);
        assert_eq!(
            state_region.as_ref().map(|r| (r.start_sec, r.end_sec)),
            Some((1.0, 2.0))
        );
        assert!(pending.is_none());

        // A region already on the state wins; the stale buffer is discarded.
        let mut state_region = Some(LoopRegion {
            start_sec: 30.0,
            end_sec: 40.0,
        });
        let mut pending = Some(region);
        install_pending_loop_region(&mut state_region, &mut pending);
        assert_eq!(
            state_region.as_ref().map(|r| (r.start_sec, r.end_sec)),
            Some((30.0, 40.0))
        );
        assert!(pending.is_none());

        // Empty buffer: no-op.
        let mut state_region = None;
        let mut pending = None;
        install_pending_loop_region(&mut state_region, &mut pending);
        assert!(state_region.is_none());
    }

    /// Stop is a barrier — clears current_track. UpdateChains after
    /// Stop (e.g., the user prepping new settings before pressing Play)
    /// MUST stay after the Stop, not be reordered before it.
    #[test]
    fn coalesce_does_not_cross_stop_barrier() {
        let buffered = vec![
            update_chain_with_intensity(0.1, false),
            AudioCommand::Stop,
            update_chain_with_intensity(0.9, true),
        ];
        let result = coalesced_command_sequence(buffered);
        assert_eq!(result.len(), 3);
        assert_eq!(update_chain_intensity(&result[0]), Some(0.1));
        assert!(matches!(result[1], AudioCommand::Stop));
        assert_eq!(update_chain_intensity(&result[2]), Some(0.9));
    }

    /// Each segment coalesces independently. A long run of UpdateChains
    /// before PlayMaster collapses to its own latest; same for after.
    /// Verifies the per-segment coalescing rule fires on both sides of
    /// a barrier instead of treating the whole buffer as one segment.
    #[test]
    fn coalesce_collapses_each_segment_independently_around_barrier() {
        let buffered = vec![
            update_chain_with_intensity(0.1, false),
            update_chain_with_intensity(0.2, false),
            update_chain_with_intensity(0.3, false),
            dummy_play_master("track-b"),
            update_chain_with_intensity(0.7, false),
            update_chain_with_intensity(0.8, false),
            update_chain_with_intensity(0.9, true),
        ];
        let result = coalesced_command_sequence(buffered);
        // Pre-barrier segment collapses to the last of (0.1, 0.2, 0.3) = 0.3
        // Then PlayMaster
        // Post-barrier segment collapses to the last of (0.7, 0.8, 0.9) = 0.9
        assert_eq!(result.len(), 3);
        assert_eq!(update_chain_intensity(&result[0]), Some(0.3));
        assert!(matches!(result[1], AudioCommand::PlayMaster { .. }));
        assert_eq!(update_chain_intensity(&result[2]), Some(0.9));
    }

    /// Pause / Resume / Seek / SetLoop are NOT barriers — they don't
    /// change the loaded track. UpdateChains can coalesce across them
    /// (subject to the "non-UpdateChain commands keep submission order,
    /// latest UpdateChain dispatched LAST" rule within the segment).
    #[test]
    fn coalesce_does_treat_pause_resume_seek_as_non_barriers() {
        let (seek_reply, _rx) = mpsc::channel();
        let buffered = vec![
            update_chain_with_intensity(0.1, false),
            AudioCommand::Pause,
            update_chain_with_intensity(0.5, false),
            AudioCommand::Resume,
            update_chain_with_intensity(0.7, false),
            AudioCommand::Seek {
                position_sec: 12.0,
                reply: seek_reply,
            },
            update_chain_with_intensity(0.9, true),
            AudioCommand::SetLoop(None),
        ];
        let result = coalesced_command_sequence(buffered);
        // All non-UpdateChain commands keep their order (Pause, Resume,
        // Seek, SetLoop), and the latest UpdateChain (0.9) dispatches
        // last after all of them.
        assert_eq!(result.len(), 5);
        assert!(matches!(result[0], AudioCommand::Pause));
        assert!(matches!(result[1], AudioCommand::Resume));
        assert!(matches!(result[2], AudioCommand::Seek { .. }));
        assert!(matches!(result[3], AudioCommand::SetLoop(None)));
        assert_eq!(update_chain_intensity(&result[4]), Some(0.9));
    }

    // ----- Landing-cache invalidation (Codex review fix) -------------------

    /// No prior entry → always invalidate. First load needs to fall
    /// through the predicate's positive branch.
    #[test]
    fn invalidate_landing_cache_when_no_prior_entry() {
        let path = std::path::PathBuf::from("/tmp/a.wav");
        assert!(should_invalidate_landing_cache(None, &path, None));
    }

    /// Same canonical path AND same mtime → DO NOT invalidate. This
    /// is the Original/Mastered toggle case where the cache should be
    /// preserved.
    #[test]
    fn keep_landing_cache_when_path_and_mtime_match() {
        let path = std::path::PathBuf::from("/tmp/a.wav");
        let mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        let prior = DecodedCacheEntry {
            canonical_path: path.clone(),
            mtime,
            pcm: DecodedPcm {
                samples: vec![],
                sample_rate: 48_000,
                channels: 2,
            }
            .into(),
        };
        assert!(!should_invalidate_landing_cache(Some(&prior), &path, mtime));
    }

    /// Different canonical path → invalidate. User switched tracks.
    #[test]
    fn invalidate_landing_cache_on_path_change() {
        let prior_path = std::path::PathBuf::from("/tmp/a.wav");
        let new_path = std::path::PathBuf::from("/tmp/b.wav");
        let mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        let prior = DecodedCacheEntry {
            canonical_path: prior_path,
            mtime,
            pcm: DecodedPcm {
                samples: vec![],
                sample_rate: 48_000,
                channels: 2,
            }
            .into(),
        };
        assert!(should_invalidate_landing_cache(
            Some(&prior),
            &new_path,
            mtime
        ));
    }

    /// Same path BUT different mtime → invalidate. The file was
    /// re-saved or replaced; cached landing gains were computed
    /// against the OLD PCM and would mis-land the new one. Pre-fix,
    /// only path-change invalidation existed, so a same-path /
    /// different-mtime case would silently mis-land.
    #[test]
    fn invalidate_landing_cache_on_mtime_change_same_path() {
        let path = std::path::PathBuf::from("/tmp/a.wav");
        let old_mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        let new_mtime =
            Some(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(60));
        let prior = DecodedCacheEntry {
            canonical_path: path.clone(),
            mtime: old_mtime,
            pcm: DecodedPcm {
                samples: vec![],
                sample_rate: 48_000,
                channels: 2,
            }
            .into(),
        };
        assert!(
            should_invalidate_landing_cache(Some(&prior), &path, new_mtime),
            "same-path / different-mtime must invalidate — pre-fix this slipped through"
        );
    }

    /// Same path with prior mtime Some and new mtime None (file no
    /// longer reports mtime — e.g. filesystem doesn't support it
    /// after a path swap) → invalidate. The Option mismatch IS a
    /// mtime mismatch under PartialEq.
    #[test]
    fn invalidate_landing_cache_on_mtime_disappearing() {
        let path = std::path::PathBuf::from("/tmp/a.wav");
        let prior = DecodedCacheEntry {
            canonical_path: path.clone(),
            mtime: Some(std::time::SystemTime::UNIX_EPOCH),
            pcm: DecodedPcm {
                samples: vec![],
                sample_rate: 48_000,
                channels: 2,
            }
            .into(),
        };
        assert!(should_invalidate_landing_cache(Some(&prior), &path, None));
    }

    /// 8 s preview window still produces accurate landing on sources
    /// LONGER than the window. The perf optimization measures only the
    /// middle 8 s of the decoded PCM rather than the full PCM, trusting
    /// that the BS.1770 gating over multiple 400 ms blocks is
    /// representative enough for landing-gain computation. This test
    /// fixes the gate: a 16 s source must still land within target
    /// tolerance, proving the windowing didn't break landing accuracy
    /// for longer material.
    #[test]
    fn live_preview_landing_accurate_on_source_longer_than_window() {
        let sample_rate = 48_000;
        let channels: u16 = 2;
        // 16 s source: double the 8 s preview window so the windowed
        // measurement reads only the middle half of the signal. If the
        // chain produced different LUFS in the first/last 4 s than the
        // middle 8 s, the landing gain would be off — this test asserts
        // the gain computed from the window still lands the FULL signal
        // on target.
        let samples = sine_signal((sample_rate as usize) * 16, sample_rate, channels);
        let mut settings = settings_with_intensity(1.0);
        settings.delivery_profile = DeliveryProfile::BroadcastEu;

        let coeffs = live_preview_coeffs(sample_rate, channels, &samples, &settings, true)
            .expect("preview coeffs on long source");
        assert!(
            coeffs.export_landing_gain_lin < 1.0,
            "loud 16 s signal targeting BroadcastEU -23 should attenuate; got {}",
            coeffs.export_landing_gain_lin
        );

        // Apply preview gain to a fresh FULL-LENGTH chain render and
        // confirm the resulting integrated LUFS lands on target. This is
        // the property that gates "is the windowed measurement
        // representative?" — if the answer is no, the full-signal LUFS
        // would drift away from -23 by more than the 0.5 dB tolerance.
        let mut rendered = samples.clone();
        let mut chain = MasteringChain::new(sample_rate, channels as usize, &settings);
        chain.coeffs.export_landing_gain_lin = coeffs.export_landing_gain_lin;
        chain.process_interleaved(&mut rendered, channels as usize);
        let measured = crate::engine::measure_integrated_lufs(&rendered, sample_rate, channels)
            .expect("measure long-source preview");
        assert!(
            (measured - -23.0).abs() < 0.5,
            "16 s source with 8 s window measurement should still land at \
             BroadcastEU target -23 LUFS within ±0.5 dB; got {measured:.2}"
        );
    }

    /// Ceiling-bounded LUFS landing: when the chain leaves headroom below
    /// the user's true-peak ceiling and the target is above the chain's
    /// natural output, the preview should push upward toward target — not
    /// refuse-upward like the prior policy did.
    #[test]
    fn live_preview_coeffs_push_upward_bounded_by_ceiling_headroom() {
        let sample_rate = 48_000;
        let channels: u16 = 2;
        // Quiet sine (~-30 dBFS): chain at intensity 0.5 + Universal won't
        // drive the limiter, so plenty of headroom below the ceiling for
        // an upward LUFS push.
        let mut samples = sine_signal(sample_rate as usize * 2, sample_rate, channels);
        for s in samples.iter_mut() {
            *s *= 0.1;
        }
        let mut settings = settings_with_intensity(0.5);
        settings.delivery_profile = DeliveryProfile::LoudRock; // -10.5 LUFS / -1 dBTP

        let coeffs = live_preview_coeffs(sample_rate, channels, &samples, &settings, true)
            .expect("preview coeffs");
        assert!(
            coeffs.export_landing_gain_lin > 1.0,
            "expected upward LUFS landing when chain leaves headroom below \
             ceiling, got gain {}",
            coeffs.export_landing_gain_lin
        );

        // Apply preview gain to a fresh chain render and confirm the result
        // lands at or near target without crossing the ceiling.
        let mut rendered = samples.clone();
        let mut chain = MasteringChain::new(sample_rate, channels as usize, &settings);
        chain.coeffs.export_landing_gain_lin = coeffs.export_landing_gain_lin;
        chain.process_interleaved(&mut rendered, channels as usize);
        let measured = crate::engine::measure_integrated_lufs(&rendered, sample_rate, channels)
            .expect("measure preview");
        assert!(
            (measured - -10.5).abs() < 0.5,
            "expected preview near LoudRock target -10.5 LUFS with full headroom, \
             got {measured:.2}"
        );
        let peak = rendered.iter().map(|s| s.abs()).fold(0.0_f32, f32::max);
        let peak_dbfs = if peak > 0.0 {
            20.0 * peak.log10()
        } else {
            -120.0
        };
        assert!(
            peak_dbfs <= -1.0 + 0.5,
            "ceiling-bounded preview peak should stay near or below -1 dBTP, \
             got {peak_dbfs:.2} dBFS"
        );
    }

    /// Feed a 1 kHz sine through a MasteringSource, send a new ChainCoeffs
    /// through its mpsc channel mid-stream, and verify the output's RMS in
    /// the post-update region reflects the new chain (higher input gain).
    /// This is the test that *should* have caught the bug Dan reported during
    /// Phase 12.1 listening — it isolates the live-update path from the audio
    /// device, from frontend state, and from Tauri IPC.
    #[test]
    fn mastering_source_applies_live_coeff_updates_via_channel() {
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let total_frames = 16_384; // ~371 ms, well past warmup + crossfade
        let samples = sine_signal(total_frames, sample_rate, channels);

        // Initial chain: intensity 0.0 -> Universal gain push ≈ 0.6 dB.
        let initial_settings = settings_with_intensity(0.0);
        let initial_chain = MasteringChain::new(sample_rate, channels as usize, &initial_settings);
        let (coeffs_tx, coeffs_rx) = mpsc::channel::<LiveCoeffUpdate>();
        let peak = Arc::new(AtomicU32::new(0));
        let lufs = Arc::new(AtomicI32::new(i32::MIN));
        let integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let mut source = MasteringSource::new(
            samples,
            channels,
            sample_rate,
            initial_chain,
            coeffs_rx,
            peak,
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            lufs,
            integrated_lufs,
            Arc::new(SpectrumRing::new()),
        );

        // Drain the first half at the initial chain.
        let half = total_frames * channels as usize / 2;
        let mut output_initial: Vec<f32> = Vec::with_capacity(half);
        for _ in 0..half {
            if let Some(s) = source.next() {
                output_initial.push(s);
            } else {
                break;
            }
        }

        // Send updated chain (intensity 1.0 -> Universal gain ≈ 2.4 dB).
        let new_settings = settings_with_intensity(1.0);
        let new_coeffs = ChainCoeffs::from_settings(sample_rate, &new_settings);
        coeffs_tx
            .send(LiveCoeffUpdate {
                generation: 1,
                coeffs: new_coeffs,
            })
            .expect("send new coeffs");

        // Drain the second half. The coeff check fires every 128 frames; the
        // crossfade then takes 512 frames. The new chain is fully active by
        // ~640 frames after the send (≈ 1280 samples at stereo).
        let mut output_updated: Vec<f32> = Vec::with_capacity(half);
        for _ in 0..half {
            if let Some(s) = source.next() {
                output_updated.push(s);
            } else {
                break;
            }
        }

        // Compare the steady-state region of each half. Skip generously past
        // the crossfade and filter-warmup transients (4096 samples = ~46 ms).
        let warmup_skip = 4096;
        let steady_initial = &output_initial[warmup_skip..];
        let steady_updated = &output_updated[warmup_skip..];
        let rms_initial = rms(steady_initial);
        let rms_updated = rms(steady_updated);

        assert!(
            rms_initial > 0.0,
            "initial RMS should be non-zero (got {rms_initial})"
        );
        assert!(
            rms_updated > 0.0,
            "updated RMS should be non-zero (got {rms_updated})"
        );
        // Universal at intensity 0.0 -> preset_scale 0.4 -> gain_db 0.6 -> gain 1.071x.
        // Universal at intensity 1.0 -> preset_scale 1.6 -> gain_db 2.4 -> gain 1.318x.
        // Expected RMS ratio ≈ 1.23. Allow loose threshold but require a
        // clearly-audible jump.
        let ratio = rms_updated / rms_initial;
        assert!(
            ratio > 1.10,
            "expected live coeff update to raise output RMS by >10% \
             (rms_initial={rms_initial:.4}, rms_updated={rms_updated:.4}, ratio={ratio:.3}). \
             If this fails, the MasteringSource is not picking up new coeffs from the channel."
        );
    }

    #[test]
    fn mastering_source_ignores_stale_live_coeff_generations() {
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let total_frames = 24_576;
        let samples = sine_signal(total_frames, sample_rate, channels);

        let initial_settings = settings_with_intensity(0.0);
        let initial_chain = MasteringChain::new(sample_rate, channels as usize, &initial_settings);
        let (coeffs_tx, coeffs_rx) = mpsc::channel::<LiveCoeffUpdate>();
        let peak = Arc::new(AtomicU32::new(0));
        let lufs = Arc::new(AtomicI32::new(i32::MIN));
        let integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let mut source = MasteringSource::new(
            samples,
            channels,
            sample_rate,
            initial_chain,
            coeffs_rx,
            peak,
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            lufs,
            integrated_lufs,
            Arc::new(SpectrumRing::new()),
        );

        let third = total_frames * channels as usize / 3;
        let mut output_initial: Vec<f32> = Vec::with_capacity(third);
        for _ in 0..third {
            if let Some(s) = source.next() {
                output_initial.push(s);
            }
        }

        let mut newer_settings = settings_with_intensity(0.0);
        newer_settings.output_gain_db = 6.0;
        let newer_coeffs = ChainCoeffs::from_settings(sample_rate, &newer_settings);

        let mut stale_settings = settings_with_intensity(0.0);
        stale_settings.output_gain_db = -24.0;
        let stale_coeffs = ChainCoeffs::from_settings(sample_rate, &stale_settings);

        coeffs_tx
            .send(LiveCoeffUpdate {
                generation: 2,
                coeffs: newer_coeffs,
            })
            .expect("send newer coeffs");
        coeffs_tx
            .send(LiveCoeffUpdate {
                generation: 1,
                coeffs: stale_coeffs,
            })
            .expect("send stale coeffs");

        let mut output_newer: Vec<f32> = Vec::with_capacity(third);
        for _ in 0..third {
            if let Some(s) = source.next() {
                output_newer.push(s);
            }
        }

        coeffs_tx
            .send(LiveCoeffUpdate {
                generation: 1,
                coeffs: stale_coeffs,
            })
            .expect("send late stale coeffs");

        let mut output_after_late_stale: Vec<f32> = Vec::with_capacity(third);
        for _ in 0..third {
            if let Some(s) = source.next() {
                output_after_late_stale.push(s);
            }
        }

        let warmup_skip = 4096;
        let rms_initial = rms(&output_initial[warmup_skip..]);
        let rms_newer = rms(&output_newer[warmup_skip..]);
        let rms_after_late_stale = rms(&output_after_late_stale[warmup_skip..]);

        assert!(
            rms_newer > rms_initial * 1.6,
            "newest generation should apply the louder coeffs \
             (initial={rms_initial:.4}, newer={rms_newer:.4})"
        );
        assert!(
            rms_after_late_stale > rms_initial * 1.6,
            "late stale generation must not overwrite the active newer coeffs \
             (initial={rms_initial:.4}, after_late_stale={rms_after_late_stale:.4})"
        );
    }

    #[test]
    fn metered_pcm_source_feeds_original_playback_meters_without_dsp() {
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let total_frames = 24_000;
        let samples = sine_signal(total_frames, sample_rate, channels);
        let peak = Arc::new(AtomicU32::new(0));
        let lufs = Arc::new(AtomicI32::new(i32::MIN));
        let integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let spectrum = Arc::new(SpectrumRing::new());
        let mut source = MeteredPcmSource::new(
            samples.clone(),
            channels,
            sample_rate,
            peak.clone(),
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            lufs.clone(),
            integrated_lufs.clone(),
            spectrum,
        );

        let mut rendered = Vec::with_capacity(samples.len());
        for _ in 0..samples.len() {
            rendered.push(source.next().expect("source sample"));
        }

        assert_eq!(rendered.len(), samples.len());
        assert!(
            rendered
                .iter()
                .zip(samples.iter())
                .all(|(a, b)| (*a - *b).abs() < 1.0e-7),
            "Original metered source must pass PCM through unchanged"
        );
        let peak_linear = f32::from_bits(peak.load(Ordering::Relaxed));
        assert!(peak_linear > 0.25, "expected source peak meter to update");
        assert_ne!(
            lufs.load(Ordering::Relaxed),
            i32::MIN,
            "expected source momentary LUFS to update"
        );
        assert_ne!(
            integrated_lufs.load(Ordering::Relaxed),
            i32::MIN,
            "expected source integrated LUFS to update"
        );
    }

    #[test]
    fn mastering_source_tracks_latest_under_sustained_updates() {
        // Reproduces the realtime stutter / laggy-knob symptom: pre-Fix-A,
        // sustained coefficient updates (knob sweep) re-armed the crossfade
        // every check interval, leaving self.chain frozen at the pre-sweep
        // settings. Output stayed dominated by the stale chain and the
        // source ran 2x DSP for the whole sweep.
        //
        // Post-Fix-A, each mid-fade update promotes the prior pending chain
        // to main before installing the new one, so the audible chain
        // converges to the latest settings within at most one
        // COEFFS_CROSSFADE_FRAMES window.
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let total_frames = 16_384;
        let samples = sine_signal(total_frames, sample_rate, channels);

        let initial_settings = settings_with_intensity(0.0);
        let initial_chain = MasteringChain::new(sample_rate, channels as usize, &initial_settings);
        let (coeffs_tx, coeffs_rx) = mpsc::channel::<LiveCoeffUpdate>();
        let peak = Arc::new(AtomicU32::new(0));
        let lufs = Arc::new(AtomicI32::new(i32::MIN));
        let integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let mut source = MasteringSource::new(
            samples,
            channels,
            sample_rate,
            initial_chain,
            coeffs_rx,
            peak,
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            lufs,
            integrated_lufs,
            Arc::new(SpectrumRing::new()),
        );

        let loud_settings = settings_with_intensity(1.0);
        let loud_coeffs = ChainCoeffs::from_settings(sample_rate, &loud_settings);

        // Pre-update baseline window, then a sustained stream of "loud"
        // updates at twice the check interval rate so every coeff check
        // finds something pending.
        let baseline_samples = 1024_usize;
        let send_every = 64_usize;
        let total_samples = total_frames * channels as usize;
        let mut output: Vec<f32> = Vec::with_capacity(total_samples);
        let mut gen_counter: u64 = 0;
        for i in 0..total_samples {
            if i >= baseline_samples && i % send_every == 0 {
                gen_counter += 1;
                coeffs_tx
                    .send(LiveCoeffUpdate {
                        generation: gen_counter,
                        coeffs: loud_coeffs,
                    })
                    .expect("send loud coeffs");
            }
            match source.next() {
                Some(s) => output.push(s),
                None => break,
            }
        }
        assert!(gen_counter > 0, "test should have sent updates");

        // Compare the late steady-state region against the pre-update
        // baseline. Intensity 0.0 -> 1.0 raises Universal gain push from
        // ~0.6 dB to ~2.4 dB (~1.23x RMS). Pre-Fix-A this jump never
        // materialized under sustained updates because self.chain was
        // never promoted; post-Fix-A the late RMS clearly tracks loud.
        let warmup_skip = 512_usize;
        let pre_steady = &output[warmup_skip..baseline_samples];
        let late_start = output.len().saturating_sub(4096);
        let late_steady = &output[late_start..];
        let rms_pre = rms(pre_steady);
        let rms_late = rms(late_steady);
        let ratio = rms_late / rms_pre;
        assert!(
            ratio > 1.15,
            "Fix A regression: source did not converge to loud settings under \
             sustained updates. rms_pre={rms_pre:.4}, rms_late={rms_late:.4}, \
             ratio={ratio:.3}. This indicates the crossfade is being \
             permanently reset and self.chain is frozen at the initial chain."
        );
    }

    #[test]
    fn decode_cache_lookup_returns_pcm_on_path_and_mtime_match() {
        let pcm = DecodedPcm {
            samples: vec![0.1, 0.2, 0.3, 0.4],
            sample_rate: 44_100,
            channels: 2,
        };
        let mtime = Some(std::time::SystemTime::UNIX_EPOCH);
        let entry = DecodedCacheEntry {
            canonical_path: PathBuf::from("/fake/canonical/track.wav"),
            mtime,
            pcm: pcm.clone().into(),
        };
        let hit = decode_cache_lookup(
            Some(&entry),
            &PathBuf::from("/fake/canonical/track.wav"),
            mtime,
        );
        assert!(hit.is_some());
        let got = hit.unwrap();
        assert!(
            Arc::ptr_eq(&got.samples, &entry.pcm.samples),
            "warm cache lookup copied PCM"
        );
        assert_eq!(*got.samples, pcm.samples);
        assert_eq!(got.sample_rate, pcm.sample_rate);
        assert_eq!(got.channels, pcm.channels);
    }

    #[test]
    fn decode_cache_lookup_misses_on_path_mismatch() {
        let entry = DecodedCacheEntry {
            canonical_path: PathBuf::from("/fake/canonical/a.wav"),
            mtime: Some(std::time::SystemTime::UNIX_EPOCH),
            pcm: DecodedPcm {
                samples: vec![0.0],
                sample_rate: 44_100,
                channels: 1,
            }
            .into(),
        };
        let miss = decode_cache_lookup(
            Some(&entry),
            &PathBuf::from("/fake/canonical/b.wav"),
            Some(std::time::SystemTime::UNIX_EPOCH),
        );
        assert!(miss.is_none());
    }

    #[test]
    fn decode_cache_lookup_misses_on_mtime_mismatch() {
        let entry = DecodedCacheEntry {
            canonical_path: PathBuf::from("/fake/canonical/a.wav"),
            mtime: Some(std::time::SystemTime::UNIX_EPOCH),
            pcm: DecodedPcm {
                samples: vec![0.0],
                sample_rate: 44_100,
                channels: 1,
            }
            .into(),
        };
        // Same path, different mtime — file was modified, cache must invalidate.
        let later = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(60);
        let miss = decode_cache_lookup(
            Some(&entry),
            &PathBuf::from("/fake/canonical/a.wav"),
            Some(later),
        );
        assert!(miss.is_none());
    }

    #[test]
    fn decode_cache_lookup_misses_on_empty_cache() {
        let miss = decode_cache_lookup(
            None,
            &PathBuf::from("/fake/path.wav"),
            Some(std::time::SystemTime::UNIX_EPOCH),
        );
        assert!(miss.is_none());
    }

    /// A second, simpler test: confirm that *something* changed in the output
    /// after the channel send, by comparing the post-update buffer to a
    /// re-run of the same initial chain on the same input. If they're
    /// byte-identical (or near it) the live-update path is dead.
    #[test]
    fn mastering_source_output_differs_after_live_update() {
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let total_frames = 8_192;
        let samples_a = sine_signal(total_frames, sample_rate, channels);
        let samples_b = sine_signal(total_frames, sample_rate, channels);

        let initial_settings = settings_with_intensity(0.0);

        // Reference run: never send new coeffs.
        let ref_chain = MasteringChain::new(sample_rate, channels as usize, &initial_settings);
        let (_ref_tx, ref_rx) = mpsc::channel::<LiveCoeffUpdate>();
        let ref_peak = Arc::new(AtomicU32::new(0));
        let ref_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let ref_integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let mut ref_source = MasteringSource::new(
            samples_a,
            channels,
            sample_rate,
            ref_chain,
            ref_rx,
            ref_peak,
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            ref_lufs,
            ref_integrated_lufs,
            Arc::new(SpectrumRing::new()),
        );
        let ref_output: Vec<f32> = (0..total_frames * channels as usize)
            .filter_map(|_| ref_source.next())
            .collect();

        // Live-update run: send new coeffs halfway.
        let live_chain = MasteringChain::new(sample_rate, channels as usize, &initial_settings);
        let (live_tx, live_rx) = mpsc::channel::<LiveCoeffUpdate>();
        let live_peak = Arc::new(AtomicU32::new(0));
        let live_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let live_integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let mut live_source = MasteringSource::new(
            samples_b,
            channels,
            sample_rate,
            live_chain,
            live_rx,
            live_peak,
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            live_lufs,
            live_integrated_lufs,
            Arc::new(SpectrumRing::new()),
        );
        let half = total_frames * channels as usize / 2;
        let mut live_output: Vec<f32> = Vec::with_capacity(total_frames * channels as usize);
        for _ in 0..half {
            if let Some(s) = live_source.next() {
                live_output.push(s);
            }
        }
        let new_settings = settings_with_intensity(1.0);
        let new_coeffs = ChainCoeffs::from_settings(sample_rate, &new_settings);
        live_tx
            .send(LiveCoeffUpdate {
                generation: 1,
                coeffs: new_coeffs,
            })
            .expect("send new coeffs");
        for _ in half..(total_frames * channels as usize) {
            if let Some(s) = live_source.next() {
                live_output.push(s);
            }
        }

        // First half should be ~identical between reference and live runs
        // (both running the initial chain). Sanity check that fixture.
        let first_half_diff: f32 = ref_output[..half]
            .iter()
            .zip(live_output[..half].iter())
            .map(|(a, b)| (a - b).abs())
            .sum();
        assert!(
            first_half_diff < 1e-3,
            "first half should match between ref and live (diff={first_half_diff}); fixture broken"
        );

        // Second half must differ materially — the live run got new coeffs.
        let warmup_skip = 4096;
        let second_half_ref = &ref_output[half + warmup_skip..];
        let second_half_live = &live_output[half + warmup_skip..];
        let mean_abs_diff: f32 = second_half_ref
            .iter()
            .zip(second_half_live.iter())
            .map(|(a, b)| (a - b).abs())
            .sum::<f32>()
            / second_half_ref.len() as f32;
        assert!(
            mean_abs_diff > 0.005,
            "second-half output should diverge after live update \
             (mean_abs_diff={mean_abs_diff:.5}). If this is near 0, MasteringSource \
             is silently dropping coeff updates."
        );
    }

    /// Phase 12.2 — the post-output-gain peak atomic must reflect clipping
    /// when a chain pushes the signal above 0 dBFS. Output gain is post-
    /// limiter, so dialing it well above 0 dB is the simplest way to force a
    /// clip from inside a deterministic test.
    #[test]
    fn mastering_source_peak_atomic_reflects_clipping_above_ceiling() {
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let total_frames = 4_096;
        let samples = sine_signal(total_frames, sample_rate, channels);

        // +20 dB post-limiter output gain on a 0.3-amplitude sine guarantees
        // the peak ends up well above 1.0 linear (≈ +9.5 dBFS in steady state).
        let mut settings = settings_with_intensity(0.0);
        settings.output_gain_db = 20.0;

        let chain = MasteringChain::new(sample_rate, channels as usize, &settings);
        let (_tx, rx) = mpsc::channel::<LiveCoeffUpdate>();
        let peak = Arc::new(AtomicU32::new(0));
        let lufs = Arc::new(AtomicI32::new(i32::MIN));
        let integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let mut source = MasteringSource::new(
            samples,
            channels,
            sample_rate,
            chain,
            rx,
            peak.clone(),
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            lufs,
            integrated_lufs,
            Arc::new(SpectrumRing::new()),
        );

        for _ in 0..(total_frames * channels as usize) {
            if source.next().is_none() {
                break;
            }
        }

        let peak_linear = f32::from_bits(peak.load(Ordering::Relaxed));
        assert!(
            peak_linear.is_finite(),
            "peak must be finite, got {peak_linear}"
        );
        assert!(
            peak_linear > 1.0,
            "expected post-output peak > 1.0 (above 0 dBFS) with +20 dB output gain, \
             got {peak_linear}. If this fails, MasteringSource is not folding peak \
             into the shared atomic, or the fold is reading pre-output-gain."
        );
    }

    /// Companion to the clipping test: a clean chain at neutral settings must
    /// produce a non-zero peak (audio is flowing) but must stay below 0 dBFS
    /// (limiter holds the line). Catches the failure mode where the peak fold
    /// is silently writing 0.
    #[test]
    fn mastering_source_peak_atomic_reflects_clean_signal_below_ceiling() {
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let total_frames = 4_096;
        // Modest amplitude; Universal at intensity 0 adds ~0.6 dB gain.
        let samples = sine_signal(total_frames, sample_rate, channels);

        let settings = settings_with_intensity(0.0);
        let chain = MasteringChain::new(sample_rate, channels as usize, &settings);
        let (_tx, rx) = mpsc::channel::<LiveCoeffUpdate>();
        let peak = Arc::new(AtomicU32::new(0));
        let lufs = Arc::new(AtomicI32::new(i32::MIN));
        let integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let mut source = MasteringSource::new(
            samples,
            channels,
            sample_rate,
            chain,
            rx,
            peak.clone(),
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            lufs,
            integrated_lufs,
            Arc::new(SpectrumRing::new()),
        );

        for _ in 0..(total_frames * channels as usize) {
            if source.next().is_none() {
                break;
            }
        }

        let peak_linear = f32::from_bits(peak.load(Ordering::Relaxed));
        assert!(
            peak_linear > 0.0,
            "expected non-zero peak on real signal, got {peak_linear}. \
             The atomic was never written — peak fold is broken."
        );
        assert!(
            peak_linear < 1.0,
            "expected peak below 0 dBFS on clean signal through Universal/intensity-0, \
             got {peak_linear}. Either the limiter is misbehaving or the fold is reading \
             a non-final stage."
        );
    }

    /// Swap-and-reset semantics: after consuming a window of audio, swapping
    /// the atomic must return the peak from that window AND leave the slot at
    /// zero so a follow-up window starts fresh.
    #[test]
    fn mastering_source_peak_atomic_resets_on_swap() {
        let sample_rate = 44_100;
        let channels: u16 = 2;
        let total_frames = 2_048;
        let samples = sine_signal(total_frames, sample_rate, channels);

        let settings = settings_with_intensity(0.0);
        let chain = MasteringChain::new(sample_rate, channels as usize, &settings);
        let (_tx, rx) = mpsc::channel::<LiveCoeffUpdate>();
        let peak = Arc::new(AtomicU32::new(0));
        let lufs = Arc::new(AtomicI32::new(i32::MIN));
        let integrated_lufs = Arc::new(AtomicI32::new(i32::MIN));
        let mut source = MasteringSource::new(
            samples,
            channels,
            sample_rate,
            chain,
            rx,
            peak.clone(),
            Arc::new(AtomicU32::new(0)),
            Arc::new(AtomicU32::new(0)),
            lufs,
            integrated_lufs,
            Arc::new(SpectrumRing::new()),
        );

        for _ in 0..(total_frames * channels as usize) {
            if source.next().is_none() {
                break;
            }
        }

        let first = f32::from_bits(peak.swap(0, Ordering::Relaxed));
        let second = f32::from_bits(peak.load(Ordering::Relaxed));

        assert!(
            first > 0.0,
            "first window saw signal, expected >0, got {first}"
        );
        assert_eq!(
            second.to_bits(),
            0u32,
            "after swap, the slot must be exactly zero so the next window starts fresh \
             (got {second} = bits {:#x})",
            second.to_bits()
        );
    }

    /// Tiny conversion sanity: linear→dBFS should hand back the silence
    /// sentinel for zero input (JSON can't carry -inf cleanly).
    #[test]
    fn linear_to_dbfs_returns_silence_sentinel_for_zero() {
        assert_eq!(linear_to_dbfs(0.0), SILENCE_DBFS);
        // Spot-check a known dBFS landmark: 1.0 linear == 0 dBFS exactly.
        assert!((linear_to_dbfs(1.0) - 0.0).abs() < 1e-5);
        // -6 dBFS ≈ 0.5012 linear (within rounding).
        assert!((linear_to_dbfs(0.5) - (-6.020599)).abs() < 1e-4);
    }
}
