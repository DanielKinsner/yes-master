//! Auto gain staging during audition (plan Slice 5).
//!
//! The gains are resolved off the audio thread, by the export's own
//! resolution ([`crate::gain_staging::resolve_preview`]), on the existing
//! preview worker or on `auto_gain_staging_readout`'s background task. Both
//! share the one preview-worker permit and this cache, so a song's settings
//! are resolved once and the line, the live chain and an export agree.
//!
//! Contract rule 8, as amended 2026-12-08: while a resolution is in flight
//! the chain keeps the gains it applies now, level in and limiter drive
//! alike, so nothing is heard to change; a verified result (the fast
//! estimate or the exact resolution) then applies both together. Nothing
//! rises on an unverified value, and the state is `Measuring`, never
//! settled. The audio command thread only ever `try_lock`s this cache, so it
//! never waits on a worker; the audio callback never touches it.
use super::{settings_landing_hash, LandingSettingsHash, PlaybackPcm};
use crate::{
    analysis::SourceLevel,
    gain_staging::Resolution,
    types::{AutoGainStagingReadout, CommandResult, MasteringSettings, ResolvedGainStaging},
};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{atomic::AtomicBool, Mutex, OnceLock},
    time::SystemTime,
};

/// Resolutions kept: one per distinct settings edit per song.
const MAX_ENTRIES: usize = 64;
/// Source levels kept: one per song.
const MAX_LEVELS: usize = 16;

/// One song (file and modification time) with one set of settings, without
/// any resolved gains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Key {
    path: PathBuf,
    mtime: Option<SystemTime>,
    settings: u64,
}

impl Key {
    /// `None` for settings that cannot be keyed (non-finite values), which
    /// keeps the feature inert for them.
    pub(super) fn new(
        path: &Path,
        mtime: Option<SystemTime>,
        settings: &MasteringSettings,
    ) -> Option<Self> {
        let mut unresolved = settings.clone();
        unresolved.advanced.gain_staging_resolved = None;
        match settings_landing_hash(&unresolved) {
            LandingSettingsHash::Stable(settings) => Some(Self {
                path: path.to_path_buf(),
                mtime,
                settings,
            }),
            LandingSettingsHash::AlwaysMiss => None,
        }
    }

    fn same_source(&self, path: &Path, mtime: Option<SystemTime>) -> bool {
        self.path == path && self.mtime == mtime
    }
}

/// The decoded audio an answer was worked out on, named by what it is: its
/// sample rate, its channel count, how many samples it has and a 64-bit hash
/// of every sample's bits.
///
/// A path and a modification time name a file, and a new mix can be written
/// over a file and keep both (a copy or a sync tool that preserves times, a
/// coarse file-system clock, two bounces within one tick). This names what
/// was decoded, bit for bit: `-0.0` is not `0.0`. The hash is the standard
/// library's SipHash with its fixed key, the one `settings_landing_hash`
/// uses, so two different songs agree by accident about once in 2^64. It is
/// compared only within one run of the app and never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct AudioFingerprint {
    sample_rate: u32,
    channels: u16,
    samples: usize,
    hash: u64,
}

impl AudioFingerprint {
    pub(super) fn of(samples: &[f32], sample_rate: u32, channels: u16) -> Self {
        use std::hash::Hasher;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        // Two samples to a word: the same bits in half the hasher's rounds.
        let mut pairs = samples.chunks_exact(2);
        for pair in &mut pairs {
            hasher.write_u64((u64::from(pair[0].to_bits()) << 32) | u64::from(pair[1].to_bits()));
        }
        if let [last] = pairs.remainder() {
            hasher.write_u32(last.to_bits());
        }
        Self {
            sample_rate,
            channels,
            samples: samples.len(),
            hash: hasher.finish(),
        }
    }

    fn of_pcm(pcm: &PlaybackPcm) -> Self {
        Self::of(&pcm.samples, pcm.sample_rate, pcm.channels)
    }
}

/// One song's settings, resolved: the exact resolution (what an export
/// delivers and the line shows) and the gains audition plays. Audition keeps
/// a fast estimate's drive when the exact one is within
/// [`REFINE_THRESHOLD_DB`] of it, so refining changes nothing audible
/// (Slice 8, F3); otherwise it plays the exact gains.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct LiveEntry {
    pub(super) exact: Resolution,
    pub(super) audition: ResolvedGainStaging,
}

/// Below this difference in limiter drive the exact result does not replace
/// the estimate audition already plays (Slice 8, F3).
pub(super) const REFINE_THRESHOLD_DB: f32 = 0.3;

/// What audition plays once the exact resolution is in: the estimate's level
/// in and drive when they are within the threshold of the exact ones, so the
/// chain's coefficients do not change; otherwise the exact gains.
pub(super) fn audition_gains(
    exact: &Resolution,
    estimate: Option<&Resolution>,
) -> ResolvedGainStaging {
    match estimate {
        Some(e)
            if (e.gains.limiter_drive_db - exact.gains.limiter_drive_db).abs()
                < REFINE_THRESHOLD_DB
                && e.gains.level_in_db == exact.gains.level_in_db =>
        {
            ResolvedGainStaging {
                limiter_drive_db: e.gains.limiter_drive_db,
                ..exact.gains
            }
        }
        _ => exact.gains,
    }
}

/// Each answer with the audio it was worked out on. Audition reads by the
/// key alone; an export also checks the audio ([`lookup_for_audio`]).
type Entries = VecDeque<(Key, LiveEntry, AudioFingerprint)>;

fn cache() -> &'static Mutex<Entries> {
    static CACHE: OnceLock<Mutex<Entries>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// Each song's level with the audio it was measured on.
type Levels = Mutex<VecDeque<(PathBuf, Option<SystemTime>, AudioFingerprint, SourceLevel)>>;

fn levels() -> &'static Levels {
    static LEVELS: OnceLock<Levels> = OnceLock::new();
    LEVELS.get_or_init(|| Mutex::new(VecDeque::new()))
}

type Rates = Mutex<VecDeque<(PathBuf, Option<SystemTime>, u32)>>;

fn rates() -> &'static Rates {
    static RATES: OnceLock<Rates> = OnceLock::new();
    RATES.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// The decoded sample rate of a file version resolved here, while it is
/// remembered. The settings audition plays depend on that rate, so it is
/// part of what names an answer; knowing it, a caller can look an answer up
/// without decoding the file. Only ever recorded from the decoded audio
/// itself, never read from a file header.
pub(super) fn source_rate(path: &Path, mtime: Option<SystemTime>) -> Option<u32> {
    rates()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .iter()
        .find(|(known, known_mtime, _)| known == path && *known_mtime == mtime)
        .map(|(_, _, rate)| *rate)
}

fn remember_rate(key: &Key, rate: u32) {
    let mut known = rates()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    known.retain(|(path, mtime, _)| !key.same_source(path, *mtime));
    while known.len() >= MAX_ENTRIES {
        known.pop_front();
    }
    known.push_back((key.path.clone(), key.mtime, rate));
}

fn find(entries: &Entries, key: &Key) -> Option<LiveEntry> {
    entries.iter().find(|(k, ..)| k == key).map(|(_, r, _)| *r)
}

/// For the audio command thread: never waits. A busy lock reads as a miss,
/// which only means the song stays pending until the 50 ms retry.
pub(super) fn try_lookup(key: &Key) -> Option<LiveEntry> {
    find(&*cache().try_lock().ok()?, key)
}

/// For workers and commands.
pub(super) fn lookup(key: &Key) -> Option<LiveEntry> {
    find(
        &cache()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()),
        key,
    )
}

/// For an export: the answer held for `key`, only when it was worked out on
/// the very audio the export decoded. The key names the file by its path and
/// modification time, and a replacement can keep both; an export that took
/// the old mix's level in and drive would deliver the new mix off its target.
/// On any difference the caller resolves for itself, as an export always did
/// before it could reuse an answer. `decoded` is only asked for (it hashes
/// the whole decode) when there is an answer to check.
pub(super) fn lookup_for_audio(
    key: &Key,
    decoded: impl FnOnce() -> AudioFingerprint,
) -> Option<LiveEntry> {
    let (entry, resolved_on) = cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .iter()
        .find(|(k, ..)| k == key)
        .map(|(_, entry, audio)| (*entry, *audio))?;
    if resolved_on == decoded() {
        return Some(entry);
    }
    crate::diagnostics::info(
        "auto gain staging: the answer held for this file was worked out on other audio \
         (the file changed and kept its modification time); the export resolves for itself",
    );
    None
}

fn insert(key: Key, resolution: LiveEntry, audio: AudioFingerprint) {
    let mut entries = cache()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    entries.retain(|(k, ..)| *k != key);
    while entries.len() >= MAX_ENTRIES {
        entries.pop_front();
    }
    entries.push_back((key, resolution, audio));
}

/// The source's level, measured once per song with the export's own
/// measurement (`measure_source_level` over the decoded file), so audition's
/// level in is exactly the export's. A level kept under this file's name is
/// used only for the audio it was measured on (`audio` names `pcm`): after a
/// replacement that kept the modification time, the level is the new mix's.
fn source_level(
    key: &Key,
    pcm: &PlaybackPcm,
    audio: AudioFingerprint,
) -> CommandResult<SourceLevel> {
    if let Some(level) = levels()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .iter()
        .find(|(path, mtime, measured_on, _)| {
            key.same_source(path, *mtime) && *measured_on == audio
        })
        .map(|(.., level)| *level)
    {
        return Ok(level);
    }
    let level = crate::analysis::measure_source_level(&pcm.samples, pcm.sample_rate, pcm.channels)?;
    let mut entries = levels()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    entries.retain(|(path, mtime, ..)| !key.same_source(path, *mtime));
    while entries.len() >= MAX_LEVELS {
        entries.pop_front();
    }
    entries.push_back((key.path.clone(), key.mtime, audio, level));
    Ok(level)
}

/// Audition's fast estimate for one song's settings (Slice 8): the export's
/// drive search on parallel chunks with an emulated final check, for priority
/// Clean only; `None` for Reach target, which waits for the exact result.
/// Level in comes from the analysis when audition has it. Never stored;
/// exports never use it.
pub(super) fn estimate(
    key: &Key,
    pcm: &PlaybackPcm,
    settings: &MasteringSettings,
    analysis: Option<SourceLevel>,
    cancel: &AtomicBool,
) -> CommandResult<Option<crate::gain_staging::Estimate>> {
    if !crate::gain_staging::has_estimate(settings) {
        return Ok(None);
    }
    let level = match analysis {
        Some(level) => level,
        None => source_level(key, pcm, AudioFingerprint::of_pcm(pcm))?,
    };
    let mut unresolved = settings.clone();
    unresolved.advanced.gain_staging_resolved = None;
    crate::gain_staging::estimate_preview(
        &pcm.samples,
        pcm.sample_rate,
        pcm.channels,
        &unresolved,
        Some(&level),
        Some(cancel),
    )
}

/// Resolve one song's settings exactly, or reuse a resolution already made.
/// Run only while holding the preview-worker permit. A cancelled resolution
/// is never stored. `estimate` is what audition already plays for these
/// settings, if anything. `Ok(None)`: the feature is inert for these
/// settings.
pub(super) fn resolve_cached(
    key: &Key,
    pcm: &PlaybackPcm,
    settings: &MasteringSettings,
    estimate: Option<&Resolution>,
    cancel: &AtomicBool,
) -> CommandResult<Option<LiveEntry>> {
    if let Some(hit) = lookup(key) {
        return Ok(Some(hit));
    }
    let audio = AudioFingerprint::of_pcm(pcm);
    let level = source_level(key, pcm, audio)?;
    let mut unresolved = settings.clone();
    unresolved.advanced.gain_staging_resolved = None;
    let resolution = crate::gain_staging::resolve_preview(
        &pcm.samples,
        pcm.sample_rate,
        pcm.channels,
        &unresolved,
        Some(&level),
        Some(cancel),
    )?;
    let entry = resolution.map(|exact| LiveEntry {
        exact,
        audition: audition_gains(&exact, estimate),
    });
    if let Some(entry) = entry {
        if !cancel.load(std::sync::atomic::Ordering::Relaxed) {
            remember_rate(key, pcm.sample_rate);
            insert(key.clone(), entry, audio);
        }
    }
    Ok(entry)
}

#[cfg(test)]
#[path = "gain_staging_live_tests.rs"]
mod tests;

/// What the live chain does with one song's settings.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum LivePlan {
    /// Off, or inert: the chain is exactly today's. The readout is `None`
    /// while the switch is off.
    Inert(Option<AutoGainStagingReadout>),
    /// A verified resolution: apply its audition gains; the line shows the
    /// exact resolution.
    Settled(LiveEntry),
    /// No verified resolution yet. Apply `pending` (the gains the chain
    /// applies now, held) and resolve `key` on the worker.
    Pending {
        key: Key,
        pending: ResolvedGainStaging,
    },
}

impl LivePlan {
    /// The resolution the worker must make, if any.
    pub(super) fn key(&self) -> Option<Key> {
        match self {
            LivePlan::Pending { key, .. } => Some(key.clone()),
            _ => None,
        }
    }
}

/// Decide the live gains for `settings` (contract rules 6 to 8).
///
/// - `album`: the live surface is Album.
/// - `analysis`: the track analysis's own level, when it has arrived. It
///   decides only whether the song has a usable loudness; the level in that
///   plays comes with a verified result.
/// - `source`: the loaded file and its modification time.
/// - `held`: the gains the chain applies now for this same source, if any.
pub(super) fn plan(
    settings: &MasteringSettings,
    album: bool,
    analysis: Option<SourceLevel>,
    source: Option<(&Path, Option<SystemTime>)>,
    held: Option<ResolvedGainStaging>,
) -> LivePlan {
    if !settings.auto_gain_staging_enabled() {
        return LivePlan::Inert(None);
    }
    if let Some(readout) = crate::gain_staging::inert_readout(settings, album) {
        return LivePlan::Inert(Some(readout));
    }
    if analysis.is_some_and(|level| crate::gain_staging::level_in_for(&level).is_none()) {
        return LivePlan::Inert(Some(AutoGainStagingReadout::Unusable));
    }
    let Some(key) = source.and_then(|(path, mtime)| Key::new(path, mtime, settings)) else {
        return LivePlan::Inert(Some(AutoGainStagingReadout::Unusable));
    };
    if let Some(hit) = try_lookup(&key) {
        return LivePlan::Settled(hit);
    }
    // Hold what the chain applies now, level in included (nothing, when the
    // switch has just been turned on or the song is new). Level in alone,
    // with no drive yet, moved the level by its own size before any
    // measurement existed: the first switch-on stepped on every song whose
    // level in is not 0 (the reference song's is 0 by design, so its tests
    // could not see it). Level in and the drive now change together, on a
    // verified result.
    let held = held.unwrap_or_default();
    LivePlan::Pending {
        key,
        pending: ResolvedGainStaging {
            level_in_db: held.level_in_db,
            limiter_drive_db: held.limiter_drive_db,
            limiter_load_db: 0.0,
            stopped_at_clean_limit: false,
            stopped_by_peak_check: false,
        },
    }
}

/// Write a plan into the settings the chain is built from, and return the
/// readout for it.
pub(super) fn apply(
    plan: &LivePlan,
    settings: &mut MasteringSettings,
) -> Option<AutoGainStagingReadout> {
    match plan {
        LivePlan::Inert(readout) => {
            settings.advanced.gain_staging_resolved = None;
            *readout
        }
        LivePlan::Settled(entry) => {
            settings.advanced.gain_staging_resolved = Some(entry.audition);
            Some(entry.exact.readout())
        }
        LivePlan::Pending { pending, .. } => {
            settings.advanced.gain_staging_resolved = Some(*pending);
            Some(AutoGainStagingReadout::Measuring)
        }
    }
}
