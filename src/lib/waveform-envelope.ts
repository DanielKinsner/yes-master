import type { WaveformPeaks } from "../bindings";

// One entry per peaks object, so the memoized bar drawing keeps seeing the
// same array on every playhead tick.
const envelopes = new WeakMap<WaveformPeaks, number[]>();

/// Beta-fix S10 (plan D13): the louder of the channels at each point, so one
/// waveform shows audio in either channel. The waveform used to draw channel
/// 0 alone, so audio panned hard right drew as silence. Mono peaks are
/// returned as they are; ordinary stereo, whose channels are close, looks the
/// same as before.
export function loudestChannelEnvelope(peaks: WaveformPeaks): number[] {
  const cached = envelopes.get(peaks);
  if (cached) return cached;
  const channels = peaks.channels;
  let envelope: number[];
  if (channels.length <= 1) {
    envelope = channels[0] ?? [];
  } else {
    const length = Math.max(...channels.map((c) => c.length));
    envelope = new Array<number>(length);
    for (let i = 0; i < length; i++) {
      let loudest = 0;
      for (const channel of channels) {
        const v = channel[i] ?? 0;
        if (v > loudest) loudest = v;
      }
      envelope[i] = loudest;
    }
  }
  envelopes.set(peaks, envelope);
  return envelope;
}
