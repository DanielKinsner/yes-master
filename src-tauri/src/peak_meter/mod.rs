//! Offline finite-signal peak measurement. Never call this from an audio callback.
//!
//! Two explicitly qualified reconstructions are measured: finite cardinal sinc
//! and the recorded lowpass response. All samples, channel maxima and exterior
//! ringout participate. Results are upper bounds with recorded uncertainty, not
//! a limiter algorithm or a promise about every possible DAC reconstruction.
//! Qualification: docs/reviews/2026-09-15-peak-reconstruction-qualification.md.
mod finite_peak;
pub mod pcm;
mod reconstruction_fir;

use pcm::{InterleavedPcm, PcmSource};
use serde::Serialize;
use std::f64::consts::PI;
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

pub const VERSION: &str = "finite-sinc20-soxr16-4591255f-realfft-1";
const GRID_DENOMINATOR: f64 = 1. - PI * PI / (8. * 16. * 16.);
// Tested filter residual (<2e-13 per unit source peak) plus the fixed-size
// f64 FFT error envelope. This is amplitude-relative, not a fixed dB margin.
const FIR_NUMERICAL_GAIN: f64 = 1e-10;

fn lowpass_filter() -> &'static reconstruction_fir::ReconstructionFir {
    static FIR: OnceLock<reconstruction_fir::ReconstructionFir> = OnceLock::new();
    FIR.get_or_init(|| {
        let bytes = include_bytes!("soxr16.f64le");
        let kernel: Vec<_> = bytes
            .chunks_exact(8)
            .map(|chunk| f64::from_le_bytes(chunk.try_into().expect("fixed coefficient width")))
            .collect();
        reconstruction_fir::ReconstructionFir::new(&kernel)
    })
}

/// Bound either reconstruction's change from a maximum per-sample error.
/// For finite sinc: at most two terms at distance k-1/2 from the nearest
/// integer; bound their harmonic sum by its first term plus an integral.
/// For the lowpass response: maximum polyphase L1 norm and the qualified
/// between-grid/numerical envelope. This is amplitude-domain, not a dB margin.
pub fn reconstruction_error_gain(frames: usize) -> f64 {
    if frames == 0 {
        return 0.;
    }
    let sinc = if frames == 1 {
        1.
    } else {
        1. + 2. / PI * (2. + (2. * frames as f64 - 1.).ln())
    };
    sinc.max((lowpass_filter().maximum_l1 + FIR_NUMERICAL_GAIN) / GRID_DENOMINATOR)
        * (1. + 16. * f64::EPSILON)
}

fn allocated<T: Clone + Default>(len: usize) -> Result<Vec<T>, &'static str> {
    let mut result = Vec::new();
    result
        .try_reserve_exact(len)
        .map_err(|_| "peak workspace allocation failed")?;
    result.resize(len, T::default());
    Ok(result)
}

#[derive(Debug, Serialize)]
pub struct ChannelPeak {
    pub finite: finite_peak::ChannelPeak,
    pub lowpass_grid: f64,
    pub lower: f64,
    pub upper: f64,
}

#[derive(Debug, Serialize)]
pub struct PeakMeasurement {
    pub version: &'static str,
    pub channels: Vec<ChannelPeak>,
}

impl PeakMeasurement {
    pub fn upper(&self) -> f64 {
        self.channels.iter().fold(0_f64, |m, c| m.max(c.upper))
    }

    /// Silence has no finite dB peak. Keep it distinct from measurement failure.
    pub fn upper_dbtp(&self) -> Option<f64> {
        let peak = self.upper();
        (peak > 0.).then(|| 20. * peak.log10())
    }

    pub fn widest_interval_db(&self) -> f64 {
        self.channels.iter().fold(0_f64, |m, c| {
            m.max(if c.upper == 0. {
                0.
            } else {
                20. * (c.upper / c.lower).log10()
            })
        })
    }
}

/// Offline measurement shares the machine with realtime playback: leave these
/// logical cores to the audio callback, the UI and the OS.
const RESERVED_CORES: usize = 2;
/// Measured gains flatten beyond this (2026-09-22 preview benchmark: 16 → 24
/// threads saved a further 9%).
const MAX_WORKERS: usize = 16;
/// Below this many blocks per worker a thread is not worth starting, so short
/// signals keep the calling thread only.
const MIN_BLOCKS_PER_WORKER: usize = 16;

/// How many threads may split a pass's independent blocks.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Workers {
    /// A lease from the process-wide budget; the production default.
    Budget,
    /// Exactly this many (at most one per block), bypassing the budget. Tests
    /// use it to compare thread counts on any machine.
    #[cfg_attr(not(test), allow(dead_code))]
    Exact(usize),
}

fn worker_budget() -> usize {
    logical_cores()
        .saturating_sub(RESERVED_CORES)
        .clamp(1, MAX_WORKERS)
}

#[cfg(not(test))]
fn logical_cores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// Test builds (the opt-in speed benches) can make the budget behave as on a
/// machine with fewer logical cores: `YES_MASTER_LOGICAL_CORES=4`. Windows'
/// `available_parallelism` reports every logical processor even under a
/// process affinity mask, so the benches set both. Not available in the app.
#[cfg(test)]
fn logical_cores() -> usize {
    std::env::var("YES_MASTER_LOGICAL_CORES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
}

/// The offline budget as the benches see it.
#[cfg(test)]
pub(crate) fn offline_budget_for_bench() -> usize {
    worker_budget()
}

static EXTRA_WORKERS_IN_USE: AtomicUsize = AtomicUsize::new(0);

/// Extra threads borrowed from one process-wide pool of `budget - 1`, so
/// concurrent measurements (a preview preparation during an export) share the
/// budget instead of each claiming every core. The calling thread always
/// works too, so acquiring never waits.
struct WorkerLease<'a> {
    in_use: &'a AtomicUsize,
    extra: usize,
}

impl<'a> WorkerLease<'a> {
    fn acquire_from(in_use: &'a AtomicUsize, wanted: usize, budget: usize) -> Self {
        let pool = budget.saturating_sub(1);
        let mut current = in_use.load(Ordering::Relaxed);
        loop {
            let extra = wanted.min(pool.saturating_sub(current));
            if extra == 0 {
                return Self { in_use, extra };
            }
            match in_use.compare_exchange_weak(
                current,
                current + extra,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Self { in_use, extra },
                Err(actual) => current = actual,
            }
        }
    }
}

impl Drop for WorkerLease<'_> {
    fn drop(&mut self) {
        if self.extra > 0 {
            self.in_use.fetch_sub(self.extra, Ordering::AcqRel);
        }
    }
}

/// Extra offline threads borrowed from the same process-wide budget as the
/// block passes below, so a preview render and a concurrent measurement (an
/// export, say) never claim more than that budget between them. Released on
/// drop; acquiring never waits and may grant fewer than wanted, or none.
pub(crate) struct OfflineWorkers(WorkerLease<'static>);

impl OfflineWorkers {
    pub(crate) fn extra(&self) -> usize {
        self.0.extra
    }
}

pub(crate) fn lease_offline_workers(wanted: usize) -> OfflineWorkers {
    OfflineWorkers(WorkerLease::acquire_from(
        &EXTRA_WORKERS_IN_USE,
        wanted,
        worker_budget(),
    ))
}

/// Run `work` over consecutive ranges of `blocks` independent blocks and return
/// the results in block order. The first range runs on the calling thread with
/// `source`; the others run on scoped threads with their own readers. Callers
/// merge the ordered results exactly as their serial loop would, so the
/// measurement is identical for any thread count.
fn for_block_ranges<S, T>(
    source: &S,
    blocks: usize,
    workers: Workers,
    work: impl Fn(&dyn PcmSource, Range<usize>) -> Result<T, &'static str> + Sync,
) -> Result<Vec<T>, &'static str>
where
    S: PcmSource + ?Sized,
    T: Send,
{
    let (count, _lease) = match workers {
        Workers::Exact(count) => (count.min(blocks).max(1), None),
        Workers::Budget => {
            let budget = worker_budget();
            let wanted = budget.min(blocks / MIN_BLOCKS_PER_WORKER).max(1);
            let lease = WorkerLease::acquire_from(&EXTRA_WORKERS_IN_USE, wanted - 1, budget);
            (1 + lease.extra, Some(lease))
        }
    };
    let readers: Option<Vec<_>> = (1..count).map(|_| source.worker_reader()).collect();
    let Some(readers) = readers.filter(|_| count > 1) else {
        return Ok(vec![work(&pcm::Borrowed(source), 0..blocks)?]);
    };
    let ranges: Vec<Range<usize>> = (0..count)
        .map(|i| blocks * i / count..blocks * (i + 1) / count)
        .collect();
    let work = &work;
    std::thread::scope(|scope| {
        let mut pending = Vec::with_capacity(count - 1);
        for (range, reader) in ranges[1..].iter().cloned().zip(readers) {
            let fallback = range.clone();
            let spawned = std::thread::Builder::new()
                .name("peak-measure".into())
                .spawn_scoped(scope, move || work(&*reader, range));
            pending.push(spawned.map_err(|_| fallback));
        }
        let mut results = Vec::with_capacity(count);
        results.push(work(&pcm::Borrowed(source), ranges[0].clone()));
        for job in pending {
            results.push(match job {
                Ok(handle) => handle
                    .join()
                    .unwrap_or(Err("peak measurement worker failed")),
                // No thread available: measure that range here instead.
                Err(range) => work(&pcm::Borrowed(source), range),
            });
        }
        results.into_iter().collect()
    })
}

/// The recorded-lowpass half of [`measure`] alone: its grid bound over all
/// channels, without the finite-sinc pass. Auto gain staging's audition
/// estimate reads it as a cheaper, close reading of the qualified peak. It is
/// not itself qualified: the finite-sinc half can be higher.
pub(crate) fn lowpass_upper(
    samples: &[f32],
    channels: usize,
    cancelled: impl Fn() -> bool + Sync,
) -> Result<f64, &'static str> {
    let source = InterleavedPcm::new(samples, channels)?;
    let grid = lowpass_filter().measure(&source, Workers::Budget, &cancelled)?;
    let sample_peak = samples
        .iter()
        .fold(0_f64, |m, &v| m.max(f64::from(v.abs())));
    Ok(grid
        .into_iter()
        .map(|g| (g + FIR_NUMERICAL_GAIN * sample_peak) / GRID_DENOMINATOR)
        .fold(0_f64, f64::max))
}

/// The finite-sinc half of [`measure`] alone: its continuous upper bound over
/// all channels. The larger of this and [`lowpass_upper`] is the qualified
/// reading, to within the lowpass half's numerical reserve (which
/// [`lowpass_upper`] takes from the loudest channel, so the pair never reads
/// below [`measure`]). Research only: auto gain staging's research readings
/// use it; nothing shipped does.
#[cfg(any(test, feature = "gain-staging-research"))]
pub(crate) fn finite_upper(
    samples: &[f32],
    channels: usize,
    cancelled: impl Fn() -> bool + Sync,
) -> Result<f64, &'static str> {
    let source = InterleavedPcm::new(samples, channels)?;
    Ok(finite_peak::measure(&source, Workers::Budget, &cancelled)?
        .into_iter()
        .map(|channel| channel.continuous_upper)
        .fold(0_f64, f64::max))
}

/// Run `work` over consecutive ranges of `items`, on the calling thread plus
/// extra threads leased from the same process-wide budget as the peak passes
/// (so a concurrent measurement shares it, and the reserved cores stay with
/// realtime playback). Results come back in range order. Auto gain staging's
/// audition estimate uses it; it is not a measurement and makes no
/// thread-count-independence promise beyond what each caller documents.
pub(crate) fn map_ranges_on_budget<T: Send>(
    items: usize,
    min_items_per_worker: usize,
    work: impl Fn(Range<usize>) -> T + Sync,
) -> Vec<T> {
    let by_size = items / min_items_per_worker.max(1);
    #[cfg(test)]
    {
        if let Some(budget) = PINNED_RANGE_BUDGET.with(std::cell::Cell::get) {
            return map_ranges(items, budget.min(by_size).max(1), &work);
        }
    }
    let budget = worker_budget();
    let wanted = budget.min(by_size).max(1);
    let lease = WorkerLease::acquire_from(&EXTRA_WORKERS_IN_USE, wanted - 1, budget);
    map_ranges(items, 1 + lease.extra, &work)
}

#[cfg(test)]
thread_local! {
    static PINNED_RANGE_BUDGET: std::cell::Cell<Option<usize>> =
        const { std::cell::Cell::new(None) };
}

/// Test builds can pin the worker budget, for calls made on this thread, to
/// that of a machine with this budget while nothing else borrows from it.
/// [`map_ranges_on_budget`] then makes that machine's split (unpinned, its
/// split follows the machine's core count and whatever other tests hold of
/// the shared budget at that moment); [`map_fixed_ranges_on_budget`] keeps
/// its fixed layout and runs it on that many threads. The threads are not
/// leased, as with [`Workers::Exact`]. Restored on drop.
#[cfg(test)]
pub(crate) struct PinnedRangeBudget(Option<usize>);

#[cfg(test)]
impl PinnedRangeBudget {
    pub(crate) fn pin(budget: usize) -> Self {
        Self(PINNED_RANGE_BUDGET.with(|pinned| pinned.replace(Some(budget.max(1)))))
    }
}

#[cfg(test)]
impl Drop for PinnedRangeBudget {
    fn drop(&mut self) {
        PINNED_RANGE_BUDGET.with(|pinned| pinned.set(self.0));
    }
}

/// `work` over `count` consecutive ranges of `items`: the first on the calling
/// thread, the rest on scoped threads. Results come back in range order.
fn map_ranges<T: Send>(
    items: usize,
    count: usize,
    work: &(impl Fn(Range<usize>) -> T + Sync),
) -> Vec<T> {
    let ranges: Vec<Range<usize>> = (0..count)
        .map(|i| items * i / count..items * (i + 1) / count)
        .collect();
    if count == 1 {
        return vec![work(0..items)];
    }
    std::thread::scope(|scope| {
        let mut pending = Vec::with_capacity(count - 1);
        for range in ranges[1..].iter().cloned() {
            let fallback = range.clone();
            let spawned = std::thread::Builder::new()
                .name("gain-staging-estimate".into())
                .spawn_scoped(scope, move || work(range));
            pending.push(spawned.map_err(|_| fallback));
        }
        let mut results = Vec::with_capacity(count);
        results.push(work(ranges[0].clone()));
        for job in pending {
            results.push(match job {
                Ok(handle) => handle
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
                Err(range) => work(range),
            });
        }
        results
    })
}

/// Run `work` over a fixed layout of consecutive ranges of `items`: as many
/// ranges as the largest worker budget ([`MAX_WORKERS`]) makes, or fewer when
/// they would fall under `min_items_per_range`. The layout follows from
/// `items` alone, never from this machine's core count or from what else
/// borrows from the budget at that moment; the budget only decides how many
/// of the ranges run at once. A caller whose result depends on where the
/// ranges are cut gets the same result on every machine: auto gain staging's
/// audition estimate, whose chunks each start from warmed-up state (F09).
/// The layout is the one [`map_ranges_on_budget`] makes on a machine with
/// the full budget and nothing else borrowing. Results come back in range
/// order.
pub(crate) fn map_fixed_ranges_on_budget<T: Send>(
    items: usize,
    min_items_per_range: usize,
    work: impl Fn(Range<usize>) -> T + Sync,
) -> Vec<T> {
    let count = MAX_WORKERS.min(items / min_items_per_range.max(1)).max(1);
    let ranges: Vec<Range<usize>> = (0..count)
        .map(|i| items * i / count..items * (i + 1) / count)
        .collect();
    #[cfg(test)]
    {
        if let Some(budget) = PINNED_RANGE_BUDGET.with(std::cell::Cell::get) {
            return run_ranges(&ranges, budget, &work);
        }
    }
    let budget = worker_budget();
    let lease = WorkerLease::acquire_from(&EXTRA_WORKERS_IN_USE, budget.min(count) - 1, budget);
    run_ranges(&ranges, 1 + lease.extra, &work)
}

/// `work` over each of `ranges`, on up to `threads` threads: the calling
/// thread and scoped helpers, each taking the next range not yet started.
/// Results come back in range order, whichever thread ran each.
fn run_ranges<T: Send>(
    ranges: &[Range<usize>],
    threads: usize,
    work: &(impl Fn(Range<usize>) -> T + Sync),
) -> Vec<T> {
    let threads = threads.min(ranges.len()).max(1);
    if threads == 1 {
        return ranges.iter().cloned().map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<T>>> =
        ranges.iter().map(|_| std::sync::Mutex::new(None)).collect();
    let run = || loop {
        let index = next.fetch_add(1, Ordering::Relaxed);
        let Some(range) = ranges.get(index) else {
            break;
        };
        let result = work(range.clone());
        *results[index]
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(result);
    };
    std::thread::scope(|scope| {
        // A helper that cannot be started only means fewer threads: the
        // ranges it would have taken are taken by the others.
        let helpers: Vec<_> = (1..threads)
            .filter_map(|_| {
                std::thread::Builder::new()
                    .name("gain-staging-estimate".into())
                    .spawn_scoped(scope, run)
                    .ok()
            })
            .collect();
        run();
        for helper in helpers {
            if let Err(panic) = helper.join() {
                std::panic::resume_unwind(panic);
            }
        }
    });
    results
        .into_iter()
        .map(|slot| {
            slot.into_inner()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .expect("every range ran")
        })
        .collect()
}

pub fn measure(
    samples: &[f32],
    channels: usize,
    cancelled: impl Fn() -> bool + Sync,
) -> Result<PeakMeasurement, &'static str> {
    measure_source(&InterleavedPcm::new(samples, channels)?, cancelled)
}

/// The provider can replay deterministic delivery PCM from bounded scratch.
/// State is local to this call; only immutable filter plans are shared. Source
/// facts/results are not cached here, so a second source cannot inherit a peak.
/// Independent blocks may be measured on worker threads within the process
/// budget; results are identical to a single-thread measurement.
pub fn measure_source(
    source: &(impl PcmSource + ?Sized),
    cancelled: impl Fn() -> bool + Sync,
) -> Result<PeakMeasurement, &'static str> {
    measure_source_with_workers(source, default_workers(), cancelled)
}

#[cfg(not(test))]
fn default_workers() -> Workers {
    Workers::Budget
}

/// Test builds (including the native callback benches) can pin the worker
/// count, e.g. `YES_MASTER_PEAK_WORKERS=1` for a single-thread comparison.
#[cfg(test)]
fn default_workers() -> Workers {
    std::env::var("YES_MASTER_PEAK_WORKERS")
        .ok()
        .and_then(|value| value.parse().ok())
        .map_or(Workers::Budget, Workers::Exact)
}

/// Seconds for the finite-sinc pass, the reconstruction-filter pass and the
/// whole measurement, plus the refined share of blocks (speed bench only).
/// `workers == 0` means the budget.
#[cfg(test)]
pub(crate) fn bench_parts(
    samples: &[f32],
    channels: usize,
    workers: usize,
) -> Vec<(&'static str, f64)> {
    let source = InterleavedPcm::new(samples, channels).unwrap();
    let workers = if workers == 0 {
        Workers::Budget
    } else {
        Workers::Exact(workers)
    };
    let t = std::time::Instant::now();
    let finite = finite_peak::measure(&source, workers, || false).unwrap();
    let finite_s = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    lowpass_filter()
        .measure(&source, workers, || false)
        .unwrap();
    let lowpass_s = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    measure_source_with_workers(&source, workers, || false).unwrap();
    let total_s = t.elapsed().as_secs_f64();
    let examined: usize = finite.iter().map(|c| c.examined_blocks).sum();
    let refined: usize = finite.iter().map(|c| c.refined_blocks).sum();
    vec![
        ("finite", finite_s),
        ("lowpass", lowpass_s),
        ("total", total_s),
        ("refined", 100.0 * refined as f64 / examined.max(1) as f64),
    ]
}

pub(crate) fn measure_source_with_workers(
    source: &(impl PcmSource + ?Sized),
    workers: Workers,
    cancelled: impl Fn() -> bool + Sync,
) -> Result<PeakMeasurement, &'static str> {
    if source.channels() == 0
        || source.channels() > 32
        || source.frames() > (i64::MAX as usize / 8).min(usize::MAX / 8)
    {
        return Err("invalid peak PCM geometry");
    }
    if cancelled() {
        return Err("cancelled");
    }
    let finite = finite_peak::measure(source, workers, &cancelled)?;
    if cancelled() {
        return Err("cancelled");
    }
    let lowpass = lowpass_filter().measure(source, workers, &cancelled)?;
    let mut channels = Vec::new();
    channels
        .try_reserve_exact(finite.len())
        .map_err(|_| "peak result allocation failed")?;
    for (finite, lowpass_grid) in finite.into_iter().zip(lowpass) {
        let reserve = FIR_NUMERICAL_GAIN * finite.sample_peak;
        let lower = finite.grid_lower.max((lowpass_grid - reserve).max(0.));
        let upper = finite
            .continuous_upper
            .max((lowpass_grid + reserve) / GRID_DENOMINATOR);
        if !lower.is_finite() || !upper.is_finite() {
            return Err("non-finite peak result");
        }
        channels.push(ChannelPeak {
            finite,
            lowpass_grid,
            lower,
            upper,
        });
    }
    Ok(PeakMeasurement {
        version: VERSION,
        channels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F09. The fixed layout: where the ranges are cut follows from the
    /// number of items alone. The worker budget only decides how many run at
    /// once, every range runs exactly once, and the results come back in
    /// range order. It is the layout `map_ranges_on_budget` makes with the
    /// full budget.
    #[test]
    fn the_fixed_range_layout_does_not_depend_on_the_budget() {
        for (items, min_items) in [
            (0, 4),
            (3, 4),
            (8, 4),
            (1_000, 10),
            (1_000_003, 1 << 17),
            (50, 1),
        ] {
            let full = {
                let _pinned = PinnedRangeBudget::pin(MAX_WORKERS);
                map_ranges_on_budget(items, min_items, |range| range)
            };
            assert!(full.len() <= MAX_WORKERS);
            assert_eq!(full.first().map(|r| r.start), Some(0));
            assert_eq!(full.last().map(|r| r.end), Some(items));
            for budget in [1, 2, 3, 5, MAX_WORKERS, 40] {
                let _pinned = PinnedRangeBudget::pin(budget);
                let ran = AtomicUsize::new(0);
                let ranges = map_fixed_ranges_on_budget(items, min_items, |range| {
                    ran.fetch_add(1, Ordering::Relaxed);
                    range
                });
                assert_eq!(ranges, full, "{items} items, budget {budget}");
                assert_eq!(ran.load(Ordering::Relaxed), full.len());
                // The same pin moves the other helper's split.
                let follows = map_ranges_on_budget(items, min_items, |range| range);
                assert_eq!(follows.len(), budget.min(items / min_items).max(1));
            }
        }
    }
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct SplitReads<'a>(InterleavedPcm<'a>);
    impl PcmSource for SplitReads<'_> {
        fn frames(&self) -> usize {
            self.0.frames()
        }
        fn channels(&self) -> usize {
            self.0.channels()
        }
        fn read_channel(
            &self,
            channel: usize,
            start: usize,
            out: &mut [f64],
        ) -> Result<(), &'static str> {
            for (i, chunk) in out.chunks_mut(257).enumerate() {
                self.0.read_channel(channel, start + 257 * i, chunk)?;
            }
            Ok(())
        }
    }

    #[test]
    fn replayable_reads_preserve_channels_finite_edges_and_reset() {
        let mut stereo = vec![0.; 2 * 8193];
        for frame in 0..8193 {
            stereo[2 * frame + 1] = if frame % 2 == 0 { 0.6 } else { -0.6 };
        }
        stereo[2 * 8192] = 1.4;
        let direct = measure(&stereo, 2, || false).unwrap();
        let source = SplitReads(InterleavedPcm::new(&stereo, 2).unwrap());
        let replay = measure_source(&source, || false).unwrap();
        assert_eq!(
            serde_json::to_value(&direct).unwrap(),
            serde_json::to_value(&replay).unwrap()
        );
        assert!(direct.channels[0].upper >= 1.4_f32 as f64);
        assert!(direct.channels[1].upper > 1.4);
        let silent = measure(&[0.; 34], 2, || false).unwrap();
        assert_eq!(silent.upper_dbtp(), None);
        assert_eq!(silent.widest_interval_db(), 0.);
    }

    #[test]
    fn invalid_or_cancelled_measurements_never_become_silence() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut x = vec![0.; 8193];
            x[8192] = bad;
            assert!(measure(&x, 1, || false).is_err());
        }
        assert!(measure(&[0.], 2, || false).is_err());
        assert!(measure(&[0.], 0, || false).is_err());
        let source = vec![0.2; 40_000];
        for limit in [0, 2, 17, 50] {
            let calls = AtomicUsize::new(0);
            assert_eq!(
                measure(&source, 1, || calls.fetch_add(1, Ordering::Relaxed)
                    >= limit)
                .unwrap_err(),
                "cancelled"
            );
            assert_eq!(calls.load(Ordering::Relaxed), limit + 1);
        }
    }

    fn measured(source: &(impl PcmSource + ?Sized), workers: Workers) -> serde_json::Value {
        serde_json::to_value(measure_source_with_workers(source, workers, || false).unwrap())
            .unwrap()
    }

    /// Stereo programme with full-scale near-Nyquist bursts (inter-sample
    /// overs that force the refinement pass), a quiet tone, a slow decaying
    /// sweep and a late isolated transient. The length leaves a partial block.
    fn demanding_stereo(frames: usize) -> Vec<f32> {
        let mut stereo = vec![0_f32; 2 * frames];
        for n in 0..frames {
            let t = n as f32;
            stereo[2 * n] = if (n / 3000) % 2 == 0 {
                if n % 2 == 0 {
                    0.97
                } else {
                    -0.97
                }
            } else {
                0.3 * (t * 0.013).sin()
            };
            stereo[2 * n + 1] =
                0.8 * (t * 0.0007 * (1. + t / 90_000.)).sin() * (-t / 200_000.).exp();
        }
        stereo[2 * (frames - 7) + 1] = 1.2;
        stereo
    }

    /// 2026-09-22: block passes may run on several threads. Each block's math
    /// is unchanged and results merge in block order, so every reported field,
    /// including refinement bookkeeping, must equal the serial measurement.
    #[test]
    fn worker_threads_reproduce_serial_results_exactly() {
        let stereo = demanding_stereo(23 * 4096 + 1234);
        let source = InterleavedPcm::new(&stereo, 2).unwrap();
        let serial = measured(&source, Workers::Exact(1));
        assert!(
            serial["channels"][0]["finite"]["refined_blocks"]
                .as_u64()
                .unwrap()
                > 0,
            "the signal must exercise the order-dependent refinement pass"
        );
        // Uneven splits, more workers than blocks, and the default budget.
        for workers in [
            Workers::Exact(2),
            Workers::Exact(3),
            Workers::Exact(5),
            Workers::Exact(64),
            Workers::Budget,
        ] {
            assert_eq!(measured(&source, workers), serial, "{workers:?}");
        }
        let left: Vec<f32> = stereo.iter().step_by(2).copied().collect();
        let mono = InterleavedPcm::new(&left, 1).unwrap();
        assert_eq!(
            measured(&mono, Workers::Exact(4)),
            measured(&mono, Workers::Exact(1))
        );
        let silent_right: Vec<f32> = stereo.chunks(2).flat_map(|frame| [frame[0], 0.]).collect();
        let silent = InterleavedPcm::new(&silent_right, 2).unwrap();
        assert_eq!(
            measured(&silent, Workers::Exact(4)),
            measured(&silent, Workers::Exact(1))
        );
    }

    /// Staged files are read through `RefCell` readers; each worker must open
    /// its own and still see exactly the delivered samples, dither included.
    #[test]
    fn staged_file_and_dithered_delivery_workers_match_serial_reads() {
        let dir = tempfile::tempdir().unwrap();
        let stereo = demanding_stereo(19 * 4096 + 77);
        for bits in [16, 24, 32] {
            let path = crate::wav_writer::write_wav(
                &dir.path().join(format!("staged-{bits}.wav")),
                &stereo,
                48_000,
                2,
                bits,
            )
            .unwrap();
            let delivery = crate::wav_writer::DeliveryPcm::new(&stereo, 2, bits, || false).unwrap();
            let serial = measured(&delivery, Workers::Exact(1));
            assert_eq!(
                measured(&delivery, Workers::Exact(4)),
                serial,
                "delivery {bits}"
            );
            let file = pcm::WavPcm::open(&path).unwrap();
            assert_eq!(
                measured(&file, Workers::Exact(4)),
                serial,
                "staged file {bits}"
            );
        }
    }

    /// The refinement pass's decisions depend on record order, so worker
    /// results must come back as contiguous ranges in block order covering
    /// every block exactly once, whatever the thread count.
    #[test]
    fn block_ranges_return_in_order_and_cover_every_block_once() {
        let samples = vec![0.1_f32; 64];
        let source = InterleavedPcm::new(&samples, 1).unwrap();
        for blocks in [0, 1, 7, 100, 1_001] {
            for workers in [1, 2, 3, 8, 2_000] {
                let parts =
                    for_block_ranges(&source, blocks, Workers::Exact(workers), |_, range| {
                        Ok(range.collect::<Vec<_>>())
                    })
                    .unwrap();
                assert_eq!(
                    parts.len(),
                    workers.min(blocks).max(1),
                    "{blocks}/{workers}"
                );
                let flat: Vec<_> = parts.into_iter().flatten().collect();
                assert_eq!(flat, (0..blocks).collect::<Vec<_>>(), "{blocks}/{workers}");
            }
        }
        // A worker's error surfaces instead of a partial result.
        let failed = for_block_ranges(&source, 100, Workers::Exact(4), |_, range| {
            if range.contains(&60) {
                Err("late block failed")
            } else {
                Ok(())
            }
        });
        assert_eq!(failed.unwrap_err(), "late block failed");
    }

    #[test]
    fn cancelling_worker_threads_never_returns_a_measurement() {
        let source = vec![0.2_f32; 2 * 40 * 4096];
        let pcm = InterleavedPcm::new(&source, 2).unwrap();
        for limit in [0, 1, 5, 40, 300, 2_000] {
            let calls = AtomicUsize::new(0);
            let result = measure_source_with_workers(&pcm, Workers::Exact(4), || {
                calls.fetch_add(1, Ordering::Relaxed) >= limit
            });
            assert_eq!(result.unwrap_err(), "cancelled", "limit {limit}");
        }
    }

    #[test]
    fn worker_leases_share_one_bounded_pool_and_return_it() {
        let in_use = AtomicUsize::new(0);
        let first = WorkerLease::acquire_from(&in_use, 10, 6);
        assert_eq!(first.extra, 5, "a pool of budget - 1 extra threads");
        let second = WorkerLease::acquire_from(&in_use, 10, 6);
        assert_eq!(
            second.extra, 0,
            "a concurrent measurement runs on its own thread"
        );
        drop(first);
        let third = WorkerLease::acquire_from(&in_use, 2, 6);
        assert_eq!(third.extra, 2);
        drop((second, third));
        assert_eq!(in_use.load(Ordering::Relaxed), 0);
    }
}
