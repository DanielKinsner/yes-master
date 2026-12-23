# YES Master — Landing Brief

> **Source for landing-page copy + image generation.** Everything here is
> **present-tense** — what YES Master *is today*. No roadmap, no "coming soon,"
> no version numbers, no dev/build detail. **If a generator reads one file for
> the landing page, read THIS one — not `README.md`** (the README contains
> developer and roadmap sections that must not appear on the landing page).

## In one line

YES Master is a local-first desktop app that masters your finished track or
album — and shows you exactly what it did.

## Hero copy (pick or mix)

**Live (2026-09-01):** One-click mastering. Your Endgame Sound.
(Two beats, one line each, pinned so neither can rag. The name is the promise:
Y.E.S. = Your Endgame Sound, carried by title case alone — a colour shift and a
glow were both tried and both announced it.)

**Previous primary:** Master your track in real time. Hear every move. Ship with proof.
(Two beats since 2026-08-18; the em-dash form wrapped raggedly against the console hero.)

**Supporting subheads:**
- Not just louder. More legible.
- Three decisions. One finished master.
- The four Standard sounds. When you need more, the studio opens.
- Real-time audition on your machine — no upload, no account.

## The promise (what the page sells)

Drop in audio. Hear what the mastering chain is doing in real time. Pick a sound,
set a loudness, shape the intensity. Create a finished, technically-checked
master, with audio processing running locally.

Push it as hard as you want: YES Master measures what actually happened and shows
you — live meters, quality checks, a post-render receipt — so you always know the
truth about the file you're shipping. Analysis, preview preparation and export
take processing time; do not promise zero waiting or universal responsiveness.

## Two views, one engine (the core visual story)

- **Standard — the hero.** One clean column: pick a **Style**
  (Universal · Clarity · Tape · Oomph), a **Loudness** (Low / Medium / High),
  shape with **Intensity**, hit **Create Master**. A/B Original vs Mastered at
  the same playhead. No clutter, no ceremony.
- **Advanced — the proof.** The full console: eight styles, a 7-band visual EQ,
  width/warmth, compressor controls, live metering, delivery formats, and an
  export review with a measured receipt.

## What's on screen (for image generation)

A focused, studio-grade desktop interface:

- A **waveform** with an Original / Mastered A/B toggle that keeps the same
  playhead.
- A **visual EQ curve** the user shapes by hand (Advanced).
- **Live meters** moving in real time — peak, LUFS (loudness), gain reduction,
  spectrum.
- **Style / preset tiles** and an **Intensity** control.
- A big **Create Master** button (Standard), or an **export review** (Advanced)
  showing delivered LUFS, true peak, dynamic range, and pass/fail checks.
- Any **iPhone / Android** screen shown must be labelled as a not-currently-
  available companion surface, never as part of the desktop beta proof
  (amended 2026-07-24, U1 — see "Mobile status").

## Feature pillars (present tense)

- **Real-time.** The mastering chain runs live while audio plays, with audible
  control changes and measured output.
- **Local.** Audio processing runs on your machine — no upload, no round-trip,
  no account, works offline. (Your audio staying private is a welcome side effect,
  not the pitch.)
- **Honest.** It measures the rendered file and surfaces real problems; it never
  hides what it did.
- **Safe by design.** Exports never overwrite your source. Volume-matched
  auditioning never changes your export level.
- **Adaptive, gently.** It reads each track and eases its moves to fit — it
  tames, never overcooks.
- **Smart Match (Beta).** Pick a song you want yours to sit next to; the tone
  moves part of the way there. Tone only, in Standard and Advanced. Never
  promise that the master will sound like the reference (matrix S-15).
- **Auto gain staging (Beta).** Sets the level automatically, so a song is
  limited only as much as its loudness needs. Off until turned on, in
  Advanced. Never promise that it sounds better (matrix S-16).
- **Cross-platform.** Windows and macOS desktop. **Desktop is the product you
  can get.** (Amended 2026-07-24, U1: this pillar used to append the phone
  bridges to the same sentence, which reads as three shipping products. The
  engine sharing is true; the availability implication is not. See "Mobile
  status" below.)

## Who it's for

Musicians and producers finishing tracks. Album-minded creators who need
consistent loudness and flow. Anyone with an already-processed or AI-generated
track who wants to add taste without making the file worse.

## Tone & visual direction

Confident, calm, pro-audio. **Mastering studio / control room**, not consumer
gadget: precise meters, clean type, focused dark surfaces, real waveforms and EQ
curves. Trustworthy and legible over flashy. Three established directions to
match: **trust-first** (simple, reassuring) · **control-room** (serious console)
· **mobile-forward** (same vocabulary, pocket-sized).

## Mobile status (added 2026-07-24, U1; superseded 2026-09-01)

**Owner decision, 2026-09-01: the landing page says nothing about mobile at
all.** The one permitted sentence ("iPhone and Android are not currently
available") read as an odd, unprompted line on a desktop product page, and the
owner removed it. There is no mobile section, no anchor, and no mention of a
phone platform anywhere on the page. `LandingCopy.test.tsx` asserts this. The
history below is kept so nobody reintroduces the sentence thinking it was an
oversight.

**iPhone and Android are parked.** The shared engine really does power
CI-tested native bridges, and their measured output is pinned bit-parity against
desktop — but no mobile build is downloadable, dated, or owner-approved for
release (owner decisions D9, D15; product policy in `docs/PRODUCT.md` "Mobile
Companions").

The page may state, **once and quietly**, that mobile is not currently
available. It may not:

- give a date, a season, a release order, or the word "soon";
- list mobile features in a way that reads as a product a visitor can obtain;
- show a mobile screenshot as evidence of the desktop beta.

This is the single deliberate exception to the "no roadmap" hard rule below, and
it exists because saying nothing at all about mobile would be *less* honest than
saying "not yet" — a visitor who has seen the mobile screens should not be left
guessing. Anything beyond one date-free sentence is out of bounds.

## Page order (added 2026-07-25, U6)

The sequence is the argument, not a layout preference. A visitor gets one
hierarchy, and each section answers the question the previous one raises:

1. **Hero** (`#top`) — the problem and the outcome.
2. **Workflow** (`#how`) — what you actually do: three decisions.
3. **Proof deck** (`#standard` / `#advanced`) — Standard as the hero, Advanced
   as the depth, a receipt as the evidence. Since 2026-09-01 the plates are the
   owner's real-session captures ("The Machine Restocks on Friday").
4. **Sound character** (`#sound`) — the styles, and adaptive restraint.
5. **Album** (`#album`) — proof that the depth is real. Deliberately low.
6. **Beta terms** (`#beta`) — the arrangement, stated before anyone downloads.
7. **Final action** (`#get-started`) — the download, rendered from real release
   state (`src/landing/release-config.ts`, U5).

**There is no Mobile section** (owner, 2026-09-01). It previously sat second,
directly under the hero, with a phone screenshot and six present-tense feature
cards — a product no visitor can obtain, occupying the page's most valuable
position — and was then reduced to one sentence low on the page before being
removed entirely. Do not bring it back in any size.

**Album stays low.** Album-minded creators are inside the primary audience, not
a second one; leading with a record-length workflow misrepresents what most
visitors came to do, which is finish one track.

**Audience order** (settled): independent artists finishing their own records
first, creators releasing their first few tracks second, engineers who want the
whole console third. Describe who it fits — never what anyone lacks. "Broke",
"amateur", and "nonprofessional" are banned, and so is any framing that treats
an already-processed track as a rescue case.

## Hard rules for generation

- **Present tense only** — describe what it *is*, never what it *will be*. The
  one exception is the date-free mobile-status sentence above.
- **No roadmap, no "coming soon," no version numbers, no build/dev detail.**
- Standard is the hero; Advanced is the proof.
- Load-bearing words: **real-time, simple, honest, legible** (and **local** framed
  as *instant*, not *private*).
- **Every claim on the page needs a row in `docs/CAPABILITY_EVIDENCE_MATRIX.md`.**
  A claim with no row is a defect, not an oversight.

## Studio redesign (2026-09-04, separate branch)

The owner-selected `YES_Master_Studio_Handoff` supersedes previous visual
layout directions in this brief. Its `copy/PAGE_COPY.md` is the wording source;
its approved theme defines the blue-and-amber studio composition. This is a
marketing-only change, with release activity parked and no deployment.

The first two bands use the supplied shared studio background and transparent
Standard / Advanced laptop layers. HTML holds all headlines, navigation,
body copy, buttons and icons. The second band reads "Advanced mode. Total
control."; "Watch demo" is a labelled unavailable placeholder until media is
supplied. It does not open an audio player or imply browser mastering.

Page order: Standard hero, Advanced teaser, benefits, combined Standard
workflow (`#how`, preserving `#standard`), Advanced controls (`#advanced`),
measured export (`#export`), sound character,
album/projects, beta FAQ, final action. The old separate Standard proof section
is consolidated into the workflow. Studio photography
is now also permitted in the two hero bands by the owner's selected direction.

The handoff Standard and Advanced captures remain unchanged image bytes;
CSS viewports reveal details and keyboard/touch controls enlarge the full
source. Album delivery remains a labelled illustration. On 2026-09-05 the owner
replaced the illustrated report fields with an unchanged, expandable screenshot
of an actual export receipt; its measurements describe that export only.
The owner Album capture remains available under
"Take a closer look". Source hashes and provenance live in the landing manifest.
The diagrams do not imply one shared Standard/Advanced/Album export ceremony.

The existing release resolver, download/signup components, current domain,
noindex setting and native app remain unchanged. The final action retains
availability details and optional signup status below the approved closing.

### Follow-up atmosphere pass, 2026-09-04

The owner requested a newly generated, more frontal Advanced laptop and more
visual warmth throughout the marketing page after reviewing the first pass.
That direction supersedes reuse of the angled Advanced chassis. The new blank
laptop contains the original Advanced screenshot as a separate, unwarped HTML
image. The sound section gains an editorial tape-machine photograph; the final
invitation sits beside a musician listening in a studio. Neither scene is
product proof or a testimonial.
Photos use responsive WebP variants and lazy loading. No product or gate changes.
Prompts/provenance: `docs/landing-mockups/studio-refinement-artwork.md`.

## Owner removal — 2026-09-05

The Sign-off photograph (pencil and blank sheet) and its caption are removed.
Export now leads directly into sound character. The owner chose to retain the
rest of the existing live layout; the broader consolidation experiment is parked.
