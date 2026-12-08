// Decode at the file's OWN sample rate, the way the desktop app renders
// ("preserve source rate" unless a delivery profile says otherwise).
//
// `decodeAudioData` always resamples to the rate of the context it runs on,
// and a default `AudioContext` runs at whatever the user's device is set to.
// So the container header is read first to learn the file's rate, and the
// decode runs on an OfflineAudioContext at that rate. Formats whose header
// can't be read here fall back to 48 kHz.

export const DEFAULT_SAMPLE_RATE = 48_000;
const PLAUSIBLE = (rate: number) => (rate >= 8_000 && rate <= 384_000 ? rate : null);

const ascii = (view: DataView, at: number, length: number) => {
  let s = "";
  for (let i = 0; i < length && at + i < view.byteLength; i++) s += String.fromCharCode(view.getUint8(at + i));
  return s;
};

function wav(view: DataView): number | null {
  const head = ascii(view, 0, 4);
  if ((head !== "RIFF" && head !== "RF64") || ascii(view, 8, 4) !== "WAVE") return null;
  let at = 12;
  while (at + 8 <= view.byteLength) {
    const id = ascii(view, at, 4);
    const size = view.getUint32(at + 4, true);
    if (id === "fmt " && at + 12 <= view.byteLength) return PLAUSIBLE(view.getUint32(at + 12, true));
    at += 8 + size + (size & 1);
  }
  return null;
}

function aiff(view: DataView): number | null {
  if (ascii(view, 0, 4) !== "FORM") return null;
  const form = ascii(view, 8, 4);
  if (form !== "AIFF" && form !== "AIFC") return null;
  let at = 12;
  while (at + 8 <= view.byteLength) {
    const id = ascii(view, at, 4);
    const size = view.getUint32(at + 4, false);
    if (id === "COMM" && at + 26 <= view.byteLength) {
      // 80-bit IEEE 754 extended: 1 sign + 15 exponent bits, 64-bit mantissa with explicit integer bit.
      const p = at + 16;
      const exponent = ((view.getUint8(p) & 0x7f) << 8) | view.getUint8(p + 1);
      const mantissa = view.getUint32(p + 2, false) * 2 ** 32 + view.getUint32(p + 6, false);
      return PLAUSIBLE(Math.round(mantissa * 2 ** (exponent - 16383 - 63)));
    }
    at += 8 + size + (size & 1);
  }
  return null;
}

function flac(view: DataView): number | null {
  if (ascii(view, 0, 4) !== "fLaC" || view.byteLength < 21) return null;
  if ((view.getUint8(4) & 0x7f) !== 0) return null; // first block must be STREAMINFO
  return PLAUSIBLE((view.getUint8(18) << 12) | (view.getUint8(19) << 4) | (view.getUint8(20) >> 4));
}

function mp3(view: DataView): number | null {
  let at = 0;
  if (ascii(view, 0, 3) === "ID3" && view.byteLength >= 10) {
    const size = ((view.getUint8(6) & 0x7f) << 21) | ((view.getUint8(7) & 0x7f) << 14) | ((view.getUint8(8) & 0x7f) << 7) | (view.getUint8(9) & 0x7f);
    at = 10 + size + ((view.getUint8(5) & 0x10) ? 10 : 0);
  }
  const RATES = { 3: [44_100, 48_000, 32_000], 2: [22_050, 24_000, 16_000], 0: [11_025, 12_000, 8_000] } as Record<number, number[]>;
  const end = Math.min(view.byteLength - 3, at + 65_536);
  for (let i = at; i < end; i++) {
    if (view.getUint8(i) !== 0xff || (view.getUint8(i + 1) & 0xe0) !== 0xe0) continue;
    const b1 = view.getUint8(i + 1), b2 = view.getUint8(i + 2);
    const version = (b1 >> 3) & 3, layer = (b1 >> 1) & 3, index = (b2 >> 2) & 3;
    if (version === 1 || layer === 0 || index === 3 || !RATES[version]) continue;
    return RATES[version][index];
  }
  return null;
}

function ogg(view: DataView): number | null {
  if (ascii(view, 0, 4) !== "OggS") return null;
  const end = Math.min(view.byteLength - 16, 8_192);
  for (let i = 0; i < end; i++) {
    if (view.getUint8(i) === 0x01 && ascii(view, i + 1, 6) === "vorbis") return PLAUSIBLE(view.getUint32(i + 12, true));
    if (ascii(view, i, 8) === "OpusHead") return 48_000; // Opus always decodes at 48 kHz
  }
  return null;
}

type Mp4Box = { type: string; body: number; end: number };

/** The boxes laid end to end in [from, to). Stops at the first malformed one. */
function mp4Boxes(view: DataView, from: number, to: number): Mp4Box[] {
  const out: Mp4Box[] = [];
  let at = from;
  while (at + 8 <= to) {
    let size = view.getUint32(at, false);
    let body = at + 8;
    if (size === 1) {
      if (at + 16 > to) break;
      size = view.getUint32(at + 8, false) * 2 ** 32 + view.getUint32(at + 12, false);
      body = at + 16;
    } else if (size === 0) {
      size = to - at;
    }
    if (size < body - at || at + size > to) break;
    out.push({ type: ascii(view, at + 4, 4), body, end: at + size });
    at += size;
  }
  return out;
}

const mp4Child = (view: DataView, box: Mp4Box | null | undefined, type: string) =>
  box ? mp4Boxes(view, box.body, box.end).find((b) => b.type === type) ?? null : null;

/** Beta-fix S14: an MP4/M4A's audio rate from its box tree, wherever `moov`
 *  sits. Returns `undefined` when the file is not MP4 at all, and `null` when
 *  it is MP4 but the rate cannot be found: never a guess from another format.
 *  The old probe scanned the first 4 MiB for "mp4a"; with the metadata after a
 *  large `mdat` it found nothing, and the MP3 probe then read an MP3-like sync
 *  pattern inside the AAC data and answered 44.1 kHz for a 48 kHz file. */
function mp4(view: DataView): number | null | undefined {
  const top = mp4Boxes(view, 0, view.byteLength);
  if (top.length === 0 || (top[0].type !== "ftyp" && top[0].type !== "moov")) return undefined;
  const moov = top.find((b) => b.type === "moov");
  if (!moov) return null;
  for (const trak of mp4Boxes(view, moov.body, moov.end)) {
    if (trak.type !== "trak") continue;
    const mdia = mp4Child(view, trak, "mdia");
    const hdlr = mp4Child(view, mdia, "hdlr");
    // hdlr: version/flags (4), pre_defined (4), handler_type (4).
    if (!hdlr || hdlr.body + 12 > hdlr.end || ascii(view, hdlr.body + 8, 4) !== "soun") continue;
    // The audio sample entry's rate: 16.16 fixed point, 32 bytes into the entry.
    const stsd = mp4Child(view, mp4Child(view, mp4Child(view, mdia, "minf"), "stbl"), "stsd");
    const entry = stsd && stsd.body + 8 <= stsd.end ? mp4Boxes(view, stsd.body + 8, stsd.end)[0] : undefined;
    const entryStart = entry ? entry.body - 8 : -1;
    const fromEntry = entry && entryStart + 34 <= entry.end ? PLAUSIBLE(view.getUint16(entryStart + 32, false)) : null;
    if (fromEntry) return fromEntry;
    // Fallback: the media header's timescale (v0 at +12, v1 at +20).
    const mdhd = mp4Child(view, mdia, "mdhd");
    if (mdhd && mdhd.body + 24 <= mdhd.end) {
      const at = view.getUint8(mdhd.body) === 1 ? mdhd.body + 20 : mdhd.body + 12;
      return PLAUSIBLE(view.getUint32(at, false));
    }
    return null;
  }
  return null;
}

/** The container's declared sample rate, or null when it can't be read. */
export function sniffSampleRate(buffer: ArrayBuffer): number | null {
  const view = new DataView(buffer);
  if (view.byteLength < 12) return null;
  for (const probe of [wav, aiff, flac, ogg]) {
    try { const rate = probe(view); if (rate) return rate; } catch { /* keep probing */ }
  }
  // An MP4 answers for itself: its own rate or unknown, never an MP3 guess.
  try {
    const rate = mp4(view);
    if (rate !== undefined) return rate;
  } catch {
    if (ascii(view, 4, 4) === "ftyp") return null;
  }
  try { return mp3(view); } catch { return null; }
}

export type Decoded = { audio: AudioBuffer; fileRate: number | null; decodedRate: number };

/** Decode `buffer` at its own rate (or 48 kHz when unknown/unsupported). */
export async function decodeAtSourceRate(buffer: ArrayBuffer): Promise<Decoded> {
  const fileRate = sniffSampleRate(buffer);
  let context: OfflineAudioContext;
  try { context = new OfflineAudioContext(1, 1, fileRate ?? DEFAULT_SAMPLE_RATE); }
  catch { context = new OfflineAudioContext(1, 1, DEFAULT_SAMPLE_RATE); }
  const audio = await context.decodeAudioData(buffer);
  return { audio, fileRate, decodedRate: audio.sampleRate };
}

/** A playback context at the track's rate when the browser allows it. */
export function playbackContext(sampleRate: number): AudioContext {
  try { return new AudioContext({ sampleRate }); }
  catch { return new AudioContext(); }
}
