//! Symphonia-backed PCM decode utilities.
//!
//! Two entry points:
//! - [`decode_full`] reads the entire file into an interleaved `f32` buffer
//!   plus its sample rate / channel count. Used by both the audio thread
//!   (live playback / preview) and the engine's render paths (export).
//! - [`decode_to_peaks`] reads the file once and produces a downsampled
//!   max-abs-per-pixel peak envelope for the waveform UI, without keeping
//!   the full PCM in memory.
//!
//! Both helpers share the same Symphonia probe / format / decoder loop;
//! the difference is only what they accumulate from each packet.

use std::path::Path;

use symphonia::core::audio::{AudioBufferRef, SampleBuffer};
use symphonia::core::codecs::{Decoder, DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, FormatReader, Track};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::types::{CommandError, CommandResult};

pub struct DecodedPeaks {
    pub channels: Vec<Vec<f32>>,
    pub samples_per_pixel: u32,
    pub total_samples: u64,
    pub sample_rate: u32,
}

#[derive(Debug, Clone)]
pub struct DecodedPcm {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbedAudioFormat {
    pub sample_rate: u32,
    pub channels: u16,
}

pub const MIN_WAVEFORM_PIXELS: u32 = 64;
pub const MAX_WAVEFORM_PIXELS: u32 = 16_384;

pub fn clamp_waveform_target_pixels(target_pixels: u32) -> u32 {
    target_pixels.clamp(MIN_WAVEFORM_PIXELS, MAX_WAVEFORM_PIXELS)
}

fn estimated_decode_capacity(
    n_frames: Option<u64>,
    channel_count: u16,
    file_size_bytes: u64,
) -> usize {
    let Some(frames) = n_frames else {
        return 0;
    };
    let claimed = frames.saturating_mul(u64::from(channel_count));
    let file_bound = file_size_bytes.saturating_mul(8);
    claimed.min(file_bound).min(usize::MAX as u64) as usize
}

/// Validated sample rate from codec params. `Some(0)` is crafted-file
/// garbage — reject it here rather than let a zero rate reach filter
/// coefficient math or duration division downstream (D1, 2026-07-03);
/// `None` falls back to 44.1 kHz (some containers omit the field).
fn validated_sample_rate(rate: Option<u32>) -> CommandResult<u32> {
    match rate {
        Some(0) => Err(CommandError::Decode(
            "invalid sample rate 0 in source header".to_string(),
        )),
        Some(r) => Ok(r),
        None => Ok(44_100),
    }
}

fn decoded_channel_count(decoded: &AudioBufferRef<'_>) -> CommandResult<u16> {
    let channels = decoded.spec().channels.count().max(1);
    u16::try_from(channels)
        .map_err(|_| CommandError::Decode(format!("unsupported decoded channel count {channels}")))
}

fn reconcile_decoded_channel_count(observed: &mut Option<u16>, actual: u16) -> CommandResult<u16> {
    match *observed {
        Some(previous) if previous == actual => Ok(previous),
        Some(previous) => Err(CommandError::Decode(format!(
            "decoded channel count changed from {previous} to {actual}"
        ))),
        None => {
            *observed = Some(actual);
            Ok(actual)
        }
    }
}

/// Panic boundary for the untrusted-parser layer (D1, 2026-07-03). A
/// crafted file can panic INSIDE symphonia before any of our validation
/// runs (proven: a 0 Hz fmt chunk asserts in symphonia-core units.rs) —
/// and a panic in a command thread is a crash a hostile file can trigger
/// at will. Convert it into the same typed `CommandError::Decode` any
/// other malformed file gets. (Cargo profiles keep the default unwind
/// strategy, so `catch_unwind` is effective in dev and release.)
///
/// EVERY Symphonia parse of user-supplied bytes must run inside this guard
/// — decode, waveform peaks, format probe, and import metadata alike. The
/// import path once grew its own unguarded probe in files.rs and a crafted
/// 0 Hz WAV panicked the command, leaving the frontend's import promise
/// unresolved (2026-08-31 audit, L-01).
fn guard_untrusted_audio_parse<T>(
    path: &Path,
    body: impl FnOnce() -> CommandResult<T>,
) -> CommandResult<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)).unwrap_or_else(|_| {
        Err(CommandError::Decode(format!(
            "malformed audio file: {}",
            path.display()
        )))
    })
}

/// The shape every section of a chained stream must share with the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SectionShape {
    sample_rate: u32,
    channels: Option<usize>,
}

impl SectionShape {
    fn of(track: &Track) -> CommandResult<Self> {
        Ok(Self {
            sample_rate: validated_sample_rate(track.codec_params.sample_rate)?,
            channels: track.codec_params.channels.map(|c| c.count()),
        })
    }

    fn describe(self) -> String {
        match self.channels {
            Some(1) => format!("{} Hz mono", self.sample_rate),
            Some(2) => format!("{} Hz stereo", self.sample_rate),
            Some(n) => format!("{} Hz {n}-channel", self.sample_rate),
            None => format!("{} Hz", self.sample_rate),
        }
    }
}

/// The next section's track must match the first section's shape; anything
/// else is refused with a message that says why, never imported in part.
fn check_chained_section(first: SectionShape, next: SectionShape) -> CommandResult<()> {
    let channels_differ = matches!((first.channels, next.channels), (Some(a), Some(b)) if a != b);
    if first.sample_rate != next.sample_rate || channels_differ {
        return Err(CommandError::Decode(format!(
            "This file joins audio sections in different formats ({} then {}), so it \
             can't be imported as one track. Convert it to a single format and import it again.",
            first.describe(),
            next.describe()
        )));
    }
    Ok(())
}

/// A chained stream that was not split into its sections (see
/// [`ogg_sections`]) signals `ResetRequired` at a section boundary. Repair R1:
/// continuing past that reset in one reader silently lost short sections
/// (Symphonia's end-of-stream probe leaves its current page elsewhere, so a
/// section whose audio fits in one page was dropped at the next reset). Every
/// well-formed chained Ogg is now split before decoding, so a reset here
/// means a chain that cannot be read completely: fail clearly, never a
/// silent partial.
const UNSPLIT_CHAIN_MESSAGE: &str = "This file joins audio sections in a way that can't be \
     read completely, so it can't be imported as one track. Convert it to a single file and \
     import it again.";

/// A section delivered noticeably less audio than it declares (repair R1).
const PARTIAL_SECTION_MESSAGE: &str = "Part of this file's audio could not be read, so it \
     can't be imported as one track. Convert it to a single file and import it again.";

/// Codec padding allowed between a section's declared length and the frames
/// it decodes to: one long Vorbis half-block and then some. A missing section
/// or a lost audio page is far larger.
const SECTION_PADDING_FRAMES: u64 = 4_096;

/// Repair R1: the byte ranges of a chained Ogg file's physical streams
/// (sections), read from page headers only; nothing is decoded. A section
/// starts at the first of a run of beginning-of-stream pages. `Ok(None)` for
/// anything that is not Ogg, that does not walk cleanly page by page, or that
/// has a single section, so ordinary files take the ordinary path unchanged.
fn ogg_sections(path: &Path) -> CommandResult<Option<Vec<std::ops::Range<u64>>>> {
    use std::io::{BufReader, Read};
    let file = std::fs::File::open(path).map_err(|e| CommandError::Io(e.to_string()))?;
    let len = file
        .metadata()
        .map_err(|e| CommandError::Io(e.to_string()))?
        .len();
    let mut reader = BufReader::new(file);
    let mut header = [0u8; 27];
    let mut lacing = [0u8; 255];
    let mut starts = Vec::new();
    let mut previous_was_first_page = false;
    let mut pos = 0u64;
    while pos < len {
        if reader.read_exact(&mut header).is_err() || &header[..4] != b"OggS" {
            return Ok(None);
        }
        let segments = usize::from(header[26]);
        if reader.read_exact(&mut lacing[..segments]).is_err() {
            return Ok(None);
        }
        let body: u64 = lacing[..segments].iter().map(|&b| u64::from(b)).sum();
        let first_page = header[5] & 0x02 != 0;
        if first_page && !previous_was_first_page {
            starts.push(pos);
        }
        previous_was_first_page = first_page;
        pos += 27 + segments as u64 + body;
        reader
            .seek_relative(body as i64)
            .map_err(|e| CommandError::Io(e.to_string()))?;
    }
    if starts.len() < 2 {
        return Ok(None);
    }
    let ends = starts.iter().skip(1).copied().chain(std::iter::once(len));
    Ok(Some(starts.iter().zip(ends).map(|(&s, e)| s..e).collect()))
}

/// A window onto one byte range of a file, so one section of a chained Ogg
/// is read exactly as if it were a whole file (repair R1).
struct FileRange {
    file: std::fs::File,
    start: u64,
    len: u64,
    pos: u64,
}

impl FileRange {
    fn open(path: &Path, range: &std::ops::Range<u64>) -> std::io::Result<Self> {
        use std::io::Seek;
        let mut file = std::fs::File::open(path)?;
        file.seek(std::io::SeekFrom::Start(range.start))?;
        Ok(Self {
            file,
            start: range.start,
            len: range.end.saturating_sub(range.start),
            pos: 0,
        })
    }
}

impl std::io::Read for FileRange {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self.len.saturating_sub(self.pos);
        let want = buf.len().min(usize::try_from(left).unwrap_or(usize::MAX));
        if want == 0 {
            return Ok(0);
        }
        let n = self.file.read(&mut buf[..want])?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl std::io::Seek for FileRange {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        let target = match to {
            std::io::SeekFrom::Start(n) => i128::from(n),
            std::io::SeekFrom::End(d) => i128::from(self.len) + i128::from(d),
            std::io::SeekFrom::Current(d) => i128::from(self.pos) + i128::from(d),
        };
        let target = u64::try_from(target).map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "seek before the start of the section",
            )
        })?;
        self.file
            .seek(std::io::SeekFrom::Start(self.start + target))?;
        self.pos = target;
        Ok(target)
    }
}

impl symphonia::core::io::MediaSource for FileRange {
    fn is_seekable(&self) -> bool {
        true
    }
    fn byte_len(&self) -> Option<u64> {
        Some(self.len)
    }
}

/// Every packet of `track_id`, decoded and sanitized, appended to `samples`
/// (interleaved). Shared by the whole-file decode and each chained section.
fn decode_packets(
    format: &mut dyn FormatReader,
    track_id: u32,
    decoder: &mut dyn Decoder,
    samples: &mut Vec<f32>,
    observed_channel_count: &mut Option<u16>,
) -> CommandResult<()> {
    let mut sample_buf: Option<SampleBuffer<f32>> = None;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                return Err(CommandError::Decode(UNSPLIT_CHAIN_MESSAGE.to_string()));
            }
            Err(e) => return Err(CommandError::Decode(e.to_string())),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded: AudioBufferRef = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphoniaError::IoError(_)) => continue,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(e) => return Err(CommandError::Decode(e.to_string())),
        };
        let actual_channel_count = decoded_channel_count(&decoded)?;
        reconcile_decoded_channel_count(observed_channel_count, actual_channel_count)?;
        if sample_buf.is_none() {
            let spec = *decoded.spec();
            let duration = decoded.capacity() as u64;
            sample_buf = Some(SampleBuffer::<f32>::new(duration, spec));
        }
        let sbuf = sample_buf.as_mut().unwrap();
        sbuf.copy_interleaved_ref(decoded);
        // Hostile-input boundary (D1, 2026-07-03): a float WAV can carry
        // any bit pattern — NaN/±Inf here would poison analysis, the live
        // chain, and the rendered file (NaN × gain stays NaN all the way
        // to the WAV writer). Zero non-finite samples and clamp to ±64
        // (+36 dBFS, far beyond any real program material) so a crafted
        // file can't blow out the engine's f32 headroom either.
        samples.extend(sbuf.samples().iter().map(|s| {
            if s.is_finite() {
                s.clamp(-64.0, 64.0)
            } else {
                0.0
            }
        }));
    }
    Ok(())
}

/// Repair R1: decode a chained Ogg section by section, each from its own byte
/// range as a standalone file, so every section takes Symphonia's ordinary
/// single-stream path. Every section must match the first's format (S8's
/// clear failure otherwise) and deliver its declared length, allowing codec
/// padding. Returns interleaved samples, the rate and the decoded channels.
fn decode_ogg_sections(
    path: &Path,
    sections: &[std::ops::Range<u64>],
) -> CommandResult<(Vec<f32>, u32, u16)> {
    let mut samples = Vec::new();
    let mut observed_channel_count: Option<u16> = None;
    let mut first: Option<SectionShape> = None;
    for range in sections {
        let source = FileRange::open(path, range).map_err(|e| CommandError::Io(e.to_string()))?;
        let mss = MediaSourceStream::new(Box::new(source), Default::default());
        let mut hint = Hint::new();
        hint.with_extension("ogg");
        let mut format = symphonia::default::get_probe()
            .format(
                &hint,
                mss,
                &FormatOptions::default(),
                &MetadataOptions::default(),
            )
            .map_err(|e| CommandError::Decode(e.to_string()))?
            .format;
        let track = first_decodable_track(format.tracks())
            .ok_or_else(|| {
                CommandError::Decode(
                    "a chained section of this file has no decodable audio".to_string(),
                )
            })?
            .clone();
        let shape = SectionShape::of(&track)?;
        match first {
            None => first = Some(shape),
            Some(first) => check_chained_section(first, shape)?,
        }
        let mut decoder = symphonia::default::get_codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|e| CommandError::Decode(e.to_string()))?;
        let before = samples.len();
        decode_packets(
            &mut *format,
            track.id,
            &mut *decoder,
            &mut samples,
            &mut observed_channel_count,
        )?;
        let channels = usize::from(
            observed_channel_count
                .or(shape.channels.and_then(|c| u16::try_from(c).ok()))
                .unwrap_or(2)
                .max(1),
        );
        let frames = ((samples.len() - before) / channels) as u64;
        if let Some(declared) = track.codec_params.n_frames {
            if frames.saturating_add(SECTION_PADDING_FRAMES) < declared {
                return Err(CommandError::Decode(PARTIAL_SECTION_MESSAGE.to_string()));
            }
        }
    }
    let first = first.ok_or_else(|| CommandError::Decode("no decodable track".to_string()))?;
    let channels = observed_channel_count
        .or(first.channels.and_then(|c| u16::try_from(c).ok()))
        .unwrap_or(2)
        .max(1);
    Ok((samples, first.sample_rate, channels))
}

/// The waveform envelope of already-decoded interleaved samples, binned the
/// same way as [`decode_to_peaks`] bins while it streams.
fn peaks_from_interleaved(
    samples: &[f32],
    channels: usize,
    sample_rate: u32,
    target_pixels: u32,
) -> DecodedPeaks {
    let channels = channels.max(1);
    let total_frames = (samples.len() / channels) as u64;
    let samples_per_pixel = if total_frames > 0 {
        ((total_frames as f64 / target_pixels as f64).ceil() as u32).max(1)
    } else {
        (sample_rate / 50).max(1)
    };
    let mut channel_peaks = vec![Vec::with_capacity(target_pixels as usize); channels];
    let mut running_max = vec![0.0_f32; channels];
    let mut window_frames: u64 = 0;
    for frame in samples.chunks_exact(channels) {
        for (ch, &v) in frame.iter().enumerate() {
            running_max[ch] = running_max[ch].max(v.abs());
        }
        window_frames += 1;
        if window_frames >= u64::from(samples_per_pixel) {
            for ch in 0..channels {
                channel_peaks[ch].push(running_max[ch]);
                running_max[ch] = 0.0;
            }
            window_frames = 0;
        }
    }
    if window_frames > 0 {
        for ch in 0..channels {
            channel_peaks[ch].push(running_max[ch]);
        }
    }
    DecodedPeaks {
        channels: channel_peaks,
        samples_per_pixel,
        total_samples: total_frames,
        sample_rate,
    }
}

/// Beta-fix S8: an Ogg file's length across all of its chained sections,
/// summed from each section's declared frame count while reading page headers
/// only (nothing is decoded). The container header describes only the first
/// section, so a chained file imported with the first section's duration and
/// drew its waveform at the wrong resolution. `Ok(None)` for anything that is
/// not Ogg, or when a section does not declare its length; an unchained Ogg
/// returns exactly its header's count. A section in another format fails with
/// the same clear message as the decode.
fn ogg_chained_frames(path: &Path) -> CommandResult<Option<u64>> {
    use std::io::{Read, Seek};
    let mut magic = [0u8; 4];
    let mut file = std::fs::File::open(path).map_err(|e| CommandError::Io(e.to_string()))?;
    if file.read_exact(&mut magic).is_err() || &magic != b"OggS" {
        return Ok(None);
    }
    file.seek(std::io::SeekFrom::Start(0))
        .map_err(|e| CommandError::Io(e.to_string()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("ogg");
    let mut format = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| CommandError::Decode(e.to_string()))?
        .format;
    let track = first_decodable_track(format.tracks())
        .ok_or_else(|| CommandError::Decode("no decodable track".to_string()))?;
    let first = SectionShape::of(track)?;
    let Some(mut total) = track.codec_params.n_frames else {
        return Ok(None);
    };
    loop {
        match format.next_packet() {
            Ok(_) => {}
            Err(SymphoniaError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                let track = first_decodable_track(format.tracks()).ok_or_else(|| {
                    CommandError::Decode(
                        "a chained section of this file has no decodable audio".to_string(),
                    )
                })?;
                check_chained_section(first, SectionShape::of(track)?)?;
                let Some(frames) = track.codec_params.n_frames else {
                    return Ok(None);
                };
                total = total.saturating_add(frames);
            }
            Err(e) => return Err(CommandError::Decode(e.to_string())),
        }
    }
    Ok(Some(total))
}

pub fn decode_full(path: &Path) -> CommandResult<DecodedPcm> {
    guard_untrusted_audio_parse(path, || decode_full_inner(path)).inspect_err(|e| {
        crate::diagnostics::warn(format!("decode failed for {}: {e}", path.display()))
    })
}

fn decode_full_inner(path: &Path) -> CommandResult<DecodedPcm> {
    // Repair R1: a chained Ogg is decoded section by section.
    if let Some(sections) = ogg_sections(path)? {
        let (samples, sample_rate, channels) = decode_ogg_sections(path, &sections)?;
        // Ogg declares no speaker mask the fold could use; fold by count.
        let (samples, channels) = fold_interleaved_above_stereo_to_stereo(samples, channels, None);
        return Ok(DecodedPcm {
            samples,
            sample_rate,
            channels,
        });
    }
    let file_size_bytes = std::fs::metadata(path)
        .map_err(|e| CommandError::Io(e.to_string()))?
        .len();
    let file = std::fs::File::open(path).map_err(|e| CommandError::Io(e.to_string()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| CommandError::Decode(e.to_string()))?;
    let mut format = probed.format;

    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| CommandError::Decode("no decodable track".to_string()))?;
    let stream_track_id = track.id;
    let sample_rate = SectionShape::of(track)?.sample_rate;
    let channel_count = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(2)
        .max(1) as u16;
    let estimated_capacity =
        estimated_decode_capacity(track.codec_params.n_frames, channel_count, file_size_bytes);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| CommandError::Decode(e.to_string()))?;

    let mut observed_channel_count: Option<u16> = None;
    let mut samples: Vec<f32> = Vec::with_capacity(estimated_capacity);
    decode_packets(
        &mut *format,
        stream_track_id,
        &mut *decoder,
        &mut samples,
        &mut observed_channel_count,
    )?;

    let channels = observed_channel_count.unwrap_or(channel_count);
    // Above-stereo sources fold to stereo AT DECODE (owner decision,
    // 2026-07-06 audit): the mastering chain is stereo-native — the multiband
    // compressor and width stage process channels 0-1 only — so decoding a
    // 5.1 file as-is mastered the front pair (compression + makeup gain) and
    // passed center/surrounds through untouched. Folding here keeps
    // analysis, audition, track render, and album render all processing the
    // SAME signal, using the same tested downmix as album stereo delivery
    // (LFE excluded). Header probes (probe_audio_format) still report the
    // file's real channel count, so import UI and album records stay honest.
    // Beta-fix S9: fold by the speaker positions the file declares, when it
    // declares them (a WAVE_FORMAT_EXTENSIBLE channel mask); otherwise by
    // count as before.
    let layout = if channels > 2 {
        declared_wav_channel_mask(path, channels)
    } else {
        None
    };
    let (samples, channels) = fold_interleaved_above_stereo_to_stereo(samples, channels, layout);
    Ok(DecodedPcm {
        samples,
        sample_rate,
        channels,
    })
}

pub(crate) const SURROUND_DOWNMIX_GAIN: f32 = 0.707_106_77;

fn add_downmix_sample(acc: &mut f32, weight_sum: &mut f32, sample: f32, weight: f32) {
    *acc += sample * weight;
    *weight_sum += weight;
}

/// Fold one interleaved frame of any channel count down to stereo. Canonical
/// fold for the whole engine: applied at decode for every imported source,
/// and reused by the album path's `convert_channel_count` for direct-PCM
/// callers. Common 5.1 order (L, R, C, LFE, Ls, Rs) is assumed for 6+
/// channels; LFE is intentionally not folded into stereo delivery.
pub(crate) fn downmix_frame_to_stereo(frame: &[f32]) -> [f32; 2] {
    if frame.is_empty() {
        return [0.0, 0.0];
    }
    if frame.len() == 1 {
        return [frame[0], frame[0]];
    }
    if frame.len() == 2 {
        return [frame[0], frame[1]];
    }

    let mut left = 0.0;
    let mut right = 0.0;
    let mut left_weight = 0.0;
    let mut right_weight = 0.0;

    add_downmix_sample(&mut left, &mut left_weight, frame[0], 1.0);
    add_downmix_sample(&mut right, &mut right_weight, frame[1], 1.0);

    match frame.len() {
        3 => {
            add_downmix_sample(&mut left, &mut left_weight, frame[2], SURROUND_DOWNMIX_GAIN);
            add_downmix_sample(
                &mut right,
                &mut right_weight,
                frame[2],
                SURROUND_DOWNMIX_GAIN,
            );
        }
        4 => {
            add_downmix_sample(&mut left, &mut left_weight, frame[2], SURROUND_DOWNMIX_GAIN);
            add_downmix_sample(
                &mut right,
                &mut right_weight,
                frame[3],
                SURROUND_DOWNMIX_GAIN,
            );
        }
        5 => {
            add_downmix_sample(&mut left, &mut left_weight, frame[2], SURROUND_DOWNMIX_GAIN);
            add_downmix_sample(
                &mut right,
                &mut right_weight,
                frame[2],
                SURROUND_DOWNMIX_GAIN,
            );
            add_downmix_sample(&mut left, &mut left_weight, frame[3], SURROUND_DOWNMIX_GAIN);
            add_downmix_sample(
                &mut right,
                &mut right_weight,
                frame[4],
                SURROUND_DOWNMIX_GAIN,
            );
        }
        _ => {
            add_downmix_sample(&mut left, &mut left_weight, frame[2], SURROUND_DOWNMIX_GAIN);
            add_downmix_sample(
                &mut right,
                &mut right_weight,
                frame[2],
                SURROUND_DOWNMIX_GAIN,
            );
            // Common 5.1 order is L, R, C, LFE, Ls, Rs. LFE is intentionally
            // not folded into stereo delivery.
            add_downmix_sample(&mut left, &mut left_weight, frame[4], SURROUND_DOWNMIX_GAIN);
            add_downmix_sample(
                &mut right,
                &mut right_weight,
                frame[5],
                SURROUND_DOWNMIX_GAIN,
            );
            for (offset, sample) in frame.iter().copied().enumerate().skip(6) {
                if offset % 2 == 0 {
                    add_downmix_sample(&mut left, &mut left_weight, sample, SURROUND_DOWNMIX_GAIN);
                } else {
                    add_downmix_sample(
                        &mut right,
                        &mut right_weight,
                        sample,
                        SURROUND_DOWNMIX_GAIN,
                    );
                }
            }
        }
    }

    [left / left_weight.max(1.0), right / right_weight.max(1.0)]
}

// WAVE_FORMAT_EXTENSIBLE speaker bits (dwChannelMask). Channels appear in
// the data in ascending bit order.
const SPEAKER_FRONT_LEFT: u32 = 0x1;
const SPEAKER_FRONT_RIGHT: u32 = 0x2;
const SPEAKER_FRONT_CENTER: u32 = 0x4;
const SPEAKER_LOW_FREQUENCY: u32 = 0x8;
const SPEAKER_BACK_LEFT: u32 = 0x10;
const SPEAKER_BACK_RIGHT: u32 = 0x20;
const SPEAKER_BACK_CENTER: u32 = 0x100;
const SPEAKER_SIDE_LEFT: u32 = 0x200;
const SPEAKER_SIDE_RIGHT: u32 = 0x400;
const BACK_CENTER_DOWNMIX_GAIN: f32 = 0.5;

/// Where one declared speaker goes in the stereo fold: (left weight, right
/// weight). `None` for a position this table does not cover.
fn speaker_fold_weights(bit: u32) -> Option<(f32, f32)> {
    match bit {
        SPEAKER_FRONT_LEFT => Some((1.0, 0.0)),
        SPEAKER_FRONT_RIGHT => Some((0.0, 1.0)),
        SPEAKER_FRONT_CENTER => Some((SURROUND_DOWNMIX_GAIN, SURROUND_DOWNMIX_GAIN)),
        // LFE is intentionally not folded into stereo delivery.
        SPEAKER_LOW_FREQUENCY => Some((0.0, 0.0)),
        SPEAKER_BACK_LEFT | SPEAKER_SIDE_LEFT => Some((SURROUND_DOWNMIX_GAIN, 0.0)),
        SPEAKER_BACK_RIGHT | SPEAKER_SIDE_RIGHT => Some((0.0, SURROUND_DOWNMIX_GAIN)),
        SPEAKER_BACK_CENTER => Some((BACK_CENTER_DOWNMIX_GAIN, BACK_CENTER_DOWNMIX_GAIN)),
        _ => None,
    }
}

/// Per-channel (left, right) fold weights for a declared layout, in data
/// order, or `None` when any declared position is not covered (the caller
/// then keeps the count-based fold).
fn layout_fold_weights(mask: u32) -> Option<Vec<(f32, f32)>> {
    (0..32)
        .map(|bit| 1u32 << bit)
        .filter(|bit| mask & bit != 0)
        .map(speaker_fold_weights)
        .collect()
}

/// Fold one frame by declared speaker positions. Accumulates in data order
/// with the same weight normalization as `downmix_frame_to_stereo`, so a
/// standard-order 5.1 file folds to exactly the same samples as before.
fn downmix_frame_by_layout(frame: &[f32], weights: &[(f32, f32)]) -> [f32; 2] {
    let (mut left, mut right, mut left_weight, mut right_weight) = (0.0, 0.0, 0.0, 0.0);
    for (&sample, &(to_left, to_right)) in frame.iter().zip(weights) {
        if to_left > 0.0 {
            add_downmix_sample(&mut left, &mut left_weight, sample, to_left);
        }
        if to_right > 0.0 {
            add_downmix_sample(&mut right, &mut right_weight, sample, to_right);
        }
    }
    [left / left_weight.max(1.0), right / right_weight.max(1.0)]
}

/// Fold an interleaved above-stereo buffer down to interleaved stereo; mono
/// and stereo buffers pass through untouched. Returns the (possibly new)
/// buffer and its channel count.
///
/// Beta-fix S9: with a declared speaker layout the fold follows the positions
/// (a tagged 2.1 file's LFE is no longer treated as a centre, a tagged 3.1
/// file's centre no longer lands in the left speaker only). Without one, or
/// with a position the table does not cover, the count-based fold is kept.
fn fold_interleaved_above_stereo_to_stereo(
    samples: Vec<f32>,
    channels: u16,
    layout: Option<u32>,
) -> (Vec<f32>, u16) {
    if channels <= 2 {
        return (samples, channels);
    }
    let ch = channels as usize;
    let weights = layout.and_then(|mask| {
        let weights = layout_fold_weights(mask);
        if weights.is_none() {
            crate::diagnostics::info(format!(
                "speaker layout {mask:#x} has a position the stereo fold does not cover; \
                 folding by channel count"
            ));
        }
        weights.filter(|w| w.len() == ch)
    });
    let frames = samples.len() / ch;
    let mut folded = Vec::with_capacity(frames * 2);
    for frame in samples.chunks_exact(ch) {
        folded.extend_from_slice(&match &weights {
            Some(weights) => downmix_frame_by_layout(frame, weights),
            None => downmix_frame_to_stereo(frame),
        });
    }
    (folded, 2)
}

/// The speaker mask a WAV file declares in a WAVE_FORMAT_EXTENSIBLE `fmt `
/// chunk, when it has one that matches its channel count. Symphonia reports a
/// layout for every file but invents one from the count when the file has no
/// mask, so its layout cannot tell a tagged 3.1 file from an untagged
/// four-channel one; the header itself can. Anything else (another container,
/// plain PCM, a missing, zero or mismatched mask) is "untagged".
fn declared_wav_channel_mask(path: &Path, channels: u16) -> Option<u32> {
    use std::io::Read;
    let mut header = Vec::with_capacity(4096);
    std::fs::File::open(path)
        .ok()?
        .take(64 * 1024)
        .read_to_end(&mut header)
        .ok()?;
    wav_extensible_channel_mask(&header, channels)
}

fn wav_extensible_channel_mask(bytes: &[u8], channels: u16) -> Option<u32> {
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
    let u16_at = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let riff = bytes.get(0..4)?;
    if (riff != b"RIFF" && riff != b"RF64" && riff != b"BW64") || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let id = bytes.get(at..at + 4)?;
        let size = u32_at(at + 4)? as usize;
        let body = at + 8;
        if id == b"fmt " {
            if u16_at(body)? != WAVE_FORMAT_EXTENSIBLE || u16_at(body + 2)? != channels {
                return None;
            }
            // cbSize, then wValidBitsPerSample, then dwChannelMask.
            if size < 40 || u16_at(body + 16)? < 22 {
                return None;
            }
            let mask = u32_at(body + 20)?;
            return (mask != 0 && mask.count_ones() == u32::from(channels)).then_some(mask);
        }
        // Chunks are word aligned.
        at = body.checked_add(size)?.checked_add(size & 1)?;
    }
    None
}

pub fn decode_to_peaks(path: &Path, target_pixels: u32) -> CommandResult<DecodedPeaks> {
    guard_untrusted_audio_parse(path, || decode_to_peaks_inner(path, target_pixels))
}

fn decode_to_peaks_inner(path: &Path, target_pixels: u32) -> CommandResult<DecodedPeaks> {
    let target_pixels = clamp_waveform_target_pixels(target_pixels);
    // Repair R1: a chained Ogg draws every section; its length is the audio
    // actually decoded, not the first section's header.
    if let Some(sections) = ogg_sections(path)? {
        let (samples, sample_rate, channels) = decode_ogg_sections(path, &sections)?;
        return Ok(peaks_from_interleaved(
            &samples,
            usize::from(channels),
            sample_rate,
            target_pixels,
        ));
    }
    let file = std::fs::File::open(path).map_err(|e| CommandError::Io(e.to_string()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| CommandError::Decode(e.to_string()))?;
    let mut format = probed.format;

    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| CommandError::Decode("no decodable track".to_string()))?;
    let stream_track_id = track.id;
    let sample_rate = SectionShape::of(track)?.sample_rate;
    let channel_count = track
        .codec_params
        .channels
        .map(|c| c.count())
        .unwrap_or(2)
        .max(1);
    let total_frames = track.codec_params.n_frames.unwrap_or(0);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| CommandError::Decode(e.to_string()))?;

    let samples_per_pixel = if total_frames > 0 {
        ((total_frames as f64 / target_pixels as f64).ceil() as u32).max(1)
    } else {
        (sample_rate / 50).max(1)
    };

    let mut channel_peaks: Vec<Vec<f32>> = Vec::new();
    let mut running_max: Vec<f32> = Vec::new();
    let mut observed_channel_count: Option<u16> = None;
    let mut window_frames: u64 = 0;
    let mut total_decoded_frames: u64 = 0;
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphoniaError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(SymphoniaError::ResetRequired) => {
                return Err(CommandError::Decode(UNSPLIT_CHAIN_MESSAGE.to_string()));
            }
            Err(e) => return Err(CommandError::Decode(e.to_string())),
        };
        if packet.track_id() != stream_track_id {
            continue;
        }
        let decoded: AudioBufferRef = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(SymphoniaError::IoError(_)) => continue,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(e) => return Err(CommandError::Decode(e.to_string())),
        };
        let actual_channel_count = decoded_channel_count(&decoded)?;
        let decoded_channels =
            reconcile_decoded_channel_count(&mut observed_channel_count, actual_channel_count)?
                as usize;
        if channel_peaks.is_empty() {
            channel_peaks = vec![Vec::with_capacity(target_pixels as usize); decoded_channels];
            running_max = vec![0.0; decoded_channels];
        }
        if sample_buf.is_none() {
            let spec = *decoded.spec();
            let duration = decoded.capacity() as u64;
            sample_buf = Some(SampleBuffer::<f32>::new(duration, spec));
        }
        let sbuf = sample_buf.as_mut().unwrap();
        sbuf.copy_interleaved_ref(decoded);
        let samples = sbuf.samples();
        let frames = samples.len() / decoded_channels.max(1);
        total_decoded_frames += frames as u64;

        for frame in 0..frames {
            for ch in 0..decoded_channels {
                let v = samples[frame * decoded_channels + ch].abs();
                if v > running_max[ch] {
                    running_max[ch] = v;
                }
            }
            window_frames += 1;
            if window_frames >= u64::from(samples_per_pixel) {
                for ch in 0..decoded_channels {
                    channel_peaks[ch].push(running_max[ch]);
                    running_max[ch] = 0.0;
                }
                window_frames = 0;
            }
        }
    }

    if channel_peaks.is_empty() {
        channel_peaks = vec![Vec::new(); channel_count];
    }

    if window_frames > 0 {
        for ch in 0..channel_peaks.len() {
            channel_peaks[ch].push(running_max[ch]);
        }
    }

    Ok(DecodedPeaks {
        channels: channel_peaks,
        samples_per_pixel,
        total_samples: total_decoded_frames,
        sample_rate,
    })
}

/// Header metadata as the container actually declares it — `None` where the
/// container omits a field. Callers decide their own fallbacks; this layer
/// only guarantees the values that ARE present are sane (no zero rate, no
/// zero channels, finite duration).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ProbedAudioMetadata {
    pub(crate) duration_seconds: Option<f64>,
    pub(crate) sample_rate: Option<u32>,
    pub(crate) channels: Option<u16>,
}

/// First track Symphonia can actually decode; skips metadata-only tracks.
fn first_decodable_track(tracks: &[Track]) -> Option<&Track> {
    tracks
        .iter()
        .find(|track| track.codec_params.codec != CODEC_TYPE_NULL)
}

/// Read just the container/codec header — no audio decode — inside the
/// untrusted-parse guard. The single metadata probe for every command path
/// (import and album format resolution both map over this).
pub(crate) fn probe_audio_metadata(path: &Path) -> CommandResult<ProbedAudioMetadata> {
    guard_untrusted_audio_parse(path, || probe_audio_metadata_inner(path))
}

fn probe_audio_metadata_inner(path: &Path) -> CommandResult<ProbedAudioMetadata> {
    let file = std::fs::File::open(path).map_err(|e| CommandError::Io(e.to_string()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| CommandError::Decode(e.to_string()))?;
    let format = probed.format;
    let track = first_decodable_track(format.tracks())
        .ok_or_else(|| CommandError::Decode("no decodable track".to_string()))?;
    let params = &track.codec_params;

    if params.sample_rate == Some(0) {
        return Err(CommandError::Decode(
            "invalid sample rate 0 in source header".to_string(),
        ));
    }
    let channels = match params.channels.map(|c| c.count()) {
        Some(0) => {
            return Err(CommandError::Decode(
                "invalid channel count 0 in source header".to_string(),
            ))
        }
        Some(count) => Some(u16::try_from(count).map_err(|_| {
            CommandError::Decode(format!(
                "unsupported channel count {count} in source header"
            ))
        })?),
        None => None,
    };
    // Beta-fix S8: a chained Ogg's header covers only its first section.
    let n_frames = match ogg_chained_frames(path)? {
        Some(frames) => Some(frames),
        None => params.n_frames,
    };
    let duration_seconds = match (n_frames, params.sample_rate) {
        (Some(frames), Some(sr)) if sr > 0 => {
            let seconds = frames as f64 / f64::from(sr);
            seconds.is_finite().then_some(seconds)
        }
        _ => None,
    };

    Ok(ProbedAudioMetadata {
        duration_seconds,
        sample_rate: params.sample_rate,
        channels,
    })
}

/// Read just the container/codec header to learn the source format without
/// decoding any audio. Used by the album render path to resolve album-wide
/// delivery format before any track is processed. Strict mapping over
/// `probe_audio_metadata`: a missing rate falls back to 44.1 kHz and missing
/// channels to stereo (some containers omit the fields), matching the
/// pre-existing compatibility contract.
pub fn probe_audio_format(path: &Path) -> CommandResult<ProbedAudioFormat> {
    let metadata = probe_audio_metadata(path)?;
    Ok(ProbedAudioFormat {
        sample_rate: validated_sample_rate(metadata.sample_rate)?,
        channels: metadata.channels.unwrap_or(2).max(1),
    })
}

/// Read just the container/codec header to learn the source sample rate
/// without decoding any audio. Kept as the narrow helper for existing callers.
pub fn probe_sample_rate(path: &Path) -> CommandResult<u32> {
    Ok(probe_audio_format(path)?.sample_rate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use symphonia::core::audio::Channels;
    use symphonia::core::codecs::{CodecParameters, CODEC_TYPE_PCM_S16LE};

    fn audio_track(id: u32, sample_rate: u32, channels: Channels) -> Track {
        let mut params = CodecParameters::new();
        params
            .for_codec(CODEC_TYPE_PCM_S16LE)
            .with_sample_rate(sample_rate)
            .with_channels(channels)
            .with_n_frames(u64::from(sample_rate));
        Track::new(id, params)
    }

    // Beta-fix S8: what a chained section must share with the first.
    #[test]
    fn a_chained_section_with_the_same_shape_continues() {
        let stereo = SectionShape {
            sample_rate: 44_100,
            channels: Some(2),
        };
        assert!(check_chained_section(stereo, stereo).is_ok());
        // A section that does not declare channels is checked when decoded.
        let undeclared = SectionShape {
            sample_rate: 44_100,
            channels: None,
        };
        assert!(check_chained_section(stereo, undeclared).is_ok());
    }

    #[test]
    fn a_chained_section_in_another_format_is_refused_with_a_clear_message() {
        let first = SectionShape {
            sample_rate: 44_100,
            channels: Some(2),
        };
        for (next, says) in [
            (
                SectionShape {
                    sample_rate: 48_000,
                    channels: Some(2),
                },
                "44100 Hz stereo then 48000 Hz stereo",
            ),
            (
                SectionShape {
                    sample_rate: 44_100,
                    channels: Some(1),
                },
                "44100 Hz stereo then 44100 Hz mono",
            ),
            (
                SectionShape {
                    sample_rate: 44_100,
                    channels: Some(6),
                },
                "44100 Hz stereo then 44100 Hz 6-channel",
            ),
        ] {
            let message = check_chained_section(first, next).unwrap_err().to_string();
            assert!(message.contains(says), "{message}");
            assert!(
                message.contains("can't be imported as one track"),
                "{message}"
            );
        }
    }

    // ---- Beta-fix S9: fold by declared speaker position ----

    /// A WAVE_FORMAT_EXTENSIBLE header (IEEE float) with an explicit mask.
    fn extensible_wav(mask: u32, channels: u16, frames: &[Vec<f32>]) -> Vec<u8> {
        let mut data = Vec::new();
        for frame in frames {
            assert_eq!(frame.len(), usize::from(channels));
            for s in frame {
                data.extend_from_slice(&s.to_le_bytes());
            }
        }
        let block_align = channels * 4;
        let mut fmt = Vec::new();
        fmt.extend_from_slice(&0xFFFEu16.to_le_bytes());
        fmt.extend_from_slice(&channels.to_le_bytes());
        fmt.extend_from_slice(&48_000u32.to_le_bytes());
        fmt.extend_from_slice(&(48_000 * u32::from(block_align)).to_le_bytes());
        fmt.extend_from_slice(&block_align.to_le_bytes());
        fmt.extend_from_slice(&32u16.to_le_bytes());
        fmt.extend_from_slice(&22u16.to_le_bytes());
        fmt.extend_from_slice(&32u16.to_le_bytes());
        fmt.extend_from_slice(&mask.to_le_bytes());
        // KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
        fmt.extend_from_slice(&[
            0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38,
            0x9B, 0x71,
        ]);
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&((4 + 8 + fmt.len() + 8 + data.len()) as u32).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&(fmt.len() as u32).to_le_bytes());
        out.extend_from_slice(&fmt);
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&data);
        out
    }

    /// Decode a file whose only signal is 0.5 on channel `lit`.
    fn decode_one_speaker(mask: u32, lit: usize) -> [f32; 2] {
        let channels = mask.count_ones() as u16;
        let frames: Vec<Vec<f32>> = (0..64)
            .map(|_| {
                (0..usize::from(channels))
                    .map(|c| if c == lit { 0.5 } else { 0.0 })
                    .collect()
            })
            .collect();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layout.wav");
        std::fs::write(&path, extensible_wav(mask, channels, &frames)).unwrap();
        let pcm = decode_full(&path).unwrap();
        assert_eq!(pcm.channels, 2);
        [pcm.samples[64], pcm.samples[65]]
    }

    fn expected(mask: u32, lit: usize) -> [f32; 2] {
        let weights = layout_fold_weights(mask).unwrap();
        let (wl, wr) = weights
            .iter()
            .fold((0.0_f32, 0.0_f32), |(l, r), w| (l + w.0, r + w.1));
        let (to_l, to_r) = weights[lit];
        [0.5 * to_l / wl.max(1.0), 0.5 * to_r / wr.max(1.0)]
    }

    fn assert_close(actual: [f32; 2], wanted: [f32; 2], what: &str) {
        assert!(
            (actual[0] - wanted[0]).abs() < 1e-6 && (actual[1] - wanted[1]).abs() < 1e-6,
            "{what}: got {actual:?}, wanted {wanted:?}"
        );
    }

    #[test]
    fn each_declared_speaker_folds_to_its_side() {
        let fl = SPEAKER_FRONT_LEFT;
        let fr = SPEAKER_FRONT_RIGHT;
        let fc = SPEAKER_FRONT_CENTER;
        let lfe = SPEAKER_LOW_FREQUENCY;
        let (bl, br, bc) = (SPEAKER_BACK_LEFT, SPEAKER_BACK_RIGHT, SPEAKER_BACK_CENTER);
        let (sl, sr) = (SPEAKER_SIDE_LEFT, SPEAKER_SIDE_RIGHT);
        for (name, mask) in [
            ("2.1", fl | fr | lfe),
            ("3.0", fl | fr | fc),
            ("3.1", fl | fr | fc | lfe),
            ("4.0 back centre", fl | fr | fc | bc),
            ("quad", fl | fr | bl | br),
            ("5.0", fl | fr | fc | sl | sr),
            ("5.1", fl | fr | fc | lfe | bl | br),
            ("7.1", fl | fr | fc | lfe | bl | br | sl | sr),
        ] {
            for lit in 0..mask.count_ones() as usize {
                assert_close(
                    decode_one_speaker(mask, lit),
                    expected(mask, lit),
                    &format!("{name}, channel {lit}"),
                );
            }
        }
    }

    #[test]
    fn the_audit_cases_land_where_they_belong() {
        // A tagged 2.1 file's LFE is excluded (it used to be treated as centre).
        let lfe_only = decode_one_speaker(
            SPEAKER_FRONT_LEFT | SPEAKER_FRONT_RIGHT | SPEAKER_LOW_FREQUENCY,
            2,
        );
        assert_eq!(lfe_only, [0.0, 0.0]);
        // A tagged 3.1 file's centre reaches both sides equally (it used to
        // land in the left speaker only).
        let centre = decode_one_speaker(
            SPEAKER_FRONT_LEFT | SPEAKER_FRONT_RIGHT | SPEAKER_FRONT_CENTER | SPEAKER_LOW_FREQUENCY,
            2,
        );
        assert!(
            centre[0] > 0.0 && (centre[0] - centre[1]).abs() < 1e-7,
            "{centre:?}"
        );
    }

    #[test]
    fn a_standard_order_5_1_file_folds_bit_identically_to_the_count_based_fold() {
        let mask = SPEAKER_FRONT_LEFT
            | SPEAKER_FRONT_RIGHT
            | SPEAKER_FRONT_CENTER
            | SPEAKER_LOW_FREQUENCY
            | SPEAKER_BACK_LEFT
            | SPEAKER_BACK_RIGHT;
        let weights = layout_fold_weights(mask).unwrap();
        let mut state = 0x1234_5678_u32;
        for _ in 0..2_000 {
            let frame: Vec<f32> = (0..6)
                .map(|_| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (state >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
                })
                .collect();
            let by_layout = downmix_frame_by_layout(&frame, &weights);
            let by_count = downmix_frame_to_stereo(&frame);
            assert_eq!(by_layout[0].to_bits(), by_count[0].to_bits());
            assert_eq!(by_layout[1].to_bits(), by_count[1].to_bits());
        }
    }

    #[test]
    fn an_undeclared_or_uncovered_layout_keeps_the_count_based_fold() {
        let frame = [0.1_f32, 0.2, 0.3, 0.4];
        let count_based = downmix_frame_to_stereo(&frame).to_vec();
        // No mask: today's fold.
        let (untagged, _) = fold_interleaved_above_stereo_to_stereo(frame.to_vec(), 4, None);
        assert_eq!(untagged, count_based);
        // A front-left-of-centre speaker (0x40) is not in the table.
        let uncovered = SPEAKER_FRONT_LEFT | SPEAKER_FRONT_RIGHT | 0x40 | SPEAKER_FRONT_CENTER;
        let (fallback, _) =
            fold_interleaved_above_stereo_to_stereo(frame.to_vec(), 4, Some(uncovered));
        assert_eq!(fallback, count_based);
    }

    #[test]
    fn only_a_real_extensible_mask_counts_as_declared() {
        let quad =
            SPEAKER_FRONT_LEFT | SPEAKER_FRONT_RIGHT | SPEAKER_BACK_LEFT | SPEAKER_BACK_RIGHT;
        let frames = vec![vec![0.0_f32; 4]; 4];
        let tagged = extensible_wav(quad, 4, &frames);
        assert_eq!(wav_extensible_channel_mask(&tagged, 4), Some(quad));
        // Mask that disagrees with the channel count, or zero: untagged.
        assert_eq!(
            wav_extensible_channel_mask(&extensible_wav(0x7, 4, &frames), 4),
            None
        );
        assert_eq!(
            wav_extensible_channel_mask(&extensible_wav(0, 4, &frames), 4),
            None
        );
        // Plain PCM: untagged.
        let plain = plain_pcm_wav(4);
        assert_eq!(wav_extensible_channel_mask(&plain, 4), None);
        // Not a WAV at all.
        assert_eq!(wav_extensible_channel_mask(b"OggS\0\0\0\0", 4), None);
    }

    fn plain_pcm_wav(channels: u16) -> Vec<u8> {
        let mut out = Vec::new();
        let block_align = channels * 2;
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36u32 + 8).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&48_000u32.to_le_bytes());
        out.extend_from_slice(&(48_000 * u32::from(block_align)).to_le_bytes());
        out.extend_from_slice(&block_align.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&8u32.to_le_bytes());
        out.extend_from_slice(&[0u8; 8]);
        out
    }

    #[test]
    fn metadata_track_selection_skips_null_tracks_before_audio() {
        let tracks = vec![
            Track::new(1, CodecParameters::new()),
            audio_track(7, 48_000, Channels::FRONT_LEFT | Channels::FRONT_RIGHT),
        ];

        let selected = first_decodable_track(&tracks).expect("audio track");
        assert_eq!(selected.id, 7);
        assert_eq!(selected.codec_params.sample_rate, Some(48_000));
        assert_eq!(selected.codec_params.channels.map(|c| c.count()), Some(2));
    }

    fn write_silence_wav(path: &Path, sample_rate: u32) {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(path, spec).expect("create");
        for _ in 0..1024 {
            w.write_sample(0_i16).expect("write");
        }
        w.finalize().expect("finalize");
    }

    fn write_overclaimed_wav(path: &Path) {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());
        bytes.extend_from_slice(b"WAVE");
        bytes.extend_from_slice(b"fmt ");
        bytes.extend_from_slice(&16_u32.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&2_u16.to_le_bytes());
        bytes.extend_from_slice(&44_100_u32.to_le_bytes());
        bytes.extend_from_slice(&(44_100_u32 * 2 * 2).to_le_bytes());
        bytes.extend_from_slice(&4_u16.to_le_bytes());
        bytes.extend_from_slice(&16_u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());
        bytes.extend_from_slice(&[0_u8; 64]);
        std::fs::write(path, bytes).expect("write overclaimed wav");
    }

    #[test]
    fn estimated_decode_capacity_is_bounded_by_file_size() {
        assert_eq!(
            estimated_decode_capacity(Some(u32::MAX as u64), 2, 256),
            2_048
        );
        assert_eq!(estimated_decode_capacity(Some(10), 2, 10_000), 20);
        assert_eq!(estimated_decode_capacity(None, 2, 256), 0);
    }

    #[test]
    fn decoded_channel_count_reconciliation_rejects_mid_stream_changes() {
        let mut observed = None;
        assert_eq!(
            reconcile_decoded_channel_count(&mut observed, 1).expect("first channel count"),
            1
        );
        assert_eq!(
            reconcile_decoded_channel_count(&mut observed, 1).expect("same channel count"),
            1
        );

        let err = reconcile_decoded_channel_count(&mut observed, 2).expect_err("changed channels");
        assert!(matches!(
            err,
            CommandError::Decode(message)
                if message.contains("decoded channel count changed from 1 to 2")
        ));
    }

    #[test]
    fn decode_full_returns_for_tiny_wav_with_absurd_frame_claim() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let p = tmp.path().join("overclaimed.wav");
        write_overclaimed_wav(&p);
        let result = std::panic::catch_unwind(|| decode_full(&p));
        assert!(result.is_ok(), "decode_full panicked");
    }

    #[test]
    fn probe_sample_rate_reads_header_rate() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let p = tmp.path().join("probe.wav");
        write_silence_wav(&p, 44_100);
        assert_eq!(probe_sample_rate(&p).expect("probe"), 44_100);
    }

    #[test]
    fn probe_audio_format_reads_header_rate_and_channels() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let p = tmp.path().join("probe-format.wav");
        write_silence_wav(&p, 48_000);
        let probed = probe_audio_format(&p).expect("probe format");
        assert_eq!(probed.sample_rate, 48_000);
        assert_eq!(probed.channels, 1);
    }

    // Unsupported / garbage input must surface as a Decode error, never a
    // panic, on every entry point.
    #[test]
    fn garbage_input_is_a_decode_error_not_a_panic() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let p = tmp.path().join("garbage.wav");
        std::fs::write(&p, b"this is definitely not an audio container").expect("write garbage");
        assert!(matches!(decode_full(&p), Err(CommandError::Decode(_))));
        assert!(matches!(
            decode_to_peaks(&p, 100),
            Err(CommandError::Decode(_))
        ));
        assert!(matches!(
            probe_sample_rate(&p),
            Err(CommandError::Decode(_))
        ));
    }

    #[test]
    fn decode_full_round_trips_a_known_wav() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let p = tmp.path().join("silence.wav");
        write_silence_wav(&p, 44_100);
        let pcm = decode_full(&p).expect("decode");
        assert_eq!(pcm.channels, 1);
        assert_eq!(pcm.sample_rate, 44_100);
        assert_eq!(pcm.samples.len(), 1024);
    }

    /// 2026-07-06 audit: the mastering chain is stereo-native (multiband
    /// compressor and width process channels 0-1 only), so a 5.1 source
    /// decoded as-is got its front pair mastered while center/surrounds
    /// passed through untouched. Decode now folds above-stereo sources to
    /// stereo with the same downmix the album delivery path uses.
    #[test]
    fn decode_full_folds_above_stereo_sources_to_stereo() {
        // One constant 5.1 frame (L, R, C, LFE, Ls, Rs), repeated.
        const FRAME_I16: [i16; 6] = [8_192, -4_096, 6_144, 16_384, 2_048, -2_048];
        const FRAMES: usize = 256;
        let tmp = tempfile::tempdir().expect("tempdir");
        let p = tmp.path().join("surround.wav");
        let spec = hound::WavSpec {
            channels: 6,
            sample_rate: 44_100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(&p, spec).expect("create");
        for _ in 0..FRAMES {
            for s in FRAME_I16 {
                w.write_sample(s).expect("write");
            }
        }
        w.finalize().expect("finalize");

        let pcm = decode_full(&p).expect("decode");
        assert_eq!(
            pcm.channels, 2,
            "above-stereo must fold to stereo at decode"
        );
        assert_eq!(pcm.samples.len(), FRAMES * 2);

        // The fold must be the shared album downmix applied to the decoded
        // (i16-quantized) frame — LFE excluded, surrounds at -3 dB.
        let frame_f32: Vec<f32> = FRAME_I16.iter().map(|&s| s as f32 / 32_768.0).collect();
        let expected = downmix_frame_to_stereo(&frame_f32);
        let mid = FRAMES; // an even sample index = a left sample mid-buffer
        assert!(
            (pcm.samples[mid] - expected[0]).abs() < 1.0e-3
                && (pcm.samples[mid + 1] - expected[1]).abs() < 1.0e-3,
            "fold must match downmix_frame_to_stereo: got ({}, {}), want ({}, {})",
            pcm.samples[mid],
            pcm.samples[mid + 1],
            expected[0],
            expected[1]
        );

        // Header probes keep reporting the file's real channel count — the
        // import UI and album records rely on that for honesty.
        let probed = probe_audio_format(&p).expect("probe");
        assert_eq!(probed.channels, 6);
    }
}
