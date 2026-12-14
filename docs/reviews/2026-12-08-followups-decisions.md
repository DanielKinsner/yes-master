# Follow-ups that need your call (2026-12-08)

> **Decided 2026-12-11.** Asked "go with option A on steps 6 and 7, and hold
> the sound questions until Codex's review lands?", the owner answered
> **"Yes, go"**. Step 6 is built at option A on every item
> ([running note](2026-12-08-followups.md), step 6); 7a is built at option
> A (running note, step 7a; plan
> `docs/plans/2026-12-11-reference-loudness-plan.md`); 7b is built at
> option A (running note, step 7b; plan
> `docs/plans/2026-12-11-reuse-a-reference-plan.md`); step 8 is held, the A
> options included.
>
> **Answered 2026-12-14.** The release session checked the branch at
> `04e6633` and put five items to the owner with a recommendation on each
> ("Go with my recommendation on all five?"). His answer: **"Yes, all
> five"**. (1) Step 1's reuse at export gets a content check before it
> lands. (2) The Auto gain staging pop-up shows on hover and keyboard focus
> only, not on the focus a mouse click leaves. (3) The 6a heading stays as
> built. (4) The 6e export note uses the tab names: "Push to target limited
> this song by up to 9.4 dB to get to -9.0 LUFS. Check it by ear. Stay
> clean stops at 6 dB." (5) The 7b menu and question words stay as
> written. All built ([running note](2026-12-08-followups.md), "After the
> release session's check"). Step 8 stays held.
>
> **One more answer, 2026-12-14.** Asked "Should the pop-up also drop away
> the moment you click the switch?", with the recommendation "Hide it on
> click. The moment you click the switch, the pop-up drops away and stays
> away until you move off and come back.", the owner answered **"Yes, hide
> on click"**. Built (running note, "Hide on click").

Steps 1 to 5 of the follow-ups are done and needed no decision
([running note](2026-12-08-followups.md)). **Nothing on this page is built.**
(True when written, 2026-12-08; see the note above.)
Each item has lettered options and my recommendation. A short answer per
item is enough ("6a B, 6b A, ...").

None of these needs a listening session to decide. Where a choice changes
the sound, the option list says so, and the proof would be measurement and
tests, as usual.

## Step 6: wording and small product items

These change words on screen or in the receipt. No audio changes.

### 6a. Auto gain staging: say what it does without hovering (`product-4`)

Today the one-sentence explanation is replaced by the numbers as soon as the
switch is on, and the two tabs (`Clean` / `Reach target`) have no visible
heading: "Loudness priority" is read by screen readers only.

- **A (my recommendation).** Give the tabs a visible heading in musician
  words: **"If it can't get this loud cleanly:"** with the tabs renamed
  **"Stay clean"** and **"Push to target"**. The receipt and docs keep the
  engineering names in brackets on first mention.
- **B.** Keep `Clean` / `Reach target`, add only the heading: **"If it can't
  get this loud cleanly:"**.
- **C.** Leave as is.

The block has a fixed height (the same constraint as the compare hint), so
the heading takes the place of nothing: it sits on the tabs' own line. I
would check it at 1360x740 before calling it done.

### 6b. Smart Match: a clearer "partial" notice (`product-5`)

Today, when a band has moved as far as Smart Match allows, the line ends:
"Your reference is very different from this track, so the match is partial."

- **A (my recommendation).** **"Some bands moved as far as Smart Match
  allows. Check it by ear."** (The limits are a 4 dB cut and a 3 dB boost
  per band; naming one figure in the line would be wrong for the other.)
- **B.** **"The match is partial: some bands hit Smart Match's limit (cut
  4 dB, boost 3 dB)."**
- **C.** Leave as is.

And in the band strip, a band whose boost the safety rule cancelled shows
"Gap 6.0, Closed 0.0" with no reason:

- **A (my recommendation).** Add under such a band: **"Not boosted: this
  track has almost nothing there."**
- **B.** Leave as is.

### 6c. Smart Match in Standard: say it is at half strength (`product-7`)

Standard uses a fixed 50%. With a reference from the same genre that moves
under 1 dB, so "nothing changed" is a likely first reaction.

- **A (my recommendation).** Words only. After a pick, the line in Standard
  gains **"at half strength"**: for example "Matched to "Song" at half
  strength: cleared 1.2 dB of mud." No new control.
- **B.** Three chips like Intensity: **Light / Half / Full** (25, 50, 100%).
  This is a new control in Standard and stores the choice with the song, so
  it is a feature, not wording. Full strength can move a band as far as the
  caps allow (a 4 dB cut, a 3 dB boost).
- **C.** Leave as is.

### 6d. When the search stops short and nothing says why (`V7`)

Seen on 60-second clips and at -6 LUFS only. The search ran out of tries or
reached the end of its range; the line shows the gains and the receipt shows
"Reached -9.6 LUFS of -9.0" with no reason.

- **A (my recommendation).** Add one reason sentence, as the two other stops
  already have: **"Reached -9.6 LUFS of -9.0. This is as close as auto gain
  staging gets on this song."**
- **B.** Leave as is (rare, and the numbers are shown).

### 6e. Heavy limiting on `Reach target` (`V13`)

`Reach target` can limit by much more than `Clean`'s 6 dB. The line shows
the figure, and the export warns only when the result is louder than
-8 LUFS.

- **A (my recommendation).** An advisory note on the export (not a block)
  when `Reach target` limited by more than 6 dB: **"Reach target limited
  this song by up to 9.4 dB to get to -9.0 LUFS. Check it by ear. Clean
  stops at 6 dB."** (Since 2026-12-14 the note uses the tab names: "Push to
  target limited… Stay clean stops at 6 dB.")
- **B.** The same note, and also in the Advanced line while auditioning.
- **C.** Leave as is: `Reach target` is the opt-in mode and the figure is on
  screen.

### 6f. Two EQ bands dragged onto each other (`V4`)

With Mid dragged to 3 kHz, or High-mid to 2 kHz, and a gap of about 6 dB or
more, the Smart Match line and receipt can say 4.0 dB while the EQ delivers
about 2.2 dB. The direction is always right, and default band positions are
exact.

- **A (my recommendation).** Report the move the EQ actually made. The
  number then matches the audio in every case. It changes numbers in the
  line and the receipt for those dragged-band cases only; no audio changes.
- **B.** Keep the numbers; add a sentence to the docs only.
- **C.** Leave as is.

## Step 7: two features

Each stores something new in a project, so nothing starts without your yes.

### 7a. Show the reference's loudness

One extra meter pass on audio that is already decoded when you pick a
reference; one number stored with the reference (its loudness in LUFS). A
project saved by the new build still opens in an older one; the older one
drops the number, as it drops the reference today.

- **A (my recommendation).** Show it, and offer it. Advanced: the Smart
  Match card reads **"Your reference: -8.3 LUFS"** with a button **"Use
  reference loudness"** that sets the song's target to it. Standard: the
  same line, and the nearest Loudness choice is marked **"closest to your
  reference"**. Nothing changes until you press or pick: an export is as
  today unless you choose it.
- **B.** Show it only (the line, no button, no mark).
- **C.** Not now.

Size: about a day including tests, the phone bridges (the reference type is
shared) and the screen checks. A reference picked before this has no
loudness; the line then offers "Measure again" by picking the file once
more.

### 7b. Reuse a reference

A reference is a name and six numbers, so reuse costs nothing; today an EP
means a file dialog per song.

- **A (my recommendation).** Both parts: a **"Use for every song"** action
  on a song's reference (copies it to the project's other songs; each can
  still be changed or removed), and the **last five references** offered
  under "Choose reference…". The recent list is kept on this computer, not
  in the project.
- **B.** "Use for every song" only (nothing new stored outside the project).
- **C.** Not now.

Size: about a day. "Use for every song" overwrites other songs' references,
so it asks first when any of them already has one.

## Step 8: sound questions

These change what a master sounds like. I am not asking you to listen to
anything to decide; where a number would help, I say what I would measure
first. What is on record today:

### 8a. Smart Match and the Style do not know about each other (`product-1`)

Smart Match measures "reference minus your raw mix" and closes half of that
gap; the Style's own EQ then goes on top. With a bass-heavy Style and a
bass-heavy reference the master can end up with more low end than the
reference. This was a recorded design choice (M14), not a bug. Not
measured: how far it overshoots on your songs with each Style.

- **A (my recommendation).** Say it: one line in the Advanced card and the
  docs, **"Your Style still applies on top of the match."** No sound change.
- **B.** Measure the gap against the predicted master instead. Reverses M14
  and changes every Smart Match result. I would first measure the size of
  the overshoot per Style on the songs we have, and bring you that table
  before any code.
- **C.** A cap: never let the Style push a matched band past the reference
  by more than a set amount. Also a sound change; same measurement first.

### 8b. Auto gain staging sets its level from the single loudest peak (`dsp-3`)

"Level in" puts the song's loudest peak at -1.9 dBTP, and `Clean`'s limit
is read from that same peak. One stray click can cost several dB of drive
and make `Clean` stop early. The evaluation never used unmastered band
mixes, the app's main input. The feature is off by default.

- **A (my recommendation).** Leave the sound alone while it is Beta and off
  by default; before it is ever on by default, run three to five real
  unmastered mixes (one with an isolated loud hit) through the existing
  measurement harness and bring you the numbers. I need the mixes from you:
  the unmastered folder was empty.
- **B.** Change the rule now to a robust reading (for example the level
  that 99.9% of short blocks stay under). Changes the sound of every song
  with the switch on, and needs your decision on plan items A5 and rule 2.
- **C.** Leave as is, no follow-up.

### 8c. A reference from another genre mostly hits the caps (`dsp-4`)

On record: in the committed cross-genre run, 20 of 25 pairs showed the
"partial" notice, with a median of four bands moved by 1 dB or more. A
second master of the same song matches well (0.4 to 1.0 dB moves, all in
the right direction).

- **A (my recommendation).** Wording now (6b above), no sound change.
  Smart Match is at its best with a reference of the same kind of music,
  and the notice should say when it is not.
- **B.** Scale the amount down when the reference is very different, so a
  far-off reference gives a gentle overall tilt instead of several capped
  bands. A sound change; I would bring the same 25 pairs before and after.
- **C.** Leave as is.

### 8d. The "air" move lands mostly above 12 kHz (`dsp-5`)

Minor, and the dB figures in the review are not verified.

- **A (my recommendation).** Measure first, then decide: where the air
  band's move lands on the three songs, as a small table. No code change
  until you have seen it.
- **B.** Leave as is.

## What I recommend, in one line

6a A, 6b A and A, 6c A, 6d A, 6e A, 6f A; 7a A, 7b A; 8a A, 8b A, 8c A,
8d A. Everything in step 6 and both features are ordinary builds with
tests. Step 8 at my recommendation changes no sound at all.
