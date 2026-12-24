# YES Master — Changelog & Project Ledger

A concise, **milestone-level** record of what has shipped, newest first. This is
the "what happened" companion to:

- **docs/IDEAS_BACKLOG.md** — "what we could still build" (surfaced/forgotten ideas).
- **docs/OPEN_THREADS_AND_DECISIONS.md** — "what's still open / owner-gated."

Detailed handoffs, reviews, and execution records live under **docs/archive/**;
this ledger summarizes them so the corpus is scannable without opening 40 files.
Dates are milestone dates, not exact commit times.

---

## 2026-12-23 — YES Master 0.9.6 published

Tag `yes-master-v0.9.6-manual-14`, built from `82143f1`, published
2026-12-24T05:45:10Z on the owner's word ("Publish when green"). The site
offers it since the same day (`f366681`).

- **MP3 exports are faster:** LAME quality 2 instead of 0, the owner's choice
  of 2026-12-08 ([#66](https://github.com/DanielKinsner/yes-master/pull/66)).
  A 4-minute song at 320 kbps took 11.3 s instead of 17.8 s when it was
  measured. Only MP3 files change.
- **The follow-ups that were on `main`** since 2026-12-14 (speed, plainer
  words, the reference's loudness, reuse a reference) ship with it.
- **Both Beta features are now described where people look:** in-app Help, the
  user and testing guides, the README, the site's Advanced section and the
  release notes. 0.9.5 shipped them with no mention outside `PRODUCT.md`.
- **Wording:** the Auto gain staging line starts with the plain result ("No
  limiting needed.", "Limiting up to 3.1 dB."), then the two gains. Smart
  Match's popover has two short captions instead of three.
- **Release notes** now have a "What's new" part, and a test ties it to the
  version number.
- **Create Master stays put at the minimum window** while "Measuring preview
  level…" shows; it used to slip 14 px past the bottom edge.
- **Easier to read:** "Creating…" on the Create Master button (it was about
  1.1:1 against the button), the idle compressor rows in Advanced, the flow
  name and a full-length Flow amount slider in Album's sidebar (it was 13 to
  23 px long), and small gaps between labels that ran together.
- The user guide no longer says a master is written next to the source file;
  the app asks where to save.

## 2026-12-14 — The smart-feature follow-ups are on `main` (not a release)

Internal entry, not a release: no version change, no build published, no
site deployment. `main` moved from `73a6b73` to `b8bba6f` by fast-forward
on 2026-12-15T02:07:22Z, on the owner's word ("yes merge on green."),
after all 11 checks passed on that commit
([#69](https://github.com/DanielKinsner/yes-master/pull/69), 47 commits).
0.9.5 stays the published version; this work ships with the next release.

- On `main` now: the five follow-up entries dated 2026-12-08 to 2026-12-14
  in this ledger (speed, plainer words, the reference's loudness, reuse a
  reference, and the one fix and two changes after the release session's
  check).
- Exported audio with both Beta features off is unchanged: export identity
  987 values, 0 differences against the 0.9.5 release record (run on
  `4d15afe`; no engine file changed after it).
- Not on `main`: step 8 (the sound questions, held), Codex's findings 4, 6
  beyond the export guard and 7, and the MP3 quality change
  ([#66](https://github.com/DanielKinsner/yes-master/pull/66), draft).

## 2026-12-14 — Follow-ups: one fix and two changes after the release session's check (branch)

Internal entry, not a release. Built on `claude/loving-raman-8a1bf0`; on
`main` since 2026-12-14 (`b8bba6f`). Owner, 2026-12-14, to five items the
release session put to him: "Yes, all five".

- **Fix, never released:** with Auto gain staging on, an export takes the
  gains audition already worked out only when the audio it decoded is the
  audio they were worked out on. A new mix written over the file with its
  "date modified" kept was exported with the old mix's gains: peaks held,
  loudness off target. The reuse is from this branch's step 1.
- The Auto gain staging pop-up shows on hover and keyboard focus only, and
  a click on the switch puts it away at once ("Yes, hide on click"); it
  comes back when the pointer or focus leaves and returns. On 0.9.5 it
  stays up after a mouse click on the switch until a click somewhere
  else.
- The browser lane: a scenario that throws now reports what the page did
  (page errors, failed requests, bad responses, console messages, a
  renderer crash), with a standing control that reproduces a blank page.
- The export's heavy-limiting note uses the tab names: "Push to target
  limited this song by up to 9.4 dB to get to -9.0 LUFS. Check it by ear.
  Stay clean stops at 6 dB."
- Exported audio is unchanged: export identity 987 values, 0 differences.

## 2026-12-14 — Follow-ups, step 7b: reuse a reference (branch)

Internal entry, not a release. Built on `claude/loving-raman-8a1bf0`; on
`main` since 2026-12-14 (`b8bba6f`). Owner, 2026-12-11: "Yes, go" to
option A of item 7b. App only; no audio changes.

- "Choose reference…" and "Change…" open a small menu when there is
  something to offer: the file dialog, the last five references picked on
  this computer, and "Use for every song".
- A recent reference applies at once, with no file and no measuring. The
  list holds names and numbers only and is never part of a project.
- "Use for every song" copies a song's reference to the project's other
  songs in one undo step, and asks first when it would replace a reference
  another song already has.

## 2026-12-14 — YES Master 0.9.5 published

Tag `yes-master-v0.9.5-manual-13`, built from `a9c80c5`, published
2026-12-14T18:34:34Z on the owner's word ("Yes, publish it"). The site
offers it since the same day (`0f9fb10`).

- **Smart Match (Beta):** pick a reference song and the tone is nudged
  toward it, in Standard and Advanced.
- **Auto gain staging (Beta, off by default):** level-aware drive into the
  limiter, in Advanced, with a `Clean` and a `Reach target` priority.
- **Advanced layout:** both features sit in the main column, out of the
  right rail.
- **A mix bounced over the same file is noticed** when the window becomes
  active, before a play and before an export, and is analysed again with
  its own loudness, tone, length and format. A Play or an export that was
  already waiting takes the new file too, the receipt describes it, and the
  Auto gain staging line shows its numbers.
- **The first switch-on of Auto gain staging** changes nothing until a
  verified result.
- **Playback:** a live edit that trades gain ahead of the limiter for gain
  after it no longer sends audio out above the steady level (in 0.9.4 a
  large input gain step with `Preview LUFS` on could peak above full
  scale). Exports were never affected.
- **Speed:** the launch and preview work merged on 2026-12-08 ships here.
- With both Beta features off, exports are bit-identical to 0.9.4's (987
  compared values, 0 differences).

Not in this release: the MP3 quality change, and the follow-ups from the
2026-12-08 review and from Codex's review (its findings 4, 6 and 7).

## 2026-12-11 — Follow-ups, step 7a: the reference's loudness (branch)

Internal entry, not a release. Built on `claude/loving-raman-8a1bf0`; on
`main` since 2026-12-14 (`b8bba6f`). Owner, 2026-12-11: "Yes, go" to
option A of item 7a. No audio changes.

- Picking a Smart Match reference also measures its loudness, from the
  audio already decoded, and keeps that one number with the reference.
- The row reads "Your reference: −8.3 LUFS". Advanced has a "Use reference
  loudness" button that sets the song's loudness target to it; Standard
  marks the nearest Loudness choice "closest to your reference". Nothing
  sets a target automatically.
- A reference picked before this has no loudness and offers "Measure
  again" (pick the file once more; the switch stays as it is).
- A project saved by this build opens in 0.9.5 and 0.9.4: the number is
  one optional field that older builds skip.

## 2026-12-11 — Follow-ups, step 6: plainer words on the smart features (branch)

Internal entry, not a release. Built on `claude/loving-raman-8a1bf0`; on
`main` since 2026-12-14 (`b8bba6f`). Owner, 2026-12-11: "Yes, go" to
option A on every item of step 6 in the decision brief. No audio changes.

- Auto gain staging's two tabs have a visible heading, "If it can't get
  this loud cleanly:", and read `Stay clean` and `Push to target`. In the
  deck's shortest wide windows the heading gives way to the status line.
- When the search stops short of the target for no nameable reason, the
  line and the export receipt say "This is as close as auto gain staging
  gets on this song."
- A `Reach target` export that limited by more than 6 dB carries an
  advisory note saying by how much.
- Smart Match's partial notice reads "Some bands moved as far as Smart
  Match allows. Check it by ear."; a band whose boost was withheld is
  marked, with "Not boosted: this track has almost nothing there."; and
  Standard says it matches "at half strength".
- The Smart Match line, strip and receipt report the move the EQ made, not
  the one decided, in the one case where they differ: two EQ bands dragged
  onto each other (Mid at 3 kHz delivers 2.2 dB of a 4.0 dB cut). With the
  Style's band positions every number is as before.

## 2026-12-08 — Follow-ups after the 0.9.5 line (branch, under way)

Internal entry, not a release. Built on `claude/loving-raman-8a1bf0`, after
the frozen 0.9.5 line; on `main` since 2026-12-14 (`b8bba6f`).

- Speed, part 1: with Auto gain staging on, an export reuses the gains
  audition already resolved for the same file and settings (about 4.7 s
  down to 2.9 s on a 4-minute song), and an edit no longer measures the
  same level two or three times. Exported files are byte-identical.
- Speed, part 2: the Advanced gain staging line reads numbers that are
  already worked out without waiting behind another background job (also
  just after a song is selected), no longer asks for them a second time
  while the playing song is being measured, and the audition worker frees
  its slot before it reports. Nothing audible and no file changes.
- Speed, part 3: the exact gain staging measurement (the one behind
  ` · refining…`, and an export's own when nothing is worked out yet) sets
  up on more than one core, about half a second quicker on a 4-minute
  song, and a `Reach target` export that delivers an earlier pass no longer
  renders it twice. Exported files are byte-identical.
- Three small truth fixes. A lossy export's receipt decides "Reached … LUFS
  of …" from the delivered file, as its "target not reached" note does. The
  fast gain staging estimate is the same on every computer (it followed the
  core count; by at most 0.23 dB on the songs measured). With `Preview
  LUFS` on, a `Reach target` result starts playing together with its own
  measured level instead of a few seconds before it. Exported audio is
  unchanged.

## 2026-12-08 — The 0.9.5 fix set on the smart features (branch)

Internal entry, not a release. On `claude/loving-raman-8a1bf0`; not merged
to `main`, no version change. Owner-approved for 0.9.5 ("Yes, fix it
first"; "go with A but lets follow up immediately with everything else").

- A fixed mix bounced over the same file while its project is open is read
  again by itself: when the window becomes active, before a play and before
  an export. Before, the old mix's loudness, peak and tone profile kept
  being applied until a manual Re-analyze: Auto gain staging's level in
  during playback (and "not enough audio" for a song first analysed while
  silent), Smart Match's and Adapt's tone moves in playback and in the
  export, and a paused song resumed the old audio.
- The engine stamps each analysis with the file version it measured and
  never applies an analysed level, or at export a tone profile, to another
  version.
- The first switch-on of Auto gain staging no longer steps the level
  before anything is measured (it did on every song whose level in is not
  0: +1.23 dB on "Doors Open", −1.27 dB on `funk.wav`). While measuring, the
  chain keeps exactly what it plays; level in and the limiter drive then
  change together. Contract rule 8 is amended.
- Two approved copy lines: "Matches tone. Loudness stays at your Loudness
  choice." under Standard's Smart Match invitation, and "To compare by ear,
  turn on Preview LUFS." under Auto gain staging's numbers while the switch
  is on and `Preview LUFS` is off (drawn where the block has a free line,
  otherwise in the row's tooltip).
- New regressions: nine in the engine (seven on real files written over on
  disk, two on the first switch-on), eleven in the app for the re-bounce,
  and the copy-line tests.

## 2026-12-08 — Smart features brought up to date with `main` (branch)

Internal entry, not a release. On `claude/loving-raman-8a1bf0`; not merged to
`main`, no version change.

- One branch now holds Smart Match, auto gain staging and the Advanced
  layout together with everything `main` gained since the 0.9.2 beta: the
  0.9.3 fixes, the app basics, the 0.9.4 Preview LUFS speed-up and the speed
  hunt. `main` was merged into the feature stack's top (`6bdec2f`) at
  `8c8945b` and `5acd828`; 17 files conflicted and both sides survive in
  each. The three original feature branches are untouched.
- A Smart Match reference pick now belongs to the project it was started
  in: it can no longer land in another project that shares the song ID (two
  saved copies of one project).
- New regressions: the pick's project check (four hook tests) and Cancel on
  the gain staging export path.
- With both features off, exports equal `main`'s: the export-identity run
  compared 987 fields with 0 differences. Session analysis and WAV export
  are no slower than `main`.
- Details and what was not checked:
  `docs/reviews/2026-12-08-smart-features-on-main.md`.

## 2026-12-08 — YES Master 0.9.4 published

Release `yes-master-v0.9.4-manual-12`, built from `main` at `e22a63f` by
release run `47960168285`, was published as GitHub's latest release at
2026-12-08T02:49:12Z (the evening of 2026-12-07 at the office) on the owner's
word ("if its ready for the live release please do that"). The public
`latest.json` that installed copies read now says 0.9.4.

- **What it carries to users.**
  - *The dependency update held back from 0.9.3:* Tauri 2.12.7 and
    `tauri-plugin-updater` 2.14.1 with the patched `zip`, `rustls`, `url`,
    `cookie`, `serde_json`, `tokio` and `rustix` releases. CI's "Dependency
    advisories (npm + RustSec)" job passes on `main` again. Lockfiles only.
  - *A shorter Preview LUFS wait.* With Preview LUFS on, the wait after each
    settings change is about 1.7× shorter on ordinary songs and 2.8× on a
    96 kHz file (office PC, 24 logical cores), with bit-identical landing
    gains. Write-up: `docs/reviews/2026-12-07-preview-lufs-wait.md`. The
    owner tried a build and chose to keep the exact whole-song measurement.
- **Checked before publication.** The export-identity harness on the
  release code: 987 fields, 0 differences against the recorded baseline, so
  exported masters are unchanged. CI on `e22a63f`: all 11 jobs passed on the
  first attempt, the Windows and macOS desktop lanes included (run
  `47960104728`). Release run 12 and its audit passed; all 13 listed files
  matched `SHA256SUMS.txt`. The verifier used by the updater inside 0.9.3
  accepted the three update files and rejected a tampered copy. The Windows
  installer was installed over 0.9.3 on the office PC; the app started as
  0.9.4, restored the session and logged no warning or error.
- **Checked after publication.** `latest.json`, both installers, the `.msi`
  and the Mac update archive downloaded without credentials match
  `SHA256SUMS.txt`. The public 0.9.3 installed on the office PC logged
  "update available: 0.9.4" a third of a second after starting.
- **Not checked.** Nobody has opened the Mac build. The five-step hand check
  through the screen was not run on this build, and the in-app update was
  offered but not installed: both need screen control, which only the owner
  can allow at the PC. He was told and chose to publish ("Sure. Your
  recommendation is the way"). No listening. Nothing below 24 logical cores
  has been timed.
- **Website.** yesdsp.com offers 0.9.4 since 2026-12-08 (`8a5cce9`,
  deployed from `de0f5eb`; the production smoke check passed). The beta end
  date stays 2027-01-19.

## 2026-12-03 — YES Master 0.9.3 published

Release `yes-master-v0.9.3-manual-11`, built from `main` at `22f6dc0` by
release run `46804032507`, was published as GitHub's latest release at
2026-12-03T17:03:31Z on the owner's word. It carries the two entries below
(the December beta fixes and the project basics) to users. The public
`latest.json` that installed copies read now says 0.9.3.

- **Checked.** The draft was unchanged since the build. After publication
  the public `latest.json` is `0.9.3`, and the Windows installer, the Mac
  disk image, the `.msi` and the Mac update archive downloaded without
  credentials match `SHA256SUMS.txt`. The Windows installer was installed on
  the office PC; the five-step basics hand test, an import and an export
  passed in the installed app.
- **In-app update, Windows.** The public 0.9.2, installed again on the
  office PC, offered 0.9.3 and updated itself in about three seconds after
  one click. First end-to-end proof of the updater against a public release.
- **Not checked.** The Mac build has not been installed by anyone, and the
  in-app update has not been observed on a Mac. No listening.
- **Dependency advisories (owner decision, 2026-12-02).** 0.9.3 ships on the
  same tested Tauri and updater packages as 0.9.2, with CI's RustSec step
  still failing. The dependency update moves to 0.9.4 so it can be
  install-tested first.
- **Website.** yesdsp.com offers 0.9.3 since 2026-12-03 (`6cc84cd`,
  deployed from `57a1382`; the production smoke check passed). The deploy
  also took the December website demo fixes live. The beta end date stays
  2027-01-19: it is now counted from the launch date (`BETA_LAUNCHED_AT`),
  so a new release does not extend the beta.

## 2026-12-02 — Project basics and version 0.9.3

Merged into `main` from `claude/beta-fixes-90f815`; published as 0.9.3 on
2026-12-03 (entry above). Details and the hand test are in
`docs/reviews/2026-12-01-beta-fixes.md` ("Project basics and version 0.9.3").

- **Unsaved changes.** The app knows when the project differs from what was
  last saved or opened. Open project and New project ask first (Cancel,
  Don't Save, Save) instead of silently replacing unsaved work.
- **Window title.** Shows the project's name, "Untitled" when it has no
  file, and a dot when there are unsaved changes.
- **Keys.** Ctrl+O opens a project; Ctrl+N (and a new button) starts a new
  one. After Ctrl+S, focus returns to the box that was being typed in.
- **Version.** 0.9.3 everywhere the build reads it.

## 2026-12-01 — Beta fixes from the December audits

Integrated into `main` (merge `6b482fd`) while the version was still 0.9.2;
published as part of 0.9.3 on 2026-12-03. The work was done on `claude/beta-fixes-90f815`. The
plan, the review note and the evidence are
`docs/plans/2026-12-01-beta-fixes-execution-plan.md` and
`docs/reviews/2026-12-01-beta-fixes.md`.

- **Session and projects.** An autosave that cannot be reopened is kept as a
  `session.unreadable-<time>.json` copy instead of being overwritten. Opening
  a project is one clean replacement: playback stops, Undo is emptied, and
  nothing of the old project carries over. The user's latest Open wins, and an
  Open that fails supersedes nothing. A structural test pins that every wait
  in the project hook is followed by a guarded write.
- **Audition and export agree.** Standard auditions the recipe it exports, and
  the export report describes the file that was rendered, not the controls as
  they are now.
- **Export.** One export at a time across Track and Album. Its progress and
  Cancel stay visible in both views, and Cancel is offered until the file is
  written and never after.
- **Files.** A chained Ogg delivers every section or fails with a clear
  message. Tagged multichannel files fold to stereo by speaker position.
- **Display.** The waveform draws the louder channel. Its dB scale and the EQ
  curve are drawn where the levels and the filter response really are; the EQ
  curve is pinned to the engine by a parity file.
- **Controls.** Escape discards a typed number, including after the box was
  cleared. The Back to Standard and Export With Review dialogs keep keyboard
  focus inside.
- **Website demo (code only, nothing deployed).** Analytics carries no file
  name or error text, an M4A is decoded at its real rate, the reported
  loudness is that of the returned audio, and Volume Match plays both sides at
  a level both can reach.

Ordinary exports are unchanged: the export baseline compared 987 fields with 0
differences. Graded by the planning session at `de8e325` (frontend 1,063
tests; engine 749 with the private-fixture lane; 44 headless checks), and
hand-tested by the owner on the unsigned Windows installer built from
`de8e325`.

## 2026-12-01 — A song switch no longer carries the last song's limiter drive (branch)

Internal entry, not a release. On `claude/advanced-layout-06d0cc` from merge
`0785ce0`; not merged to `main`.

- With auto gain staging on, a new song auditioned as Original first no
  longer starts its Mastered playback with the previous song's limiter
  drive. Found by the 2026-12-01 independent audit (F13).
- Both plays now forget the previous song in one shared step, and
  everything learned per song lives in one place. Exports are unaffected.
- Details: `docs/reviews/2026-11-25-auto-gain-staging-phase-c.md`.

## 2026-11-30 — Fixes from the since-beta verification (branch)

Internal entry, not a release. On `claude/advanced-layout-06d0cc`, which
carries the engine fixes from `claude/auto-gain-staging-bf8b35` since merge
`a2cad63`; not merged to `main`.

- Reach target keeps its best pass when a song's peaks stop it, instead of
  its last and most limited one, and never ends below what Clean reaches.
- With `Preview LUFS` or `Volume Match` on, the fast estimate plays at the
  right level from the start instead of 2 to 4 dB quiet for about 16 s. The
  exact numbers arrive later in exchange (about 13 s on a 4-minute song).
- The export receipt card shows the `Auto gain staging:` line, and
  `Reached … LUFS of ….` whenever the export fell short of its target.
- A hand-made preset with very high input gain no longer crashes the export.
- Interface fixes: the Clean / Reach target radios take Space and the
  arrows; a reference pick lands in its own song; two wrong status lines
  and one hidden one are corrected.
- With both features off, exports are unchanged. Details:
  `docs/reviews/2026-11-30-since-beta-verification.md`.

## 2026-11-30 — Advanced layout: Smart Match and gain staging leave the rail (branch)

Internal entry, not a release. On `claude/advanced-layout-06d0cc`, stacked on
`claude/auto-gain-staging-bf8b35`; not merged.

- The Advanced right rail is main's again: no Smart Match card and no gain
  staging row, so it scrolls no more than main's at any size.
- Auto gain staging sits in the Loudness Target block of the deck, under the
  profile select: one row when off, the line and the Clean / Reach target
  tabs when on, never making the deck taller.
- Smart Match is a header control in the Equalizer header, styled as the
  gain staging row's sibling (a state dot, `SMART MATCH` and Beta, then the
  reference and the amount), whose popover holds the card unchanged plus one
  caption; the Equalizer graph draws each band's gap and correction as bars.
- No engine, binding, Standard or sound change.

## 2026-11-27 — Auto gain staging: a fast estimate in audition (branch)

Internal entry, not a release. On `claude/auto-gain-staging-bf8b35`, not
merged.

- With priority Clean, audition plays a fast estimate of the gains about
  1.4 s after a change on a 4-minute song (the exact result follows about
  16 s later); the line adds ` · refining…` meanwhile. Reach target has no
  fast estimate and waits for the exact result.
- Exports never use the estimate: 360 of 360 test exports are bit-identical
  to the previous build.
- Gate F1 passed on Clean on development and holdout material; F2 passed
  except the 7-minute switch-on (4.4 s against 4.0 s), accepted by the
  planning session.

## 2026-11-25 — Auto gain staging (Beta) built on a branch

Internal entry, not a release or an announcement. Built on
`claude/auto-gain-staging-bf8b35`, not merged; the plan is
`docs/plans/2026-11-24-auto-gain-staging-execution-plan.md`.

- Two automatic gains, so a song is limited only as much as its loudness
  target needs: level in before the Style, toward the level the Styles were
  voiced at (the owner's reference song is exactly 0.0 dB), and a limiter
  drive chosen on the delivered loudness. The landing and peak protection
  stay the last step.
- A switch in Advanced with a Beta tag, off by default. Off or inert, renders
  are bit-identical to before. Loudness priority `Clean` stops at 6 dB of
  limiting and says what it reached; `Reach target` goes past it, and stops
  with an explanation when a song's peaks hold it down.
- Audition resolves the gains on the existing preview worker with the
  export's own resolution, so the line, what plays and the export agree.
  A new combination of settings takes several seconds to settle on long
  songs; playback continues meanwhile.
- Standard, Album, mobile and the browser try-it are unchanged. The Track
  receipt carries the render's line.
- Engine gates: seven of eight passed at Checkpoint B, including the holdout.
  E4's Reach-target half failed as written; after the planning session's
  change it reaches the target in 129 of 136 development and 50 of 50
  holdout cases. One of the 20 acceptance cases took 0.09 dB more limiting
  than the amended rule allows. Whether it sounds better is the owner's hand
  test.

---

## 2026-11-24 — Smart Match (Beta) built on a branch

Internal entry, not a release or an announcement. Built on
`claude/smart-balance-2e58b2`, not merged; the plan is
`docs/plans/2026-11-24-smart-match-execution-plan.md`.

- Smart Balance (automatic tone fixing) was dropped, and Smart Match (the user
  picks a reference song) replaces it. This was approved on the planning
  session's recommendation, after Checkpoint A showed one healthy range for
  all music is too blunt.
- The chain moves the track's six-band tone part of the way toward a chosen
  reference: 50% by default, capped at a 4 dB cut or a 3 dB boost per band,
  with a 0.3 dB dead zone. A song without a reference is bit-identical to
  before.
- Standard gets one row under Loudness; Advanced adds a six-band strip and a
  Match amount slider; the Track receipt carries the render's Smart Match
  line. Album, mobile and the browser try-it are unchanged.
- The evaluation passed 9 of 10 gates. G6 (gap closed end to end) failed as
  written and was accepted with a documented limitation: the moves come before
  the compressor and limiter, so the final change can be smaller on loud
  material.

---

## 2026-09-04 — Audio correctness and regression hardening

Integrated into `main`; not a published release. Implementation commits
`e4de416` through `ac8859c`, with evidence in
`docs/plans/2026-09-04-audio-correctness.md`.

- Corrected compressor soft-knee continuity, limiter lookahead/true-peak behavior,
  stereo/sample-rate analysis, and whole-track preview landing.
- Receipts measure delivered PCM; Album output assembly streams files and
  exposes per-track targets and peaks. Signal-chain indicators follow resolved
  backend processing. Standard controls fit the supported minimum height.
- Bounded live-meter history, accelerated high-rate limiting, moved cold Volume
  Match off the command thread, and protected workers across A/B/device changes.
- Added synthetic math, delivery, memory and lifecycle regressions in normal
  test lanes. Updated sound references only for explained mathematical changes;
  no preset calibration or golden tolerance relaxation.
- Local Rust/frontend/native-bridge/browser/Windows package checks passed.
  Combined owner listening/native playback remains open. Machine-switch notes
  include the independent export measurement and minor receipt follow-ups.

## 2026-09-01 — Ship-review fixes and Tier B polish (Friday ship plan S1–S7)

Executor run of `docs/plans/2026-09-01-friday-ship-execution-plan.md`, the
decision-complete plan from the 2026-09-01 whole-product review (owner
decisions D1–D11 locked in-session). Nothing tagged or published (D3).
Commits on `main`, in order:

- **Docs (`c5dec99`):** the owner launch checklist's Mac step uses the macOS
  15+ Gatekeeper path (Privacy & Security → Open Anyway); the beta guide gains
  a display-scaling caveat (D6); the owner queue gains the custom-domain row
  (D1) and closes T-03 copy-first (D10); the nav-CTA (both axes) vs hero-CTA
  (horizontal only) rule is permanent in `docs/TESTING.md`; the July Vera
  ship plan is archived.
- **Landing origin (`c9f1b67`):** canonical, `og:url`, `og:image` and
  `twitter:image` publish from `https://yes-master.vercel.app` — no custom
  domain was bought; a same-origin test guards all four; the signup error
  copy drops the unowned mailbox; "Eight presets" → "Eight styles" (D9).
- **Window fits the screen (`0f67d87` tier 1, `5418039` tier 2 — D4):** the
  main window opens centred at 1920×1080 when the primary monitor's logical
  work area holds it and maximized when it does not; below the 1360×740
  layout floor the webview zooms natively to fit, clamped at 0.8 (the
  owner's revert-not-tune rule is in the commit message). Ten unit tests.
- **Dependabot:** all 17 open PRs closed, none merged, until after the tag;
  the post-launch merge batches are queued in the plan's §9.
- **Tier B polish:** one label for import, "Import audio", at all three
  entry points (`25d3b53`); Settings drops the placeholder Build row — Help
  owns the build stamp (`eb8330b`); render and audio-device failures map to
  plain language (`c953bfa`); both receipt surfaces say when never-overwrite
  saved a render under a `__n` name and name the file that was left alone
  (`06e8a41`); "EQUALIZER (Dynamic)" → "EQUALIZER" (`030f134`, D11a); the
  receipt's mastering-target chip uses short profile names, "Streaming ·
  -14.0 LUFS" (`7d16b06`, D11b).
- **Landing captures** were regenerated by the asset gate each time a captured
  surface changed (four recaptures); the owner's real-session plates are
  untouched and still show the pre-rename rail label until re-plated by hand.

## 2026-09-01 — Mobile visual parity and Android device-verified MP3 flow

- **Landing page (later 2026-09-01):** the hero runs full-bleed at every width on
  an ultra-wide plate of the same scene (3840w/1280w variants); the mobile
  sentence and section were removed; the workflow headline is pinned to one
  sentence per line; the export receipt's low-dynamic-range check now reads as
  post-export advice and names the delivered measurement.
- **Landing page:** headline is now "One-click mastering. Your Endgame Sound."
  pinned to two lines; the hero art is the owner's re-rendered console
  composite with a real session on screen; the Standard, Advanced and Album
  plates are the owner's real-session captures, bound in the asset manifest
  under `ownerCaptures`; a full-bleed sign-off photograph sits between the
  proof and the styles; the proof section reads "One engine. Two rooms."
- **Android first launch and mastering flow:** replaced the sparse prototype
  surface with the same complete Track Master console, visual hierarchy, and
  control vocabulary as iPhone. Empty, ready, working, done, and error states
  now share one dark, scroll-safe mobile system.
- **Mobile analysis presentation:** iPhone and Android now blur the app beneath
  the desktop-inspired analysis animation. Successful fast analyses remain
  visible for at least three seconds; real longer analyses are never extended,
  failures are immediate, and reduced-motion settings are respected.
- **Android bridge repair:** reproduced the tester APK's
  `UnsatisfiedLinkError` on an Android 16 arm64 emulator and traced it to a
  missing C++ ABI symbol required by the native audio dependency. The APK now
  packages loadable arm64 and x86_64 bridges, checks every expected ABI plus
  16 KB ELF alignment during the build, and calls the real JNI bridge in a
  connected-device test.
- **End-to-end Android evidence:** imported a real MP3 through the system file
  picker, analyzed it, auditioned playback, exercised all mastering controls,
  rendered and shared a 44.1 kHz / 24-bit WAV, then rendered again and proved
  the first export was not overwritten. Android host, lint, assembly, and
  connected-device lanes are green.
- **Desktop export safety:** changing only a delivery format field while a
  named target is selected now preserves that target's effective loudness and
  true-peak values when transitioning to Custom, with regression coverage.
- **Build dependency hygiene:** refreshed the transitive Browserslist data
  packages to the patched release; `npm audit --audit-level=high` is clean.

## 2026-08-31 — Adversarial audit: beta.1 blocked; Phase A remediation lands

The 2026-08-31 adversarial audit confirmed launch blockers in release-bound
code; `v0.9.2-beta.1` @ `c750da6` is **audit-blocked / NO-GO pending owner
disposition** (not rejected; tag/draft/evidence frozen). Claude verified all
30 findings against code (24 confirmed, 0 refuted — triage doc beside the
plan) and executed remediation on `codex/launch-readiness-remediation`,
red-test-first, one behavior per commit:

- **Import hardening (L-01):** `files.rs` lost its private unguarded
  Symphonia probe; import metadata now routes through decode's
  `guard_untrusted_audio_parse` boundary — a crafted 0 Hz WAV returns a
  typed error instead of panicking `import_tracks`.
- **Updater (L-02/L-03):** availability is latched in managed state and
  queryable (`available_update_version`), so a missed startup event can't
  strand the notice; failed installs keep a recovery toast with single-flight
  Retry + fixed-origin "Download manually" (`open_release_page`, opener
  plugin, URL pinned identically in TS/Rust/landing).
- **UI/a11y (U-01, A-01/A-02/A-03, U-02):** sticky TOOLS opaque again (the
  last cascade rule had gone transparent; browser probe now gates computed
  alpha); loudness select named; committed axe-core WCAG A/AA gate over four
  app states (drove a `--text-2` contrast lift to AA); export receipt got a
  real focus trap + restoration to the rail Export button, a fixed grid
  shell with a scroll-only body, and a 32×32 close target.
- **Evidence honesty (T-01/T-02/T-03):** loaded Standard has a permanent
  browser scenario; album-warning now runs a REAL Export Album and proves
  the four delivery advisories; landing CTA tests measure per-axis and say
  exactly what they gate (hero-above-fold question queued for the owner).
- **Build/security (B-01, S-01/S-02):** Vite config selection is explicit
  everywhere (stale emitted `vite.config.js` shadow deleted, never ignorable
  again); `anyhow` patched to 1.0.103 in all three locks; CI `cargo audit`
  now `--deny unsound` with exactly the Linux GTK3 exception.
- **Docs (D-01):** PRODUCT/APP_BEHAVIOR/BETA_TESTING/matrix/backlog/banners
  reconciled to the 2026-08-25 listening approval and the audit-blocked
  candidate state; the highest-risk truths are pinned by static tests.
- **Independent review pass (same day):** Codex reviewed the branch
  (`docs/superpowers/plans/2026-08-31-phase-a-codex-review.md`, verdict
  HOLD, 8 findings — all verified and fixed): updater dismissal could
  swallow a failed install and stale replay could resurrect a dismissed
  toast; album render didn't gate updater actions; the contrast token was
  computed against the wrong ground and axe could scan mid-animation; the
  receipt geometry probe could pass without Show file or real scroll.

**Exact Phase A commits** on `codex/launch-readiness-remediation`:
Task 1 `b81d820` import panic shield · Task 2 `d874d90` updater
latch/replay · Task 3 `5fe2a90` failed-install recovery · Task 4 `e1f0b36`
sticky-TOOLS opacity · Task 5 `6986032` contrast token + `9f60023`
loudness name/axe gate · Task 6 `a20ab26` receipt focus trap · Task 7
`a15284a` receipt shell · Task 8 `9a4bf1f` loaded-Standard + `63657cc`
album advisories + `acab580` CTA honesty · Task 9 `1c9b35a` vite config ·
Task 10 `80e2898` RustSec gate · Task 11 `691392d` docs · capture refresh
`69c789f` · Codex review `6ed3b53` · review fixes `016b29f` (updater
#3/#4/#8), `333c6dc` (contrast #2), `0cf48ce` (axe settle #1 + geometry
#7), and the launch-records commit carrying this map (#5/#6).

## 2026-08-25 — Owner decisions batch, Space carve-out, U19 Android remediation, U18 plan

Owner decisions recorded in session (details in
`docs/OPEN_THREADS_AND_DECISIONS.md` 2026-08-25 block): the standing
listening gates are **approved** — one final by-ear check remains, folded
into U15 immediately before beta activation (AC-5/Phase-B/album-character
calibration stays parked post-beta); the queued Space and single-key
questions were answered; and the parked mobile remediation chunk was
unlocked (U18/U19 — in-app quality only, U20 still parked).

- **Desktop:** Space now passes through to checkbox/radio inputs — the only
  keyboard way to toggle them (Link Stereo was untogglable by keyboard);
  transport everywhere else. Regression test verified red pre-fix. A/L/?
  single-key shortcuts ship as-is for beta (preference = post-beta polish).
- **Android (U19 complete):** theme extracted to `ui/theme/Theme.kt` (policy:
  pinned dark console in both OS modes); TalkBack semantics across
  Ready/Done/Error (named sliders, seek announces time, merged Volume Match
  switch, style-tile selection state, polite live regions); Done/Error
  screens scroll on small displays/large font. New **JVM/Robolectric Compose
  lane** (14 tests, negative-controlled) gates the same `gradlew test` CI
  runs; physical-device TalkBack/background-audio proof stays U20.
- **iPhone (U18 ready):** both impossible states confirmed real (Mastered
  selectable and Create Master tappable with no track). Swift can't build on
  the Windows box, so a decision-complete Mac-session plan shipped instead:
  `docs/plans/2026-08-25-u18-iphone-remediation-plan.md`.

## 2026-08-20 — Adversarial-review fixes: loop guard, dependency advisories, CI security gate, release hardening

A full-repo adversarial review (Codex; docs in `docs/reviews/2026-08-20-*`)
was triaged finding-by-finding and the confirmed items fixed:

- **Loop bug (real):** the `L` shortcut could arm a loop with no region drawn
  — the button is disabled in that state but the keyboard path bypassed it,
  and drawing a region later silently started looping. `toggleLoop` now
  requires a region to arm (disarm always allowed) and rolls the optimistic
  flag back if the backend rejects the change. The old test encoded the bug;
  replaced with the intended contract + a rollback test.
- **Dependency advisories cleared:** npm `brace-expansion` → 5.0.9 and
  `nanoid` → 3.3.18 (both dev-only, `npm audit` now 0 at every level);
  `plist` 1.9.0 → 1.10.0 / `quick-xml` 0.39.4 → 0.41.0 (RUSTSEC-2026-0194/5,
  DoS, low exposure — Tauri plumbing, no user-XML path) in **all three**
  Cargo lockfiles (desktop, iPhone, Android). All lanes re-run green.
- **CI security gate added:** a `security-audit` job fails on high+ npm
  advisories and on actual RustSec vulnerabilities in the three lockfiles
  (cargo-audit 0.22.2 pinned; unmaintained-crate warnings warn, not fail).
  CI could previously stay green after a new advisory published.
- **Release workflow hardened:** workflow token dropped to `contents: read`
  with job-level write only where the draft is created/audited; every action
  SHA-pinned (the workflow holds the updater signing key); Azure secrets
  scoped to the Windows leg; `artifact-signing-cli` pinned `0.11.0 --locked`.
  Next draft run doubles as the proving run.
- **Docs reconciled:** go/no-go top boxes no longer show superseded 0.9.1
  evidence as current (banner + reset candidate boxes, history kept); README
  updated to the 0.9.2 candidate and the active plan.
- **Not fixed on purpose** (owner feel decisions, queued in
  `docs/OWNER_INPUT_QUEUE.md`): Space-on-checkbox carve-out and a
  disable/remap preference for the single-key shortcuts. The review's framing
  of the global Space transport as a defect was rejected — it is the
  Phase 12.1 owner-requested DAW behavior.

## 2026-08-19 — Candidate `v0.9.1-beta.1` superseded; version 0.9.2

Owner decision: the 2026-07-27 candidate no longer represents `main` (~70
commits of feature/design work landed after the tag), so it is superseded
and the candidate freeze is lifted until the next tag. Version bumped to
**0.9.2** in the three desktop manifests, the three Cargo.locks, the preview
mock build stamp, the lockfile and the bug-form placeholder
(`version-coherence.test.ts` green). Next: install + the one listening
sitting on current `main`, re-run U14's gates, re-tag `v0.9.2-beta.1`, delete
the stale 07-27 drafts on GitHub. Recorded in `docs/OPEN_THREADS_AND_DECISIONS.md`
and `docs/plans/beta-go-no-go.md` §Candidate freeze.

## 2026-08-19 — Pass 4: moments & onboarding

- **Keyboard**: ← / → seek 5 s (Shift: 30 s), Home jumps to start, **A**
  flips Original/Mastered, **L** toggles the loop (Advanced only), **?**
  opens a Shortcuts overlay. One catalogue (`lib/shortcuts.ts`) feeds the
  handlers, the overlay and Help, so the overlay can never advertise a dead
  key; all shortcuts yield to text entry and the seek/A/L keys also yield to
  focused knobs / number fields / selects.
- **"Try a demo track"** beside Import in the empty state: the engine
  synthesises a 24 s loop (Am–F–C–G pad, bass, drums; mixed quiet, peaks
  −8 dBFS so the master has room to move) once into app-data
  `demo/yes-master-demo.wav` and imports it (`demo.rs`,
  `prepare_demo_track`). A bundled CC track can replace the generator later
  without changing the contract.
- **Standard per-card reset**: a quiet ↺ on each step label — Style →
  Universal, Intensity → 50%, Loudness → Low — disabled at the default.
- **Export Complete card**: visible **Show file** + **Done** actions; the
  preview mock now carries delivered measurements so captures show the
  Results section; the Mastering-target chip is neutral (fact, not warning).
- Settings/Help (one `ChromeDialog`) and toasts (one `Toast` + stack) were
  already consistent — verified, no change.

## 2026-08-19 — Pass 3: colour & state semantics

- **Amber rule**: on the console chrome amber means EQ/bipolar *cut* and
  nothing else; warnings keep amber only inside warning surfaces (export
  gate, receipt rows, concern chips). Source Insight's REVIEW pill is a
  neutral **New** status chip; the compressor hint's rule is neutral.
- **Edited markers**: Tone Shape, input/output gain and compressor knobs
  show a small dot beside the label while off their default (`Knob`
  `editedIndicator`; Intensity deliberately not); the active Styles tile
  says **edited** when Advanced edits sit on top of the style.
- Cobalt-for-live already held for the loudness picker and tiles (raised
  neutral / preset accent) — verified, no change.

## 2026-08-19 — Stuck-analysis root cause, per-track "analyzing", deep-scan progress, header rhythm

- **Root cause of "analysis running for minutes on one small file"** (owner
  report): the session-restore path skipped `finishAnalysis` when its effect
  had been cancelled mid-flight (Fast Refresh re-running App's effects in
  `tauri dev` does exactly that), so the batch stayed in the in-flight set
  for the life of the session and the pill/card said "analyzing" over a
  finished result. Measured: the Rust analysis of a mono 48 kHz 1:51 file
  takes 0.7 s release / 0.9 s debug. Fix: every begun batch is finished
  unconditionally (source-pinned in `useTrackMaster.integration.test.tsx`).
- **"Analyzing" is per track**: `isAnalyzing` is true only while the
  *selected* track is in an in-flight batch (`isAnyAnalyzing` remains for
  the stage timer and the analysis-complete autosave). Another track's
  batch no longer lights the pill/Insight card/waveform slot.
- **Deep-scan sub-progress**: the costliest stage now emits 0.80→0.98 as
  the windowed scan runs (`scan_windows_with_progress`; output identical,
  snapshots green, iPhone + Android lanes green), so the bar moves instead
  of parking at 80%.
- **Track header rhythm**: a touch more air under the title; the meta row is
  one quiet line; the session pill sits at text height with no fill (the
  dot carries the state); INSIGHT's label shares the title's left gutter.

## 2026-08-19 — Pass 2: hierarchy, density, laptop size

- **Analysis progress has two owners, not four**: the header SessionStatus
  pill (coarse, with progress) and the waveform slot (rich). The sidebar
  footer line and the bottom bar's "Processing · …" pill are gone; the
  bottom bar is live meters only (pinned by a count test in
  `App.playback-kind.test.tsx`).
- **Flow layout (≤1279 wide or ≤819 tall, i.e. the 1360×740 floor)**: title +
  meta row take the full width and the preview toolbar sits beneath, so
  Album Master's row (identity · Follow/Override · pill) is one line and
  Track/Album headers land the waveform at the same Y. The Follows/Overrides
  status chip is assistive-tech-only at every size (the segmented control
  states the choice).
- **Signal-chain stages jump to their controls**: EQ / Warmth / Air / Comp /
  Width / Saturation / Limiter are buttons that scroll the owning section
  into view and flash it (`STAGE_JUMP_TARGETS`, `#jump-*` ids); Source stays
  a plain node.
- **Rail density**: compressor advisory + adaptive guidance are hairline
  notes (2px rule, no box); per-band plan rows + preset summary read as a
  compact table; sidebar "Overrides" is neutral, not warn-coloured.
- **T4 type rung** 0.6 → 0.64rem (captions/pills/subtext) for laptop
  legibility.

## 2026-08-19 — Owner tune of the alive pass + Standard-return gate for Advanced-only styles

- **Quieter**: preset tile hover ~40% as dramatic; knob hover glow + drag
  effect ~30% less; MASTER OUT bars +6% saturation only while Mastered is
  audible.
- **One heading rung**: Standard's step labels / rail titles / TRACKS now sit
  on Advanced's T1 rung (size, weight, white). The ✓ chip on Standard's
  selected Style tile is gone — border/glow/tinted label already say it.
- **Advanced→Standard with an Advanced-only style** (Spatial / Warmth /
  Punch / Loud / custom) now goes through the Back-to-Standard confirm
  (it used to land on "no style selected"). The dialog names the style and
  says it becomes Universal at the same intensity/loudness; Reset all on
  the Advanced rail still keeps the style (`needsStandardReturnReset` /
  `resetForStandardReturn` in `lib/standard-managed.ts`, pinned by
  `App.transitions.test.tsx` 7b).

## 2026-08-19 — Alive pass 1: A/B flip moment, meter ballistics, live GR, console motion

Plan: `docs/superpowers/plans/2026-08-19-ui-alive-pass-1.md` (Passes 2–4
roadmap in its appendix). Presentation only — no audio-path, playhead,
render, or export semantics changed; the L10 audio crossfade on A/B is as it
was.

- **A/B flip lands**: the selected side of Original/Mastered blooms once on
  flip; while Mastered is audible the waveform's played span runs brighter
  (the `.app` root now carries `data-playback-kind` / `data-playing`,
  pinned by `App.playback-kind.test.tsx`).
- **MASTER OUT ballistics**: rate-limited fall (24 dB/s) + peak-hold pips
  (1 s hold, 12 dB/s decay; red above −1 dBFS). Pure helper
  `lib/meter-ballistics.ts`, unit-tested; `hooks/useMeterBallistics.ts`.
- **Live per-band gain reduction** in the Per-band Compressor card while the
  master plays (`lib/gain-reduction.ts`); the playback tick had carried
  `gr_*_db` since Phase 12.2 with no surface.
- **Console motion**: rail + sidebar arrive with the deck on entering
  Advanced; a clean export draws its check; Standard's ✓ pops. Every effect
  is registered in `App.delight.test.tsx` (reduced-motion opt-out, no reflow
  properties, named purpose).

## 2026-08-19 — Bipolar knobs, global Advanced reset, one type hierarchy

- **Bipolar boost/cut knobs**: Tone Shape Low/Mid/High and the rail's
  Input/Output gain knobs grow their arc from the centre and follow the
  Visual EQ's signed palette — blue above 0 dB, amber below, neutral at rest
  (`Knob` `bipolar`; `--eq-boost` / `--eq-cut` tokens pinned to the TS
  constants by `Knob.bipolar.test.tsx`). Visual EQ nodes are one size.
- **Reset all** on the Advanced rail (Track and Album Master): one header
  action puts every non-managed control back to its first-open state
  (`resetToStandardManaged`), one undo step, behind a confirm dialog; style /
  intensity / loudness target / delivery format stay.
- **Insight review**: opening the INSIGHT disclosure acknowledges the analysis
  (the REVIEW pill disappears as it opens); clicking the pill opens it. The
  in-panel "Mark reviewed" / Unreviewed affordances are gone.
- **Type hierarchy**: the rail's three stacked density override layers
  collapsed into one tokenised block with four rungs (heading / control /
  value / subtext); deck section labels and Tone Shape knob titles sit on the
  same rungs as the rail; Preset Density uses the feel-control slider layout.
- **Visual EQ at any aspect**: the panel's viewBox width now follows its
  rendered aspect ratio (height fixed in user units), so labels, nodes and
  strokes are no longer smeared horizontally on wide decks (4K); the drag
  torture script normalises node x to the plot area accordingly. Rail dials
  54px; played waveform span softened ~25%; the 1360x740 flow layout clamps
  the deck dials so Intensity no longer runs under Tone Shape.
- **Album header fix**: at console sizes under 1700px the two preview toggles
  stack so Album Master's one-line badge row no longer runs under the
  Original/Mastered switch; the waveform card's Y is unchanged in both modes.

## 2026-08-18 — Premium design pass, blue/amber dynamic EQ, movable EQ bands

- **Desktop shell restyle** (`design/premium-pass`, merged): hairline seams,
  top-lit graphite surfaces, cobalt accent reserved for what is live, raised
  neutral segmented controls, gradient waveform with a lit played span,
  refined buttons/chips/selects/meters/overlays, one staggered console reveal.
- **Dynamic EQ redraw**: boost is blue above 0 dB, cut is amber below (two
  clipped copies of the same curve), hollow ring nodes coloured by role.
- **Landing redesign**: owner-supplied 4K console hero, app-matched tokens,
  timeline workflow, framed captures, real preset artwork, definition-list
  terms; every July claims test still pins the copy. Headline is now
  "Master your track in real time. Hear every move. Ship with proof."
- **EQ bands movable in frequency** (`feat/eq-variable-bands`): each of the
  seven bands' Hz is a setting (`MasteringSettings.eq_bands`), clamped by the
  engine to a per-band window; defaults equal the historical constants so
  presets, projects and byte-identity snapshots are unchanged. Node drag =
  gain + frequency in one mutation (one undo step); double-click resets both.
  Rust/TS goldens re-blessed; iPhone + Android bridges rebuilt and tested.

## 2026-07-08 — Export receipt rebuilt into the "Export Complete" card

Owner-approved premium slice (an explicit exception to the UI-polish freeze).
The Track Master export receipt (Advanced view) was rebuilt into the
"Export Complete" card design, frontend only, in eight small commits — one per
section. Everything is wired to data the app already has: nothing invented,
nothing hardcoded.

- **Track** — display name + the 13c metadata-diet identity line
  (duration · format · sample rate · channels).
- **File saved** — filename + full path with a copy-to-clipboard button
  alongside the existing reveal-in-file-manager action.
- **Mastering style** — the preset's own orb art (same PNGs as the Styles
  tiles) + its real label/blurb, beside a radial intensity dial showing the
  real percentage and the real intensity label (50% is "Moderate", not the
  mock's fictional "Aggressive"). `PRESET_OPTIONS` moved to
  `lib/preset-copy.ts` as the single source for that copy.
- **Results** — Integrated loudness / True peak / **Dynamic range** from
  measured render values; the old row was mislabelled "LRA" but the engine
  measures dynamic range, not EBU Loudness Range. Mastering Target chip = real
  delivery-profile name + target LUFS.
- **Quality check** — the receipt's honesty surface: source measurements with
  per-axis icons driven by the REAL export checks. A warned/critical export
  can never render as an all-green card; format-only checks (bit depth, sample
  rate) surface as their own honest rows. Logic in a pure, unit-tested helper
  (`lib/receipt-quality.ts`).
- **Audio format** — bit depth · sample rate · file type (channels omitted:
  the delivered channel count isn't measured on the receipt).
- **Footer** — export timestamp + real build stamp (version · git hash · build
  time) from the `build_info` command; no external link, no fabricated engine
  version.
- **Layout** — the mock's two-column premium card, responsive (collapses to one
  column on narrow windows), verified at 1920×1080 and 1360×740.

No Rust changes: the card is fed by props from the render site
(selectedTrack / selectedSettings / selectedAnalysis) rather than widening the
export-receipt payload.

## 2026-07-04 — Local diagnostics (log + save-a-report)

The first "product meets the world" slice from the blind-spot review: the
backend previously had no logging at all (two eprintln sites), so field
failures were invisible. Now: a rotating local log (~2 MiB cap; startup,
panics, decode/render/session failures, device loss — never hot paths), a
"Save diagnostics report" button in Help (one plain-text file: version/OS,
log tails, session summary), and the #1 support case made explainable —
a discarded autosaved session now logs WHY it was skipped. Privacy stance
unchanged and stated in the report itself: no telemetry, nothing leaves
the machine unless the user saves and shares the file.

## 2026-07-04 — Hardening follow-ups + iPhone store-readiness batch

Same-day continuation of the hardening push (branches
`harden/2026-07-04-loop-region-followup`, `feat/iphone-store-readiness`):

- **loop_region hostile-IPC fix.** The D5 "plausible" finding confirmed real:
  the audio thread never cleared an armed loop region on track switch — only a
  racing fire-and-forget frontend IPC message did. The clear now rides on the
  Play/Stop commands themselves (same-track O/M swaps and arm-then-play keep
  the region); policy pinned by three tests.
- **`.wf-overview` offset closed (ledger 11a → 9/10).** The margin half of the
  paired 30px offset proved visually inert; browser-preview A/B measured a
  bounding box identical to the fraction of a pixel. Only `.std-tile` stays
  parked (owner-eye).
- **iPhone store-readiness (Wave 8, keystore-free).**
  `ITSAppUsesNonExemptEncryption:false` declared; required-reason API audit
  clean against the existing privacy manifest; progress honesty (S8.2) and the
  stale-landing guard (S8.3b) closed as already-shipped with evidence; typed
  FFI error codes replace message sniffing (S8.3a — pinned on both sides of
  the wire, with `CommandError::with_context` preserving the error class
  through analyze aggregation); the silent adaptive-context fallback is
  structurally removed (live attach now fails like render); the untruthful
  Documents-folder flags dropped. Swift halves compile/run on the mac CI lane.
  Remaining owner-gated: Android signing (keystore), background-audio
  (decision), archive validation (Mac). **Note: CI has been billing-blocked
  since 2026-07-04 — every lane, including the first macOS run of the
  fingerprint tolerance goldens, needs a re-run once GitHub billing is fixed.**

## 2026-07-03/04 — Hostile-input hardening push + D5 follow-ups

A grill-driven hardening sweep (plan + owner decisions:
`docs/plans/2026-07-03-hardening-plan.md`) executed in ~50 small commits,
followed by two Codex-built feature slices reviewed/merged 2026-07-04.
**Five real bugs found and fixed**, each with a proving test:

- **RS-09 — limiter tail truncation.** Every export silently dropped its final
  ~3 ms and carried a ~3 ms silent lead-in; a chain flush now keeps output
  sample-aligned with the source.
- **Unloadable-session save.** A `1e39` in a `.ams.json` became `+inf` in an
  f32, re-serialized as `null`, and made every later save/autosave a file the
  app could never reopen (silent session loss). Loads clamp raw floats to
  f32-finite; saves verify read-back before renaming into place.
- **Never-overwrite finalize race.** Overlapping exports to the same name
  clobbered the earlier render at finalize; the writer now diverts to a
  `__{n}` sibling and reports the actual path.
- **True-peak ceiling breach.** High-crest material at hot delivery targets
  shipped up to +1.68 dBTP over the profile's −1 dBTP promise (limiter caps
  sample peaks; inter-sample peaks sailed through, and the landing only
  ceiling-bounded boosts). The landing now applies a level-only safety trim in
  both directions; 27-cell landing matrix pins the contract.
- **Hostile-decode panic.** A crafted 0 Hz WAV crashed symphonia itself; a
  panic boundary + rate validation + NaN/Inf sample sanitization now guard all
  decode entry points.

Also shipped: album promise proofs (loudness consistency, manifest
truthfulness, no-partial-output incl. pass-2/manifest failures, named hostile
errors); Override = full sound exemption end-to-end with honest receipts; the
album character system gated OFF pending owner listening; adaptive-ruin
property proofs (reduce-only/capped/floored, incl.
`intentional_brightness_is_never_buried`); the **preset fingerprint harness**
(safety bounds at intensity 0.5 AND 1.0, pairwise distinctness floor across
all 28 pairs, OS-independent tolerance golden, owner MD/CSV report); hostile
project-JSON + export-I/O batteries; orphaned render-tmp startup sweep; a
capture-endpoint security pass (finding: no backend exists yet — form pinned
safe-disabled, go-live checklist parked); dead-code tail (11b) and CSS
styling-debt batch (11a, 8/10, browser-verified); D5 runtime-abuse review
(33 abuse patterns verified clean). **Codex follow-ups:** export cancellation
(job registry, `cancel_render`, job-scoped progress, cancelled = no output)
and playback device-loss surfacing (ticker stall detector,
`playback:device-lost`, recovery banner). Owner-gated remainder: Wave-10
listening sittings (3-entry Spot-Listen Queue in the plan doc).

---

## 2026-06-23 — Repo-wide audit remediation (macOS-weighted)

Executed the 2026-06-23 audit plan
(`docs/reviews/2026-06-23-repo-wide-audit-macos-focus.md`), Batches A–H, in
small pushed commits with per-fix TDD and CI verification. All behavior-
preserving except the explicit Batch C bug fixes; no preset/DSP voicing changed.

- **Cross-platform goldens made arch/OS-independent (§1).** Replaced the per-OS
  exact-byte preset SHAs + the `deep_analysis` `[u32;16]` and `analysis` 6-band
  exact-equality goldens with a single reference compared within a tight
  tolerance (decimated `max_abs_delta < 1e-6` for the chain output; scale-aware
  value tolerance for the metrics). An Intel/x86_64 Mac now passes by
  construction — no per-OS SHA regen ever needed again. Real-time DSP untouched;
  confirmed green on macOS-arm64 CI and still fails on a synthetic drift.
- **Live-audition correctness (Batch C).** §3 `removeTrack` no longer leaks a
  stale playing/meter/loop state onto the auto-selected sibling; §4 a live
  delivery-profile/ceiling change now reaches the audition limiter (was clamping
  to the OLD ceiling until restart — broke "A/B matches export"); §5 an
  Album↔Track switch mid-audition re-pushes the live chain.
- **Stabilization tripwire tests (Batch A)** pinning the non-negotiables:
  adaptive-compressor gate OFF by default, Volume-Match export-level invariance,
  compressor-Off scope, VM-off default, and the wav write-primitive contract.
- **Wire-drift gate hardened (Batch B):** recurse into nested struct types and
  register the previously-ungated wire types (`ProjectState`, album render
  payloads, `ExportReport`/`QualityCheck`/`UserPreset`, device/waveform).
- **Small correctness (Batch D):** concurrent analysis-batch progress no longer
  dropped; "Export Anyway" honors the export re-entrancy guard; Android native-
  JSON Gson parses are crash-guarded.
- **Security hardening (Batch E):** the shared mobile facade now rejects `..`
  traversal on `output_dir`/`source_path` before `create_dir_all`/decode (closed
  a sandbox-escape on both bridges); desktop path contract pinned + Swift
  VolumeMatch finite-guard.
- **Doc drift (Batch G):** landing style names corrected to Universal/Clarity/
  Tape/Oomph; `ENGINE_REFERENCE.md` preset table + worked example regenerated
  from the shipped 85%-lean constants; the macOS-SHA open thread closed.
- **Dead-code delete (Batch H):** 3.2 MB of unreferenced landing PNGs + verified-
  dead Rust/FE/mobile symbols removed (4 list items were found genuinely used
  and kept).

## 2026-06-22 — Preset 85% lean + docs hygiene

- **Presets re-voiced to the "85% lean."** All 8 character presets
  (universal / clarity / tape / spatial / oomph / warmth / punch / loud) set to
  `baseline + 0.85·(research delta)`; `custom` left untouched. This backs off the
  earlier full-100% pass after listening. Windows byte-identity snapshots
  regenerated; Windows desktop build rebuilt and installed. (`659bea5`)
- **macOS verification handoff** added — `docs/HANDOFF_2026-06-22_MACOS_VERIFICATION.md`.
  The 7 macOS snapshot SHAs were initially Windows placeholders (`3d6818a`);
  real Apple Silicon SHAs landed in `cc03d56`, and the follow-up deep-analysis
  per-OS fixture bits landed in `88853dc`.
- **README** sharpened (local-first, "no black box" framing). (`8d2e20a`)
- **Docs hygiene pass**: 31 completed/superseded docs archived under
  `docs/archive/` with status banners; this ledger system (CHANGELOG /
  IDEAS_BACKLOG / OPEN_THREADS_AND_DECISIONS) added. (`24fcb07`)

## ~2026-06-18 → 06-22 — Public marketing landing page

- Shipped a public **landing page** (`src/LandingPage.tsx` / `.css`); the desktop
  binary routes a browser visit to it; **Vercel** deploy configured
  (`vercel.json`, `.vercelignore`); responsive verification lane
  (`npm run verify:landing`). Source-of-truth copy in `docs/landing-brief.md`.

## 2026-06-16 — Final review queue + album parity

- **Final repo-wide review implementation** complete — Waves A–E, slices #1–#20,
  all landed with commit SHAs.
  (`docs/archive/plans/2026-06-16-final-review-implementation-plan.md`)
- **Album channel-count parity** shipped: mixed mono/stereo resolution + above-
  stereo fold-down to stereo delivery, with delivery-profile parity tests.
- The three listening gates (manual listening, reference-retune, already-mastered
  matrix) were **deferred to Wave 10** (owner-gated) — see OPEN_THREADS.

## 2026-06-15 — Owner listening/UX triage

- Owner listening/UX triage (L1–L15) captured and largely executed on the
  mechanical-tail branch.
  (`docs/archive/LISTENING_FINDINGS_2026-06-15.md`)

## 2026-06-12 — Shippability planning + adaptive-compressor spec

- **Public-release planning**: master shippability audit (P0–P3 registry) +
  shippability roadmap (Waves 0–10) + desktop / iPhone / Android shippability
  plans. **Desktop-first v0.1.0** decision.
- **Adaptive Compressor MVP** spec written (per-band, reduce-only, gated rollout
  AC-1…AC-5). Plumbing (AC-1…AC-4) landed but the feature is **gated OFF** pending
  the owner ear-calibration session (AC-5).
  (`docs/plans/2026-06-12-adaptive-compressor-mvp-spec.md`)

## 2026-06-08 → 06-11 — Standard view + adaptive Tier-1 accepted

- **Standard view** shipped and stabilized (the default, simplified workflow:
  pick Style + Loudness + Intensity → Create Master, fixed 44.1 kHz / 24-bit
  WAV at −1 dBTP).
- **Adaptive DSP Tier-1** (reduce-only guardrails, one Adapt Strength dial,
  per-axis trim caps) accepted by owner listening (2026-06-11).
- **Refactor backlog** (19 items) executed in full (2026-06-09).
  (`docs/archive/reviews/2026-06-10-consolidated-refactor-backlog.md`)

## 2026-06-02 → 06-04 — Adaptive DSP Tier-1/Tier-2 build

- Tier-1 guardrails designed, reviewed, and merged; Tier-2 Phase-A (additive/
  neutral) landed and **Phase-B confidence gating built but OFF by default**,
  pending owner calibration.
- Deep-analysis (per-window scan) computed but **not yet wired into the sound**.

## 2026-05-27 → 05-29 — Release-candidate finish + reviews

- Track Master stabilization (import / analyze / audition / export), overwrite
  protection, already-mastered fixture matrix, and a stack of adversarial master
  reviews — all consolidated and actioned.
  (`docs/archive/RELEASE_EVIDENCE_2026-05-28.md`,
  `docs/archive/reviews/2026-05-29-master-review.md`)

---

### Still in flight (not shipped)

See **docs/OPEN_THREADS_AND_DECISIONS.md** for the live list. Headlines:
the AC-5 adaptive-compressor listening session + Phase-B gate flip, the three
Wave-10 listening signoffs, the PRODUCT.md S5.4 canon refresh
(mobile/album/adaptive wording), and mobile store-readiness.
