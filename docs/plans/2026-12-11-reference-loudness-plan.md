# Show and offer the reference's loudness (follow-ups step 7a)

Short plan, written before the build as the owner asked. Decision:
2026-12-11, "Yes, go" to option A of item 7a in
[the decision brief](../reviews/2026-12-08-followups-decisions.md): show the
reference's loudness, and offer it.

## What it does

When you pick a Smart Match reference, the app already decodes the whole
file to read its tone. It now also reads its loudness from that same
decoded audio (integrated loudness, the LUFS figure the rest of the app
uses), and keeps that one number with the reference.

- **Advanced**, in the Smart Match card: a line **"Your reference: -8.3
  LUFS"** and a button **"Use reference loudness"**. The button sets this
  song's loudness target to that figure.
- **Standard**, in the Smart Match row: the same line. The Loudness choice
  nearest to the reference (Low -14, Medium -11, High -9) is marked
  **"closest to your reference"**.
- **Nothing changes until you press or pick.** Picking a reference still
  matches tone only. An export is exactly as today unless you chose the
  reference's loudness yourself.

## Rules

1. The loudness is measured once, when the file is picked, from the audio
   Smart Match already decodes. No second decode and no extra wait worth
   naming (one meter pass over audio already in memory).
2. It is stored with the reference as one optional number. The reference's
   tone numbers and name are unchanged.
3. "Use reference loudness" sets the song's target to the reference's
   loudness rounded to one decimal, held inside the range the target
   control allows. It is one undo step, like typing the number.
4. It never moves the target by itself: not on picking a reference, not on
   opening a project, not on switching Smart Match on or off.
5. It does not look at, or change, anything in the audio chain. A song
   without a reference renders bit-identically, as today; so does a song
   with one, until its target is changed by hand or by the button.
6. Album: Smart Match applies to Track Master only, so the line and the
   button are not shown there.
7. A reference picked before this build has no loudness. In its place the
   row offers **"Measure again"**, which opens the file picker: picking the
   file once more measures it. Nothing else about that reference changes
   unless a different file is picked.
8. The receipt and the tone match are untouched.

## How a project opens in other builds

The project file gains one optional field inside the stored reference.
Project files are read and written by the engine through typed records
that ignore fields they do not know (no strict mode on these records).

| A project saved by this build, opened in… | What happens |
| --- | --- |
| this build | Everything as saved. |
| **0.9.5** (has Smart Match, not this field) | Opens normally. The reference, its switch and amount, and the match itself are all there. The loudness number is ignored. If 0.9.5 then saves the project, the number is gone from the file; back in this build the row offers "Measure again". Nothing else is lost. |
| **0.9.4** and older (no smart features) | As today for any smart-feature project: it opens, and when that build saves, it drops the reference, the amount and the gain staging switch. Not made worse by this change. |

| A project saved by 0.9.5 or older, opened in this build | What happens |
| --- | --- |
| with a reference | Opens normally; the reference has no loudness, so the row offers "Measure again". |
| without one | Unchanged. |

A song's loudness target, once set by the button, is an ordinary target:
every build reads it the same way.

## What is built

- Engine: the reference measurement also returns the loudness; the
  reference record gains the optional field (`loudness_lufs`).
- App: the line and the button in the Advanced card; the line and the
  "closest to your reference" mark in Standard; "Measure again" for a
  reference without a loudness.
- The phone apps share the record's type. They have no Smart Match, so
  nothing shows there; their bridge checks are run because a shared type
  changed.

## Proof before it is called done

- Engine tests: the loudness is the meter's reading of the same decoded
  audio; a refused file still refuses; a stored reference without the field
  loads, and so does one with fields this build does not know.
- A song with a reference and no change of target renders the same bytes
  with and without the field (the field is not read by the chain).
- App tests for each line, the mark, the button's one action and "Measure
  again"; the shared-type drift checks; the headless lane, with the new
  lines' room checked at 1360x740; the phone bridge checks.

## Not in this step

Matching loudness automatically; anything in Album; a loudness for a
reference without picking its file again (the file is not kept, by design).

## As built (2026-12-11)

Built as planned. Details the plan left open, and one thing it did not
foresee:

- **The line for a reference with no loudness** reads `Your reference: —
  LUFS` beside the `Measure again` button. The dash is the app's mark for
  "no number" (the strip uses it); no new sentence was written.
- **"Measure again" keeps the switch** as it is, and the Match amount. An
  ordinary pick still starts switched on. So measuring an older reference
  changes nothing the user hears, even when a different file is picked
  while the match is off.
- **The button's target** is the loudness to one decimal, held inside the
  target's range of -24 to -6 LUFS. A reference at -5.2 LUFS sets -6.0; the
  line still shows -5.2. The button is disabled while the target is
  already there.
- **Standard's mark** sits inside the Loudness choice, beside its name. The
  choices are rows with free width, so nothing grows or moves when a
  reference is picked. On a tie (a reference exactly between two choices)
  the quieter choice is marked.
- **Not foreseen: a file the loudness meter cannot read.** A file that is
  almost all silence can pass the reference checks and still give the
  meter nothing to gate on. It is a reference with no loudness (and offers
  `Measure again`), never a nonsense number. Pinned by a test.
- **Room at 1360x740, measured in the browser:** Standard's loudness line
  ends 3 px inside the window with a two-line result above it, also with
  the `Measure again` button; the three Loudness choices keep their 39 px.
  The Advanced popover is 355 px tall and inside the window.
- **Caches.** A reference without a loudness is written exactly as before,
  so nothing already measured for existing songs is measured again after
  the update. Picking the file again changes the settings (as any pick
  does), so that song's preview is measured once more.
