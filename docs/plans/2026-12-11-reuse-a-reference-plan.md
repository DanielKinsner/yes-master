# Reuse a reference (follow-ups step 7b)

Short plan, written before the build as the owner asked. Decision:
2026-12-11, "Yes, go" to option A of item 7b in
[the decision brief](../reviews/2026-12-08-followups-decisions.md): both
parts, "Use for every song" and the last five references.

## What it does

A reference is a name and a few numbers, so using it again costs nothing.
Today an EP means one file dialog per song.

- **Use for every song.** On a song that has a reference, one action copies
  that reference to every other song in the project. Each song keeps its
  own copy: it can still be changed, switched off or removed per song.
- **Recent references.** The last five references picked on this computer
  are offered when you press "Choose reference…" or "Change…". Picking one
  applies it at once: no file dialog and no measuring.

## Where it sits

"Choose reference…" and "Change…" open a small menu when there is
something to offer:

- **Choose a file…** (what the button does today);
- **Recent**, then up to five names;
- **Use for every song**, when the song has a reference and the project has
  other songs.

With nothing to offer (no recent references, and no other songs or no
reference yet) the button opens the file dialog directly, exactly as
today. The menu is the same in Standard and in Advanced's popover.

## Rules

1. **"Use for every song" asks first when it would replace something.** If
   any other song already has a reference, a question names how many and
   offers Replace and Cancel. With none to replace it just does it.
2. It copies the reference only (name, tone numbers and, when measured, its
   loudness). On each other song the match starts switched on, as after a
   pick, and that song's own Match amount is kept.
3. It is one undo step for all songs together.
4. It never touches a song's loudness target or anything else.
5. Track Master only. In Album the row is disabled, as today.
6. **The recent list** holds references, not files: the name, the tone
   numbers and the loudness. No path and no audio. It is kept on this
   computer, outside any project, newest first, five at most. Picking the
   same reference again moves it to the top instead of adding a copy.
7. A reference goes on the list when its file is picked and measured here.
   A reference that came in with a project made elsewhere is not added
   until it is picked or used from the menu.
8. A damaged or unreadable list is treated as empty. It is never an error.
9. A recent reference from an earlier build has no loudness; it then
   behaves like any older reference (the row offers "Measure again").

## How a project opens in other builds

**Nothing new is stored in a project.** A reference copied to other songs
is an ordinary reference on each of them, the same record a pick writes.
The recent list is not in the project at all.

| A project saved by this build, opened in… | What happens |
| --- | --- |
| this build | Everything as saved. |
| **0.9.5** | Opens normally. Every song has its reference, switch and amount. Only the loudness number from step 7a is skipped, as that step's plan says. |
| **0.9.4** and older (no smart features) | As today for any smart-feature project: it opens, and when that build saves, it drops the references. Not made worse by this change. |

A project from 0.9.5 or older opens here unchanged. The recent list of
another computer does not travel with a project.

## What is built

- App only. No engine change, no wire change, nothing new for the phone
  bridges.
- The recent list (browser storage of the app's own window, the same place
  the last export folder is remembered).
- The menu on the row's button, keyboard and screen reader included: arrow
  keys move, Enter or Space chooses, Escape closes and puts focus back on
  the button, and none of those keys reach the transport.
- The question before replacing other songs' references.

## Proof before it is called done

- Tests for the list (order, five at most, no duplicates, a damaged list),
  the menu (what it offers when, each item's action, keys), the question
  (asked only when something would be replaced; Cancel changes nothing),
  and the hook (every other song gets the reference in one undo step; the
  song's own amount is kept; nothing else changes).
- The headless lane: the menu inside the window in Standard at 1360x740 and
  in the Advanced popover, and no key from it reaching the transport.
- `npm test`, the type-check and the landing screenshot gate.
- Not needed, because no engine file changes: the fixture lanes, the
  export-identity harness and the phone bridge lanes.

## Not in this step

Clearing or editing the recent list; references shared between computers;
"use for every song" from Album mode; built-in references.

## As built (2026-12-14)

Built as planned, after `main` at 0.9.5 was merged into the branch.
Details the plan left open:

- **Working copy that the decision did not name.** The decision named "Use
  for every song" and "Choose reference…". The menu and the question
  needed a few more words, written plainly and listed here for the owner
  to change: `Choose a file…`, `Recent`, and the question `3 other songs
  already have a reference. Replace them with "<name>"?` (singular: `1
  other song already has a reference. Replace it with "<name>"?`) with
  `Cancel` and `Replace`.
- **A song is not offered the reference it already has.** So right after a
  first pick the list is empty for that song, and its button stays the
  plain button unless the project has other songs.
- **A recent reference keeps a loudness once it has one.** If the same
  reference is met again without a loudness (a project from an earlier
  build), the measured figure on the list is kept.
- **Where the menu opens.** Under the button when it fits, else above it.
  Measured at 1360x740 in Standard, where the row sits at the window's
  bottom edge: above the button, whole inside the window.
- **In Advanced the popover stays open** under the menu and under the
  question. Escape closes the menu, or cancels the question, and nothing
  else.
- **The undo step.** The copies are made back to back and fall inside the
  app's existing undo grouping, so one Undo takes them all back. An edit
  made less than a third of a second before it would be grouped with it,
  as with any two quick edits.
- **Focus after using a recent reference** from "Choose reference…" is not
  on a control: the button it was on is replaced by the reference's
  controls. The same happens today after a file pick. Not changed here.
