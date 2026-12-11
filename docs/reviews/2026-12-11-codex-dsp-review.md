# Codex's DSP review of 0.9.5, checked and acted on (2026-12-11)

An adversarial review of the engine and the smart features by Codex, run on
the office Windows PC against `main` at `37fcbae` (the smart features and
their fix set, merged that day), with the public 0.9.4 tree and the
follow-up branch `7b454e2` beside it. Its report and the text evidence it
left are kept unchanged in
[`evidence/2026-12-11-codex-dsp-review/`](evidence/2026-12-11-codex-dsp-review/).
It recommended holding the 0.9.5 publication.
Not copied: its waveform page, the two sample tables behind it, the
probe sources (they name local folders) and the ZIP of the same files.

The release session read each finding against the code before acting. All
seven are real. The owner chose to fix four before 0.9.5 ("Yes, fix all
four"); three are listed.

## The findings

| # | Finding | Checked against the code | 0.9.5 |
| --- | --- | --- | --- |
| 1 | Mastered playback can go above full scale for a few milliseconds when cached gains swap in (auto gain staging switched off with `Preview LUFS` on; in public 0.9.4, a large input gain step). | Real. The chain a live edit installs inherits the prior chain's state and applied its gains after the limiter at once. | **Fixed** (`17acc5c`) |
| 2 | Press Play while the window-focus check is still analysing a new bounce: the old mix resumes. | Real. The Play's own check found nothing left to do, and the loaded state it had read predated the focus check. | **Fixed** (`1d920b8`) |
| 3 | Export with the save dialog open while the focus check finds the bounce: the receipt and the export checks describe the old mix. The album export plans from the old analyses the same way. | Real. The audio of a single song was right (the engine holds its own lock); the album plan is computed from those analyses. | **Fixed** (`1d920b8`) |
| 4 | Smart Match can cut a band it reports as boosted. | Real, in one kind of layout: two EQ bands dragged almost onto each other (Low Mid and Mid within about 100 Hz). Default positions are exact. It sharpens the known V4, which had recorded "the direction is always right". | Listed |
| 5 | A bounce of another length keeps the old duration, rate and channel count. | Real. The refresh never updated the song itself. | **Fixed** (`1d920b8`) |
| 6 | A replacement that keeps the file's old modification time is not noticed. | Real, and needs a tool that restores timestamps; a DAW bounce always advances it. | Listed |
| 7 | The whole-track tonal analysis drops the last partial window (up to 2.7 s at 48 kHz). | Real, and in every release so far. Changing it moves every song's analysis a little, so it is an owner decision. | Listed |

Codex also confirmed the follow-up branch's `c601b45` (the receipt's auto
gain staging line judged on the delivered file for lossy formats, F11). That
fix stays with the follow-ups.

## Finding 1: what the fix had to cover

Codex's write-up named one store of old-level audio: the limiter's
lookahead (3 ms). The regression test found a second, larger one: the
memory of the stages ahead of the limiter. With the first alone fixed, the
test still measured +15 to +25 dB over the steady level.

- **The limiter's lookahead.** Each frame inside it now leaves with the
  post-limiter gains (Volume Match, output gain, landing gain) it entered
  under. The chain keeps a ring of those gains in the limiter's ring order
  and reads it for one lookahead after it inherits another chain's state; a
  nested edit copies the ring.
- **Filter and follower memory.** The EQ and crossover filter states and the
  envelope followers hold audio at the prior level (the crossover's group
  delay alone holds about a millisecond at full level). On an input gain
  change the inherited memory is multiplied by the gain ratio, which is
  what those stages would hold had the new gain always applied.

A chain that never inherited another's state takes the unchanged direct
path. That is every offline render, so every export.

Test `a_gain_trade_across_the_limiter_stays_within_the_steady_levels`, through
the production Mastered route: 44.1, 48 and 96 kHz; a tone and a music-like
signal; input gain trades of 12 and 24 dB each way with the landing gain
holding the level; one edit and three in quick succession (48 cases).

| | Before | After |
| --- | ---: | ---: |
| Peak in the quarter second after the edit, over the two steady renders | up to +25 dB | at most +0.08 dB |
| Worst millisecond, tone | up to +25 dB | at most +0.08 dB |
| Worst millisecond, music-like | up to +18 dB | at most +1.3 dB |

The 1.3 dB is the inherited limiter not yet holding the gain reduction the
steady render carries from earlier hits; it stays under the ceiling. Either
half of the fix alone fails the test.

Not measured: real songs through the installed app, anything by ear, and a
physical output.

## Findings 2, 3 and 5: one cause

One changed-source check runs at a time. A caller that was already waiting
when another caller's check found the change (a Play pressed while the
focus check analysed, an export whose dialog was open) got an empty answer
from its own check, and what it had captured before waiting was from before
the change.

The checks now keep what they find outside React state: a version per song,
counted up at each change found, with the fresh analysis. Every load of a
song records the version it read. Play resumes only audio of the current
version. An export and an album take the analysis of a change found since
their click, whoever's check found it. The check also asks the engine for a
changed file's length, rate and channel count (the probe an import uses)
and updates the song in place; a loop region that ends past the new end is
dropped and the loop disarmed; a playhead past the new end starts the new
file from the beginning.

Eight new tests in the re-bounce group of
`src/hooks/useTrackMaster.integration.test.tsx`, each failing on the code
before the fix. Codex's three failing cases are among them, rewritten in
the file's style.

## Found by the hand test of the test build

The on-screen steps were run on the installed test build `3931e75` by
screen control, with two real files of different length and rate swapped
under one name. The fixes above held in the real window, including the one
thing no test can show: the window-focus signal arrives, and a click on
Play in the inactive window right after a swap plays the new file. Two
display slips of the same family turned up, fixed in `a2806de`:

- The export receipt showed the length the song had when Export was
  clicked. It now takes the song as the changed-source check left it.
- From a found bounce until the next Play the Auto gain staging line showed
  the old mix's level in and drive: the engine keeps the old audio loaded,
  and its live line won over the line for the file on disk. The live line
  now wins only while the loaded audio is the current version of the file.

In both, the audio played and the exported file were right.

## Listed, not in 0.9.5

- **Finding 4** goes with the follow-up wording item 6f (report the move the
  EQ made) and adds a question that item did not have: whether to refuse or
  reduce a move the fitted EQ reverses. That changes the sound in those
  layouts only.
- **Finding 6**: a content check beside the timestamp, most useful where a
  cached result is accepted at export (the follow-up branch's `perf-1`).
- **Finding 7**: a weighted last window or an even spread of windows,
  measured against the fixture corpus before any pinned value moves.

## Checked on the release commit

See the 2026-12-11 entry in `docs/OPEN_THREADS_AND_DECISIONS.md` and
[`evidence/2026-12-11-release-095/`](evidence/2026-12-11-release-095/).
