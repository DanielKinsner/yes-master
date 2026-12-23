# Current App Behavior

This document describes what the current program does now, not what older
handoffs planned.

## Application

- Tauri desktop app.
- React/TypeScript UI.
- Rust backend for decode, analysis, playback, DSP, render, export checks, and
  project/file operations.
- Product name shown to users: YES Master.
- Package/repo identity: `yes-master`.
- Supported minimum window size: **1360×740** (Q16, verified 2026-07-08;
  enforced by `tauri.conf.json` `minWidth`/`minHeight`). The app is usable on
  **1366×768** laptops — the Advanced desk tiles cleanly (sidebar / main / rail)
  with no horizontal scroll, and Standard keeps its preset tiles, intensity
  knob, and Create Master action fully visible. Only cosmetic bottom padding
  below the intensity knob compresses at the extreme floor (the clamp-sized
  Standard blocks reach their minimum and `overflow: hidden` trims the excess,
  no control is clipped). While "Measuring preview level…" shows, the level
  meter gives up the line's height; Create Master does not move. The dense Advanced view scrolls vertically on short
  viewports, as it already did at any height below ~1230 px.
- Track and Album share the Advanced rail's section widths and pinned Export
  position. Header metadata reserves the same height in both modes so the
  timeline does not move when the Album follow/override control appears.
  The Album Adapt Strength explanation appears on hover or keyboard
  focus within the rail's bounds. Controls scroll vertically when needed.
- Auto Width keeps the same track's last resolved slider position during a mode
  switch or settings update, until the backend returns its new value. Pending
  status is exposed to assistive technology and in the value's hover text;
  the retained display value never controls DSP or carries to another track.

## Track Master

Track Master supports:

- Importing local audio. Above-stereo sources (e.g. 5.1) fold down to stereo
  at decode (common 5.1 order, LFE excluded) so analysis, audition, and
  export all process the same stereo signal the chain masters; header probes
  and album records still report the file's real channel count.
- Source analysis publishes each completed result and backend profile immediately.
  One desktop analysis batch worker runs at a time; ready tracks can be selected
  and played while later tracks finish. The list shows the remaining count.
- A source file replaced on disk while its project is open (a fixed mix
  bounced over the same name) is read again without the user asking. Each
  analysis belongs to the file version it measured (path and modification
  time). The app asks the engine which songs changed when the window becomes
  active again, before a play, and before a Track export, a preview render
  and an Album export (after the save dialog). A changed song is analysed
  again as by Re-analyze, so its numbers, waveform and `REVIEW` badge are
  the new file's. Play on a paused song then loads the new file at the
  playhead and does not resume the old audio; a song playing at that moment
  switches to the new file at the same spot. A file that cannot be analysed
  (a bounce still being written) is not exported or played as Mastered; the
  analysis error is shown and the file is tried again when it next changes.
  The engine holds a second lock: Auto gain staging never applies an
  analysed level to another version of the file, and a Track render of a
  file that changed since its analysis analyses it again for that render.
  The song's length in the list is not re-read.
- Waveform display.
- Original/Mastered audition at the same playhead.
- Region selection and loop playback. Return to start sits beside Loop; Standard
  centers that single action below the time. It and Home seek to zero, preserve
  playing/paused state, and disarm looping while retaining the region. Finished
  playback stays paused. Track grips support pointer dragging with insertion
  feedback and edge scrolling, plus Up/Down keyboard ordering in all views.
  Selection and settings stay attached to track identity.
- Presets and intensity.
- Visual EQ/tone shaping.
- Volume Match for audition only; a cold measurement runs in the background.
- Preview LUFS matches whole-track export loudness. The LUFS target is an
  integrated target, not a momentary loudness cap. Since-play LUFS measures
  the current playback run; live peak is dBFS, separate from export true peak.
- When Preview LUFS is already requested, the selected ready track starts
  premeasurement automatically, including Standard. Measuring is truthful pending
  state; switching source/settings cancels obsolete work. Only the selected track
  is prepared. Preparation and live measurements share one heavy-worker permit.
- Export receipts report delivered decoded-audio loudness/peak/LRA. Album receipts expand
  to per-track delivered loudness, true peak, resolved target and ceiling.
  The continuous album file has its own measured peak and programme ceiling.
  Decoded lossy ceiling excesses remain visible advisories, including small misses;
  lossless FLAC/AIFF must preserve the protected PCM exactly. No automatic lossy
  headroom or extra corrective encode is applied. MP3 receipt readback preserves
  decoded samples above full scale; general MP3 import/playback remains separate.
  Target shortfalls are informational; warning-aware export remains advisory.
- Final-rate Track/rendered-preview and album per-track PCM receive qualified
  peak protection even without a loudness target or usable integrated loudness.
  Exact deterministic delivery samples are verified before writing. Peak readings
  include finite edges and a measured reconstruction uncertainty, with estimator
  version recorded in diagnostics; live dBFS meters remain a separate reading.
  Album export verifies the whole assembled programme before finalizing either
  form. A necessary boundary correction applies the same downward gain to all
  retained float tracks, preserving relative levels and exact component/album
  PCM parity. Each track keeps its own ceiling; the programme ceiling is the
  least restrictive resolved track ceiling. Device-rate audition remains tracked
  separately in the active mastering-quality implementation ledger.
- Delivery profile selection.
- Advanced controls. The Advanced rail carries a global **Reset all**
  (2026-08-19; it confirms first — a misclick must not wipe a tuning) that returns every non-managed control — gains, EQ gains and
  band positions, feel controls, compressor, adaptive strength — to its
  first-open state in one undo step; style, intensity, loudness target and
  delivery format are Standard-managed and stay. Signed-gain knobs (Tone
  Shape, input/output gain) are bipolar: blue above 0 dB, amber below,
  matching the Visual EQ.
- Explicit compressor modes.
- Per-band compressor detail.
- WAV (default) or MP3 mastering export, with the same chosen processing. MP3
  offers CBR 320 (default), 256, 192 and 128 kbps. Encoding choice never changes
  preset, Intensity or controls. Standard MP3 is 44.1 kHz; Advanced maps delivery
  rates in the 44.1 kHz family to 44.1 kHz, retains 32 kHz, and otherwise uses
  48 kHz. WAV retains the existing format controls. Both Track and Album support
  MP3; there is no separate conversion workflow. Lossy true-peak excursions are
  measured from the completed MP3 and reported, not hidden by measuring its input.
- Explicit save destination for export.
- Desktop candidate formats additionally include FLAC, AIFF, AAC / M4A,
  AAC (ADTS), and Ogg Vorbis in Track and Album. FLAC/AIFF use 16/24-bit
  integer PCM; a requested 32-bit float export is delivered as 24-bit and
  labeled accordingly. AAC targets 256 kbps by default (320/192/128 available);
  Vorbis uses VBR quality 6 (4/8 available). Lossy controls hide inapplicable
  PCM precision settings without discarding them. New lossy rates resolve to
  44.1 kHz for that family, otherwise 48 kHz. File extensions and receipt facts
  follow the captured export choice. ADTS priming/padding is disclosed.
  AIFF/AIF are accepted imports. WAV/MP3 and mobile scope stay as above.
- Warning-aware export review.
- Post-render export receipt/checks.
- Track and Album expose Export without a separate Tools/audit-WAV action.
  Live audition needs no preparatory render; users can export to check a file
  in another player. Internal offline verification remains available to tests.
- Baseline Settings and contextual Help dialogs.
- Visible Save/Open Project feedback.
- Live Master Out meters with plain Standard labels and technical Advanced
  labels/tooltips: live loudness is not the selected target, since-play LUFS is
  the current playback run, and peak is dBFS/peak behavior. Meters have
  real ballistics (2026-08-19): peaks fall at a controlled rate and a
  peak-hold pip marks the highest recent peak (red above −1 dBFS). The
  Advanced per-band compressor card shows live gain reduction per band
  while the master plays. The Original/Mastered flip and the played span of
  the waveform react visually to which source is audible; all such motion
  is presentation-only and respects `prefers-reduced-motion`.
- Returning from Advanced to Standard confirms first when the track carries
  Advanced edits **or** an Advanced-only style (Spatial / Warmth / Punch /
  Loud / custom — Standard has tiles for four styles only). The reset clears
  the edits and, for an Advanced-only style, lands on Universal at the same
  intensity and loudness; the dialog says so by name. (2026-08-19)
- A first-run guide in Standard view: subtle floating coachmarks that walk a
  new user to the Original→Mastered flip, then a send-off and one Advanced
  pointer. Dismissible, never blocking, persisted under
  `yes-master:first-run-guide`, resettable from Settings ("Show first-run
  tips again"). Entering Advanced or pre-flipping to Mastered ends it
  silently. Spec: `docs/superpowers/specs/2026-06-11-first-run-guide-design.md`.
- A first-launch welcome hero: when no track is loaded, the empty state
  shows the orb idling as the brand visual with the product promise and
  import CTA, plus **Try a demo track** (2026-08-19): the engine synthesises
  a short loop once into app-data and imports it, so a first-run user with
  nothing to drop still reaches the A/B. Never a wall — import and drag-drop
  always work; reduced motion gets a static glyph.
- Keyboard (2026-08-19): Space play/pause; ← / → seek 5 s (Shift 30 s); Home;
  **A** flips Original/Mastered; **L** toggles the loop (Advanced only);
  Ctrl/Cmd+Z/Y undo/redo; **?** opens the Shortcuts overlay. All yield to
  text entry; seek/A/L also yield to focused knobs, number fields, selects.
- Standard cards carry a per-card ↺ (Style → Universal, Intensity → 50%,
  Loudness → Low), disabled at the default (2026-08-19).
- An analysis orb: a particle point-cloud animates in the waveform slot
  while analysis runs and persists through the waveform decode, then
  morphs into the track's real waveform when peaks arrive. Presentation
  only — playback readiness never waits on it; any interaction cuts it;
  `prefers-reduced-motion` disables it. Spec:
  `docs/superpowers/specs/2026-06-11-analysis-orb-design.md`.
- Real analysis progress: the backend emits `analysis:progress` events at
  the actual analyzer phase boundaries (decode → dynamics → stereo field →
  tonal balance → deep scan), identified by batch and track,
  and the deep scan itself reports sub-progress (0.80→0.98) as its windows
  run. The UI's stage labels and bar track real work; queued tracks say
  Waiting to analyze with no invented timer progress. "Analyzing" is per track
  (2026-08-19): the header pill, Insight card and waveform slot reflect
  the selected track's own batch, not any batch anywhere.
- A clean Standard `Create Master` confirms itself: success card with file
  name, landed LUFS, and a Show file action. Invalid renders keep the
  prominent re-render alert; album receipts stay in their own flow.

Track Master Delivery Profile and Delivery Format are authoritative for Track
Master exports:

- Named profiles set their owned target LUFS, ceiling, bit depth, and sample
  rate together.
- For WAV, Custom Source keeps the source sample rate.
- Custom WAV format can request 44.1 kHz, 48 kHz, or 96 kHz.
- The rendered WAV, export receipt, and export checks report the effective
  rendered sample rate and bit depth.
- A requested/rendered sample-rate mismatch is treated as a technical integrity
  issue.

Album Master now honors an album-wide Delivery Format (sample rate + bit depth,
chosen on the Album panel; Auto = highest source rate / first-track bit depth).
It resamples each track to that single album rate and resolves one album-wide
channel count. Mixed mono/stereo albums render stereo, with mono tracks upmixed,
and sources above stereo fold down to stereo delivery. Mixed-rate and mixed
channel-count albums therefore render one continuous file instead of failing.

Album exports land in an `<AlbumTitle>/` subfolder of the chosen directory
(Q25 option ii): the per-track WAVs or MP3s, the continuous album, and `metadata/manifest.json`
stay together and never mix with a prior render. The title is sanitized for
filesystem safety and an empty title falls back to `Album`; an existing
subfolder is never overwritten (a fresh ` (2)` suffix is used instead).

New Track export suggestions use `Song_mastered.wav`; Album per-track files use
`01-Song_mastered.wav`, numbered in the final left-rail order. Existing outputs
are not renamed. MP3 uses the same names with `.mp3`. The continuous MP3 is
encoded once from lossless album assembly, preserving rail order, gaps and
overrides; it is never assembled from lossy track files. Temporary float WAVs
are private staging and are cleaned up. The Album receipt explains that the metadata folder contains
supporting export details, which are not needed to play or share the audio.

Album-layer sound shaping (owner decisions 2026-07-03 D7/D9):

- The album layer modulates per-track loudness via the user-chosen arc plus
  source compensation only. The character-inference system (per-track genre
  labels → extra loudness pulls and EQ/width/warmth/intensity biases) is
  built but **gated OFF by default** pending an owner listening session
  (`YES_MASTER_ALBUM_CHARACTER` env opt-in; `album.rs::ALBUM_CHARACTER`).
- A track marked **Override** gets full sound exemption: its own settings
  and its own loudness target render unmodified — no arc offset, no album
  bias — while the album delivery format (rate / depth / channels) still
  applies. The album manifest, render report, and Album panel receipt all
  mark overridden tracks ("Override: track N rendered with its own
  settings").

Mastered preview readiness timeouts surface recoverable user-facing guidance
instead of silent non-playback.

### Smart Match (Beta)

Smart Balance (automatic tone fixing) was dropped, and Smart Match (the user
picks a reference song) replaces it. What it is and its limits are in
`docs/PRODUCT.md`; the wording below is the plan's locked copy
(`docs/plans/2026-11-24-smart-match-execution-plan.md`).

- **Where.** Standard shows one row in the right column under Loudness.
  Under the invitation ("Pick a song you want this track to sit next to.")
  Standard adds, on its own line, "Matches tone. Loudness stays at your
  Loudness choice." (2026-12-08, owner-approved wording): the row sits in
  the Loudness step, and it matches tone only. The two lines are the row's
  existing two-line budget; after a pick the line names the tone moves
  itself and the note is not shown.
  Advanced keeps it out of the right rail (advanced layout plan, 2026-11-30):
  a header control in the Equalizer header, between the `EQUALIZER` label
  and the reset button, opens a popover that holds the same row, the six-band strip,
  the Match amount slider and the captions, and the Equalizer graph draws the
  gaps and corrections as bars.
- **The Advanced header control.** A sibling of the Auto gain staging head
  row (restyled after the owner's look, 2026-11-30): a flat button with no
  border at rest and the deck's control radius, the reset button's hover and
  focus treatment, a state dot, then `SMART MATCH` in the gain staging
  label's exact type with the same Beta tag. The dot is hollow without a
  reference, when switched off and in Album, the accent when on, the warm
  accent when the match is partial, and throbs while a pick is measured.
  With a reference, the name (shortened to fit) and the amount as a
  percentage follow in normal case, dimmer than the label. When the header
  is narrow it drops the Beta tag, then the name, then shortens the label to
  `MATCH`; the amount always stays. Disabled in Album. Its accessible name
  never changes with width: "Smart Match Beta" without a reference, "Smart
  Match, <full name>, <amount>%" with one. The result line is always its
  polite live status and its described-by text, and its tooltip on hover and
  keyboard focus, shown above the header so it never covers the plot (in
  Album the control's anchor takes focus, since the disabled button cannot).
- **The popover.** It opens on click and Enter (Space stays play/pause, as on
  every button) and closes on Escape, an outside click, or focus leaving it;
  Escape returns focus to the header control. Tab runs from the control
  into the popover and on to the control after it. It sits above the control
  inside the window and costs the console no height. Without a reference it
  is where `Choose reference…` lives. Only the header control's line is a
  live status, so a change is announced once whether the popover is open or
  not.
- **Choosing.** `Choose reference…` opens the audio file dialog. While the file
  is measured the line reads "Listening to your reference…" and the controls
  are busy. A pick that is measured switches Smart Match on at the current
  amount. A newer pick for the same song supersedes one still being
  measured; a pick on another song does not. A pick belongs to the song it
  was started for: it lands in that song's own Track settings even if Album
  is showing by then (never in the Album settings), and is dropped if the
  song was removed meanwhile. A pick also belongs to the project it was
  started in: if another project is opened, or a new one started, while
  the file is being chosen or measured, nothing is measured or applied
  there, even when the other project has a song with the same ID (two
  saved copies of one project). A refused or
  unreadable file keeps the previous reference, and the line says why
  ("That file can't be used as a reference: …") until the next pick, switch
  or removal.
- **The line.** It is built from the backend readout's numbers:
  - no reference: "Pick a song you want this track to sit next to.";
  - track not analysed yet: "Listening to your track…";
  - track analysed without a six-band profile: "Not enough audio to analyze
    this track.";
  - applied: `Matching "<name>": cleared 1.2 dB of mud, added 0.8 dB of air.`,
    naming up to three moves of 0.3 dB or more, largest first, with " Some
    bands moved as far as Smart Match allows. Check it by ear." added when a
    cap limited a band (a 4 dB cut or a 3 dB boost; wording since
    2026-12-11). In Standard, which always matches at the default amount,
    the sentence reads `Matching "<name>" at half strength: …` (2026-12-11);
  - the numbers are the moves the EQ made. With the EQ bands where the Style
    puts them that is the decided correction. With two bands dragged onto
    each other the EQ cannot deliver all of it (Mid dragged to 3 kHz
    delivers about 2.2 dB of a 4.0 dB midrange cut), and the line, the strip
    and the receipt then report what it delivered (2026-12-11; before, they
    named the decided number). Reporting only: the audio is the same;
  - nothing to move: `Already close to "<name>". Nothing to change.`;
  - switched off: `Match to "<name>" is off.`;
  - Match amount at 0: "Match amount is at 0, so Smart Match is idle.";
  - Album mode: "Smart Match applies to Track Master, not Album renders."

  While a fresh readout is on its way after an edit, the last numbers stay on
  screen, dimmed. Coming back from switched off, an amount of 0 or Album there
  are no numbers to keep: the line reads "Listening to your track…" until the
  fresh readout arrives.
- **Controls.** With a reference: the name (shortened past 60 characters, full
  name on hover and keyboard focus), an on/off switch, `Change…` and a remove
  button. Choosing, changing, switching, removing and each amount change are
  one undo step each.
- **The reference's loudness (2026-12-11).** When a reference is picked its
  integrated loudness is measured too, from the audio already decoded for
  the tone measurement, and kept with the reference as one number. Under
  the result line the row reads `Your reference: −8.3 LUFS` (one decimal, a
  real minus).
  - **Advanced** adds the button `Use reference loudness`: the song's
    loudness target becomes that figure, to one decimal and held inside the
    target's range (−24 to −6 LUFS, so a reference at −5.2 sets −6.0). It is
    the same edit as typing the number (the profile becomes Custom), one
    undo step, and the button is disabled once the target is there.
  - **Standard** shows the line without a button, and the Loudness choice
    nearest to the reference carries the mark `closest to your reference`,
    inside the choice beside its name; on a tie the quieter choice. The mark
    selects nothing and no choice changes size for it.
  - **Nothing sets a target by itself:** not picking a reference, not
    opening a project, not the switch. A song's loudness changes only when
    the button is pressed or a Loudness choice is picked.
  - **A reference from an earlier build has no loudness.** The line then
    reads `Your reference: — LUFS` with the button `Measure again`, which
    opens the file picker: picking the file once more measures it. The
    switch and the Match amount stay as they are.
  - A file the loudness meter cannot read (almost all silence) is still a
    reference; it has no loudness and offers `Measure again`.
  - Not shown without a reference or in Album. The chain never reads the
    number: a song renders the same samples with it and without it.
- **Reusing a reference (2026-12-11).** A reference is a name and a few
  numbers, so one that was measured once can be used again without its
  file.
  - **The menu.** `Choose reference…` and `Change…` open a small menu when
    there is something to offer: `Choose a file…` first (what the button
    did before), then `Recent` with up to five names, then `Use for every
    song`. With nothing to offer the button opens the file dialog directly,
    as before. The menu is the same in Standard and in Advanced's popover,
    opens under the button or above it, whichever is inside the window, and
    closes on a choice, Escape, Tab or a click elsewhere, with focus back on
    the button. The arrow keys move through it, Home and End jump, Enter and
    Space choose; none of those keys reaches the transport while it is open
    (Space does not play, the arrows do not seek).
  - **Recent references** are the last five picked and measured on this
    computer, newest first: the name, the tone numbers and the loudness. No
    path and no audio. They are kept in the app window's own storage,
    outside any project. Using one applies it at once, switched on, with no
    file dialog and no measuring, as one undo step. Picking or using a
    reference already on the list moves it to the top. A song is not offered
    the reference it already has. A damaged list reads as empty.
  - **Use for every song** shows on a song that has a reference when the
    project has other songs. It copies that reference to each other song's
    own settings: switched on there, as after a pick, with that song's own
    Match amount kept. Nothing else of any song changes, no loudness target
    included. It is one undo step for all the songs together. When any other
    song already has a reference it asks first, naming how many (`3 other
    songs already have a reference. Replace them with "<name>"?`, with
    `Cancel` and `Replace`); Cancel, Escape and a click beside the question
    change nothing, and in Advanced the popover stays open under it.
  - Track Master only: in Album the button is disabled, as before.
  - Nothing new is stored in a project. A copied reference is an ordinary
    reference on each song.
- **Standard at the minimum window.** At 1360×740 the line shows two lines and
  ends in an ellipsis when longer. The full line is on hover, read by screen
  readers, and shown unclamped in Advanced's popover. From 860 px tall it
  shows up to four lines.
- **Advanced strip.** Per band (Sub, Bass, Low mids, Mids, Presence, Air): the
  gap to the reference and the correction applied, with capped bands marked.
  A band whose boost was withheld because the track has almost nothing
  there (the "never boost what the track lacks" rule) carries a `*` in its
  Closed cell, and a note under the strip reads "* Not boosted: this track
  has almost nothing there." (2026-12-11; before, the band showed a gap and
  0.0 closed with no reason.) Two captions (three before 0.9.6):
  "Tone only, not loudness or width. The compressor and limiter come after,
  so a loud song can change less than shown." and "Graph: outline is the gap,
  solid bar is what was closed." The Match amount slider runs 0–100%
  (default 50%) and is disabled without a reference.
- **Bars on the Equalizer graph.** In the Advanced deck's compact graph only,
  under the curve and the nodes, never in the pointer's way. Per band,
  between the six-band meter's own edges (20, 80, 250, 800, 2500, 6500 Hz and
  min(Nyquist, 16 kHz)) and on the graph's ±12 dB scale: an outline from
  0 dB to the gap, and a solid bar from 0 dB to the correction; cuts amber,
  boosts blue. Outlines show whenever the track and the reference both have
  a profile and the song is not in Album; solid bars only while Smart Match
  is on; switched off, outlines only, dimmed. A bar beyond ±12 dB stops at
  the plot's edge; a capped band ends in an amber cap mark. A correction of
  0.05 dB or more is printed by its bar at 11 px, where it fits inside its
  band; the bar always shows. The numbers are the strip's.
- **Known limitation (G6).** The corrective EQ runs ahead of the compressor
  and limiter. On loud, heavily limited material the change measured on the
  finished master can be smaller than the move shown. The gate that checked
  the end-to-end change failed as written and was accepted with this
  documented limitation; nothing was retuned to hide it.
- **Persistence.** The reference (its name and six-band measurement, not the
  audio) is saved with the song in the project and the session. Presets never
  carry it.
- **Resets.** Tone reset (EQ and Intensity) leaves Smart Match alone. Reset
  all and the return to Standard keep the reference and its switch, and put
  a non-default Match amount back to 50%.
- **Receipt.** When the song has a reference, the Track export receipt shows
  the render's own line under Mastering style, for example
  `Smart Match: "<name>" at 50% · cleared 1.2 dB mud, added 0.8 dB air`, or
  `Smart Match: off` when the reference is kept but inactive. A song that
  never used Smart Match shows no line.
- **Signal chain readout.** When Smart Match borrows the Warmth or Air slot,
  the readout counts it as EQ and never shows the user's Warmth or Air as on.

### Auto Gain Staging (Beta)

What it is and its limits are in `docs/PRODUCT.md`; the wording below is the
plan's locked copy
(`docs/plans/2026-11-24-auto-gain-staging-execution-plan.md`).

- **Where.** Advanced only, in the deck's Loudness Target block under the
  loudness profile select, after a hairline (advanced layout plan,
  2026-11-30): a head row with the label `Auto gain staging`, a Beta tag and
  an on/off switch; while the switch is on, its line and two tabs under the
  visible heading "If it can't get this loud cleanly:", named `Stay clean`
  and `Push to target` (2026-12-11; they are the priorities `Clean` and
  `Reach target`, the names the engine, the receipt's stop phrases and the
  rest of this document keep). The heading and both names stay on one line
  each at every console size. The tabs are a radio group: one Tab stop on the chosen
  one, ← → ↑ ↓ choose the other and move focus with it, Space chooses the
  focused one and Enter and click still work; while focus is in the group,
  Space and the arrows never reach the transport (radios keep Space, the
  2026-08-25 carve-out). Off and in Album the block shows the head row alone: the
  line is not drawn but stays the polite live status and is the head row's
  tooltip on hover and keyboard focus (in Album the head row takes focus,
  since the disabled switch cannot). A click in the head row puts it away at
  once, with the pointer still on the switch, so the loudness number and the
  profile menu behind it are seen (owner, 2026-12-14: "Yes, hide on click";
  before, it stayed up over them until a click somewhere else). So does
  Enter on the switch; Space there is play/pause, as everywhere outside text
  fields, checkboxes and radios, and leaves the switch and the tooltip as
  they are. It comes back on the next arrival: the pointer leaving the row
  and returning, or focus leaving the head row and returning. The same in
  Album, where a click on the disabled switch lands on the head row. On, the line shows the whole lines the
  block has room for, at least one at every supported console size, and ends
  in an ellipsis when longer, with the full line in the same tooltip, so the
  deck never grows. At 1700 px wide and up, below 960 px tall (where the deck
  sits at its shortest), the block's `LOUDNESS TARGET` label and the loudness
  number share one header row, the number a size smaller, to make that line's
  room. Where the Equalizer has width to spare beyond a 280 px plot, the
  block widens to 240 px. Standard shows nothing new.
- **The compare-by-ear hint** (2026-12-08, owner-approved wording). While the
  switch is working (measuring, refining or a settled line) and
  `Preview LUFS` is off, a second line under the status line reads "To
  compare by ear, turn on Preview LUFS." (with it off, the switch-off
  version plays louder). It never takes a line the status line needs and
  never grows the deck: it is drawn when a whole line is left over, counted
  against a two-line status so it does not appear while measuring and then
  vanish. Measured: drawn at 1440x900, 1680x971, 1920x1020 and taller, and
  2560x1361; not at 1360x740, 1600x860, 1760x990, or 1920x1001 and shorter.
  Where it is not drawn it is in the row's tooltip, which then opens on
  pointing at or focusing the switch, and it describes the switch for
  assistive technology.
- **The line.** It is built from the backend's readout:
  - off: "Sets the level for this song automatically, so it is limited only
    as much as your loudness needs.";
  - resolving: "Measuring this song…" (with Clean, until the fast estimate
    plays; with Reach target, until the exact result lands);
  - while the Clean estimate plays and the exact result is pending
    (Slice 8): the estimate's line without its closing period, plus
    ` · refining…`, for example `Limiting up to 2.0 dB. Level in −3.3 dB ·
    limiter drive +1.4 dB · refining…`;
  - no limiting needed (the plain result comes first since 0.9.6): `No
    limiting needed. Level in −3.3 dB · limiter drive 0.0 dB.`;
  - limiting: `Limiting up to 3.1 dB. Level in +2.1 dB · limiter drive
    +4.5 dB.`;
  - stopped at the clean limit: `Reached −11.2 LUFS of −9.0. Going louder
    needs more than 6 dB of limiting.`;
  - stopped by the peak check (Reach target): `Reached −11.3 LUFS of −9.0.
    This song's peaks stop it going louder under your ceiling.`;
  - stopped short for neither reason (the search ran out of tries or of
    range; seen on 60-second clips and at −6 LUFS): `Reached −9.6 LUFS of
    −9.0. This is as close as auto gain staging gets on this song.`, when
    the delivered loudness is more than 0.25 LU under the target, the
    export's own "target not reached" allowance (2026-12-11). The export
    receipt adds the same reason sentence under its gain staging line;
  - no loudness target: "Choose a loudness target to use auto gain
    staging.";
  - no usable measurement: "Not enough audio to measure this track." This
    is also the line when the measurement for the current settings fails
    (the file moved, or would not decode); it is never left showing the
    previous settings' numbers, and the next settings change measures again;
  - Album mode (switch disabled): "Auto gain staging applies to Track
    Master, not Album renders."

  Numbers have one decimal place and a real minus sign.
- **Audition.** After a settings change, and when the switch is turned on,
  the chain keeps the gains it applies now, level in and limiter drive alike,
  until a verified result arrives; level in and the drive then change
  together (2026-12-08; before, level in applied at once, which stepped the
  level on the first switch-on of every song whose level in is not 0).
  Nothing rises on a value left over from different settings. The chain that
  plays while pending is the chain that was playing, so its preview level
  and Volume Match stay exactly as they were.
  - **Clean:** the preview worker then plays a fast estimate of the gains for
    these settings (Slice 8: the export's search on parallel chunks, with
    its final check emulated from the lowpass half of the qualified peak
    meter), which may raise the drive, and then the exact resolution. The
    estimate is the same on every computer: it cuts a song into chunks the
    same way whatever the core count (since 2026-12-08; before, it followed
    the number of free worker threads, by at most 0.23 dB of drive on the
    songs measured).
  - **The estimate's level** (2026-11-30). With `Preview LUFS` on, the
    estimate plays at once at the preview level it predicts for itself: the
    export's landing rule on its own lowpass peak reading, for these
    settings, and never a boost, so it is never louder than with
    `Preview LUFS` off. The worker then measures its chain's real preview
    level and applies it before the exact search starts: in the release
    build on the office PC about 4.5 s after the change on a 2-minute song,
    7.7–7.8 s on the 4-minute reference song and 16–18 s on a 7-minute song.
    On most songs the prediction was within 0.1 dB of the real level (867 of
    900 development cases). On bright material, where the export's final
    peak check reads a higher peak, the estimate can play up to about
    1.7 dB too loud until the real level is applied. With `Volume Match`
    on, the estimate is matched for its own chain from its first moment.
    With no preview level in use, none of this extra measurement runs.
  - The exact result replaces the estimate only when their drives differ by
    0.3 dB or more; otherwise nothing audible changes, the level included,
    and the line shows the exact numbers. In that case audition keeps
    playing the estimate's drive, less than 0.3 dB from the exact one, while
    the line shows the exact resolution: a narrow, audition-only exception
    to the line reporting the gains the chain used. Exports and receipts
    always use and report the exact gains. When the drives do differ, the
    level can move at settle along with the gains (on 8 of 900 development
    cases by 0.3 dB or more, at most 1.0 dB).
  - With `Preview LUFS` on, the exact numbers arrive later than without it,
    because the estimate's real level is measured first (about 9 s, 13 s
    and 34–43 s on the three songs above); the settled sound arrives about
    as before.
  - **Reach target has no fast estimate.** The drive holds or falls, and the
    line reads "Measuring this song…" until the exact result lands. With
    `Preview LUFS` on, that result is held until its own level has been
    measured, so the new gains and their level start playing together
    (since 2026-12-08; before, the gains played for a few seconds with only
    the attenuating part of the previous level). On
    bright material the export's final peak check can stop a Reach target
    search early, which a fast estimate cannot see, so an estimate could
    land well above the exact result; Clean cannot, because its drive never
    passes the clean limit.
  - Every change goes through the usual coefficient crossfade. Settings
    already resolved apply at once. Original/Mastered keeps the playhead,
    and Volume Match measures the chain audition plays. Exports never use
    the estimate.
- **Where the numbers come from.** For the loaded Mastered song, the line
  follows what the audio plays. Otherwise it comes from a background
  resolution of the selected song, which shares the preview worker's permit
  and the live chain's cache. Numbers that are already worked out are read
  from that cache at once, without waiting for the permit, also just after
  the song is selected. While the playing song is being measured (the line
  reads "Measuring this song…" or ends in ` · refining…`) no second request
  is made for it; once it has settled the numbers are fetched, so switching
  to Original shows them without a wait.
- **Standard and resets.** Switched on, it is an Advanced edit: entering
  Standard asks to reset it, and Reset all and the return to Standard turn
  it off. The Advanced Controls card's reset and the Equalizer's reset leave
  it alone. Switched off, it keeps the chosen priority.
- **Receipt.** When the song used the switch, the Track export receipt shows
  `Auto gain staging: off`, or the render's own line, for example
  `Auto gain staging: level in −3.3 dB · limiter drive 0.0 dB · limiting
  0.0 dB`, with ` · stopped at the clean limit` or ` · stopped by the peak
  check` appended when that applies. It sits directly under the Smart Match
  line. When the drive stopped short of the target, a second line gives the
  delivered loudness against it, for example `Reached −12.2 LUFS of −9.0.`
  A song whose settings never carried the switch shows no line.

## Project, Settings, And Help

- Save Project and Open Project use `.ams.json` project files.
- Save/Open success and cancelled dialogs surface calm visible feedback.
- Open Project restores state, selects a track when possible, and reports
  recovery issues that need user action.
- Settings covers current baseline app defaults and app info.
- Settings includes an Audio Output selector. System default is the fallback;
  choosing a named output stores the device name locally and reopens the
  playback stream so the next Original/Mastered audition uses that device.
- Help explains current Import/Analyze, Original vs Mastered, Volume Match vs
  Preview LUFS, Delivery Profile/Format, Export Review, and Save/Open behavior.
- Help also offers "Save diagnostics report": a plain-text file (app version,
  recent log tail, session summary) assembled locally and written to a
  user-chosen path. The app keeps a small rotating log (~2 MiB cap, error
  paths and lifecycle only) under app-data `logs/`; panics are captured
  there too. There is no telemetry — nothing leaves the machine unless the
  user saves the report and shares it themselves.

## Export Checks And Review

The backend checks rendered-output measurements for:

- True peak above critical/safe streaming thresholds.
- Loudness above very-loud territory.
- Dynamic range below the low-dynamic-range threshold.
- Bit depth below 16-bit.
- Non-finite LUFS metering.
- Already-compressed source combined with moderate/heavy preset compression.

Before an export receipt exists, the right rail derives preflight review rows
from current source analysis for true peak, loudness, and dynamic range. These
rows make already-hot or already-compressed sources visible before the user
treats export as a clean path.

The export button is warning-aware:

- No review rows: `Export Master`.
- Warning or critical review rows: `Export With Review`.
- First `Export With Review` click opens the review gate, a modal.
- `Adjust Settings` (and `Escape`, and the scrim) closes it and does not export.
- `Export Anyway` calls the existing export path.

Quality rows are advisory when the app can write a file. Technical failures
still stop export through the render/save path: invalid paths, cancelled save
dialogs, decode/render/write failures, or corrupt/non-finite render state.

### One owner per warning (U10)

Every warning, blocker, and advisory has exactly one owner and is presented
once. Where a second surface must restate a fact to be usable — a decision gate
needs to show what you are deciding about — that surface is **modal**, and the
surface behind it is made `inert`, so no user ever meets the same fact twice.

| Fact | Single owner | Location | Notes |
|---|---|---|---|
| Source analysis (loudness / dynamic range / spectrum / stereo / true peak) + Re-analyze | `SourceInsight` | Under the track title, `INSIGHT` disclosure | Structured rows from `sourceInsightRows`. Since 2026-08-18 the right rail carries no `SOURCE CHECK` card — the rail is configuration → processing → delivery → export. |
| "New analysis to review" (`REVIEW`) | `SourceInsight` | Insight row badge | An **unacknowledged analysis revision**, not a warning: keyed on `track_id + measured_at_iso` (`lib/source-insight.ts`), cleared the moment the Insight disclosure opens (clicking the badge also opens it — 2026-08-19), persisted in localStorage, returns after Re-analyze or a new source. Findings keep their own status regardless. |
| Export check rows (post-export) | `SourceInsight` | Insight disclosure, "Last export" group | Fed by the receipt's checks; the pre-export gate still derives its rows from the same analysis (`derivePreflightChecks` in RightRail). |
| Pre-export decision | `ExportReviewDialog` | Modal over the rail | Restates the warned rows **because** the rail is inert behind it; it is the decision point, not a second report. |
| Post-export result + quality rows | `ExportReceiptCard` | Modal | `aria-modal`, so it owns the checks while up. Rows built by `buildQualityRows`. |
| Standard hard-stop ("saved, but…") | `standardExportNotes().invalid` | Standard rail, `role="alert"` | Standard suppresses cosmetic warnings entirely. |
| Standard integrity note | `standardExportNotes().integrityNote` | Standard rail, inline | One tiny note, never a modal. |
| Album delivery advisories (upsampled / upmixed / folded / override) | `AlbumExportReceipt` | Sidebar receipt | One line each, one place. |
| Per-track album scan state (role, target, override, concern) | `SequenceRowFacts` | Sidebar track row | A chip's visible text plus its `.sr-only` expansion is **one** indicator rendered for two audiences, not a duplicate. |
| Follow/Override control + its explanation | `OverrideBanner` | Track workspace header | The control; the sidebar chip is the scan indicator. Distinct purposes, distinct locations. |
| Disabled-action reasons | the owning component | `title` + `aria-describedby` on the control | Computed once per action and reused for both, so the two cannot drift. |
| Recoverable errors | `formatUserError` | `Toast`, `tone="danger"` | One mapping, one surface. |

`src/App.warning-ownership.test.tsx` pins this table.

## Compressor Modes

The app has an explicit compressor mode field:

- `Preset`: current preset/density fallback behavior.
- `Manual`: user per-band values replace preset compression.
- `Off`: bypasses creative/preset compression only.

`Off` does not bypass the limiter, ceiling protection, LUFS landing, metering,
or export warnings.

Density Auto keeps its requested null value: the thumb shows 0.50 for named
presets and 0.00 for Custom. Adapt/source changes do not move that requested
thumb. Idle band readouts use backend-resolved compression after source guards;
their tooltips include resolved attack, release and makeup. Until a matching
source/settings/analysis response arrives, fallback values are labeled before
Adapt. This display never seeds Manual values: entering Manual retains the
existing requested preset/density defaults and explicit overrides. If a
low-dynamic-range source is loaded while `Preset` mode is active, the card gives
local guidance to compare compression Off by ear.

## Private Fixture And Reference Lanes

Private audio is local-only and ignored by git.

The already-mastered matrix runner measures preset/compressor cases against
private fixtures:

```powershell
cd src-tauri
cargo run --example private_fixture_matrix -- --manifest ..\private-audio-fixtures\manifest.json --output ..\test-output\private-fixture-matrix
```

The private reference tuning runner compares YES Master presets against external
reference masters:

```powershell
cd src-tauri
cargo run --example private_reference_tuning -- --references "..\tests for presets" --output ..\test-output\private-reference-tuning
```

Both lanes write ignored ledgers and rendered WAVs. Do not commit private audio,
rendered private masters, waveform images from private audio, or fixture-specific
ledgers.

Both lanes honor `YES_MASTER_CONFIDENCE_GATING`. Leave it unset for the default
release path; set it to `1` only when collecting Phase B confidence-gate evidence
against the same private fixtures/references.

## Reference Retune Snapshot

The 2026-05-26 reference retune preserved `-14 LUFS` delivery landing and
compressor-mode semantics. External references were hotter than YES Master
exports; that is expected for this slice.

Observed aggregate after the retune:

```text
universal  ref -10.53 LUFS, YES -14.00 LUFS, DR gap -0.31 LU, warnings dynamic_range_low|comp_density_on_compressed_source
clarity    ref -12.04 LUFS, YES -14.00 LUFS, DR gap -0.50 LU, warnings dynamic_range_low|comp_density_on_compressed_source
oomph      ref -11.87 LUFS, YES -14.00 LUFS, DR gap -1.10 LU, warnings dynamic_range_low|comp_density_on_compressed_source
tape       ref  -9.91 LUFS, YES -14.00 LUFS, DR gap -0.82 LU, warnings dynamic_range_low|comp_density_on_compressed_source
```

Oomph remains the least-matched preset and needs careful listening before any
further subjective retune.

## Current Gaps

1. Owner listening was **approved 2026-08-25** — automated tests still cannot
   approve taste, so any FUTURE sound change reopens a listening note. The one
   remaining sound gate is a final by-ear spot-check on the installed
   candidate (go/no-go §5).
2. The full private fixture matrix runner evidence is complete; the
   already-mastered listening matrix closed with the 2026-08-25 approval.
3. Preset retuning (Oomph included) is closed unless a new listening note
   opens it.
4. The already-integrated autoupdater has its end-to-end update proof on
   Windows (2026-12-03, public 0.9.2 to public 0.9.3); the Mac path still
   needs one.
   Its permanent key is configured. Paid Apple notarization and Windows
   Authenticode are post-beta trust upgrades; the $0 beta may ship ad-hoc /
   unsigned installers with explicit OS-warning guidance (D16, 2026-07-20).
   Store-style distribution remains deferred.
5. Cloud-placeholder sources (OneDrive Files-On-Demand, Dropbox online-only)
   are untested territory: a dehydrated file can stall decode/analysis for
   the duration of a network hydration, and no unit test can construct one
   without a cloud provider. Path SHAPES are pinned (UNC shares, verbatim
   `\\?\` paths, >260-char nesting — `src-tauri/tests/portability_paths.rs`);
   hydration BEHAVIOR awaits the owner's exploratory pass
   (docs/OWNER_SMOKE_TEST.html #13) and its notes.
6. Sessions store absolute source paths, so a `.ams.json` moved to another
   machine restores tracks whose sources are missing (honest per-track
   recovery errors, no crash). A "relink missing sources" affordance is
   backlog (IDEAS_BACKLOG), not built.
