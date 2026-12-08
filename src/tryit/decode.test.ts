import { describe, expect, it } from "vitest";
import { sniffSampleRate } from "./decode";

const bytes = (...parts: (string | number[])[]) => {
  const out: number[] = [];
  for (const part of parts) {
    if (typeof part === "string") for (const ch of part) out.push(ch.charCodeAt(0));
    else out.push(...part);
  }
  return new Uint8Array(out).buffer;
};
const le32 = (n: number) => [n & 255, (n >> 8) & 255, (n >> 16) & 255, (n >>> 24) & 255];
const be32 = (n: number) => [(n >>> 24) & 255, (n >> 16) & 255, (n >> 8) & 255, n & 255];

describe("sniffSampleRate", () => {
  it("reads WAV (RIFF and RF64) fmt chunks, skipping earlier chunks", () => {
    const junk = ["JUNK", le32(4), [0, 0, 0, 0]];
    const fmt = ["fmt ", le32(16), [1, 0, 2, 0], le32(44_100), le32(176_400), [4, 0, 16, 0]];
    expect(sniffSampleRate(bytes("RIFF", le32(100), "WAVE", ...junk, ...fmt))).toBe(44_100);
    expect(sniffSampleRate(bytes("RF64", le32(100), "WAVE", "fmt ", le32(16), [1, 0, 2, 0], le32(96_000), le32(0), [0, 0, 0, 0]))).toBe(96_000);
  });
  it("reads AIFF's 80-bit extended sample rate", () => {
    const comm = ["COMM", be32(18), [0, 2], be32(1000), [0, 16], [0x40, 0x0e, 0xbb, 0x80, 0, 0, 0, 0, 0, 0]];
    expect(sniffSampleRate(bytes("FORM", be32(100), "AIFF", ...comm))).toBe(48_000);
  });
  it("reads FLAC STREAMINFO", () => {
    const streaminfo = new Array(34).fill(0);
    streaminfo[10] = 0x17; streaminfo[11] = 0x70; streaminfo[12] = 0x00; // 96000 << 4 at bytes 18..20 of the file
    expect(sniffSampleRate(bytes("fLaC", [0x00, 0, 0, 34], streaminfo))).toBe(96_000);
  });
  it("reads the first MP3 frame header after an ID3v2 tag", () => {
    const id3 = ["ID3", [3, 0, 0], [0, 0, 0, 5], [0, 0, 0, 0, 0]];
    expect(sniffSampleRate(bytes(...id3, [0xff, 0xfb, 0x90, 0x00]))).toBe(44_100);
    expect(sniffSampleRate(bytes(...id3, [0xff, 0xf3, 0x50, 0x00]))).toBe(22_050);
    expect(sniffSampleRate(bytes(...id3, [0xff, 0xfb, 0x94, 0x00]))).toBe(48_000);
  });
  it("reads Ogg Vorbis and treats Opus as 48 kHz", () => {
    const page = ["OggS", new Array(24).fill(0)];
    expect(sniffSampleRate(bytes(...page, [0x01], "vorbis", le32(0), [2], le32(44_100), new Array(16).fill(0)))).toBe(44_100);
    expect(sniffSampleRate(bytes(...page, "OpusHead", new Array(16).fill(0)))).toBe(48_000);
  });
  // Beta-fix S14: real MP4 box trees, metadata before or after the audio.
  const box = (type: string, ...payload: number[][]): number[] => {
    const body = payload.flat();
    return [...be32(8 + body.length), ...type.split("").map((c) => c.charCodeAt(0)), ...body];
  };
  const str = (s: string) => s.split("").map((c) => c.charCodeAt(0));
  const be16 = (n: number) => [(n >> 8) & 255, n & 255];
  const ftyp = box("ftyp", str("M4A "), be32(0), str("M4A mp42isom"));
  /** A trak with a handler, a media header and one sample entry. */
  const trak = (handler: string, entryRate: number, timescale: number, mdhdVersion = 0) => {
    const mdhd = mdhdVersion === 1
      ? box("mdhd", [1, 0, 0, 0], new Array(16).fill(0), be32(timescale), new Array(8).fill(0), new Array(4).fill(0))
      : box("mdhd", [0, 0, 0, 0], new Array(8).fill(0), be32(timescale), be32(0), new Array(4).fill(0));
    const hdlr = box("hdlr", [0, 0, 0, 0], be32(0), str(handler), new Array(12).fill(0), [0]);
    // SampleEntry: reserved(6) data_ref(2); AudioSampleEntry: reserved(8),
    // channels(2), sample size(2), pre_defined(2), reserved(2), rate 16.16(4).
    const entry = box("mp4a", new Array(6).fill(0), be16(1), new Array(8).fill(0), be16(2), be16(16), [0, 0, 0, 0], be16(entryRate), [0, 0]);
    const stsd = box("stsd", [0, 0, 0, 0], be32(1), entry);
    return box("trak", box("mdia", mdhd, hdlr, box("minf", box("stbl", stsd))));
  };
  const moov = (...traks: number[][]) => box("moov", box("mvhd", new Array(100).fill(0)), ...traks);
  /** An mdat full of MP3-frame-like sync bytes, the trap the old scan fell into. */
  const mdat = (bytesLong: number) => {
    const out = [...be32(8 + bytesLong), ...str("mdat")];
    for (let i = 0; i < bytesLong; i++) out.push([0xff, 0xfb, 0x90, 0x00][i % 4]);
    return out;
  };
  const file = (...parts: number[][]) => new Uint8Array(parts.flat()).buffer;

  it("reads the sound track's sample entry when the metadata comes first", () => {
    expect(sniffSampleRate(file(ftyp, moov(trak("soun", 44_100, 44_100)), mdat(1024)))).toBe(44_100);
    expect(sniffSampleRate(file(ftyp, moov(trak("soun", 48_000, 48_000)), mdat(1024)))).toBe(48_000);
  });
  it("reads it when the metadata sits after more than 4 MiB of audio, never an MP3 guess", () => {
    const big = mdat(5 * 1024 * 1024);
    expect(sniffSampleRate(file(ftyp, big, moov(trak("soun", 48_000, 48_000))))).toBe(48_000);
  });
  it("skips a video track and falls back to the media timescale when the entry rate is unusable", () => {
    const tracks = moov(trak("vide", 0, 90_000), trak("soun", 0, 96_000));
    expect(sniffSampleRate(file(ftyp, mdat(64), tracks))).toBe(96_000);
    expect(sniffSampleRate(file(ftyp, moov(trak("soun", 0, 88_200, 1)), mdat(64)))).toBe(88_200);
  });
  it("follows a 64-bit box size", () => {
    const payload = 2048;
    const large = [...be32(1), ...str("mdat"), ...be32(0), ...be32(16 + payload), ...new Array(payload).fill(0xff)];
    expect(sniffSampleRate(file(ftyp, large, moov(trak("soun", 44_100, 44_100))))).toBe(44_100);
  });
  it("answers unknown for an MP4 without a usable sound track, not a guess", () => {
    expect(sniffSampleRate(file(ftyp, mdat(4096), moov(trak("vide", 0, 90_000))))).toBeNull();
    expect(sniffSampleRate(file(ftyp, mdat(4096)))).toBeNull();
  });
  it("returns null for unknown or tiny inputs", () => {
    expect(sniffSampleRate(bytes("hello world, not audio at all"))).toBeNull();
    expect(sniffSampleRate(bytes("RIFF"))).toBeNull();
    expect(sniffSampleRate(bytes("RIFF", le32(100), "WAVE", "fmt ", le32(16), [1, 0, 2, 0], le32(7_000), le32(0), [0, 0, 0, 0]))).toBeNull();
  });
});
