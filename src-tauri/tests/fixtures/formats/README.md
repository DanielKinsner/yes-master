# Synthetic import fixtures

These small synthetic files support `advertised_extensions_decode`; they contain
no owner audio. The AIFF/AIF aliases were generated from the existing
`synthetic-1s.wav` with the qualified FFmpeg 8.0.3 encoder, `-c:a pcm_s16be`.
Both aliases contain identical AIFF bytes and exercise extension-based probing.

## `chained-three-short.ogg` (repair R1)

A chained Ogg muxed by an external tool: three complete Ogg Vorbis files
joined byte for byte. Each section is a 0.2 s, 48 kHz mono sine (330, 363 and
400 Hz, ffmpeg's default sine level), which libvorbis packs as one header page
plus ONE audio page per section: the shape that used to lose every section
but the last. Synthetic tones only; no owner audio. Made with FFmpeg
2023-04-10 (gyan.dev build, libvorbis) on the office Windows PC:

```bash
i=0; for f in 330 363 400; do i=$((i+1))
  ffmpeg -f lavfi -i "sine=frequency=$f:sample_rate=48000:duration=0.2" -ac 1 \
    -c:a libvorbis -q:a 4 -fflags +bitexact -flags:a +bitexact \
    -serial_offset $((i*1000)) s$i.ogg
done
cat s1.ogg s2.ogg s3.ogg > chained-three-short.ogg
```

Audio files are ignored by `.gitignore`; this one is added with `git add -f`,
like the other synthetic fixtures here.
