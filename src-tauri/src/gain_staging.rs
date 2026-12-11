//! Auto gain staging (Beta): two automatic gains, so a song is limited only
//! as much as the chosen loudness needs
//! (`docs/plans/2026-11-24-auto-gain-staging-execution-plan.md`).
//!
//! 1. **Level in**, before the Style's EQ, compressor and saturation, brings
//!    every song to the level the Styles were voiced at (contract rule 2).
//! 2. **Limiter drive**, just before the limiter, adds only as much gain as
//!    the chosen loudness needs (contract rules 3 and 4).
//!
//! The existing landing and final-rate peak protection stay the last, exact
//! step, unchanged (rule 10). The chain applies the gains through
//! `MasteringSettings::active_gain_staging`; this module resolves them. It
//! is never called on the audio thread.
//!
//! **How an export resolves the drive.** The Style stages run once and their
//! output (the exact signal that reaches the limiter) is kept. Each pass then
//! runs a fresh limiter, built as the chain builds it, over that signal times
//! the drive, followed by the chain's post-limiter stages, the export's
//! sample-rate conversion and its qualified finalizer. The drive is chosen on
//! the **delivered** loudness (rule 3). The last pass is the delivered audio,
//! except on Reach target's peak-check stop, which delivers its best pass,
//! rendered once more (V1, 2026-11-30); a test pins that the delivered audio
//! equals a chain built from the resolved gains, bit for bit.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::analysis::SourceLevel;
use crate::dsp::{Limiter, MasteringChain};
use crate::output_protection::ProtectedPcm;
use crate::types::{
    AutoGainStagingReadout, CommandError, CommandResult, LoudnessPriority, MasteringSettings,
    ResolvedGainStaging, GAIN_STAGING_RANGE_DB,
};

/// The reference level (decision A6): the app's own analysis of the owner's
/// reference song, `It’s a coat-original-test.wav`. Its level in is exactly
/// 0.0 dB, so the Style stages meet that song exactly as they do today. The
/// slow fixture lane pins both values against the real file.
pub const NOMINAL_LUFS: f32 = -12.331_284_5;
pub const NOMINAL_PEAK_DBTP: f32 = -1.882_721;
/// The most the limiter may take off the loudest peak automatically (A5).
pub const CLEAN_LIMIT_DB: f32 = 6.0;
/// Target tolerance when resolving the drive.
pub const TARGET_TOLERANCE_LU: f32 = 0.2;
/// Maximum resolution passes with priority Clean. Frozen at 6 after
/// Checkpoint A (the plan allows 2 to 6) so the development material
/// satisfies R4.
pub const MAX_PASSES: usize = 6;
/// Maximum resolution passes with priority Reach target, raised to 8 by the
/// planning session at Checkpoint B (E4).
pub const MAX_PASSES_REACH_TARGET: usize = 8;
/// Reach target's no-progress rule (Checkpoint B): a pass that adds at least
/// this much drive...
pub const NO_PROGRESS_DRIVE_DB: f32 = 1.0;
/// ...and raises the delivered loudness by less than this means the song's
/// peaks, not the drive, set its loudness: the search stops.
pub const NO_PROGRESS_LOUDNESS_LU: f32 = 0.1;
/// The largest step Reach target's secant may take in one pass.
pub const REACH_TARGET_MAX_STEP_DB: f32 = 6.0;
/// Below this a source has no usable loudness measurement (A7).
const UNUSABLE_LUFS: f32 = -70.0;

/// Level in for a measured source (contract rule 2): `min(NOMINAL_LUFS −
/// loudness, NOMINAL_PEAK − true peak)`, limited to ±24 dB. `None` (inert)
/// without a usable measurement.
pub fn level_in_db(source_lufs: f32, source_peak_dbtp: f32) -> Option<f32> {
    if !source_lufs.is_finite() || source_lufs <= UNUSABLE_LUFS || !source_peak_dbtp.is_finite() {
        return None;
    }
    let raw = (NOMINAL_LUFS - source_lufs).min(NOMINAL_PEAK_DBTP - source_peak_dbtp);
    Some(raw.clamp(-GAIN_STAGING_RANGE_DB, GAIN_STAGING_RANGE_DB))
}

/// Level in from the same measurement the track analysis reports.
pub fn level_in_for(level: &SourceLevel) -> Option<f32> {
    level_in_db(level.lufs_integrated, level.true_peak_dbtp)
}

// ---------------------------------------------------------------------------
// Receipt (locked copy)
// ---------------------------------------------------------------------------

/// One decimal place and a real minus sign. A value that rounds to zero is
/// `0.0`. `signed` adds a `+` to positive values.
fn db_text(value: f32, signed: bool) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    if rounded == 0.0 {
        "0.0 dB".to_string()
    } else if rounded < 0.0 {
        format!("\u{2212}{:.1} dB", -rounded)
    } else if signed {
        format!("+{rounded:.1} dB")
    } else {
        format!("{rounded:.1} dB")
    }
}

/// The export receipt's line, from the gains the render used (rule 9):
/// `None` when the song never used the feature (so other receipts keep their
/// shape), `Auto gain staging: off` when it is off or inert, else the gains.
pub fn receipt_digest(settings: &MasteringSettings) -> Option<String> {
    settings.advanced.auto_gain_staging?;
    Some(match settings.active_gain_staging() {
        Some(g) => format!(
            "Auto gain staging: level in {} \u{b7} limiter drive {} \u{b7} limiting {}{}",
            db_text(g.level_in_db, true),
            db_text(g.limiter_drive_db, true),
            db_text(g.limiter_load_db.max(0.0), false),
            if g.stopped_at_clean_limit {
                " \u{b7} stopped at the clean limit"
            } else if g.stopped_by_peak_check {
                " \u{b7} stopped by the peak check"
            } else {
                ""
            }
        ),
        None => "Auto gain staging: off".to_string(),
    })
}

/// The limiter's load as [`receipt_digest`] printed it, in dB: the figure
/// after "limiting", to the decimal shown. `None` for a line without one
/// (`Auto gain staging: off`, or a line that is not this feature's). The
/// export's checks read the load from the receipt line itself, so a note
/// about it can never quote a different number.
pub fn receipt_limiting_db(digest: &str) -> Option<f32> {
    let figure = digest.split_once("limiting ")?.1.split(" dB").next()?;
    figure.replace('\u{2212}', "-").parse().ok()
}

/// The target, so the receipt can show the delivered loudness against it,
/// present only when the render fell short of it: the drive stopped at the
/// clean limit or by the peak check, or, whatever the stop reason, the
/// delivered loudness sits further below the target than the export's own
/// "target not reached" check allows (V7: a search that ran out of passes
/// or reached its ±24 dB bound). `delivered_lufs` is the receipt's own
/// delivered loudness, the value that check compares.
pub fn receipt_target_lufs(settings: &MasteringSettings, delivered_lufs: f32) -> Option<f32> {
    let gains = settings.active_gain_staging()?;
    let target = settings.effective_target_lufs()?;
    let short = target - delivered_lufs > crate::exports::TARGET_NOT_REACHED_LU;
    (gains.stopped_at_clean_limit || gains.stopped_by_peak_check || short).then_some(target)
}

// ---------------------------------------------------------------------------
// The drive search (pure, so its rules are tested on synthetic curves)
// ---------------------------------------------------------------------------

/// Why the drive search stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveStop {
    /// Delivered within tolerance of the target.
    Reached,
    /// Clean: the limiter would take more than the clean limit.
    CleanLimit,
    /// Reach target: more drive no longer raises the delivered loudness;
    /// the final peak check holds the song down.
    PeakCheck,
    /// The drive reached its ±24 dB bound, or the passes ran out.
    Exhausted,
}

/// The drive search for one export: what to try next after each pass.
///
/// - **Clean** adds the remaining shortfall each pass, capped at the clean
///   limit. A dB of drive adds at most a dB through a limiter, so it never
///   overshoots (contract rule 5). At most `MAX_PASSES`.
/// - **Reach target** takes a secant step through its last two passes, aimed
///   half a tolerance under the target, at least the slope-one step and at
///   most `REACH_TARGET_MAX_STEP_DB`. It may overshoot; the landing trims
///   the remainder. It stops when a pass adds at least
///   `NO_PROGRESS_DRIVE_DB` of drive and the delivered loudness rises by
///   less than `NO_PROGRESS_LOUDNESS_LU`, but never while the drive is
///   below the material's clean cap ([`DriveSearch::with_peak_check_floor`]),
///   so it always goes at least as far as Clean would (A4). On that stop it
///   delivers its best pass, not its last ([`DriveSearch::delivered_pass`]).
///   At most `MAX_PASSES_REACH_TARGET`.
#[derive(Debug, Clone)]
pub struct DriveSearch {
    priority: LoudnessPriority,
    target: f32,
    cap: f32,
    peak_check_floor: f32,
    history: Vec<(f32, f32)>,
}

impl DriveSearch {
    /// `cap` is held inside the drive's ±24 dB range, so every drive tried
    /// is one the chain applies exactly and the reported drive is the drive
    /// used (rule 9). A clean cap below −24 dB (a stage so loud that even the
    /// lowest drive limits by more than the clean limit) stops the search at
    /// −24 dB. A cap that is not a number means no cap, as without a clean
    /// limit.
    pub fn new(priority: LoudnessPriority, target: f32, cap: f32) -> Self {
        Self {
            priority,
            target,
            cap: if cap.is_nan() {
                GAIN_STAGING_RANGE_DB
            } else {
                cap.clamp(-GAIN_STAGING_RANGE_DB, GAIN_STAGING_RANGE_DB)
            },
            peak_check_floor: f32::NEG_INFINITY,
            history: Vec::new(),
        }
    }

    /// V1, ruling 2 (A4): Reach target's no-progress stop may not fire on a
    /// pass whose drive is below `floor`, the clean cap for this material
    /// (the drive at which the limiter would take the clean limit). Below
    /// it Clean would still be driving, so a dip in the delivered loudness
    /// there is not the song's peaks holding it down. Held in the drive's
    /// range like the cap; not a number means no floor.
    pub fn with_peak_check_floor(mut self, floor: f32) -> Self {
        self.peak_check_floor = if floor.is_nan() {
            f32::NEG_INFINITY
        } else {
            floor.clamp(-GAIN_STAGING_RANGE_DB, GAIN_STAGING_RANGE_DB)
        };
        self
    }

    pub fn max_passes(&self) -> usize {
        match self.priority {
            LoudnessPriority::Clean => MAX_PASSES,
            LoudnessPriority::ReachTarget => MAX_PASSES_REACH_TARGET,
        }
    }

    pub fn cap(&self) -> f32 {
        self.cap
    }

    /// The first drive: the difference between the target and the loudness
    /// of the stages with the limiter idle, within the drive's range and the
    /// cap. `max`/`min` rather than `clamp`, which panics if its bounds ever
    /// cross (they cannot once `new` holds the cap in range).
    pub fn first_drive(&self, stage_lufs: f32) -> f32 {
        if stage_lufs.is_finite() && stage_lufs > UNUSABLE_LUFS {
            (self.target - stage_lufs)
                .max(-GAIN_STAGING_RANGE_DB)
                .min(self.cap)
        } else {
            0.0
        }
    }

    /// Record one pass (its drive and delivered loudness). Returns the next
    /// drive to try, or why the search stops.
    pub fn after_pass(&mut self, drive: f32, delivered_lufs: f32) -> Result<f32, DriveStop> {
        self.history.push((drive, delivered_lufs));
        if !delivered_lufs.is_finite() {
            return Err(DriveStop::Exhausted);
        }
        if delivered_lufs >= self.target - TARGET_TOLERANCE_LU {
            return Err(DriveStop::Reached);
        }
        let previous = self.history.len().checked_sub(2).map(|i| self.history[i]);
        if self.priority == LoudnessPriority::ReachTarget && drive >= self.peak_check_floor {
            if let Some((d0, l0)) = previous {
                if drive - d0 >= NO_PROGRESS_DRIVE_DB
                    && delivered_lufs - l0 < NO_PROGRESS_LOUDNESS_LU
                {
                    return Err(DriveStop::PeakCheck);
                }
            }
        }
        if drive >= self.cap {
            return Err(
                if self.priority == LoudnessPriority::Clean && self.cap < GAIN_STAGING_RANGE_DB {
                    DriveStop::CleanLimit
                } else {
                    DriveStop::Exhausted
                },
            );
        }
        if self.history.len() >= self.max_passes() {
            return Err(DriveStop::Exhausted);
        }
        let shortfall = self.target - delivered_lufs;
        let step = match (self.priority, previous) {
            (LoudnessPriority::ReachTarget, Some((d0, l0))) if drive > d0 => {
                let slope = ((delivered_lufs - l0) / (drive - d0)).clamp(0.1, 1.0);
                let aim = self.target - 0.5 * TARGET_TOLERANCE_LU;
                ((aim - delivered_lufs) / slope)
                    .clamp(shortfall, REACH_TARGET_MAX_STEP_DB.max(shortfall))
            }
            _ => shortfall,
        };
        Ok((drive + step).min(self.cap))
    }

    /// Which recorded pass to deliver once the search stops with `stop`.
    ///
    /// On Reach target's peak-check stop (V1, ruling 1): the loudest pass
    /// rendered, and among the passes less than `NO_PROGRESS_LOUDNESS_LU`
    /// quieter than it (the no-progress rule's own measure of "no louder"),
    /// the one with the least drive. The pass that tripped the stop added a
    /// dB or more of drive for less than that, so it is never the one. On
    /// every other stop, the last pass, as before.
    pub fn delivered_pass(&self, stop: DriveStop) -> usize {
        let last = self.history.len().saturating_sub(1);
        if stop != DriveStop::PeakCheck {
            return last;
        }
        let loudest = self
            .history
            .iter()
            .map(|&(_, l)| l)
            .filter(|l| l.is_finite())
            .fold(f32::NEG_INFINITY, f32::max);
        self.history
            .iter()
            .enumerate()
            .filter(|(_, &(_, l))| l.is_finite() && loudest - l < NO_PROGRESS_LOUDNESS_LU)
            .min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0))
            .map_or(last, |(i, _)| i)
    }

    /// Every pass recorded so far: its drive and delivered loudness.
    pub fn history(&self) -> &[(f32, f32)] {
        &self.history
    }
}

// ---------------------------------------------------------------------------
// Export resolution
// ---------------------------------------------------------------------------

/// One pass of the drive search, as rendered and measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassRecord {
    pub drive_db: f32,
    /// The limiter's largest gain reduction on this pass.
    pub load_db: f32,
    /// The pass's delivered loudness (landed and protected).
    pub delivered_lufs: f32,
}

/// What an export with auto gain staging delivers.
pub struct ExportOutcome {
    /// The delivered PCM: at the delivery rate, landed and protected.
    pub samples: Vec<f32>,
    pub measured: ProtectedPcm,
    /// Search passes run (each one a full delivery). When the delivered
    /// pass is not the last (Reach target's peak-check stop), it is
    /// rendered once more to deliver it.
    pub passes: usize,
    /// Why the drive search stopped.
    pub stop: DriveStop,
    /// Every search pass, in order.
    pub history: Vec<PassRecord>,
    /// The index in `history` of the pass delivered
    /// ([`DriveSearch::delivered_pass`]).
    pub delivered_pass: usize,
}

/// The clean cap for this material: the drive at which the limiter would
/// take exactly the clean limit off the loudest peak. `None` for silence.
fn clean_cap_db(ceiling_db: f32, detector: f32) -> Option<f32> {
    (detector > 0.0).then(|| ceiling_db + CLEAN_LIMIT_DB - 20.0 * detector.log10())
}

/// The search for one priority: Clean capped at the clean cap; Reach target
/// uncapped, with its peak check floored at it (V1, ruling 2).
fn drive_search(priority: LoudnessPriority, target: f32, clean_cap: Option<f32>) -> DriveSearch {
    let cap = match priority {
        LoudnessPriority::Clean => clean_cap.unwrap_or(f32::INFINITY),
        LoudnessPriority::ReachTarget => f32::INFINITY,
    };
    DriveSearch::new(priority, target, cap)
        .with_peak_check_floor(clean_cap.unwrap_or(f32::NEG_INFINITY))
}

fn cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|c| c.load(Ordering::Relaxed))
}

fn cancel_error() -> CommandError {
    CommandError::Render("auto gain staging cancelled".into())
}

/// The signal that reaches the limiter, with the stages' ring-out on the
/// `lookahead` frames of silence the export's tail flush also feeds it.
struct StageCapture {
    pre: Vec<f32>,
    frames: usize,
    lookahead: usize,
    channels: usize,
}

const PROGRESS_CHUNK_FRAMES: usize = 4096;
/// The share of an export's progress the stage capture takes.
const CAPTURE_PROGRESS: f32 = 0.4;

/// The share of an export's progress each search pass takes after the stage
/// capture: an equal share per possible pass, and for Reach target one more,
/// because its peak-check stop renders the delivered pass once more (V1).
/// That render then still moves the bar even after the last allowed pass.
fn pass_progress_span(priority: LoudnessPriority, max_passes: usize) -> f32 {
    let renders = max_passes + usize::from(priority == LoudnessPriority::ReachTarget);
    0.6 / renders as f32
}

fn capture_stages(
    chain: &mut MasteringChain,
    samples: &[f32],
    channels: usize,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(f32),
) -> CommandResult<StageCapture> {
    let frames = samples.len() / channels;
    let lookahead = chain.latency_frames();
    let mut pre = Vec::with_capacity((frames + lookahead) * channels);
    pre.extend_from_slice(&samples[..frames * channels]);
    pre.resize((frames + lookahead) * channels, 0.0);
    let total = frames + lookahead;
    // Exactly `process_stages_inplace` on every frame. With a thread to
    // spare from the offline budget, the EQ runs here and the dynamics
    // stages one block behind on a helper: bit-identical to one thread
    // (`MasteringChain::process_stages_offline`). The check before each
    // block runs here, so it also reports the blocks handed on so far.
    let started = std::cell::Cell::new(0_usize);
    let before_block = || {
        if cancelled(cancel) {
            return true;
        }
        let done = (started.get() * PROGRESS_CHUNK_FRAMES).min(total);
        if done > 0 {
            progress(CAPTURE_PROGRESS * done as f32 / total.max(1) as f32);
        }
        started.set(started.get() + 1);
        false
    };
    let workers = crate::peak_meter::lease_offline_workers(1);
    let completed = chain.process_stages_offline(
        &mut pre,
        channels,
        PROGRESS_CHUNK_FRAMES,
        &before_block,
        workers.extra(),
    );
    drop(workers);
    if !completed {
        return Err(cancel_error());
    }
    progress(CAPTURE_PROGRESS);
    Ok(StageCapture {
        pre,
        frames,
        lookahead,
        channels,
    })
}

/// Below this many frames per thread the detector scan is not worth
/// splitting.
const DETECTOR_MIN_FRAMES_PER_WORKER: usize = 1 << 17;

/// `Limiter::detector_level` of the whole capture, split across the thread
/// budget. Exact for any split: every frame's level is computed as the whole
/// scan computes it, and the result is their maximum
/// (`Limiter::detector_level_in`).
fn detector_level_on_budget(pre: &[f32], channels: usize) -> f32 {
    let frames = pre.len() / channels.max(1);
    crate::peak_meter::map_ranges_on_budget(frames, DETECTOR_MIN_FRAMES_PER_WORKER, |range| {
        Limiter::detector_level_in(pre, channels, range)
    })
    .into_iter()
    .fold(0.0_f32, f32::max)
}

/// The loudness of the stages with the limiter idle (the capture without the
/// ring-out frames).
fn stage_loudness(stage: &StageCapture, sample_rate: u32, channels: u16) -> f32 {
    crate::engine::measure_integrated_lufs(
        &stage.pre[..stage.frames * stage.channels],
        sample_rate,
        channels,
    )
    .unwrap_or(f32::NEG_INFINITY)
}

/// The two readings the search starts from: the loudness of the stages with
/// the limiter idle, and the level the limiter will react to. Both only read
/// the capture, so with a thread to spare the loudness is read beside the
/// detector scan instead of before it. Each is the same computation over the
/// same samples as before.
fn stage_readings(stage: &StageCapture, sample_rate: u32, channels: u16) -> (f32, f32) {
    let detector = || detector_level_on_budget(&stage.pre, stage.channels);
    let workers = crate::peak_meter::lease_offline_workers(1);
    if workers.extra() == 0 {
        return (stage_loudness(stage, sample_rate, channels), detector());
    }
    std::thread::scope(|scope| {
        let beside = std::thread::Builder::new()
            .name("gain-staging-loudness".into())
            .spawn_scoped(scope, || stage_loudness(stage, sample_rate, channels));
        match beside {
            Ok(reading) => {
                let level = detector();
                let lufs = reading
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
                (lufs, level)
            }
            // No thread to be had: one after the other, as before.
            Err(_) => (stage_loudness(stage, sample_rate, channels), detector()),
        }
    })
}

/// The one finished delivery a search keeps beside the pass it is
/// rendering. Reach target's peak-check stop delivers its best pass, not its
/// last ([`DriveSearch::delivered_pass`]); kept, that pass need not be
/// rendered a second time.
struct KeptDelivery {
    limit_bytes: usize,
    pass: Option<(usize, Vec<f32>, ProtectedPcm)>,
}

impl KeptDelivery {
    fn new(limit_bytes: usize) -> Self {
        Self {
            limit_bytes,
            pass: None,
        }
    }

    /// After pass `index`, when the search goes on: `choice` is the pass a
    /// peak-check stop would deliver now. The pass already kept stays if it
    /// is that choice; otherwise this pass takes its place (the choice
    /// itself, or the most recent one). A delivery over the limit is not
    /// kept, and nothing is.
    fn offer(&mut self, choice: usize, index: usize, delivered: Vec<f32>, measured: ProtectedPcm) {
        if matches!(self.pass, Some((kept, _, _)) if kept == choice) {
            return;
        }
        self.pass = (std::mem::size_of_val(&delivered[..]) <= self.limit_bytes)
            .then_some((index, delivered, measured));
    }

    /// The delivery of pass `index`, if that is the one kept. Never another
    /// pass's.
    fn take(&mut self, index: usize) -> Option<(Vec<f32>, ProtectedPcm)> {
        match self.pass.take() {
            Some((kept, delivered, measured)) if kept == index => Some((delivered, measured)),
            _ => None,
        }
    }
}

/// The largest delivery a search keeps beside the pass it is rendering
/// (about 11 minutes of 48 kHz stereo). A longer one is rendered once more
/// when it turns out to be the delivered pass, as every one was before.
const KEEP_DELIVERY_MAX_BYTES: usize = 256 << 20;

/// One limiter pass: the drive, a fresh limiter and the post-limiter stages,
/// aligned with the source as the export's tail flush aligns it. Returns the
/// audio and the limiter's load.
fn limiter_pass(
    chain: &MasteringChain,
    template: &Limiter,
    stage: &StageCapture,
    drive_db: f32,
    progress: &dyn Fn(f32),
) -> (Vec<f32>, f32) {
    let ch = stage.channels;
    let mut limiter = template.clone();
    // Exactly the gain `ChainCoeffs::from_settings` computes for this drive.
    let gain = (drive_db != 0.0).then(|| {
        10.0_f32.powf(drive_db.clamp(-GAIN_STAGING_RANGE_DB, GAIN_STAGING_RANGE_DB) / 20.0)
    });
    let mut out = vec![0.0_f32; stage.frames * ch];
    let mut frame = vec![0.0_f32; ch];
    let mut load = 0.0_f32;
    for i in 0..stage.frames + stage.lookahead {
        frame.copy_from_slice(&stage.pre[i * ch..(i + 1) * ch]);
        if let Some(g) = gain {
            for s in frame.iter_mut() {
                *s *= g;
            }
        }
        limiter.process_frame_inplace(&mut frame);
        load = load.max(limiter.gain_reduction_db());
        chain.apply_post_limiter(&mut frame);
        if i >= stage.lookahead {
            let j = i - stage.lookahead;
            out[j * ch..(j + 1) * ch].copy_from_slice(&frame);
        }
        if i % (PROGRESS_CHUNK_FRAMES * 16) == 0 {
            progress(i as f32 / (stage.frames + stage.lookahead).max(1) as f32);
        }
    }
    (out, load)
}

/// Resolve auto gain staging for a Track Master export and render it.
///
/// Returns `Ok(None)` when the feature is inert (switch off or absent, Album,
/// no loudness target, no usable source measurement): the caller renders as
/// today, and `settings.advanced.gain_staging_resolved` is left `None`.
/// Otherwise the resolved gains are written to
/// `settings.advanced.gain_staging_resolved` (for the receipt) and the
/// delivered PCM is returned.
#[allow(clippy::too_many_arguments)]
pub fn render_export(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &mut MasteringSettings,
    delivery_rate: u32,
    bits: u16,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(f32),
) -> CommandResult<Option<ExportOutcome>> {
    render_with_level(
        samples,
        sample_rate,
        channels,
        settings,
        None,
        delivery_rate,
        bits,
        cancel,
        progress,
    )
}

/// [`render_export`] with the source's level supplied. Audition passes the
/// track analysis's own measurement, which is the same function over the
/// same decoded samples, so the result is identical; `None` measures here.
#[allow(clippy::too_many_arguments)]
pub fn render_with_level(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &mut MasteringSettings,
    level: Option<&SourceLevel>,
    delivery_rate: u32,
    bits: u16,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(f32),
) -> CommandResult<Option<ExportOutcome>> {
    render_keeping(
        samples,
        sample_rate,
        channels,
        settings,
        level,
        delivery_rate,
        bits,
        KEEP_DELIVERY_MAX_BYTES,
        cancel,
        progress,
    )
}

/// [`render_with_level`] with the size up to which a finished pass's
/// delivery is kept in case the search ends up delivering it (a Reach
/// target peak-check stop). With 0 nothing is kept and that pass is rendered
/// once more, which gives the same audio: every pass is a pure function of
/// its drive. Tests compare the two.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_keeping(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &mut MasteringSettings,
    level: Option<&SourceLevel>,
    delivery_rate: u32,
    bits: u16,
    keep_limit_bytes: usize,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(f32),
) -> CommandResult<Option<ExportOutcome>> {
    Ok(search_drive(
        samples,
        sample_rate,
        channels,
        settings,
        level,
        delivery_rate,
        bits,
        true,
        keep_limit_bytes,
        cancel,
        progress,
    )?
    .map(|found| {
        let (samples, measured) = found
            .delivery
            .expect("an export's search always delivers its audio");
        ExportOutcome {
            samples,
            measured,
            passes: found.history.len(),
            stop: found.stop,
            history: found.history,
            delivered_pass: found.delivered_pass,
        }
    }))
}

/// Where the drive search settled.
struct Searched {
    /// The delivered pass's loudness.
    delivered_lufs: f32,
    stop: DriveStop,
    history: Vec<PassRecord>,
    delivered_pass: usize,
    /// The delivered audio and its measurements, when asked for.
    delivery: Option<(Vec<f32>, ProtectedPcm)>,
}

/// The export's drive search ([`render_export`]). Writes the delivered
/// pass's gains to `settings.advanced.gain_staging_resolved`. With
/// `deliver`, also returns that pass's audio: the last pass's own buffers,
/// or, when the delivered pass is an earlier one (Reach target's peak-check
/// stop), that pass's own buffers if they were kept (one delivery of up to
/// `keep_limit_bytes` is, the one such a stop would choose at that moment),
/// else that pass rendered once more, which is bit-identical because every
/// pass is a pure function of its drive. Audition needs only the gains and
/// the loudness, so it neither keeps nor renders again.
#[allow(clippy::too_many_arguments)]
fn search_drive(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &mut MasteringSettings,
    level: Option<&SourceLevel>,
    delivery_rate: u32,
    bits: u16,
    deliver: bool,
    keep_limit_bytes: usize,
    cancel: Option<&AtomicBool>,
    progress: &dyn Fn(f32),
) -> CommandResult<Option<Searched>> {
    settings.advanced.gain_staging_resolved = None;
    let priority = match settings.advanced.auto_gain_staging {
        Some(a) if a.enabled => a.priority,
        _ => return Ok(None),
    };
    let Some(target) = settings.effective_target_lufs().filter(|t| t.is_finite()) else {
        return Ok(None);
    };
    if settings.album.is_some() || samples.is_empty() {
        return Ok(None);
    }
    let measured_level;
    let level = match level {
        Some(level) => level,
        None => {
            measured_level = crate::analysis::measure_source_level(samples, sample_rate, channels)?;
            &measured_level
        }
    };
    let Some(level_in) = level_in_for(level) else {
        return Ok(None);
    };
    let ch = usize::from(channels.max(1));
    settings.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
        level_in_db: level_in,
        ..Default::default()
    });
    let mut chain = MasteringChain::new(sample_rate, ch, settings);
    let template = MasteringChain::fresh_limiter(sample_rate, ch, settings);
    let stage = capture_stages(&mut chain, samples, ch, cancel, progress)?;

    let ceiling_dbtp = settings.effective_ceiling_dbtp();
    let ceiling_db = 20.0 * chain.coeffs.ceiling_lin.log10();
    let (stage_lufs, detector) = stage_readings(&stage, sample_rate, channels);
    let mut search = drive_search(priority, target, clean_cap_db(ceiling_db, detector));
    let usable_stage = stage_lufs.is_finite() && stage_lufs > UNUSABLE_LUFS;
    let mut drive = search.first_drive(stage_lufs);
    let max_passes = search.max_passes();
    // One pass: the drive, the limiter and post-limiter stages, the
    // export's conversion and its qualified finalizer.
    let render_pass = |drive: f32, progress: &dyn Fn(f32)| -> CommandResult<_> {
        let (rendered, load) = limiter_pass(&chain, &template, &stage, drive, progress);
        let mut delivered = if delivery_rate != sample_rate {
            crate::sample_rate::convert_interleaved(
                &rendered,
                sample_rate,
                delivery_rate,
                channels,
            )?
        } else {
            rendered
        };
        let measured = crate::output_protection::finalize(
            &mut delivered,
            delivery_rate,
            channels,
            bits,
            Some(target),
            ceiling_dbtp,
            cancel,
        )?;
        Ok((delivered, measured, load))
    };

    let mut history = Vec::new();
    let mut kept = KeptDelivery::new(keep_limit_bytes);
    loop {
        if cancelled(cancel) {
            return Err(cancel_error());
        }
        // Progress keeps moving through every pass: 0.4 for the stages, then
        // an equal share per possible render.
        let passes = history.len();
        let span = pass_progress_span(priority, max_passes);
        let pass_start = CAPTURE_PROGRESS + span * passes as f32;
        let (delivered, measured, load) =
            render_pass(drive, &|f: f32| progress(pass_start + span * 0.8 * f))?;
        history.push(PassRecord {
            drive_db: drive,
            load_db: load,
            delivered_lufs: measured.lufs,
        });
        progress(pass_start + span);
        let next = if usable_stage {
            search.after_pass(drive, measured.lufs)
        } else {
            Err(DriveStop::Exhausted)
        };
        let stop = match next {
            Ok(next_drive) => {
                // Only Reach target can deliver a pass that is not its last.
                if deliver && priority == LoudnessPriority::ReachTarget {
                    kept.offer(
                        search.delivered_pass(DriveStop::PeakCheck),
                        history.len() - 1,
                        delivered,
                        measured,
                    );
                }
                drive = next_drive;
                continue;
            }
            Err(stop) => stop,
        };
        let delivered_pass = if usable_stage {
            search.delivered_pass(stop)
        } else {
            history.len() - 1
        };
        let mut chosen = history[delivered_pass];
        let delivery = if !deliver {
            None
        } else if delivered_pass + 1 == history.len() {
            Some((delivered, measured))
        } else if let Some((kept_audio, kept_measured)) = kept.take(delivered_pass) {
            // That pass's own buffers, as it was rendered and measured.
            debug_assert_eq!(
                kept_measured.lufs.to_bits(),
                chosen.delivered_lufs.to_bits()
            );
            Some((kept_audio, kept_measured))
        } else {
            drop(delivered);
            if cancelled(cancel) {
                return Err(cancel_error());
            }
            let from = CAPTURE_PROGRESS + span * history.len() as f32;
            let (again, again_measured, again_load) =
                render_pass(chosen.drive_db, &|f: f32| progress(from + span * 0.8 * f))?;
            // Every pass is a pure function of its drive, so this equals the
            // recorded pass; report what is delivered either way (rule 9).
            debug_assert_eq!(again_load.to_bits(), chosen.load_db.to_bits());
            debug_assert_eq!(
                again_measured.lufs.to_bits(),
                chosen.delivered_lufs.to_bits()
            );
            chosen.load_db = again_load;
            chosen.delivered_lufs = again_measured.lufs;
            Some((again, again_measured))
        };
        settings.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
            level_in_db: level_in,
            limiter_drive_db: chosen.drive_db,
            limiter_load_db: chosen.load_db,
            stopped_at_clean_limit: stop == DriveStop::CleanLimit,
            stopped_by_peak_check: stop == DriveStop::PeakCheck,
        });
        progress(1.0);
        return Ok(Some(Searched {
            delivered_lufs: chosen.delivered_lufs,
            stop,
            history,
            delivered_pass,
            delivery,
        }));
    }
}

// ---------------------------------------------------------------------------
// Audition (Slice 5)
// ---------------------------------------------------------------------------

/// One song's resolution, as audition uses and shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resolution {
    /// The gains the chain applies.
    pub gains: ResolvedGainStaging,
    /// The delivered loudness of the resolution's delivered pass: what an
    /// export with these settings delivers.
    pub delivered_lufs: f32,
    pub target_lufs: f32,
}

impl Resolution {
    /// The line while this estimate plays and the exact result is pending.
    pub fn estimated_readout(&self) -> AutoGainStagingReadout {
        AutoGainStagingReadout::Estimated {
            level_in_db: self.gains.level_in_db,
            limiter_drive_db: self.gains.limiter_drive_db,
            limiter_load_db: self.gains.limiter_load_db.max(0.0),
            stopped_at_clean_limit: self.gains.stopped_at_clean_limit,
            stopped_by_peak_check: self.gains.stopped_by_peak_check,
            delivered_lufs: self.delivered_lufs,
            target_lufs: self.target_lufs,
        }
    }

    pub fn readout(&self) -> AutoGainStagingReadout {
        AutoGainStagingReadout::Settled {
            level_in_db: self.gains.level_in_db,
            limiter_drive_db: self.gains.limiter_drive_db,
            limiter_load_db: self.gains.limiter_load_db.max(0.0),
            stopped_at_clean_limit: self.gains.stopped_at_clean_limit,
            stopped_by_peak_check: self.gains.stopped_by_peak_check,
            delivered_lufs: self.delivered_lufs,
            target_lufs: self.target_lufs,
        }
    }
}

/// Resolve the gains for audition by running the export's own resolution
/// ([`render_with_level`]'s search) for the delivery these settings describe,
/// without rendering the delivered pass again when it is not the last. The
/// preview's settings already carry the export format
/// (`audio::output_route::preview_settings`), so the delivery rate and bit
/// depth are the export's, and the result equals what that export resolves.
/// `None` when the feature is inert. Never called on the audio thread.
pub fn resolve_preview(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    level: Option<&SourceLevel>,
    cancel: Option<&AtomicBool>,
) -> CommandResult<Option<Resolution>> {
    let mut resolved = settings.clone();
    resolved.volume_match = false;
    let delivery_rate = resolved.effective_sample_rate(sample_rate);
    let bits = resolved.effective_bit_depth();
    let Some(target_lufs) = resolved.effective_target_lufs() else {
        return Ok(None);
    };
    let found = search_drive(
        samples,
        sample_rate,
        channels,
        &mut resolved,
        level,
        delivery_rate,
        bits,
        false,
        0,
        cancel,
        &|_| {},
    )?;
    Ok(found.and_then(|found| {
        resolved
            .advanced
            .gain_staging_resolved
            .map(|gains| Resolution {
                gains,
                delivered_lufs: found.delivered_lufs,
                target_lufs,
            })
    }))
}

// ---------------------------------------------------------------------------
// Audition's fast estimate (Slice 8)
// ---------------------------------------------------------------------------

/// Each parallel chunk first runs this much audio before its own range, so
/// the stages' and the limiter's state (filters, envelopes, lookahead) has
/// settled. Measured on the reference song: chunked captures then match the
/// one-thread capture to within 2e-7 per sample.
const ESTIMATE_WARMUP_SECONDS: f64 = 2.0;
/// The estimate's chunks are never shorter than this many frames. A song is
/// cut into as many chunks as the largest worker budget makes (16), or
/// fewer when they would be shorter than this, the same way on every
/// machine (`peak_meter::map_fixed_ranges_on_budget`, F09): where the chunks
/// are cut changes the estimate a little, so it must not follow the core
/// count.
const ESTIMATE_MIN_FRAMES_PER_WORKER: usize = 1 << 17;
/// Frames before each chunk the true-peak reading also sees, so the
/// oversampler's filter has history at the chunk edge.
const ESTIMATE_PEAK_OVERLAP_FRAMES: usize = 256;
/// The peak reading the estimate's emulated final check uses. Audition ships
/// the lowpass half alone, for Clean only (Slice 8, the planning session's
/// option 1). The other readings are research: they exist only in test
/// builds and with the research runner's `gain-staging-research` feature, so
/// nothing can make a release build play them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstimatePeak {
    /// The recorded-lowpass half of the export's qualified peak meter, which
    /// equals the qualified reading on most music at a fraction of its cost.
    Lowpass,
    /// A BS.1770 4x true peak. On a limited master it reads the limiter's
    /// own ceiling, so it misses every pull-down of the final check.
    #[cfg(any(test, feature = "gain-staging-research"))]
    FourX,
    /// Both halves of the qualified meter on every pass: the export's own
    /// reading, at close to its cost.
    #[cfg(any(test, feature = "gain-staging-research"))]
    Qualified,
    /// The lowpass reading on every pass, then both halves once, on the pass
    /// the search stopped at. When the two would land that pass differently
    /// (the finite-sinc half reads higher and the peak binds), the search
    /// runs again with the qualified reading on every pass.
    #[cfg(any(test, feature = "gain-staging-research"))]
    Verified,
}
/// [`EstimatePeak::Verified`] keeps its lowpass search when the qualified
/// reading lands the stopping pass within this of the lowpass landing.
#[cfg(any(test, feature = "gain-staging-research"))]
const ESTIMATE_VERIFY_TOLERANCE_LU: f32 = 0.05;

fn cancelled_error(cancel: Option<&AtomicBool>) -> CommandResult<()> {
    if cancelled(cancel) {
        Err(cancel_error())
    } else {
        Ok(())
    }
}

/// The stage capture, in the estimate's fixed chunks, run on the shared
/// thread budget. Each chunk builds its own chain and warms it on the audio
/// just before its range.
fn capture_stages_parallel(
    settings: &MasteringSettings,
    samples: &[f32],
    sample_rate: u32,
    channels: usize,
    lookahead: usize,
    cancel: Option<&AtomicBool>,
) -> CommandResult<Vec<f32>> {
    let frames = samples.len() / channels;
    let total = frames + lookahead;
    let warm = (ESTIMATE_WARMUP_SECONDS * f64::from(sample_rate)) as usize;
    let zero = vec![0.0_f32; channels];
    let input = |f: usize| -> &[f32] {
        if f < frames {
            &samples[f * channels..(f + 1) * channels]
        } else {
            &zero
        }
    };
    let parts = crate::peak_meter::map_fixed_ranges_on_budget(
        total,
        ESTIMATE_MIN_FRAMES_PER_WORKER,
        |range| -> Option<Vec<f32>> {
            let mut chain = MasteringChain::new(sample_rate, channels, settings);
            let mut frame = vec![0.0_f32; channels];
            for f in range.start.saturating_sub(warm)..range.start {
                frame.copy_from_slice(input(f));
                chain.process_stages_inplace(&mut frame);
            }
            let mut out = Vec::with_capacity(range.len() * channels);
            for (n, f) in range.enumerate() {
                if n % PROGRESS_CHUNK_FRAMES == 0 && cancelled(cancel) {
                    return None;
                }
                frame.copy_from_slice(input(f));
                chain.process_stages_inplace(&mut frame);
                out.extend_from_slice(&frame);
            }
            Some(out)
        },
    );
    let mut pre = Vec::with_capacity(total * channels);
    for part in parts {
        pre.extend_from_slice(&part.ok_or_else(cancel_error)?);
    }
    Ok(pre)
}

/// One limiter pass, in the estimate's fixed chunks, run on the shared thread
/// budget, each chunk with its own limiter warmed on the driven signal just
/// before its range.
#[allow(clippy::too_many_arguments)]
fn limiter_pass_parallel(
    chain: &MasteringChain,
    template: &Limiter,
    pre: &[f32],
    channels: usize,
    lookahead: usize,
    drive_db: f32,
    sample_rate: u32,
    cancel: Option<&AtomicBool>,
) -> CommandResult<(Vec<f32>, f32)> {
    let total = pre.len() / channels;
    let warm = (ESTIMATE_WARMUP_SECONDS * f64::from(sample_rate)) as usize;
    let gain = (drive_db != 0.0).then(|| {
        10.0_f32.powf(drive_db.clamp(-GAIN_STAGING_RANGE_DB, GAIN_STAGING_RANGE_DB) / 20.0)
    });
    let parts = crate::peak_meter::map_fixed_ranges_on_budget(
        total,
        ESTIMATE_MIN_FRAMES_PER_WORKER,
        |range| -> Option<(Vec<f32>, f32)> {
            let mut limiter = template.clone();
            let mut frame = vec![0.0_f32; channels];
            let drive = |frame: &mut [f32], i: usize| {
                frame.copy_from_slice(&pre[i * channels..(i + 1) * channels]);
                if let Some(g) = gain {
                    for s in frame.iter_mut() {
                        *s *= g;
                    }
                }
            };
            for i in range.start.saturating_sub(warm)..range.start {
                drive(&mut frame, i);
                limiter.process_frame_inplace(&mut frame);
            }
            let mut out = Vec::with_capacity(range.len() * channels);
            let mut load = 0.0_f32;
            for (n, i) in range.enumerate() {
                if n % PROGRESS_CHUNK_FRAMES == 0 && cancelled(cancel) {
                    return None;
                }
                drive(&mut frame, i);
                limiter.process_frame_inplace(&mut frame);
                load = load.max(limiter.gain_reduction_db());
                chain.apply_post_limiter(&mut frame);
                if i >= lookahead {
                    out.extend_from_slice(&frame);
                }
            }
            Some((out, load))
        },
    );
    let mut rendered = Vec::with_capacity((total - lookahead.min(total)) * channels);
    let mut load = 0.0_f32;
    for part in parts {
        let (out, part_load) = part.ok_or_else(cancel_error)?;
        rendered.extend_from_slice(&out);
        load = load.max(part_load);
    }
    Ok((rendered, load))
}

/// The detector level of the whole signal, in the estimate's fixed chunks,
/// with an overlap so every frame sees its filter history.
fn detector_level_parallel(pre: &[f32], channels: usize) -> f32 {
    let frames = pre.len() / channels;
    crate::peak_meter::map_fixed_ranges_on_budget(frames, ESTIMATE_MIN_FRAMES_PER_WORKER, |range| {
        let from = range.start.saturating_sub(ESTIMATE_PEAK_OVERLAP_FRAMES);
        Limiter::detector_level(&pre[from * channels..range.end * channels], channels)
    })
    .into_iter()
    .fold(0.0_f32, f32::max)
}

/// A linear peak in dBTP.
fn linear_dbtp(value: f64) -> f32 {
    if value > 0.0 {
        20.0 * value.log10() as f32
    } else {
        f32::NEG_INFINITY
    }
}

fn estimate_peak_error(e: &str) -> CommandError {
    CommandError::Render(format!("estimate peak: {e}"))
}

/// The loudness of `pcm` and its peak reading, split across the thread budget.
fn loudness_and_peak(
    pcm: &[f32],
    rate: u32,
    channels: u16,
    peak: EstimatePeak,
    cancel: Option<&AtomicBool>,
) -> CommandResult<(f32, f32)> {
    let lufs = loudness_parallel(pcm, rate, channels)?;
    let ch = usize::from(channels.max(1));
    let stop = || cancelled(cancel);
    let upper = match peak {
        EstimatePeak::Lowpass => crate::peak_meter::lowpass_upper(pcm, ch, stop),
        #[cfg(any(test, feature = "gain-staging-research"))]
        EstimatePeak::Verified => crate::peak_meter::lowpass_upper(pcm, ch, stop),
        #[cfg(any(test, feature = "gain-staging-research"))]
        EstimatePeak::FourX => return Ok((lufs, four_x_true_peak(pcm, rate, channels)?)),
        #[cfg(any(test, feature = "gain-staging-research"))]
        EstimatePeak::Qualified => crate::peak_meter::lowpass_upper(pcm, ch, stop)
            .and_then(|lowpass| Ok(lowpass.max(crate::peak_meter::finite_upper(pcm, ch, stop)?))),
    }
    .map_err(estimate_peak_error)?;
    Ok((lufs, linear_dbtp(upper)))
}

fn estimate_loudness_error(e: ebur128::Error) -> CommandError {
    CommandError::Render(format!("estimate loudness: {e}"))
}

/// The integrated loudness of `pcm`: one meter per chunk of the estimate's
/// fixed layout, combined by `loudness_global_multiple`. The chunks' meters
/// do not see each other's history, so the reading depends a little on
/// where the chunks are cut; this is the reading that made the estimate
/// follow the worker budget before the layout was fixed (F09).
fn loudness_parallel(pcm: &[f32], rate: u32, channels: u16) -> CommandResult<f32> {
    use ebur128::{EbuR128, Mode};
    let ch = usize::from(channels.max(1));
    let frames = pcm.len() / ch;
    let parts = crate::peak_meter::map_fixed_ranges_on_budget(
        frames,
        ESTIMATE_MIN_FRAMES_PER_WORKER,
        |range| -> Result<EbuR128, ebur128::Error> {
            let mut loud = EbuR128::new(u32::from(channels), rate, Mode::I)?;
            loud.add_frames_f32(&pcm[range.start * ch..range.end * ch])?;
            Ok(loud)
        },
    );
    let meters = parts
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .map_err(estimate_loudness_error)?;
    Ok(EbuR128::loudness_global_multiple(meters.iter()).map_err(estimate_loudness_error)? as f32)
}

/// A 4x true peak of `pcm` in dBTP (research only), split across the thread
/// budget with an overlap so the oversampler has history at chunk edges.
#[cfg(any(test, feature = "gain-staging-research"))]
fn four_x_true_peak(pcm: &[f32], rate: u32, channels: u16) -> CommandResult<f32> {
    use ebur128::{EbuR128, Mode};
    let ch = usize::from(channels.max(1));
    let frames = pcm.len() / ch;
    let parts = crate::peak_meter::map_fixed_ranges_on_budget(
        frames,
        ESTIMATE_MIN_FRAMES_PER_WORKER,
        |range| -> Result<f64, ebur128::Error> {
            let from = range.start.saturating_sub(ESTIMATE_PEAK_OVERLAP_FRAMES);
            let mut peak = EbuR128::new(u32::from(channels), rate, Mode::TRUE_PEAK)?;
            peak.add_frames_f32(&pcm[from * ch..range.end * ch])?;
            let mut tp = 0.0_f64;
            for c in 0..u32::from(channels) {
                tp = tp.max(peak.true_peak(c)?);
            }
            Ok(tp)
        },
    );
    let mut tp = 0.0_f64;
    for part in parts {
        tp = tp.max(part.map_err(estimate_loudness_error)?);
    }
    Ok(linear_dbtp(tp))
}

/// What every pass of one estimate shares.
struct EstimatePasses<'a> {
    chain: &'a MasteringChain,
    template: &'a Limiter,
    pre: &'a [f32],
    channels: u16,
    lookahead: usize,
    sample_rate: u32,
    delivery_rate: u32,
    priority: LoudnessPriority,
    target: f32,
    clean_cap: Option<f32>,
    ceiling_dbtp: f32,
    stage_lufs: f32,
    level_in: f32,
    margin_db: f32,
}

/// Where one estimate search stopped, with the delivered audio and readings
/// of the pass it stopped on (which only the research reading
/// [`EstimatePeak::Verified`] checks again).
#[cfg_attr(not(any(test, feature = "gain-staging-research")), allow(dead_code))]
struct EstimateStop {
    resolution: Resolution,
    delivered_pcm: Vec<f32>,
    raw_lufs: f32,
    peak_dbtp: f32,
}

impl EstimatePasses<'_> {
    /// The export's landing rule (`ceiling_bounded_landing_delta_db`) for one
    /// pass's loudness and peak reading, in dB: toward the target, bounded
    /// by the peak's headroom under the ceiling, and no boost on an unknown
    /// peak.
    fn landing_db(&self, raw_lufs: f32, peak_dbtp: f32) -> f32 {
        crate::engine::ceiling_bounded_landing_delta_db(
            raw_lufs.is_finite().then_some(raw_lufs),
            peak_dbtp.is_finite().then_some(peak_dbtp + self.margin_db),
            Some(self.target),
            self.ceiling_dbtp,
        )
    }

    /// One pass's delivered loudness under the export's landing rule.
    fn landed(&self, raw_lufs: f32, peak_dbtp: f32) -> f32 {
        raw_lufs + self.landing_db(raw_lufs, peak_dbtp)
    }

    /// The drive search with `peak` as every pass's reading, with the
    /// export's rules: the same cap, peak-check floor and delivered pass.
    fn search(
        &self,
        peak: EstimatePeak,
        cancel: Option<&AtomicBool>,
    ) -> CommandResult<EstimateStop> {
        let ch = usize::from(self.channels.max(1));
        let mut search = drive_search(self.priority, self.target, self.clean_cap);
        let usable_stage = self.stage_lufs.is_finite() && self.stage_lufs > UNUSABLE_LUFS;
        let mut drive = search.first_drive(self.stage_lufs);
        // One pass's delivered audio (before landing) and its load.
        let render = |drive: f32| -> CommandResult<(Vec<f32>, f32)> {
            let (rendered, load) = limiter_pass_parallel(
                self.chain,
                self.template,
                self.pre,
                ch,
                self.lookahead,
                drive,
                self.sample_rate,
                cancel,
            )?;
            let delivered_pcm = if self.delivery_rate != self.sample_rate {
                crate::sample_rate::convert_interleaved(
                    &rendered,
                    self.sample_rate,
                    self.delivery_rate,
                    self.channels,
                )?
            } else {
                rendered
            };
            Ok((delivered_pcm, load))
        };
        // Each pass: drive, load, landed loudness, raw loudness, peak.
        let mut passes: Vec<(f32, f32, f32, f32, f32)> = Vec::new();
        loop {
            cancelled_error(cancel)?;
            let (delivered_pcm, load) = render(drive)?;
            let (raw_lufs, peak_dbtp) = loudness_and_peak(
                &delivered_pcm,
                self.delivery_rate,
                self.channels,
                peak,
                cancel,
            )?;
            let delivered = self.landed(raw_lufs, peak_dbtp);
            passes.push((drive, load, delivered, raw_lufs, peak_dbtp));
            let next = if usable_stage {
                search.after_pass(drive, delivered)
            } else {
                Err(DriveStop::Exhausted)
            };
            let stop = match next {
                Ok(next_drive) => {
                    drive = next_drive;
                    continue;
                }
                Err(stop) => stop,
            };
            let chosen = if usable_stage {
                search.delivered_pass(stop)
            } else {
                passes.len() - 1
            };
            let (drive, load, delivered, raw_lufs, peak_dbtp) = passes[chosen];
            // Only Reach target's peak-check stop delivers an earlier pass,
            // which only the research readings search; render it again for
            // the verified reading's check.
            let delivered_pcm = if chosen + 1 == passes.len() {
                delivered_pcm
            } else {
                drop(delivered_pcm);
                render(drive)?.0
            };
            return Ok(EstimateStop {
                resolution: Resolution {
                    gains: ResolvedGainStaging {
                        level_in_db: self.level_in,
                        limiter_drive_db: drive,
                        limiter_load_db: load,
                        stopped_at_clean_limit: stop == DriveStop::CleanLimit,
                        stopped_by_peak_check: stop == DriveStop::PeakCheck,
                    },
                    delivered_lufs: delivered,
                    target_lufs: self.target,
                },
                delivered_pcm,
                raw_lufs,
                peak_dbtp,
            });
        }
    }

    /// [`EstimatePeak::Verified`]: the lowpass search, kept when the
    /// qualified reading of its stopping pass lands that pass within
    /// [`ESTIMATE_VERIFY_TOLERANCE_LU`]; otherwise the qualified search.
    /// The flag says whether the search ran again.
    #[cfg(any(test, feature = "gain-staging-research"))]
    fn verified(&self, cancel: Option<&AtomicBool>) -> CommandResult<(EstimateStop, bool)> {
        let first = self.search(EstimatePeak::Lowpass, cancel)?;
        let ch = usize::from(self.channels.max(1));
        let finite =
            crate::peak_meter::finite_upper(&first.delivered_pcm, ch, || cancelled(cancel))
                .map_err(estimate_peak_error)?;
        let landed = self.landed(first.raw_lufs, first.peak_dbtp.max(linear_dbtp(finite)));
        let lowpass = first.resolution.delivered_lufs;
        if landed == lowpass || (landed - lowpass).abs() < ESTIMATE_VERIFY_TOLERANCE_LU {
            Ok((first, false))
        } else {
            Ok((self.search(EstimatePeak::Qualified, cancel)?, true))
        }
    }
}

/// Whether audition plays a fast estimate for these settings: with the
/// switch on and priority Clean only (Slice 8, option 1). On Clean the drive
/// never passes the clean limit, and a low peak reading makes the search
/// stop sooner rather than later. Reach target waits for the exact result:
/// on bright material the export's no-progress peak check stops its search
/// early, which a cheap peak reading cannot see (a test pins the case).
pub fn has_estimate(settings: &MasteringSettings) -> bool {
    matches!(
        settings.advanced.auto_gain_staging,
        Some(a) if a.enabled && a.priority == LoudnessPriority::Clean
    )
}

/// Audition's fast estimate (Slice 8): the gains, and the preview landing it
/// predicts for them (V2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    pub resolution: Resolution,
    /// The landing gain the estimate predicts for its own delivered pass: the
    /// export's landing rule on that pass's loudness and lowpass peak
    /// reading, for these settings, and never a boost. Audition plays it,
    /// with `Preview LUFS` on, until the real landing of the estimate's chain
    /// is measured.
    ///
    /// - Never a boost, so the estimate never plays louder than its chain
    ///   does with `Preview LUFS` off, and never boosts where the real
    ///   landing would not. On the development material the real landing's
    ///   boosts were at most 0.07 dB, so the cap costs nothing measurable.
    /// - The real reading adds the finite-sinc half, so on bright material
    ///   the prediction can be louder than the real landing (up to 1.7 dB
    ///   on Funkorama) until that is measured.
    pub landing_gain_lin: f32,
}

/// A fast estimate of the gains [`resolve_preview`] resolves, for audition
/// only (Slice 8), when [`has_estimate`] says so; otherwise `None`. It runs
/// the same drive search with the same rules, but:
///
/// - the stage capture and every limiter pass run in chunks, each warmed on
///   the audio before it, as many at once as the worker budget allows; the
///   chunks are cut the same way on every machine, so the estimate does not
///   depend on the core count or on what else is using the budget (F09);
/// - each pass's delivered loudness is the export's landing rule
///   (`ceiling_bounded_landing_delta_db`) applied to the pass's loudness and
///   the lowpass half of the qualified peak meter, instead of the qualified
///   finalizer.
///
/// Exports never use it: `render_export` is untouched. `level` is the track
/// analysis's own measurement when audition has it.
pub fn estimate_preview(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    level: Option<&SourceLevel>,
    cancel: Option<&AtomicBool>,
) -> CommandResult<Option<Estimate>> {
    if !has_estimate(settings) {
        return Ok(None);
    }
    Ok(estimate_run(
        samples,
        sample_rate,
        channels,
        settings,
        level,
        EstimatePeak::Lowpass,
        0.0,
        cancel,
    )?
    .map(|(resolution, _, landing_db)| Estimate {
        resolution,
        landing_gain_lin: if landing_db < 0.0 {
            10.0_f32.powf(landing_db / 20.0)
        } else {
            1.0
        },
    }))
}

/// The estimate with any reading and true-peak margin, for either priority:
/// research only (the runner's F1 measurements and tests). The flag says
/// whether [`EstimatePeak::Verified`] ran its search again.
#[cfg(any(test, feature = "gain-staging-research"))]
#[allow(clippy::too_many_arguments)]
pub fn estimate_preview_with(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    level: Option<&SourceLevel>,
    peak: EstimatePeak,
    true_peak_margin_db: f32,
    cancel: Option<&AtomicBool>,
) -> CommandResult<Option<(Resolution, bool)>> {
    Ok(estimate_run(
        samples,
        sample_rate,
        channels,
        settings,
        level,
        peak,
        true_peak_margin_db,
        cancel,
    )?
    .map(|(resolution, searched_again, _)| (resolution, searched_again)))
}

/// The estimate for any priority with one reading and margin: its
/// resolution, whether the verified reading searched again, and the landing
/// in dB its delivered pass predicts.
#[allow(clippy::too_many_arguments)]
fn estimate_run(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    settings: &MasteringSettings,
    level: Option<&SourceLevel>,
    peak: EstimatePeak,
    true_peak_margin_db: f32,
    cancel: Option<&AtomicBool>,
) -> CommandResult<Option<(Resolution, bool, f32)>> {
    let mut resolved = settings.clone();
    resolved.volume_match = false;
    resolved.advanced.gain_staging_resolved = None;
    let priority = match resolved.advanced.auto_gain_staging {
        Some(a) if a.enabled => a.priority,
        _ => return Ok(None),
    };
    let Some(target) = resolved.effective_target_lufs().filter(|t| t.is_finite()) else {
        return Ok(None);
    };
    if resolved.album.is_some() || samples.is_empty() {
        return Ok(None);
    }
    let measured_level;
    let level = match level {
        Some(level) => level,
        None => {
            measured_level = crate::analysis::measure_source_level(samples, sample_rate, channels)?;
            &measured_level
        }
    };
    let Some(level_in) = level_in_for(level) else {
        return Ok(None);
    };
    let delivery_rate = resolved.effective_sample_rate(sample_rate);
    let ceiling_dbtp = resolved.effective_ceiling_dbtp();
    let ch = usize::from(channels.max(1));
    resolved.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
        level_in_db: level_in,
        ..Default::default()
    });
    let chain = MasteringChain::new(sample_rate, ch, &resolved);
    let template = MasteringChain::fresh_limiter(sample_rate, ch, &resolved);
    let lookahead = chain.latency_frames();
    let frames = samples.len() / ch;
    let pre = capture_stages_parallel(&resolved, samples, sample_rate, ch, lookahead, cancel)?;
    cancelled_error(cancel)?;
    let stage_lufs =
        crate::engine::measure_integrated_lufs(&pre[..frames * ch], sample_rate, channels)
            .unwrap_or(f32::NEG_INFINITY);
    let detector = detector_level_parallel(&pre, ch);
    let ceiling_db = 20.0 * chain.coeffs.ceiling_lin.log10();
    let clean_cap = clean_cap_db(ceiling_db, detector);
    let passes = EstimatePasses {
        chain: &chain,
        template: &template,
        pre: &pre,
        channels,
        lookahead,
        sample_rate,
        delivery_rate,
        priority,
        target,
        clean_cap,
        ceiling_dbtp,
        stage_lufs,
        level_in,
        margin_db: true_peak_margin_db,
    };
    let (stop, searched_again) = match peak {
        #[cfg(any(test, feature = "gain-staging-research"))]
        EstimatePeak::Verified => passes.verified(cancel)?,
        other => (passes.search(other, cancel)?, false),
    };
    let landing_db = passes.landing_db(stop.raw_lufs, stop.peak_dbtp);
    Ok(Some((stop.resolution, searched_again, landing_db)))
}

/// What the line shows when the feature cannot run for these settings
/// (decision A7), or `None` when it is off.
pub fn inert_readout(settings: &MasteringSettings, album: bool) -> Option<AutoGainStagingReadout> {
    if !settings.auto_gain_staging_enabled() {
        return None;
    }
    if album || settings.album.is_some() {
        return Some(AutoGainStagingReadout::Album);
    }
    if settings
        .effective_target_lufs()
        .is_none_or(|t| !t.is_finite())
    {
        return Some(AutoGainStagingReadout::NoTarget);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Universal at 80% with its compressor engaged and some EQ, so every
    /// stage ahead of the limiter does work.
    fn capture_test_settings() -> MasteringSettings {
        MasteringSettings {
            preset: crate::types::Preset::Universal,
            intensity: 0.8,
            eq_sub_db: 0.0,
            eq_low_db: 2.0,
            eq_low_mid_db: 0.0,
            eq_mid_db: -1.0,
            eq_high_mid_db: 0.0,
            eq_high_db: 1.5,
            eq_sparkle_db: 0.0,
            eq_bands: crate::types::EqBandFrequencies::default(),
            volume_match: false,
            source_lufs_integrated: None,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            delivery_profile: crate::types::DeliveryProfile::Custom,
            album: None,
            advanced: Default::default(),
        }
    }

    /// `perf-4`. The stage capture (EQ and dynamics on two threads when one
    /// is free) and the two readings the search starts from (read side by
    /// side, the detector scan split across the budget) are, to the bit,
    /// the one-thread capture and readings the search used before.
    #[test]
    fn the_stage_capture_and_its_readings_are_exact_on_any_budget() {
        let (rate, ch) = (48_000_u32, 2_usize);
        // Long enough that the detector scan really splits (four ranges).
        let frames = 4 * DETECTOR_MIN_FRAMES_PER_WORKER + 12_345;
        let mut seed = 0x2545_f491_u32;
        let samples: Vec<f32> = (0..frames * ch)
            .map(|i| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let noise = (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
                let t = (i / ch) as f32 / rate as f32;
                0.25 * noise
                    + 0.5 * (std::f32::consts::TAU * 110.0 * t).sin()
                    + if i % 40_009 == 0 { 0.9 } else { 0.0 }
            })
            .collect();
        let settings = capture_test_settings();

        // One thread, frame by frame.
        let mut chain = MasteringChain::new(rate, ch, &settings);
        let lookahead = chain.latency_frames();
        let mut reference = samples.clone();
        reference.resize((frames + lookahead) * ch, 0.0);
        for frame in reference.chunks_exact_mut(ch) {
            chain.process_stages_inplace(frame);
        }
        let reference_lufs =
            crate::engine::measure_integrated_lufs(&reference[..frames * ch], rate, ch as u16)
                .unwrap();
        let reference_level = Limiter::detector_level(&reference, ch);
        assert!(reference_lufs.is_finite() && reference_level > 0.0);

        let mut chain = MasteringChain::new(rate, ch, &settings);
        let reported = std::cell::RefCell::new(Vec::new());
        let stage = capture_stages(&mut chain, &samples, ch, None, &|f| {
            reported.borrow_mut().push(f)
        })
        .unwrap();
        assert_eq!((stage.frames, stage.lookahead), (frames, lookahead));
        assert!(stage
            .pre
            .iter()
            .zip(&reference)
            .all(|(a, b)| a.to_bits() == b.to_bits()));
        assert_eq!(stage.pre.len(), reference.len());
        // The bar: never back, ends at the capture's share.
        let reported = reported.into_inner();
        assert!(reported.windows(2).all(|w| w[1] >= w[0]));
        assert_eq!(reported.last(), Some(&CAPTURE_PROGRESS));

        for budget in [1, 2, 3, 4, 9] {
            let _pinned = crate::peak_meter::PinnedRangeBudget::pin(budget);
            assert_eq!(
                detector_level_on_budget(&stage.pre, ch).to_bits(),
                reference_level.to_bits(),
                "budget {budget}"
            );
            let (lufs, level) = stage_readings(&stage, rate, ch as u16);
            assert_eq!(lufs.to_bits(), reference_lufs.to_bits(), "budget {budget}");
            assert_eq!(
                level.to_bits(),
                reference_level.to_bits(),
                "budget {budget}"
            );
        }
    }

    /// F09. Each piece of work the estimate does in chunks gives the same
    /// output, to the bit, at every worker budget: the chunks are cut the
    /// same way whatever the budget, which only decides how many run at
    /// once. The signal's level keeps moving, so the compressor's state at a
    /// chunk edge depends on where the edge is.
    #[test]
    fn the_estimates_chunked_work_does_not_depend_on_the_budget() {
        let (rate, ch) = (48_000_u32, 2_usize);
        let frames = 4 * ESTIMATE_MIN_FRAMES_PER_WORKER + 999;
        let mut seed = 0x9e37_79b9_u32;
        let samples: Vec<f32> = (0..frames * ch)
            .map(|i| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let noise = (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
                let t = (i / ch) as f32 / rate as f32;
                let swell = (std::f32::consts::TAU * 0.37 * t).sin();
                let level = 0.05 + 0.55 * swell * swell;
                level * (0.6 * noise + 0.4 * (std::f32::consts::TAU * 90.0 * t).sin())
                    + if i % 30_011 == 0 { 0.8 } else { 0.0 }
            })
            .collect();
        let settings = capture_test_settings();
        let chain = MasteringChain::new(rate, ch, &settings);
        let template = MasteringChain::fresh_limiter(rate, ch, &settings);
        let lookahead = chain.latency_frames();
        let bits = |x: &[f32]| x.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        let at = |budget: usize| {
            let _pinned = crate::peak_meter::PinnedRangeBudget::pin(budget);
            let pre =
                capture_stages_parallel(&settings, &samples, rate, ch, lookahead, None).unwrap();
            let (rendered, load) =
                limiter_pass_parallel(&chain, &template, &pre, ch, lookahead, 6.0, rate, None)
                    .unwrap();
            let level = detector_level_parallel(&pre, ch);
            let lufs = loudness_parallel(&rendered, rate, ch as u16).unwrap();
            (
                bits(&pre),
                bits(&rendered),
                load.to_bits(),
                level.to_bits(),
                lufs.to_bits(),
            )
        };
        let one = at(1);
        for budget in [2, 3, 16] {
            let other = at(budget);
            assert!(
                other.0 == one.0,
                "budget {budget}: the stage capture differs"
            );
            assert!(
                other.1 == one.1,
                "budget {budget}: the limiter pass differs"
            );
            assert_eq!(
                other.2, one.2,
                "budget {budget}: the limiter's load differs"
            );
            assert_eq!(
                other.3, one.3,
                "budget {budget}: the detector level differs"
            );
            assert_eq!(other.4, one.4, "budget {budget}: the loudness differs");
        }
    }

    /// `perf-4`. What the search keeps while it goes on: the pass a
    /// peak-check stop would deliver at that moment, one delivery at most,
    /// and it hands back only the pass asked for.
    #[test]
    fn the_search_keeps_the_pass_a_peak_check_stop_would_deliver() {
        let pass = |tag: f32, len: usize| {
            (
                vec![tag; len],
                ProtectedPcm {
                    gain_lin: 1.0,
                    lufs: tag,
                    lra: 0.0,
                    true_peak_dbtp: -1.0,
                    peak_upper: 0.5,
                    interval_db: 0.0,
                    used_fresh_meter: false,
                },
            )
        };
        let offer = |kept: &mut KeptDelivery, choice: usize, index: usize, len: usize| {
            let (audio, measured) = pass(index as f32, len);
            kept.offer(choice, index, audio, measured);
        };
        let which = |kept: &KeptDelivery| kept.pass.as_ref().map(|(index, _, _)| *index);

        // Pass 0 is the choice and stays the choice while later passes come.
        let mut kept = KeptDelivery::new(1 << 20);
        offer(&mut kept, 0, 0, 8);
        offer(&mut kept, 0, 1, 8);
        offer(&mut kept, 0, 2, 8);
        assert_eq!(which(&kept), Some(0));
        // The stop delivers pass 0: its own audio and measurement.
        let (audio, measured) = kept.take(0).expect("the kept pass");
        assert_eq!((audio, measured.lufs), (vec![0.0; 8], 0.0));
        assert_eq!(which(&kept), None);

        // A louder pass becomes the choice: it replaces the one kept.
        let mut kept = KeptDelivery::new(1 << 20);
        offer(&mut kept, 0, 0, 8);
        offer(&mut kept, 1, 1, 8);
        assert_eq!(which(&kept), Some(1));
        // The choice is a pass that was not kept (it left with an earlier
        // offer): the most recent pass is kept instead, and a stop that
        // delivers any other pass gets nothing, so it renders that pass.
        offer(&mut kept, 0, 2, 8);
        assert_eq!(which(&kept), Some(2));
        assert!(kept.take(0).is_none(), "never another pass's audio");
        assert_eq!(which(&kept), None);

        // Over the limit: not kept, and what was kept goes too, so the
        // memory held never exceeds one delivery within the limit.
        let mut kept = KeptDelivery::new(8 * std::mem::size_of::<f32>());
        offer(&mut kept, 0, 0, 8);
        assert_eq!(which(&kept), Some(0));
        offer(&mut kept, 1, 1, 9);
        assert_eq!(which(&kept), None);
        // With no room at all nothing is ever kept (the old behaviour).
        let mut kept = KeptDelivery::new(0);
        offer(&mut kept, 0, 0, 1);
        assert_eq!(which(&kept), None);
        assert!(kept.take(0).is_none());
    }

    /// The export's heavy-limiting note reads the load back from the receipt
    /// line: what it reads is what the line shows.
    #[test]
    fn the_receipt_lines_limiting_figure_reads_back() {
        let mut settings = capture_test_settings();
        settings.advanced.lufs_offset_db = Some(-9.0);
        settings.advanced.auto_gain_staging = Some(crate::types::AutoGainStagingSettings {
            enabled: true,
            priority: LoudnessPriority::ReachTarget,
        });
        assert_eq!(receipt_limiting_db("Auto gain staging: off"), None);
        assert_eq!(receipt_limiting_db("Smart Match: off"), None);
        for (load, shown) in [
            (0.0_f32, 0.0_f32),
            (3.24, 3.2),
            (6.04, 6.0),
            (6.06, 6.1),
            (9.44, 9.4),
            (12.0, 12.0),
        ] {
            for (clean, peak) in [(false, false), (true, false), (false, true)] {
                settings.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
                    level_in_db: -1.5,
                    limiter_drive_db: 7.25,
                    limiter_load_db: load,
                    stopped_at_clean_limit: clean,
                    stopped_by_peak_check: peak,
                });
                let digest = receipt_digest(&settings).expect("the feature is on");
                assert_eq!(receipt_limiting_db(&digest), Some(shown), "{digest}");
            }
        }
    }

    /// A cancelled capture stops between blocks and reports it.
    #[test]
    fn a_cancelled_stage_capture_is_an_error() {
        let settings = capture_test_settings();
        let mut chain = MasteringChain::new(48_000, 2, &settings);
        let samples = vec![0.1_f32; 2 * 48_000];
        let cancel = AtomicBool::new(true);
        assert!(capture_stages(&mut chain, &samples, 2, Some(&cancel), &|_| {}).is_err());
    }

    /// Slice 8: by construction, a Clean search never tries a drive past its
    /// cap (the clean limit), whatever loudness its passes report. So no peak
    /// reading, however low, can carry audition's Clean estimate past the
    /// clean limit.
    #[test]
    fn a_clean_search_never_drives_past_its_cap() {
        for cap in [-3.0_f32, 0.0, 2.5, 6.0, 30.0] {
            let bound = cap.min(GAIN_STAGING_RANGE_DB);
            for stage in [-60.0_f32, -30.0, -20.0, -12.0, -9.0, 0.0] {
                for pattern in 0..5 {
                    let mut search = DriveSearch::new(LoudnessPriority::Clean, -9.0, cap);
                    let mut drive = search.first_drive(stage);
                    assert!(drive <= bound, "first drive {drive} past {bound}");
                    for pass in 0..20 {
                        // Far below, just below, slowly rising, stuck, or
                        // falling as the drive rises.
                        let delivered = match pattern {
                            0 => -40.0,
                            1 => -9.3,
                            2 => -30.0 + pass as f32 * 0.5 + drive * 0.1,
                            3 => -20.0,
                            _ => -15.0 - drive,
                        };
                        match search.after_pass(drive, delivered) {
                            Ok(next) => {
                                assert!(next <= bound, "{next} past {bound}");
                                drive = next;
                            }
                            Err(_) => break,
                        }
                    }
                }
            }
        }
    }

    /// V6: a clean cap below the drive's −24 dB bound (a stage so loud that
    /// even the lowest drive limits past the clean limit) never panics. The
    /// search tries −24 dB, the lowest drive the chain applies, and stops
    /// there at the clean limit unless that already reaches the target.
    #[test]
    fn a_clean_cap_below_the_drive_range_stops_at_the_lowest_drive() {
        for cap in [-26.94_f32, -40.0, f32::NEG_INFINITY, f32::NAN] {
            for stage in [-60.0_f32, -9.0, 0.0, 15.0, 40.0] {
                let mut search = DriveSearch::new(LoudnessPriority::Clean, -9.0, cap);
                let drive = search.first_drive(stage);
                assert!(drive.is_finite(), "cap {cap} stage {stage}: {drive}");
                assert!(
                    (-GAIN_STAGING_RANGE_DB..=GAIN_STAGING_RANGE_DB).contains(&drive),
                    "cap {cap} stage {stage}: {drive}"
                );
                if !cap.is_nan() {
                    assert_eq!(drive, -GAIN_STAGING_RANGE_DB, "cap {cap} stage {stage}");
                    assert_eq!(search.after_pass(drive, -12.0), Err(DriveStop::CleanLimit));
                    let mut reached = DriveSearch::new(LoudnessPriority::Clean, -9.0, cap);
                    assert_eq!(reached.after_pass(drive, -9.05), Err(DriveStop::Reached));
                }
            }
        }
    }

    /// V1: Reach target's progress keeps a share for the render of its
    /// delivered pass, so even a peak-check stop on the last allowed pass
    /// does not show 100% while it renders. Clean's shares are unchanged.
    #[test]
    fn a_re_render_keeps_a_share_of_the_progress_bar() {
        let clean = pass_progress_span(LoudnessPriority::Clean, MAX_PASSES);
        assert_eq!(clean, 0.6 / MAX_PASSES as f32);
        let reach = pass_progress_span(LoudnessPriority::ReachTarget, MAX_PASSES_REACH_TARGET);
        let after_last = CAPTURE_PROGRESS + reach * MAX_PASSES_REACH_TARGET as f32;
        assert!(after_last + reach * 0.8 < 1.0, "{after_last}");
        assert!((after_last + reach - 1.0).abs() < 1e-6, "{after_last}");
    }

    #[test]
    fn level_in_follows_contract_rule_two() {
        assert_eq!(level_in_db(NOMINAL_LUFS, NOMINAL_PEAK_DBTP), Some(0.0));
        let loud = level_in_db(NOMINAL_LUFS + 3.0, NOMINAL_PEAK_DBTP + 1.0).unwrap();
        assert!((loud + 3.0).abs() < 1e-5, "{loud}");
        let quiet = level_in_db(NOMINAL_LUFS - 8.0, NOMINAL_PEAK_DBTP - 2.0).unwrap();
        assert!((quiet - 2.0).abs() < 1e-5, "the peak term binds: {quiet}");
        assert_eq!(level_in_db(-69.0, -60.0), Some(GAIN_STAGING_RANGE_DB));
        assert_eq!(level_in_db(-6.0, 30.0), Some(-GAIN_STAGING_RANGE_DB));
        assert_eq!(level_in_db(UNUSABLE_LUFS, -60.0), None);
        assert_eq!(level_in_db(f32::NAN, -3.0), None);
        assert_eq!(level_in_db(-14.0, f32::INFINITY), None);
    }

    /// A limiter's delivered loudness against drive: one dB per dB until
    /// `knee`, then `slope` dB per dB, and nothing past `ceiling` (a song the
    /// peak check holds down).
    fn curve(knee: f32, slope: f32, ceiling: f32) -> impl Fn(f32) -> f32 {
        move |d: f32| {
            let l = -14.0 + d.min(knee) + slope * (d - knee).max(0.0);
            l.min(ceiling)
        }
    }

    fn run(
        search: &mut DriveSearch,
        start: f32,
        f: &dyn Fn(f32) -> f32,
    ) -> (f32, usize, DriveStop) {
        let mut d = start;
        let mut passes = 0;
        loop {
            passes += 1;
            match search.after_pass(d, f(d)) {
                Ok(next) => {
                    assert!(next > d, "the drive only rises: {d} -> {next}");
                    d = next;
                }
                Err(stop) => return (d, passes, stop),
            }
        }
    }

    #[test]
    fn clean_steps_never_overshoot_and_stop_at_the_clean_limit() {
        for slope in [1.0_f32, 0.6, 0.3, 0.1] {
            let f = curve(2.0, slope, 0.0);
            let mut s = DriveSearch::new(LoudnessPriority::Clean, -9.0, 6.0);
            let mut d = 0.0;
            for _ in 0..MAX_PASSES {
                let l = f(d);
                assert!(l <= -9.0 + 1e-4, "slope {slope}: {l}");
                match s.after_pass(d, l) {
                    Ok(next) => {
                        // Exactly the remaining shortfall, capped.
                        assert!((next - (d + (-9.0 - l)).min(6.0)).abs() < 1e-5);
                        d = next;
                    }
                    Err(stop) => {
                        assert!(matches!(
                            stop,
                            DriveStop::Reached | DriveStop::CleanLimit | DriveStop::Exhausted
                        ));
                        break;
                    }
                }
            }
        }
        // Clean never reports the peak check.
        let f = curve(2.0, 0.0, -12.0);
        let mut s = DriveSearch::new(LoudnessPriority::Clean, -9.0, 6.0);
        let (_, passes, stop) = run(&mut s, 0.0, &f);
        assert_eq!(stop, DriveStop::CleanLimit);
        assert!(passes <= MAX_PASSES);
    }

    #[test]
    fn reach_target_converges_within_eight_passes_on_heavy_limiting() {
        // The slowest still needs only 22 dB of drive, inside the ±24 dB bound.
        for slope in [0.6_f32, 0.3, 0.2, 0.15] {
            let f = curve(2.0, slope, 0.0);
            let mut s = DriveSearch::new(LoudnessPriority::ReachTarget, -9.0, f32::INFINITY);
            let (d, passes, stop) = run(&mut s, 0.0, &f);
            assert_eq!(stop, DriveStop::Reached, "slope {slope}");
            assert!(passes <= MAX_PASSES_REACH_TARGET, "slope {slope}: {passes}");
            // Delivered loudness before landing overshoots the target by
            // little: at most the 6 dB step's worth past the knee.
            assert!(
                f(d) >= -9.2 && f(d) <= -9.0 + 6.0 * slope,
                "slope {slope}: {}",
                f(d)
            );
        }
    }

    #[test]
    fn reach_target_stops_by_the_peak_check_when_drive_buys_nothing() {
        // The song's peaks hold it at -11.3 LUFS whatever the drive.
        let f = curve(2.0, 0.4, -11.3);
        let mut s = DriveSearch::new(LoudnessPriority::ReachTarget, -9.0, f32::INFINITY);
        let (d, passes, stop) = run(&mut s, 0.0, &f);
        assert_eq!(stop, DriveStop::PeakCheck);
        assert!(passes <= 4, "{passes} passes, drive {d}");
        // A slow but real rise is not mistaken for it.
        let f = curve(2.0, 0.15, 0.0);
        let mut s = DriveSearch::new(LoudnessPriority::ReachTarget, -9.0, f32::INFINITY);
        assert_eq!(run(&mut s, 0.0, &f).2, DriveStop::Reached);
    }

    /// Feed recorded passes (drive, delivered) to a search; its stop.
    fn replay(search: &mut DriveSearch, passes: &[(f32, f32)]) -> Option<DriveStop> {
        passes
            .iter()
            .map(|&(d, l)| search.after_pass(d, l))
            .find_map(Result::err)
    }

    /// V1, ruling 1 (2026-11-30 verification): on Reach target's peak-check
    /// stop the search delivers its loudest pass, and among the passes less
    /// than 0.1 LU quieter than that, the one with the least drive; never
    /// the pass that tripped the stop. The tester's Funkorama passes.
    #[test]
    fn a_peak_check_stop_delivers_the_best_pass_not_the_last() {
        let floor = 4.0;
        let funk_11 = [
            (0.91, -13.22),
            (3.13, -12.46),
            (7.14, -11.64),
            (9.78, -11.51),
            (13.83, -11.70),
        ];
        let funk_9 = [
            (2.91, -12.50),
            (6.42, -11.72),
            (12.42, -11.59),
            (18.42, -11.77),
        ];
        // The loudest is barely louder than two earlier, lighter passes
        // (a step under 1 dB is never judged), so the lightest is chosen.
        let close = [(1.0, -13.0), (5.0, -11.60), (5.5, -11.62), (9.0, -11.55)];
        for (passes, delivered) in [(&funk_11[..], 3), (&funk_9[..], 2), (&close[..], 1)] {
            let mut s = DriveSearch::new(LoudnessPriority::ReachTarget, -9.0, f32::INFINITY)
                .with_peak_check_floor(floor);
            assert_eq!(replay(&mut s, passes), Some(DriveStop::PeakCheck));
            assert_eq!(s.history().len(), passes.len());
            assert_eq!(
                s.delivered_pass(DriveStop::PeakCheck),
                delivered,
                "{passes:?}"
            );
        }
        // Every other stop delivers its last pass, as before.
        let mut s = DriveSearch::new(LoudnessPriority::Clean, -9.0, 6.0);
        assert_eq!(
            replay(&mut s, &[(2.0, -12.0), (5.0, -11.0), (6.0, -11.2)]),
            Some(DriveStop::CleanLimit)
        );
        for stop in [
            DriveStop::Reached,
            DriveStop::CleanLimit,
            DriveStop::Exhausted,
        ] {
            assert_eq!(s.delivered_pass(stop), 2);
        }
    }

    /// V1, ruling 2 (A4): the peak check does not fire while the drive is
    /// below the clean cap. The tester's 60 s Funkorama clip dipped there:
    /// +1.07 dB gave -12.80 LUFS, +2.87 dB gave -12.89, and the search
    /// stopped at 2.87 dB although Clean drives on to its cap at 4.34 dB.
    #[test]
    fn the_peak_check_waits_for_the_clean_cap() {
        let clip = [(1.07, -12.80), (2.87, -12.89)];
        let mut unfloored = DriveSearch::new(LoudnessPriority::ReachTarget, -11.0, f32::INFINITY);
        assert_eq!(replay(&mut unfloored, &clip), Some(DriveStop::PeakCheck));
        let mut floored = DriveSearch::new(LoudnessPriority::ReachTarget, -11.0, f32::INFINITY)
            .with_peak_check_floor(4.34);
        assert_eq!(replay(&mut floored, &clip), None, "drives on past the dip");
        // Past the clean cap the same rule stops it.
        assert_eq!(
            replay(&mut floored, &[(8.87, -12.12), (14.87, -12.09)]),
            Some(DriveStop::PeakCheck)
        );
        assert_eq!(floored.delivered_pass(DriveStop::PeakCheck), 2);
        // A floor that is not a number is no floor.
        let mut none = DriveSearch::new(LoudnessPriority::ReachTarget, -11.0, f32::INFINITY)
            .with_peak_check_floor(f32::NAN);
        assert_eq!(replay(&mut none, &clip), Some(DriveStop::PeakCheck));
    }

    /// Delivered loudness against drive through the given points, linear
    /// between them and flat past the ends.
    fn through(points: &'static [(f32, f32)]) -> impl Fn(f32) -> f32 {
        move |d: f32| {
            let (first, last) = (points[0], points[points.len() - 1]);
            if d <= first.0 {
                return first.1;
            }
            if d >= last.0 {
                return last.1;
            }
            let i = points.iter().position(|p| p.0 >= d).unwrap();
            let (a, b) = (points[i - 1], points[i]);
            a.1 + (b.1 - a.1) * (d - a.0) / (b.0 - a.0)
        }
    }

    /// Run one priority's search on a curve the way the export does, with
    /// the landing never delivering above the target; the delivered
    /// loudness and the stop.
    fn deliver_on(
        priority: LoudnessPriority,
        target: f32,
        cap: f32,
        stage: f32,
        f: &dyn Fn(f32) -> f32,
    ) -> (f32, DriveStop) {
        let mut s = drive_search(priority, target, Some(cap));
        let mut d = s.first_drive(stage);
        loop {
            match s.after_pass(d, f(d).min(target)) {
                Ok(next) => d = next,
                Err(stop) => {
                    let (_, l) = s.history()[s.delivered_pass(stop)];
                    return (l, stop);
                }
            }
        }
    }

    /// V1, ruling 2 (A4): Reach target never ends more than 0.1 LU below
    /// what Clean reaches on the same settings, on curves with dips like the
    /// tester's clip and Funkorama, for any clean cap. Evidence on these
    /// curves, not a proof: the real songs are pinned by the slow lane.
    #[test]
    fn reach_target_never_ends_below_clean_on_curves_with_dips() {
        let clip = through(&[
            (-24.0, -36.0),
            (0.0, -13.5),
            (1.0, -12.84),
            (2.0, -13.05),
            (2.87, -12.89),
            (3.0, -12.88),
            (4.5, -12.56),
            (6.0, -12.26),
            (7.0, -12.11),
            (9.0, -12.12),
            (12.0, -12.09),
        ]);
        let funk = through(&[
            (-24.0, -37.0),
            (0.91, -13.22),
            (3.13, -12.46),
            (7.14, -11.64),
            (9.78, -11.51),
            (13.83, -11.70),
            (18.42, -11.77),
        ]);
        let dips = [("clip", &clip as &dyn Fn(f32) -> f32), ("funk", &funk)];
        for (name, f) in dips {
            for target in [-14.0_f32, -11.0, -9.0, -6.0] {
                for cap in [1.0_f32, 2.5, 4.34, 6.0, 9.0] {
                    for stage in [-16.0_f32, -14.0, -12.0] {
                        let case = format!("{name}, target {target}, cap {cap}, stage {stage}");
                        let (clean, _) = deliver_on(LoudnessPriority::Clean, target, cap, stage, f);
                        let (reach, stop) =
                            deliver_on(LoudnessPriority::ReachTarget, target, cap, stage, f);
                        assert!(
                            reach > clean - NO_PROGRESS_LOUDNESS_LU,
                            "{case}: Reach target {reach} ({stop:?}) against Clean {clean}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn db_text_uses_one_decimal_and_a_real_minus() {
        assert_eq!(db_text(-3.26, true), "\u{2212}3.3 dB");
        assert_eq!(db_text(-0.04, true), "0.0 dB");
        assert_eq!(db_text(0.0, true), "0.0 dB");
        assert_eq!(db_text(4.5, true), "+4.5 dB");
        assert_eq!(db_text(3.16, false), "3.2 dB");
    }

    /// Slice 8 research, opt-in: where the exact resolution spends its time
    /// on one file, and what a chunked, parallel stage capture costs and
    /// differs by. `YES_MASTER_BENCH_FILE` names the file.
    #[test]
    #[ignore = "timing research; YES_MASTER_BENCH_FILE"]
    fn slice_8_speed_breakdown() {
        use std::time::Instant;
        let path = std::env::var("YES_MASTER_BENCH_FILE").expect("YES_MASTER_BENCH_FILE");
        let t = Instant::now();
        let pcm = crate::decode::decode_full(std::path::Path::new(&path)).unwrap();
        println!("decode {:.3}s", t.elapsed().as_secs_f64());
        let (rate, channels) = (pcm.sample_rate, pcm.channels);
        let ch = usize::from(channels);
        let t = Instant::now();
        let level = crate::analysis::measure_source_level(&pcm.samples, rate, channels).unwrap();
        println!("source level {:.3}s", t.elapsed().as_secs_f64());
        let mut settings: MasteringSettings = serde_json::from_value(serde_json::json!({
            "preset":{"kind":"universal"},"intensity":0.5,"volume_match":false,
            "eq_low_db":0.,"eq_mid_db":0.,"eq_high_db":0.,"delivery_profile":"custom",
            "advanced":{"lufs_offset_db":-9.0,"ceiling_dbtp":-1.0,
              "target_sample_rate":44100,"bit_depth":24,
              "auto_gain_staging":{"enabled":true,"priority":"clean"}}
        }))
        .unwrap();
        settings.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
            level_in_db: level_in_for(&level).unwrap(),
            ..Default::default()
        });
        let mut chain = MasteringChain::new(rate, ch, &settings);
        let t = Instant::now();
        let stage = capture_stages(&mut chain, &pcm.samples, ch, None, &|_| {}).unwrap();
        let capture_s = t.elapsed().as_secs_f64();
        println!("stage capture (1 thread) {capture_s:.3}s");
        let t = Instant::now();
        let stage_lufs =
            crate::engine::measure_integrated_lufs(&stage.pre[..stage.frames * ch], rate, channels)
                .unwrap();
        println!(
            "stage lufs {:.3}s ({stage_lufs:.2})",
            t.elapsed().as_secs_f64()
        );
        let t = Instant::now();
        let det = Limiter::detector_level(&stage.pre, ch);
        println!(
            "detector level {:.3}s ({det:.3})",
            t.elapsed().as_secs_f64()
        );
        let template = MasteringChain::fresh_limiter(rate, ch, &settings);
        let t = Instant::now();
        let (rendered, load) = limiter_pass(&chain, &template, &stage, 2.0, &|_| {});
        println!(
            "limiter pass {:.3}s (load {load:.2})",
            t.elapsed().as_secs_f64()
        );
        let t = Instant::now();
        let mut delivered =
            crate::sample_rate::convert_interleaved(&rendered, rate, 44_100, channels).unwrap();
        println!("SRC to 44.1k {:.3}s", t.elapsed().as_secs_f64());
        let t = Instant::now();
        let m = crate::output_protection::finalize(
            &mut delivered,
            44_100,
            channels,
            24,
            Some(-9.0),
            -1.0,
            None,
        )
        .unwrap();
        println!(
            "finalize {:.3}s ({:.2} LUFS)",
            t.elapsed().as_secs_f64(),
            m.lufs
        );
        let mut again =
            crate::sample_rate::convert_interleaved(&rendered, rate, 44_100, channels).unwrap();
        let t = Instant::now();
        let prepared = crate::output_protection::prepare(&again, 44_100, channels, None).unwrap();
        println!(
            "prepare (qualified peak + lufs) {:.3}s",
            t.elapsed().as_secs_f64()
        );
        let t = Instant::now();
        let _ = crate::output_protection::finalize_prepared(
            &mut again,
            &prepared,
            24,
            Some(-9.0),
            -1.0,
            None,
        )
        .unwrap();
        println!(
            "finalize_prepared (apply, dither, re-measure) {:.3}s",
            t.elapsed().as_secs_f64()
        );
        let t = Instant::now();
        let l = crate::engine::measure_integrated_lufs(&rendered, rate, channels).unwrap();
        println!(
            "limiter-output lufs {:.3}s ({l:.2})",
            t.elapsed().as_secs_f64()
        );

        // Chunked, parallel capture with a warm-up per chunk.
        for (threads, warm_s) in [(8usize, 2.0f64), (16, 2.0), (16, 4.0)] {
            let frames = pcm.samples.len() / ch;
            let warm = (warm_s * f64::from(rate)) as usize;
            let t = Instant::now();
            let mut pre = vec![0.0_f32; frames * ch];
            std::thread::scope(|scope| {
                let mut rest: &mut [f32] = &mut pre;
                let mut start = 0;
                for i in 0..threads {
                    let end = frames * (i + 1) / threads;
                    let (mine, tail) = rest.split_at_mut((end - start) * ch);
                    rest = tail;
                    let settings = &settings;
                    let samples = &pcm.samples;
                    scope.spawn(move || {
                        let mut c = MasteringChain::new(rate, ch, settings);
                        let from = start.saturating_sub(warm);
                        let mut frame = vec![0.0_f32; ch];
                        for f in from..start {
                            frame.copy_from_slice(&samples[f * ch..(f + 1) * ch]);
                            c.process_stages_inplace(&mut frame);
                        }
                        for (j, out) in mine.chunks_exact_mut(ch).enumerate() {
                            let f = start + j;
                            out.copy_from_slice(&samples[f * ch..(f + 1) * ch]);
                            c.process_stages_inplace(out);
                        }
                    });
                    start = end;
                }
            });
            let par_s = t.elapsed().as_secs_f64();
            // Compare against the sequential capture (which is offset by the
            // chain's latency in the same way, frame for frame).
            let par_lufs = crate::engine::measure_integrated_lufs(&pre, rate, channels).unwrap();
            let max_diff = pre
                .iter()
                .zip(&stage.pre[..frames * ch])
                .map(|(a, b)| (a - b).abs())
                .fold(0.0_f32, f32::max);
            println!(
                "parallel capture {threads} threads, {warm_s}s warm-up: {par_s:.3}s, lufs {par_lufs:.3} vs {stage_lufs:.3}, max sample diff {max_diff:.2e}"
            );
        }
    }

    /// Slice 8 research, opt-in: the estimate against the exact resolution
    /// on one file. `YES_MASTER_BENCH_FILE` names the file.
    #[test]
    #[ignore = "timing research; YES_MASTER_BENCH_FILE"]
    fn slice_8_estimate_vs_exact() {
        use std::time::Instant;
        let path = std::env::var("YES_MASTER_BENCH_FILE").expect("YES_MASTER_BENCH_FILE");
        let pcm = crate::decode::decode_full(std::path::Path::new(&path)).unwrap();
        let (rate, channels) = (pcm.sample_rate, pcm.channels);
        let level = crate::analysis::measure_source_level(&pcm.samples, rate, channels).unwrap();
        for preset in ["universal", "oomph"] {
            for (target, priority) in [
                (-14.0, "clean"),
                (-11.0, "clean"),
                (-9.0, "clean"),
                (-9.0, "reach_target"),
            ] {
                let settings: MasteringSettings = serde_json::from_value(serde_json::json!({
                    "preset":{"kind":preset},"intensity":0.5,"volume_match":false,
                    "eq_low_db":0.,"eq_mid_db":0.,"eq_high_db":0.,"delivery_profile":"custom",
                    "advanced":{"lufs_offset_db":target,"ceiling_dbtp":-1.0,
                      "target_sample_rate":44100,"bit_depth":24,
                      "auto_gain_staging":{"enabled":true,"priority":priority}}
                }))
                .unwrap();
                let t = Instant::now();
                let est =
                    estimate_preview(&pcm.samples, rate, channels, &settings, Some(&level), None)
                        .unwrap()
                        .unwrap()
                        .resolution;
                let est_s = t.elapsed().as_secs_f64();
                let t = Instant::now();
                let exact =
                    resolve_preview(&pcm.samples, rate, channels, &settings, Some(&level), None)
                        .unwrap()
                        .unwrap();
                let exact_s = t.elapsed().as_secs_f64();
                println!(
                    "{preset} {target} {priority}: estimate {:+.2} dB in {est_s:.2}s, exact {:+.2} dB in {exact_s:.2}s, diff {:+.3} (delivered {:.2} vs {:.2})",
                    est.gains.limiter_drive_db,
                    exact.gains.limiter_drive_db,
                    est.gains.limiter_drive_db - exact.gains.limiter_drive_db,
                    est.delivered_lufs,
                    exact.delivered_lufs
                );
            }
        }
    }

    /// Slice 8 research, opt-in: the qualified peak's two halves against a
    /// 4x reading on limited masters. `YES_MASTER_BENCH_FILE` names the file.
    #[test]
    #[ignore = "timing research; YES_MASTER_BENCH_FILE"]
    fn slice_8_peak_readings() {
        use std::time::Instant;
        let path = std::env::var("YES_MASTER_BENCH_FILE").expect("YES_MASTER_BENCH_FILE");
        let pcm = crate::decode::decode_full(std::path::Path::new(&path)).unwrap();
        let (rate, channels) = (pcm.sample_rate, pcm.channels);
        let ch = usize::from(channels);
        let level = crate::analysis::measure_source_level(&pcm.samples, rate, channels).unwrap();
        let mut settings: MasteringSettings = serde_json::from_value(serde_json::json!({
            "preset":{"kind":"universal"},"intensity":0.5,"volume_match":false,
            "eq_low_db":0.,"eq_mid_db":0.,"eq_high_db":0.,"delivery_profile":"custom",
            "advanced":{"lufs_offset_db":-9.0,"ceiling_dbtp":-1.0,
              "auto_gain_staging":{"enabled":true,"priority":"clean"}}
        }))
        .unwrap();
        settings.advanced.gain_staging_resolved = Some(ResolvedGainStaging {
            level_in_db: level_in_for(&level).unwrap(),
            ..Default::default()
        });
        let mut chain = MasteringChain::new(rate, ch, &settings);
        let stage = capture_stages(&mut chain, &pcm.samples, ch, None, &|_| {}).unwrap();
        let template = MasteringChain::fresh_limiter(rate, ch, &settings);
        let db = |v: f64| 20.0 * v.log10();
        for drive in [0.0_f32, 3.0, 6.0, 10.0] {
            let (out, load) = limiter_pass(&chain, &template, &stage, drive, &|_| {});
            let t = Instant::now();
            let tp4 = four_x_true_peak(&out, rate, channels).unwrap();
            let t4 = t.elapsed().as_secs_f64();
            let t = Instant::now();
            let low = crate::peak_meter::lowpass_upper(&out, ch, || false).unwrap();
            let tl = t.elapsed().as_secs_f64();
            let t = Instant::now();
            let full = crate::peak_meter::measure(&out, ch, || false).unwrap();
            let tf = t.elapsed().as_secs_f64();
            let finite = full
                .channels
                .iter()
                .map(|c| c.finite.continuous_upper)
                .fold(0.0_f64, f64::max);
            println!(
                "drive {drive:+.0} (load {load:.1}): 4x {tp4:+.2} dBTP in {t4:.2}s | lowpass {:+.2} in {tl:.2}s | finite sinc {:+.2} | qualified {:+.2} in {tf:.2}s",
                db(low), db(finite), db(full.upper())
            );
        }
    }

    /// Slice 8 research: what each estimate reading costs on one song, and
    /// what each half of the qualified meter costs on one delivered pass.
    /// `YES_MASTER_BENCH_FILE` names the file.
    #[test]
    #[ignore = "timing research; YES_MASTER_BENCH_FILE"]
    fn slice_8_estimate_costs() {
        use std::time::Instant;
        let path = std::env::var("YES_MASTER_BENCH_FILE").expect("YES_MASTER_BENCH_FILE");
        let pcm = crate::decode::decode_full(std::path::Path::new(&path)).unwrap();
        let (rate, channels) = (pcm.sample_rate, pcm.channels);
        let ch = usize::from(channels);
        let level = crate::analysis::measure_source_level(&pcm.samples, rate, channels).unwrap();
        for (target, priority) in [(-9.0, "clean"), (-11.0, "clean"), (-9.0, "reach_target")] {
            let settings: MasteringSettings = serde_json::from_value(serde_json::json!({
                "preset":{"kind":"universal"},"intensity":0.75,"volume_match":false,
                "eq_low_db":0.,"eq_mid_db":0.,"eq_high_db":0.,"delivery_profile":"custom",
                "advanced":{"lufs_offset_db":target,"ceiling_dbtp":-1.0,
                  "auto_gain_staging":{"enabled":true,"priority":priority}}
            }))
            .unwrap();
            for peak in [
                EstimatePeak::Lowpass,
                EstimatePeak::Verified,
                EstimatePeak::Qualified,
            ] {
                let mut times = Vec::new();
                let mut drive = 0.0;
                for _ in 0..3 {
                    let t = Instant::now();
                    let (r, _) = estimate_preview_with(
                        &pcm.samples,
                        rate,
                        channels,
                        &settings,
                        Some(&level),
                        peak,
                        0.0,
                        None,
                    )
                    .unwrap()
                    .unwrap();
                    times.push(t.elapsed().as_secs_f64());
                    drive = r.gains.limiter_drive_db;
                }
                times.sort_by(f64::total_cmp);
                println!(
                    "{target} {priority} {peak:?}: median {:.3}s (drive {drive:.2})",
                    times[1]
                );
            }
        }
        let rendered = &pcm.samples;
        for _ in 0..2 {
            let t = Instant::now();
            let lp = crate::peak_meter::lowpass_upper(rendered, ch, || false).unwrap();
            let lp_s = t.elapsed().as_secs_f64();
            let t = Instant::now();
            let fi = crate::peak_meter::finite_upper(rendered, ch, || false).unwrap();
            let fi_s = t.elapsed().as_secs_f64();
            println!(
                "source: lowpass {lp_s:.3}s ({:.2} dBTP), finite {fi_s:.3}s ({:.2} dBTP)",
                linear_dbtp(lp),
                linear_dbtp(fi)
            );
        }
    }
}
