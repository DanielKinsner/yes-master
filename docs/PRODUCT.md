# YES Master Product Canon

This is the active product source of truth for YES Master.

YES Master is a local desktop mastering app for real tracks and real albums,
with iPhone/Android companion apps sharing the same engine (see "Mobile
Companions" below; desktop ships first). It is not a certified mastering
engineer replacement, and it is not a throwaway private toy. The bar is
ship-solid: good enough to charge for. YES Master ships as a **free public beta**
(Mac + Windows together) and then flips to a **paid 1.0** — see "Distribution &
Business Model" below.

## Core Promise

Drop in audio, hear what the mastering chain is doing, shape it quickly, and
export a technically checked master without risking the source file.

The app should make the safe path obvious without preventing expert or taste-led
choices. If a user wants to push a track too hard, YES Master can allow that.
The product responsibility is to make the consequences legible through meters,
quality checks, and export review.

## Positioning & Voice

Lead with **real-time performance, simplicity, and honesty** — "master your track
in real time and see exactly what it did." The app runs locally for **speed and
simplicity** (instant response, no upload round-trip, no account, works offline),
**not** as a privacy stance; audio staying on your machine is a welcome side
effect, not the headline. Decided with the owner 2026-06-30 — do not headline
privacy in marketing or store copy. See `docs/plans/2026-06-30-launch-plan.md` §2.

## Audience

- Musicians and producers finishing tracks.
- Album-minded creators who need consistent loudness and flow.
- Users with already-processed AI/generated or service-mastered tracks who want
  to apply taste without accidentally making the file worse.

The already-mastered/AI-generated case is a stress-test class, not the whole
product identity.

## Primary Workflow

**Standard is the default view** for new users, and the last-used view is
remembered thereafter. (Migration rule, deliberate per the 2026-06-08 Simple
Mode spec: users whose sessions predate Standard were landed in Advanced —
their known surface — not bounced into a new default.) The primary workflow
is Standard's:

1. Import audio (drag-drop or the hero CTA).
2. Analyze (automatic, with real progress).
3. Audition Original vs Mastered at the same playhead.
4. Pick a Style (Universal / Clarity / Tape / Oomph) and a loudness
   (Low −14 / Medium −11 / High −9 LUFS); shape with Intensity.
5. Create Master — 44.1 kHz / 24-bit WAV by default, or MP3, with a −1 dBTP processing ceiling and no blocking
   review (see "Standard view — export ceremony" below).

The Advanced view extends this for users who want control:

6. Full preset set, EQ/tone, width/warmth, compressor modes.
7. Right rail: quality checks, delivery profile/format, advanced settings.
8. Export with warning-aware review when warnings exist.

Preview/listening is strongly encouraged, but export is allowed after analysis.

## UI Responsibility Split (Advanced view)

Standard deliberately has no judgment rail: one column of creative choices,
one Create Master action, warnings suppressed per the export ceremony below.
The split here describes Advanced.

Main UI owns creative sound:

- Presets.
- Intensity.
- Tone shape / EQ.
- Saturation, warmth, width, limiter character.
- Visual waveform and audition controls.

Right rail owns judgment and delivery:

- Quality Check.
- Delivery Profile.
- Advanced Controls.
- Per-band compressor detail.
- Delivery format.
- Export action and export review.

## Export Philosophy

Technical failures can block export:

- Invalid path.
- User cancels save dialog.
- Decode/render/write failure.
- Non-finite or corrupt render state.

Quality warnings should not block export when a file can be written:

- True-peak or codec headroom risk.
- Very loud integrated LUFS.
- Low dynamic range.
- Already-compressed source with additional compression.
- Measurable signs the output may be worse than the source.

When warnings exist, the export flow should move through review:

- Primary button: `Export With Review`.
- Review actions: `Adjust Settings` and `Export Anyway`.

No-warning path:

- Primary button: `Export Master`.

### Standard view — export ceremony

The review ceremony above describes **Advanced**. In **Standard** (the default
view), the deliberate behavior is:

- **No blocking review gate.** `Create Master` renders directly. Standard
  trusts the validated engine + the user's ears.
- **Cosmetic / advisory warnings are suppressed** (e.g. loudness-vs-reference,
  low dynamic range, codec headroom, already-compressed source). A
  non-technical user shouldn't have to weigh them.
- **One tiny, non-blocking integrity note** is kept for a genuine integrity
  issue (true-peak slipping over) — inline text, never a modal. The
  fixed-ceiling limiter makes this rare by construction.
- **Technical hard-stops are always surfaced, never hidden** — but be precise
  about *when*. Pre-render failures (invalid path, cancelled save dialog,
  decode failure) abort before any file is written: these genuinely block.
  Post-render criticals (non-finite / corrupt render, requested-vs-rendered
  sample-rate mismatch, sub-16-bit) are detected *after* the WAV is written,
  so the honest framing is "saved, but this master is invalid — re-render",
  shown prominently instead of celebrating success (not a pre-render block).
  Under Standard's pinned 44.1 kHz / 24-bit format the only post-render
  critical that can realistically fire is a corrupt/non-finite render, which
  is unknowable before rendering. This matches Advanced, which has always
  rendered-then-checked; Standard differs only in suppressing the cosmetic
  warnings.
- **Standard exports a fixed, known-safe default: 44.1 kHz / 24-bit WAV at a
  −1 dBTP ceiling**, with the Standard-chosen loudness (−14 / −11 / −9 LUFS).
  Sample rate / bit depth / ceiling are configurable only in Advanced. This
  mirrors the iPhone app's fixed WAV export. Desktop also offers MP3 at 44.1 kHz,
  with CBR 320 kbps default and 256/192/128 choices. MP3 is the same mastering
  workflow; selecting it never resets Intensity, preset or other controls.
  Track Advanced and Album batch/continuous also support MP3 with compatible
  delivery rates. Receipts measure the encoded file after decoding, including
  lossy peak excursions; this does not alter the mastering sound to chase codec
  peaks. WAV remains the default format. Mobile export scope is unchanged.

Desktop's export-format candidate also offers FLAC and AIFF (16/24-bit integer),
AAC-LC in M4A or ADTS AAC (256 kbps default; 320/192/128), and Ogg Vorbis
(VBR quality 6 default; 4/8). All are available in Standard, Advanced and Album,
including one continuous album encode. Standard uses 44.1 kHz and 24-bit for
lossless; Advanced retains lossless rate/precision controls. Requested 32-bit
float becomes 24-bit for FLAC/AIFF with an explicit receipt note. New lossy
formats use 44.1 kHz for that rate family and otherwise 48 kHz; selecting one
preserves the lossless settings for switching back. ADTS carries codec priming
and padding; M4A supports gapless metadata. ALAC and Opus are deferred.
This candidate is locally verified on Windows; Mac and installed release gates
remain in the [live evidence ledger](plans/2026-09-09-export-formats-evidence.md).

## Adaptive Mastering

What adapts per track today (all shipped, owner-listened 2026-06-11):

- Loudness landing uses the current track/render measurements.
- A resolved source profile drives Tier-1 guardrails: reduce-only trims to
  preset brightness/low boosts and a reduce-only scale on compression
  density, weighted by per-axis confidence and the user's Adapt Strength.
  A preset stays recognizable by construction (per-axis trim caps).

What deliberately does not adapt today:

- Preset tone tilt is fixed per preset (not reference-matched). The fixed
  voicing was re-tuned to an owner-directed "85% lean" on 2026-06-22 (commit
  659bea5; `custom` untouched) — Windows-verified; macOS byte-identity snapshot
  work is closed/superseded. Owner listening was **approved 2026-08-25**; the
  only remaining sound gate is one final by-ear spot-check on the installed
  candidate, and any further preset retuning requires a new listening note
  (see `docs/OPEN_THREADS_AND_DECISIONS.md`, 2026-08-25 block).
- Phase-B per-window confidence gating is built but OFF by default,
  pending the owner calibration sitting.
- Smart Match (below) is the one reference-matched tone layer, and it is
  opt-in per song. It sits on top of the preset and leaves the preset's own
  voicing unchanged.

Adaptive Compressor (decided 2026-06-12): per-band track-aware compression
with transient protection and already-mastered stand-down is **built,
reduce-only, and gated off** pending the owner calibration sitting — spec:
`docs/plans/2026-06-12-adaptive-compressor-mvp-spec.md`. It exists in the
code but is not current listening behavior; do not enable it or describe it
as active. Note the distinction: the Tier-1 guardrail restraint described
under Compressor Canon below IS active today; the per-band adaptive
processing is what stays disabled.

## Smart Match (Beta)

Smart Balance (automatic tone fixing) was dropped, and Smart Match (the user
picks a reference song) replaces it. This was approved on the planning
session's recommendation at Checkpoint A, 2026-11-24. The plan is
`docs/plans/2026-11-24-smart-match-execution-plan.md`, and the evaluation is
`docs/reviews/2026-11-24-smart-match-evaluation.md`.

The user picks a released song they want this track to sit next to. YES Master
measures both songs with the same six-band meter, then moves the track's tone
part of the way toward the reference with one small corrective EQ ahead of
the compressor and limiter.

- **Off until the user picks a reference.** A song with no reference renders
  bit-identically to one made before Smart Match existed.
- **Tone only.** Loudness, dynamics and stereo width are not matched, and the
  Advanced strip says so.
- **The reference's loudness is shown, and offered** (owner decision
  2026-12-11). The row reads "Your reference: −8.3 LUFS". Advanced has a
  "Use reference loudness" button that sets the song's loudness target to
  it; Standard marks the nearest Loudness choice "closest to your
  reference". Nothing sets a target automatically: an export is as before
  unless the user presses the button or picks the choice.
- **Bounded.** By default it closes 50% of the gap (Match amount, in Advanced).
  No band moves more than a 4 dB cut or a 3 dB boost, and moves under 0.3 dB
  are skipped. Do not raise the caps or the default amount without an owner
  decision.
- **Truthful.** The result line, the Advanced strip and the export receipt
  report the corrections the chain actually used.
- **Known limitation.** The end-to-end gate G6 failed as written and was
  accepted with a documented limitation. The moves are applied before the
  compressor and limiter, so on loud, heavily limited material the change
  measured on the finished master can be smaller than the move shown. The EQ
  stage itself does what is asked. The caption under the Advanced strip says so.
- **Where it lives.** Standard has one row under Loudness: the label, a Beta
  tag, the reference controls and a result line. In Advanced it sits beside
  the Equalizer it shapes: a header control in the Equalizer header shows
  the state, the reference and the amount, its popover holds the same row, a
  six-band strip (the gap
  to the reference and how much of it is closed) and the Match amount slider,
  and the Equalizer graph draws the gap and the closed part as bars.
- **Per song, never per preset.** Saving a preset never stores a reference,
  and applying a preset keeps the song's reference.
- **A reference can be used again** (owner decision 2026-12-11). The last
  five references picked on this computer are offered under "Choose
  reference…" and need no file; "Use for every song" copies a song's
  reference to the project's other songs, asking first when it would
  replace one. The recent list holds names and numbers only, on this
  computer, never in a project.
- **Standard-managed.** The reference and its switch survive Standard's resets
  and Advanced's Reset all. A non-default Match amount is an Advanced edit,
  and those resets put it back to 50%.
- **Track Master only.** In Album mode it is disabled, with an explanation.
  It is not on mobile or in the browser try-it.
- **Refusals.** A reference is refused only when it can't be measured: under
  30 seconds, silent, unreadable, or a sample rate too low for the air band.
  Mono references are accepted.

## Auto Gain Staging (Beta)

Two automatic gains, so a song is limited only as much as the chosen loudness
needs. The plan is
`docs/plans/2026-11-24-auto-gain-staging-execution-plan.md`. The engine
evaluation (Checkpoint B) is
`docs/reviews/2026-11-25-auto-gain-staging-evaluation.md`, and the Phase C
note (Checkpoint C) is `docs/reviews/2026-11-25-auto-gain-staging-phase-c.md`.

- **Level in.** Before the Style's EQ, compressor and saturation, the song is
  brought to the level the Styles were voiced at: the owner's reference song,
  `It’s a coat-original-test.wav`, whose level in is exactly 0.0 dB. The rule
  is `min(−12.33 LUFS − the song's loudness, −1.88 dBTP − its true peak)`,
  within ±24 dB.
- **Limiter drive.** After the Style and just before the limiter, only as much
  gain as the loudness target needs. The drive is chosen on the delivered
  loudness, after the export's sample-rate conversion and its final checks.
  The existing landing and peak protection stay the last, exact step.
- **Off by default.** It is a switch in Advanced, in the Loudness Target block
  beside the loudness it serves, with a Beta tag. Off, or
  inert (no loudness target, Album mode, or no usable measurement), the chain
  and its renders are bit-identical to before the feature. Turning it on by
  default, raising the clean limit or moving the reference level needs an
  owner decision.
- **Clean limit and Loudness priority.** With priority **Clean** (the
  default; the tab reads `Stay clean`) it never takes more than 6 dB off the
  loudest peak automatically: it stops there and says what loudness it
  reached. **Reach target** (the tab reads `Push to target`) goes past the
  clean limit; the existing export checks still apply, and an export that
  limited by more than 6 dB carries an advisory note saying by how much, in
  the tabs' names ("Push to target limited this song by up to 9.4 dB to get
  to -9.0 LUFS. Check it by ear. Stay clean stops at 6 dB."). Some songs cannot
  reach a loud target at all under the ceiling, because the export's final
  true-peak check holds them down; Reach target then stops and says so. It
  keeps the loudest result it found, with the least limiting that reaches
  it, and never stops short of where Clean would go.
- **Truthful.** The Advanced line and the export receipt show the gains and
  the limiting the chain used. Audition resolves the gains with the export's
  own resolution, so the line, what you hear and the export agree.
- **Waits.** Each new combination of settings is resolved over the whole song
  before the line settles. With priority Clean, a fast estimate plays first:
  on the office PC within about 0.8–1.2 s on a 2-minute song, 1.4–1.5 s on a
  4-minute song and 2.2–4.4 s on a 7-minute song, while the line adds
  ` · refining…`. The exact result follows in about 9–12 s, 16–17 s and
  29–47 s, and changes what plays only when the two differ by 0.3 dB or more.
  Reach target has no fast estimate: it waits for the exact result (about
  4 s, 7 s and 13 s after a switch from Clean). Returning to settings already
  resolved takes under 0.2 s. Playback keeps going meanwhile, with level in
  applied and the drive held. With `Preview LUFS` on, the estimate first
  plays at the level it predicts for itself, never louder than with
  `Preview LUFS` off, until its real preview level is measured (about
  4.5–18 s on those songs in the release build); on bright songs it can play
  up to about 1.7 dB too loud until then, and the exact numbers arrive later
  than without it. With `Volume Match` on, the estimate is matched from the
  start.
- **Works with Smart Match** and does not change its decisions.
- **Track Master only.** Album mode shows it disabled, with an explanation.
  It is not on mobile or in the browser try-it.
- **Known limits.** Its quiet test material was classical and piano heavy,
  so nothing yet establishes how it treats a typical unmastered band mix.
  Whether it sounds better is the owner's hand test.

## Compressor Canon

The compressor's baseline is preset/density fallback. It is partially
track-aware today in exactly one dimension: Tier-1 guardrails scale the
density macro down (never up) on dense sources when a source profile
resolves. There is no per-band or transient-aware adaptation yet (see
Adaptive Mastering above for the decided direction).

Required compressor modes:

- `Preset`: current preset/density fallback behavior.
- `Manual`: user values override preset fallback.
- `Off`: bypass creative/preset compressor only.

`Off` must not bypass:

- Limiter.
- Ceiling protection.
- LUFS landing.
- Metering.
- Export warnings.

Do not hide extra compression behind Compressor Off. If the target cannot be
reached cleanly, land as far as ceiling/headroom allows and surface the
shortfall — as an **informational receipt note** (delivered LUFS vs target),
not a warning row, per the adjudicated 2026-06-09 decision: an undershoot
under the chosen ceiling is honest physics, not a fault. Advanced shows the
note on the receipt; Standard suppresses it with the other advisories.

## Loudness And Safety

The app should trust the final safety stages more than nerfing tone upfront.
Creative controls can be bold. Export/quality stages must measure what happened
and make problems visible.

Volume Match is for fair audition only:

- Optional.
- Off by default.
- Does not change export level.

Export LUFS targeting should use the current track/render measurements wherever
possible. Global guesses are not enough for final delivery behavior.

## Release-Candidate Meaning

YES Master is release-candidate only when:

- Track Master import/analyze/audition/export is stable.
- Real-time controls respond while audio plays.
- Exports are not objectively worse by default on already-processed material
  without clear warnings and review.
- Warnings are visible before the user treats the export as done.
- Private-fixture slow lane has been run for DSP/export changes.
- Windows packaging works locally. (0.9.0 MSI/NSIS built 2026-07-07; the v0.1.0
  bundles were installed 2026-06-22.)
- macOS packaging works: the universal-binary `.app` / `.dmg` builds, and the
  owner has installed and run it on real hardware (M4) — owner confirmation
  pending (D12 / D15 in `docs/plans/2026-07-07-beta-execution-plan.md`).
- Beta installers are produced by the release pipeline as a universal macOS
  build and Windows MSI/NSIS builds. For the **$0 public beta**, macOS may use
  ad-hoc signing and Windows may be unsigned, with explicit Gatekeeper /
  SmartScreen install guidance. Paid Apple notarization and Windows
  Authenticode are post-beta trust upgrades, not beta blockers (D16).
- Updater artifacts are cryptographically signed with the permanent Tauri
  updater key; this free integrity gate remains beta-blocking.
- Known temporary instrumentation is removed or deliberately documented.

## Mobile Companions

The repo ships an iPhone app and an Android app (`apps/`) that reuse the
shared engine. Verified facts: both mirror Standard's fixed export recipe
(44.1 kHz / 24-bit / −1 dBTP, Standard loudness trio) and resolve the
adaptive source profile like desktop; engine output is bit-parity-pinned
against desktop. The v1 public push is desktop-first (decision 2026-06-12);
mobile execution plans live in `docs/plans/2026-06-12-iphone-shippability-plan.md`
and `docs/plans/2026-06-12-android-shippability-plan.md`.

**Product promise (owner-defined 2026-07-07):** phones go live when the owner
judges them ready; they are **Standard mode on phones by design and never fully
mimic desktop.** This matches what is built — 4 presets (Universal / Clarity /
Tape / Oomph), 3 loudness levels (−14 / −11 / −9 LUFS), and a fixed safe export
(44.1 kHz / 24-bit / −1 dBTP). **Deliberate absences on phones:** no album
mastering, no advanced controls, no custom delivery formats.

## Album Master

**Promise (owner-defined 2026-07-03):** *one coherent record* — your tracks
come out sounding like one deliberate album: consistent loudness, one
delivery format, honest per-track receipts, and nothing silently altered.
The user-chosen album flow (arc) is expressive bonus on top of that promise,
not part of it. DDP/cue sheets/ISRC metadata and gapless-playback guarantees
are explicitly out of scope for v1.

Album Master exists in Advanced: album intent, per-track override, arc
kinds, album-wide delivery format with mixed-rate resampling, continuous +
per-track renders with a manifest, mixed mono/stereo channel-count resolution,
and above-stereo source fold-down to stereo delivery.

Album export deliberately has **no pre-export review ceremony**: the rail's
review rows are per-selected-track, so albums rely on the always-visible
source checks plus honest post-render per-track receipts instead. The
warning-review flow described under Export Philosophy is Track Master's.

Two consequences of the promise (both shipped 2026-07-03):

- **Per-track Override = full sound exemption.** An overridden track renders
  with its own settings and its own loudness target — no arc offset, no
  album-layer bias — while still delivering in the album format. The
  manifest and export receipt mark it.
- **The album character system is gated OFF by default.** The per-track
  genre-inference system (labels → loudness pulls + EQ/width/warmth/
  intensity biases) is built and preserved but never runs until an owner
  listening session approves it as a visible opt-in
  (`YES_MASTER_ALBUM_CHARACTER`, see `album.rs::ALBUM_CHARACTER`).

## Public Surface

A public marketing landing page ships in-repo (`src/LandingPage.tsx` / `.css`,
Vercel-deployed; the desktop binary routes a browser visit to it). Source-of-
truth copy is `docs/landing-brief.md`, with an `npm run verify:landing` lane.

**Product role (owner-defined 2026-07-07):** the landing page is a **supported
product surface** — marketing, an **ungated download hub** (a download button
with an optional email signup beside it, *not* email-gated), and later the paid
checkout. It is in scope for launch/agent work. See "Distribution & Business
Model" below.

**Website analytics boundary (owner-defined 2026-09-05):** the production
`yesdsp.com` marketing surface may use Vercel Web Analytics for aggregate page
traffic. Analytics is limited mechanically to the public HTTPS hostname: it is
not loaded by the Tauri desktop app, the `/app` browser preview, localhost, or
Vercel preview deployments. This does not change the product's no-telemetry
contract; no installed-app behavior or audio leaves the machine.

## Distribution & Business Model

- **Free public beta first.** YES Master launches as a free, time-boxed public
  beta on Mac + Windows together (eight weeks from actual launch, per the
  September 14 owner decision; a concrete flip date is announced on
  the landing page at beta launch). Beta users lock in the founder price.
- **One paid SKU after the flip.** A single perpetual license, one-time purchase
  (no subscription). 1.0 is the paid flip. **Pricing reopened September 14:**
  the owner explicitly clarified that the former **$29 founder / $49 standard**
  figures are not fixed. Final prices and purchase terms remain open; the
  [competitive assessment](reviews/2026-09-14-pricing-assessment.md) is a
  recommendation, not newly adopted pricing.
- **Permanent export-locked demo.** After the flip the free build keeps the full
  real-time chain and the full receipt visible; only render/export is gated.
- **Sold direct** via Lemon Squeezy (merchant-of-record; handles global tax).
- **Installers on GitHub Releases**, with clear unsigned/ad-hoc beta warnings
  until paid OS signing is added. The Tauri updater pulls a cryptographically
  signed manifest from the same release.

Strategy detail: `docs/plans/2026-06-30-launch-plan.md`; execution sequencing:
`docs/plans/2026-07-07-beta-execution-plan.md`.

## Deferred

- Store-style distribution (Microsoft Store; Mac App Store skipped).
- Reference-track work beyond Smart Match (Beta): matching loudness
  automatically (the reference's loudness is shown and can be taken by hand,
  see Smart Match), matching dynamics or width; built-in references; time-varying or finer-than-six-band matching.
- Major Album Master dashboard/report expansion.
- Further subjective preset retuning beyond the 2026-06-22 "85% lean", without
  fresh listening notes.

Paid Apple code signing/notarization and Windows Authenticode are deferred as
post-beta trust upgrades (D16, 2026-07-20). The already-integrated,
cryptographically signed autoupdater remains in beta scope and must pass its
end-to-end update proof before launch. (Shown on Windows on 2026-12-03, from
the public 0.9.2 to the public 0.9.3; not yet shown on a Mac.)
