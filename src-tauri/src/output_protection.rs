//! Final-rate PCM protection and whole-file delivery verification.
//!
//! Expensive reconstruction is prepared once. A uniform gain preserves that
//! result up to explicitly measured rounding/dither residuals. Every delivered
//! sample is still read and loudness is remeasured after absolute gating.
use crate::peak_meter::{self, pcm::PcmSource};
use crate::types::{CommandError, CommandResult};
use crate::wav_writer::DeliveryPcm;
use ebur128::{EbuR128, Mode};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct ProtectedPcm {
    pub gain_lin: f32,
    pub lufs: f32,
    pub lra: f32,
    /// Conservative qualified reconstruction reading for exact delivery PCM.
    pub true_peak_dbtp: f32,
    /// Full precision bound for subsequent programme-level gain planning.
    pub peak_upper: f64,
    pub interval_db: f64,
    pub used_fresh_meter: bool,
}

/// Facts about one immutable post-chain, final-rate float buffer. The preview
/// cache owns the buffer together with these facts; neither is independently
/// replaceable. No delivery target or integer quantizer is baked in here.
#[derive(Clone)]
#[cfg_attr(test, derive(Debug, PartialEq))]
pub(crate) struct PreparedMeasurements {
    peak: PreparedPeak,
    raw_lufs: f32,
    frames: usize,
    rate: u32,
    channels: u16,
}

#[derive(Clone)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct PreparedChannelPeak {
    lower: f64,
    upper: f64,
    sample_peak: f64,
}

#[derive(Clone)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct PreparedPeak {
    channels: Vec<PreparedChannelPeak>,
}

impl PreparedPeak {
    fn upper(&self) -> f64 {
        self.channels
            .iter()
            .map(|channel| channel.upper)
            .fold(0., f64::max)
    }
    fn upper_dbtp(&self) -> Option<f64> {
        let value = self.upper();
        (value > 0.).then(|| 20. * value.log10())
    }
}

pub(crate) fn prepare(
    samples: &[f32],
    rate: u32,
    channels: u16,
    cancel: Option<&AtomicBool>,
) -> CommandResult<PreparedMeasurements> {
    let count = usize::from(channels);
    if count == 0 || rate == 0 || samples.len() % count != 0 {
        return Err(error("invalid preparation PCM format"));
    }
    let measured = peak_meter::measure(samples, count, || {
        cancel.is_some_and(|f| f.load(Ordering::Relaxed))
    })
    .map_err(error)?;
    let peak = PreparedPeak {
        channels: measured
            .channels
            .iter()
            .map(|channel| PreparedChannelPeak {
                lower: channel.lower,
                upper: channel.upper,
                sample_peak: channel.finite.sample_peak,
            })
            .collect(),
    };
    let mut meter = EbuR128::new(u32::from(channels), rate, Mode::I).map_err(error)?;
    for chunk in samples.chunks(4096 * count) {
        check_cancel(cancel)?;
        meter.add_frames_f32(chunk).map_err(error)?;
    }
    Ok(PreparedMeasurements {
        peak,
        raw_lufs: finite_loudness(&meter)?,
        frames: samples.len() / count,
        rate,
        channels,
    })
}

/// Reuse reconstruction only after comparing EVERY actual transformed sample
/// against a scalar multiple of the immutable measured response. This covers
/// actual converter rounding, rather than assuming f32 gain/SRC commutation.
pub(crate) fn prepare_linear_transform(
    reference: &[f32],
    actual: &[f32],
    original: &PreparedMeasurements,
    scalar: f32,
    cancel: Option<&AtomicBool>,
) -> CommandResult<PreparedMeasurements> {
    let count = usize::from(original.channels);
    check_cancel(cancel)?;
    if !scalar.is_finite()
        || scalar < 0.
        || reference.len() != actual.len()
        || actual.len() != original.frames * count
    {
        return Err(error("invalid transformed preparation PCM"));
    }
    let mut residuals = vec![0_f64; count];
    let mut sample_peaks = vec![0_f64; count];
    let mut meter =
        EbuR128::new(u32::from(original.channels), original.rate, Mode::I).map_err(error)?;
    for (a, b) in reference
        .chunks(4096 * count)
        .zip(actual.chunks(4096 * count))
    {
        check_cancel(cancel)?;
        for (index, (&reference, &actual)) in a.iter().zip(b).enumerate() {
            if !reference.is_finite() || !actual.is_finite() {
                return Err(error("nonfinite transformed preparation PCM"));
            }
            let channel = index % count;
            residuals[channel] = residuals[channel]
                .max((f64::from(actual) - f64::from(reference) * f64::from(scalar)).abs());
            sample_peaks[channel] = sample_peaks[channel].max(f64::from(actual).abs());
        }
        meter.add_frames_f32(b).map_err(error)?;
    }
    let norm = peak_meter::reconstruction_error_gain(original.frames);
    let channels: Vec<_> = original
        .peak
        .channels
        .iter()
        .enumerate()
        .map(|(index, channel)| {
            let error = norm * residuals[index];
            PreparedChannelPeak {
                lower: (channel.lower * f64::from(scalar) - error).max(sample_peaks[index]),
                upper: channel.upper * f64::from(scalar) + error,
                sample_peak: sample_peaks[index],
            }
        })
        .collect();
    // An imprecise residual must not create unnecessary attenuation before a
    // fresh reading. Refresh the ACTUAL raw response before planning its gain.
    let upper = channels
        .iter()
        .map(|channel| channel.upper)
        .fold(0., f64::max);
    let lower = channels
        .iter()
        .map(|channel| channel.lower)
        .fold(0., f64::max);
    let residual = residuals.iter().copied().fold(0., f64::max) * norm;
    let interval_db = if upper == 0. {
        0.
    } else {
        20. * (upper / lower).log10()
    };
    let residual_db = if upper == 0. {
        0.
    } else {
        20. * (upper / (upper - residual).max(0.)).log10()
    };
    if interval_db > 0.0501 || residual_db > 0.001 {
        crate::diagnostics::info(format!("Transformed peak preparation: fresh_meter=true interval_db={interval_db:.6} residual_db={residual_db:.6}"));
        return prepare(actual, original.rate, original.channels, cancel);
    }
    Ok(PreparedMeasurements {
        peak: PreparedPeak { channels },
        raw_lufs: finite_loudness(&meter)?,
        frames: original.frames,
        rate: original.rate,
        channels: original.channels,
    })
}

fn error(message: impl ToString) -> CommandError {
    CommandError::Render(message.to_string())
}

fn check_cancel(cancel: Option<&AtomicBool>) -> CommandResult<()> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        Err(error("output preparation cancelled"))
    } else {
        Ok(())
    }
}

fn finite_loudness(meter: &EbuR128) -> CommandResult<f32> {
    let value = meter.loudness_global().map_err(error)? as f32;
    if value.is_nan() || value == f32::INFINITY {
        return Err(error("invalid integrated loudness"));
    }
    Ok(value)
}

/// No file is written here. On error/cancellation callers discard this working
/// buffer. Source files and any previous renders are never modified.
pub fn finalize(
    samples: &mut [f32],
    rate: u32,
    channels: u16,
    bits: u16,
    target_lufs: Option<f32>,
    ceiling_dbtp: f32,
    cancel: Option<&AtomicBool>,
) -> CommandResult<ProtectedPcm> {
    // Reject malformed delivery requests before the expensive preparation.
    if !matches!(bits, 16 | 24 | 32) {
        return Err(error("invalid delivery PCM format"));
    }
    let ceiling = 10_f64.powf(f64::from(ceiling_dbtp) / 20.);
    if !ceiling_dbtp.is_finite() || !ceiling.is_finite() || ceiling <= 0. {
        return Err(error("invalid peak ceiling"));
    }
    check_cancel(cancel)?;
    let measurements = prepare(samples, rate, channels, cancel)?;
    finalize_prepared(
        samples,
        &measurements,
        bits,
        target_lufs,
        ceiling_dbtp,
        cancel,
    )
}

pub(crate) fn finalize_prepared(
    samples: &mut [f32],
    measurements: &PreparedMeasurements,
    bits: u16,
    target_lufs: Option<f32>,
    ceiling_dbtp: f32,
    cancel: Option<&AtomicBool>,
) -> CommandResult<ProtectedPcm> {
    finalize_prepared_impl(
        samples,
        measurements,
        bits,
        target_lufs,
        ceiling_dbtp,
        None,
        1,
        cancel,
    )
}

/// Device audition retains the verified file's desired gain, then constrains
/// it at the actual device rate. No second loudness target is invented here.
/// Reserve two float multiplications for landing and optional attenuation-only
/// Volume Match, which is applied after the conversion and never affects export.
pub(crate) fn finalize_prepared_device_gain(
    samples: &mut [f32],
    measurements: &PreparedMeasurements,
    desired_gain: f32,
    ceiling_dbtp: f32,
    cancel: Option<&AtomicBool>,
) -> CommandResult<ProtectedPcm> {
    if !desired_gain.is_finite() || desired_gain < 0. {
        return Err(error("invalid requested device gain"));
    }
    finalize_prepared_impl(
        samples,
        measurements,
        32,
        None,
        ceiling_dbtp,
        Some(desired_gain),
        2,
        cancel,
    )
}

/// The delivery gain `finalize_prepared` will apply, decided from the prepared
/// facts alone: loudness landing bounded by the qualified peak, the format's
/// numeric reserve and the sample cap. Verification of the delivered PCM
/// follows separately and never changes this value; callers may use it to
/// start dependent work while that verification runs.
pub(crate) fn planned_prepared_gain(
    measurements: &PreparedMeasurements,
    bits: u16,
    target_lufs: Option<f32>,
    ceiling_dbtp: f32,
) -> CommandResult<f32> {
    plan_gain(measurements, bits, target_lufs, ceiling_dbtp, None, 1)
}

fn plan_gain(
    measurements: &PreparedMeasurements,
    bits: u16,
    target_lufs: Option<f32>,
    ceiling_dbtp: f32,
    desired_override: Option<f32>,
    float_products: u32,
) -> CommandResult<f32> {
    if !matches!(bits, 16 | 24 | 32) {
        return Err(error("invalid delivery PCM format"));
    }
    let ceiling = 10_f64.powf(f64::from(ceiling_dbtp) / 20.);
    if !ceiling.is_finite() || ceiling <= 0. || !ceiling_dbtp.is_finite() {
        return Err(error("invalid peak ceiling"));
    }
    let prepared = &measurements.peak;
    let raw_lufs = measurements.raw_lufs;
    let delta = crate::engine::ceiling_bounded_landing_delta_db(
        raw_lufs.is_finite().then_some(raw_lufs),
        prepared.upper_dbtp().map(|v| v as f32),
        target_lufs,
        ceiling_dbtp,
    );
    let desired_gain = desired_override.unwrap_or_else(|| {
        if delta == 0. {
            1.
        } else {
            10_f32.powf(delta / 20.)
        }
    });
    let frames = measurements.frames;
    let norm = peak_meter::reconstruction_error_gain(frames);
    let lsb = match bits {
        16 => 1. / 32768.,
        24 => 1. / 8388608.,
        _ => 0.,
    };
    let maximum_sample = prepared
        .channels
        .iter()
        .map(|c| c.sample_peak)
        .fold(0_f64, f64::max);
    let sample_limit = if bits == 32 {
        ceiling.min(f64::from(f32::MAX))
    } else {
        ceiling.min(1.)
    };
    // TPDF <=1 LSB, rounding <=0.5 LSB; each f32 addition/multiplication
    // receives a full-relative-epsilon allowance. Actual errors are measured
    // below. This reserve is format-, length- and reconstruction-specific.
    let round_reserve = f64::from(float_products) * f64::from(f32::EPSILON) * sample_limit;
    let quant_reserve = if bits == 32 {
        0.
    } else {
        1.5 * lsb + f64::from(f32::EPSILON) * (sample_limit + lsb)
    };
    let reserve = norm * (round_reserve + quant_reserve);
    if frames > 0 && reserve >= ceiling {
        return Err(error(
            "requested ceiling is below this PCM format's verified noise bound",
        ));
    }
    let mut cap = if prepared.upper() > 0. {
        (ceiling - reserve) / prepared.upper()
    } else {
        1.
    };
    if bits != 32 && maximum_sample > 0. {
        cap = cap.min((1. - 1.5 * lsb - f64::from(f32::EPSILON)) / maximum_sample);
    }
    let candidate = f64::from(desired_gain).min(cap);
    if !candidate.is_finite() || candidate < 0. {
        return Err(error("invalid landing gain"));
    }
    let mut gain = candidate as f32;
    // Round the protection cap down. The loudness helper's tiny-delta shortcut
    // must never waive a real peak attenuation, however small.
    if f64::from(gain) > candidate && gain > 0. {
        gain = f32::from_bits(gain.to_bits() - 1);
    }
    Ok(gain)
}

#[allow(clippy::too_many_arguments)]
fn finalize_prepared_impl(
    samples: &mut [f32],
    measurements: &PreparedMeasurements,
    bits: u16,
    target_lufs: Option<f32>,
    ceiling_dbtp: f32,
    desired_override: Option<f32>,
    float_products: u32,
    cancel: Option<&AtomicBool>,
) -> CommandResult<ProtectedPcm> {
    let rate = measurements.rate;
    let channels = measurements.channels;
    let count = usize::from(channels);
    if count == 0
        || rate == 0
        || samples.len() % count != 0
        || samples.len() / count != measurements.frames
        || !matches!(bits, 16 | 24 | 32)
    {
        return Err(error("invalid delivery PCM format"));
    }
    let ceiling = 10_f64.powf(f64::from(ceiling_dbtp) / 20.);
    if !ceiling.is_finite() || ceiling <= 0. || !ceiling_dbtp.is_finite() {
        return Err(error("invalid peak ceiling"));
    }
    let cancelled = || cancel.is_some_and(|flag| flag.load(Ordering::Relaxed));
    check_cancel(cancel)?;
    let prepared = &measurements.peak;
    let gain = plan_gain(
        measurements,
        bits,
        target_lufs,
        ceiling_dbtp,
        desired_override,
        float_products,
    )?;
    let frames = samples.len() / count;
    let norm = peak_meter::reconstruction_error_gain(frames);
    let mut gain_errors = vec![0_f64; count];
    for chunk in samples.chunks_mut(4096 * count) {
        check_cancel(cancel)?;
        for (i, value) in chunk.iter_mut().enumerate() {
            let exact = f64::from(*value) * f64::from(gain);
            *value *= gain;
            gain_errors[i % count] = gain_errors[i % count].max((f64::from(*value) - exact).abs());
        }
    }
    let delivery = DeliveryPcm::new(samples, channels, bits, cancelled)?;
    let mut meter = EbuR128::new(u32::from(channels), rate, Mode::I | Mode::LRA).map_err(error)?;
    let mut scratch = vec![0_f64; 4096];
    let mut interleaved = vec![0_f32; 4096 * count];
    let mut quant_errors = vec![0_f64; count];
    for start in (0..frames).step_by(4096) {
        check_cancel(cancel)?;
        let n = 4096.min(frames - start);
        for c in 0..count {
            delivery
                .read_channel(c, start, &mut scratch[..n])
                .map_err(error)?;
            for (i, &value) in scratch[..n].iter().enumerate() {
                interleaved[i * count + c] = value as f32;
                quant_errors[c] = quant_errors[c]
                    .max((value - f64::from(samples[(start + i) * count + c])).abs());
            }
        }
        meter
            .add_frames_f32(&interleaved[..n * count])
            .map_err(error)?;
    }
    let mut upper = 0_f64;
    let mut lower = 0_f64;
    let mut maximum_residual = 0_f64;
    for (c, original) in prepared.channels.iter().enumerate() {
        let residual = norm * (gain_errors[c] + quant_errors[c]);
        maximum_residual = maximum_residual.max(residual);
        upper = upper.max(original.upper * f64::from(gain) + residual);
        lower = lower.max((original.lower * f64::from(gain) - residual).max(0.));
    }
    let width = |lo: f64, hi: f64| {
        if hi == 0. {
            0.
        } else {
            20. * (hi / lo).log10()
        }
    };
    // A valid protection interval can still report a noticeably inflated
    // upper bound after integer quantization (the 50 ms PCM16 regression).
    // Keep reconstruction uncertainty separate from newly added residual:
    // refresh when that residual alone can add more than 0.001 dB. Whole-file
    // PCM24/float reuse normally stays well below this reporting threshold.
    let residual_reporting_db = width((upper - maximum_residual).max(0.), upper);
    let used_fresh_meter = width(lower, upper) > 0.0501 || residual_reporting_db > 0.001;
    if used_fresh_meter {
        // Quiet/silent integer PCM may be dominated by dither. Reuse would be
        // safe but too imprecise; measure that delivered signal afresh.
        let fresh = peak_meter::measure_source(&delivery, cancelled).map_err(error)?;
        upper = fresh.upper();
        lower = fresh.channels.iter().map(|c| c.lower).fold(0_f64, f64::max);
    }
    check_cancel(cancel)?;
    let interval_db = width(lower, upper);
    if !upper.is_finite() || interval_db > 0.0501 {
        return Err(error("delivered peak measurement remains too uncertain"));
    }
    if upper > ceiling * (1. + 1e-10) {
        return Err(error("delivered PCM exceeds the requested peak ceiling"));
    }
    let lufs = finite_loudness(&meter)?;
    let lra = meter.loudness_range().map_err(error)? as f32;
    crate::diagnostics::info(format!(
        "PCM verified: estimator={} frames={frames} rate={rate} channels={count} bits={bits} interval_db={interval_db:.6} fresh_meter={used_fresh_meter}",
        peak_meter::VERSION));
    Ok(ProtectedPcm {
        gain_lin: gain,
        lufs,
        lra,
        true_peak_dbtp: if upper > 0. {
            (20. * upper.log10()) as f32
        } else {
            -60.
        },
        interval_db,
        used_fresh_meter,
        peak_upper: upper,
    })
}

#[cfg(test)]
#[path = "output_protection_research.rs"]
mod prepared_research;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transformed_residual_is_checked_and_large_errors_refresh_before_gain_planning() {
        for channels in [1, 2] {
            let count = usize::from(channels);
            let reference: Vec<f32> = (0..8193 * count)
                .map(|i| 0.9 * (i as f32 * 1.117).sin())
                .collect();
            let original = prepare(&reference, 48000, channels, None).unwrap();
            for disturbance in [0., 0.4] {
                let mut actual: Vec<f32> = reference.iter().map(|sample| sample * 1.73).collect();
                actual[4097 * count] += disturbance;
                let reused =
                    prepare_linear_transform(&reference, &actual, &original, 1.73, None).unwrap();
                let fresh = prepare(&actual, 48000, channels, None).unwrap();
                assert!(reused.peak.upper() >= fresh.peak.upper() - 1e-12);
                let mut direct = actual.clone();
                let result =
                    finalize_prepared_device_gain(&mut actual, &reused, 1., -1., None).unwrap();
                let fresh_result =
                    finalize_prepared_device_gain(&mut direct, &fresh, 1., -1., None).unwrap();
                assert!(result.gain_lin <= fresh_result.gain_lin);
                if disturbance != 0. {
                    assert_eq!(result.gain_lin, fresh_result.gain_lin, "refresh must precede gain planning so a loose residual does not over-attenuate");
                    assert_eq!(actual, direct);
                }
                assert!(
                    peak_meter::measure(&actual, count, || false)
                        .unwrap()
                        .upper_dbtp()
                        .unwrap()
                        <= -1. + 1e-5
                );
            }
            assert!(prepare_linear_transform(
                &reference,
                &reference[..reference.len() - 1],
                &original,
                1.,
                None
            )
            .is_err());
            assert!(prepare_linear_transform(
                &reference,
                &reference,
                &original,
                1.,
                Some(&AtomicBool::new(true))
            )
            .is_err());
        }
    }

    /// 2026-12-07: preview starts its device check from the planned gain while
    /// the delivery verification runs. The plan must be exactly the gain the
    /// verified delivery applies, for every format, target, ceiling and the
    /// short/silent/hot/quiet edge shapes, and it fails where delivery fails.
    #[test]
    fn planned_gain_is_exactly_the_gain_delivery_applies() {
        for bits in [16, 24, 32] {
            for target in [None, Some(-23.), Some(-14.), Some(-8.)] {
                for ceiling in [-1., -0.1, -6.] {
                    for kind in 0..4 {
                        let frames = if kind == 0 { 17 } else { 24_001 };
                        let source: Vec<f32> = (0..frames * 2)
                            .map(|i| match kind {
                                0 => {
                                    if i % 2 == 0 {
                                        1.4
                                    } else {
                                        -1.2
                                    }
                                }
                                1 => 0.,
                                2 => ((i / 2) as f32 * std::f32::consts::TAU * 0.49).sin() * 0.95,
                                _ => {
                                    ((i / 2) as f32 * std::f32::consts::TAU * 997. / 48000.).sin()
                                        * 0.08
                                }
                            })
                            .collect();
                        let prepared = prepare(&source, 48_000, 2, None).unwrap();
                        let planned = planned_prepared_gain(&prepared, bits, target, ceiling);
                        let mut samples = source;
                        let delivered =
                            finalize_prepared(&mut samples, &prepared, bits, target, ceiling, None);
                        match (planned, delivered) {
                            (Ok(planned), Ok(delivered)) => assert_eq!(
                                planned.to_bits(),
                                delivered.gain_lin.to_bits(),
                                "bits={bits} target={target:?} ceiling={ceiling} kind={kind}"
                            ),
                            (Err(_), Err(_)) => {}
                            (planned, delivered) => panic!(
                                "plan {:?} versus delivery {:?}",
                                planned.map(f32::to_bits),
                                delivered.map(|d| d.gain_lin.to_bits())
                            ),
                        }
                    }
                }
            }
        }
        let silent = prepare(&[0.; 34], 48_000, 2, None).unwrap();
        assert!(planned_prepared_gain(&silent, 20, Some(-14.), -1.).is_err());
        assert!(planned_prepared_gain(&silent, 24, Some(-14.), f32::NAN).is_err());
    }

    #[test]
    fn no_target_short_silent_and_targeted_pcm_are_verified_after_quantization() {
        for bits in [16, 24, 32] {
            for target in [None, Some(-23.), Some(-8.)] {
                for kind in 0..4 {
                    let frames = if kind == 0 { 17 } else { 24_001 };
                    let source: Vec<f32> = (0..frames * 2)
                        .map(|i| match kind {
                            0 => {
                                if i % 2 == 0 {
                                    1.4
                                } else {
                                    -1.2
                                }
                            }
                            1 => 0.,
                            2 => ((i / 2) as f32 * std::f32::consts::TAU * 0.49).sin() * 0.95,
                            _ => {
                                ((i / 2) as f32 * std::f32::consts::TAU * 997. / 48000.).sin()
                                    * 0.08
                            }
                        })
                        .collect();
                    let mut samples = source;
                    let protected =
                        finalize(&mut samples, 48_000, 2, bits, target, -1., None).unwrap();
                    assert!(protected.true_peak_dbtp <= -1. + 1e-5);
                    assert!(protected.interval_db <= 0.0501);
                    assert!(samples.iter().all(|v| v.is_finite()));
                    let delivered = DeliveryPcm::new(&samples, 2, bits, || false).unwrap();
                    let direct = peak_meter::measure_source(&delivered, || false).unwrap();
                    assert!(
                        direct.upper() <= 10_f64.powf(-1. / 20.) * (1. + 1e-5),
                        "bits={bits} kind={kind}"
                    );
                    assert!(
                        direct
                            .channels
                            .iter()
                            .map(|c| c.lower)
                            .fold(0_f64, f64::max)
                            <= 10_f64.powf(f64::from(protected.true_peak_dbtp) / 20.) * (1. + 1e-6)
                    );
                    if kind == 0 {
                        assert!(protected.gain_lin < 1.);
                    }
                    if kind == 1 && bits != 32 {
                        assert!(protected.used_fresh_meter);
                    }
                }
            }
        }
    }

    #[test]
    fn cancellation_and_invalid_measurements_cannot_produce_a_delivery_result() {
        let cancel = AtomicBool::new(true);
        assert!(finalize(&mut [0.5], 48000, 1, 24, None, -1., Some(&cancel)).is_err());
        for sample in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(finalize(&mut [sample], 48000, 1, 24, None, -1., None).is_err());
        }
        for ceiling in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(finalize(&mut [0.], 48000, 1, 24, None, ceiling, None).is_err());
        }
    }
}
