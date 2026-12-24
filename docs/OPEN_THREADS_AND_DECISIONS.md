# YES Master — Open Threads & Owner Decisions

> **2026-12-23 (December 24 UTC) — 0.9.6 is public and the site offers it.**
> Tag `yes-master-v0.9.6-manual-14`, built from `82143f1`, published
> 2026-12-24T05:45:10Z. Owner: "Publish when green" to "Publish 0.9.6 once
> GitHub's tests pass?", and "I think you should switch it as well" to
> "Switch the website to 0.9.6 after it's published?".
>
> - **CI on `82143f1`** (run 51477827580): all 11 jobs passed, the Windows
>   and macOS desktop lanes included, on the second attempt. On the first,
>   only the Android job failed: 14 tests could not download a package
>   (`MavenArtifactFetcher`, `IOException`). No Android file had changed
>   since that job last passed; the rerun was on the same commit.
> - **The release run** (51496273083, #14): green after three reruns of jobs
>   GitHub gave no Mac. 14 files; the 13 listed in `SHA256SUMS.txt` verified,
>   and all seven update entries verified against the key in
>   `tauri.conf.json` (a damaged copy is refused).
> - **Installed check, office PC.** The draft's Windows installer
>   (`4a133ab3…21a4`), silent install over the unsigned test build
>   `d1636ab`, opened once: the log reads `YES Master 0.9.6 (build 82143f1 ·
>   2026-12-24 05:07) starting`, then `update check: up to date`, with no
>   warnings or errors. The saved session came back; only its save time
>   changed. Backup: `session-2026-12-23-before-096-draft.json`. The owner's
>   pending look at that test build moves to 0.9.6.
> - **After publishing,** all 14 files were downloaded again without signing
>   in and match what was tested. For a few seconds the updater link
>   (`releases/latest/download/latest.json`) still returned 0.9.5's file from
>   a cache; it has returned 0.9.6's since.
> - **The site** (`f366681`): `RELEASE_TAG` and `RELEASE_METADATA` point at
>   the release; `betaEndsAt` stays 2027-01-19. `npm test` 1,367 passed; the
>   landing and app browser suites passed (105 checks). Production deployment
>   `dpl_3hrYLMaUSaWF2m5URm6bg1SLqW3Q`; `verify:landing-smoke` passed on
>   `https://www.yesdsp.com` and both download buttons serve the 0.9.6 files.
>   Rollback target: `dpl_6j8mwHcU5SyA41Re1hgHsaituByk` (the 0.9.5 site).
> - **Not checked:** any Mac build opened by hand, anything by ear, the
>   in-app update click from 0.9.5, the installer's own screens (silent
>   install), and the new screens clicked through in the installed build. The
>   owner has not said he has read the new wording.
> - **Next:** nothing is owed for 0.9.6. Step 8 (the sound questions) stays
>   held.

> **2026-12-23 — 0.9.6 on `main`: what is in it and what was checked before
> the release** (published since: the entry above).
> Owner: "Prep 0.9.6", to option (a) of that day's look at the project:
> "the finished follow-ups, the missing feature copy, the wording trims, and
> the faster MP3 export you already picked. Publishing stays your call."
> Then: "you can just merge the commits to main bro if youre confident."
> Merged by fast-forward from `claude/release-0.9.6`, with no pull request.
>
> - **In it, on top of `9c7939a`:** the MP3 quality change
>   ([#66](https://github.com/DanielKinsner/yes-master/pull/66), merged in);
>   version 0.9.6; both Beta features named in Help, the user and testing
>   guides, the README, the site's Advanced section (matrix S-15, S-16) and
>   the release notes; the Auto gain staging line with the plain result
>   first; two Smart Match captions instead of three (the G6 limitation
>   stays); new app captures. `CHANGELOG.md` has the list. The new sentences
>   are proposed wording: the owner has not said he has read them.
> - **Passed, office PC, on `98093c7`** (only documents changed before the merge):
>   the full engine tests with the private fixture lane, 967 passed, 0
>   failed, 61 ignored; `npm test`, 1,367 passed; the landing and app browser
>   suites, except the one screen below; export identity: nothing but the MP3
>   files differs from 0.9.5, and those equal the 2026-12-08 quality-2 record
>   ([evidence](reviews/evidence/2026-12-23-release-096/README.md)).
>   Earlier the same day, on the same Rust code: `cargo fmt --check` and
>   `cargo clippy --all-targets -- -D warnings`.
> - **Fixed after the merge, same day (owner: "Fix them").** Both were on
>   `main` before 0.9.6 too.
>   - **Create Master at the minimum window (1360x740).** While "Measuring
>     preview level…" showed, the button hung 14 px below the bottom edge.
>     The line takes its height from the level meter, and the meter's 112 px
>     floor had nothing left to give at that size. The floor is 80 px while
>     the line shows, and the button does not move. The browser check used
>     to see this only when its timing caught the line; it now asks every
>     time (3 of 3 runs failed on the old styles, 4 of 4 pass).
>   - **CI's "Dependency advisories".** `jsdom` is 31.3.0 (test-only; clears
>     the high `parse5` advisory; 27 to 29 cannot find an attribute value
>     containing "&"). Both phone lockfiles are on Tauri 2.12.7 and `tao`
>     0.37.3, like the desktop one (clears RUSTSEC-2026-0717). `npm audit`
>     reports 0 and `cargo audit` exits 0 on all three lockfiles. The
>     desktop lockfile did not change. Development now needs Node 22.22.2 or
>     24.15, or newer.
>   - **Found on the way: an iPhone test that failed at random.** One test
>     switches the shared Adaptive Compressor gate on while others compare
>     two renders. 13 of 45 full runs failed, 0 of 45 without that test.
>     They share a lock now: 60 of 60 pass. Test code only.
>   - **Checks:** `npm test`, 1,367 passed; the landing and app browser
>     suites, every screen on the first run; iPhone 46 passed, Android 26 passed and its ARM64 check.
>     No engine or desktop dependency file changed, so the engine lane above
>     still stands.
> - **Readability sweep, before publishing (owner: "You should fix the
>   creating for sure. If there's any other visual changes, you need to make
>   please do").** The launch film showed "Creating…" nearly invisible on
>   Create Master. Measured the painted contrast of every text run on 150
>   screens and fixed five things: that label (about 1.1:1; at least 4.5:1
>   now); Album's Flow amount slider (13 to 23 px long; its own line now) and
>   the flow name cut to "Ci…"; the idle compressor rows in Advanced (2.6:1
>   and 3.6:1); Advanced values touching the next label; the Smart Match name
>   touching its Beta badge near the minimum window. Each has a browser check
>   that failed on the old styles (`scripts/lib/readability-probe.mjs`).
>   Left as they are: controls dimmed because they are off, and white on the
>   brand blue (3.6 to 4.2:1). `npm test` 1,367 passed; the landing and app
>   browser suites passed (105 checks). Styles only: no engine file changed.
> - **The owner's word on the release:** "Publish when green" to "Publish
>   0.9.6 once GitHub's tests pass?", and "I think you should switch it as
>   well" for the site.
> - **CI on `ff1047a`** (run 51449087050): seven jobs passed. "Dependency
>   advisories" failed for the reason above. The Intel Mac encoder job was
>   cancelled ("not acquired by Runner": GitHub was short of Macs), so **the
>   Windows and macOS desktop lanes were skipped, not passed.** They passed
>   on `82143f1` (the entry above).
> - **Skipped:** the bright song `funk.wav`, in one engine test and in the
>   export comparison. The file is gone from `test-output` (see the
>   evidence note).
> - **What it changes in a master:** nothing except the MP3 encoder's
>   setting.

> **2026-12-14 — The smart-feature follow-ups are on `main` (`b8bba6f`).
> Not a release: no version change, no build published, no deployment.**
> `main` moved from `73a6b73` to `b8bba6f` by fast-forward on
> 2026-12-15T02:07:22Z
> ([#69](https://github.com/DanielKinsner/yes-master/pull/69), 47
> commits), on the owner's word: "yes merge on green." 0.9.5 stays the
> published version; this work ships with the next release.
>
> - **What is on `main` now:** steps 1 to 7 of the follow-ups (speed,
>   plainer words, the reference's loudness, reuse a reference) and the
>   one fix and two changes of 2026-12-14. The entry below has each step.
> - **The checks.** All 11 jobs of CI run 49425507756 passed on `b8bba6f`
>   (the Windows desktop job took 73 minutes: its build cache missed). The
>   release session's own runs on the office PC: on `4d15afe`, `cargo fmt`,
>   `cargo clippy --all-targets`, `cargo test` (965 passed), both phone
>   bridge lanes, `npm test` (1,359), export identity (987 values, 0
>   differences against the 0.9.5 release record) and `verify:headless`
>   (103 checks, on its second run: see "Open" below); on `b8bba6f`,
>   `npm test` (1,365), `verify:landing-assets` and `verify:headless` (103
>   checks, first run). No engine, bridge or dependency file differs
>   between the two commits. Taking out each half of the export fix
>   (`48e48f5`) made that half's new test fail.
> - **Test build on the office PC, for the owner's look (2026-12-14, 19:02
>   local; owner: "Go for it.").** Unsigned, built from `d1636ab` with
>   `npm run build:windows` on a clean tree, installer SHA-256
>   `c4926739…f860fc`, silent install over the published 0.9.5. Started
>   once and closed again: the log reads `YES Master 0.9.5 (build d1636ab ·
>   2026-12-14 19:01) starting`, the saved session came back (2 songs,
>   only its save time changed), "update check: up to date", no warnings
>   or errors. The build line in Help is the only thing that tells it from
>   the published 0.9.5. `session.json` backup:
>   `session-2026-12-14-before-followups-test-build.json`. To go back:
>   install 0.9.5 from the site. **The owner's look is pending**, about
>   five minutes, nothing by ear:
>   1. Help (`?`) reads `build d1636ab`.
>   2. Advanced, Auto gain staging off: the pointer on its switch shows the
>      pop-up; a click on the switch puts it away at once, pointer still
>      there; off the row and back, it shows again.
>   3. Auto gain staging on: the heading "If it can't get this loud
>      cleanly:" over the tabs `Stay clean` and `Push to target`.
>   4. Smart Match, "Choose reference…", pick a song: the row reads "Your
>      reference: … LUFS"; Advanced offers "Use reference loudness";
>      Standard marks one Loudness choice "closest to your reference".
>   5. "Change…" on that row opens a small menu: the file dialog first,
>      then recent references and "Use for every song".
> - **Not checked:** any Mac build beyond CI; the new screens in an
>   installed app beyond the one start above; anything by ear; the
>   pop-up's fallback for a web view without `:has()` (macOS 11). The
>   speed figures are the follow-up session's own measurements.
> - **Open, none blocking:** two one-off browser-lane failures, causes
>   unknown and not reproduced (the release session's: one scenario stayed
>   a blank page for 20 s, and 70 loads afterwards, 30 of them with every
>   core busy, had 0 failures; the follow-up session's: a tooltip not shown
>   within 3 s); the landing captures do not repeat run to run on the
>   office PC, and the capture script does not wait for album analysis;
>   `.smart-match-switch:disabled` now also ignores the pointer (no visible
>   effect found); after a new mix is written over a file with its date
>   kept, audition can still show and play the old mix's numbers until a
>   re-analysis (the export is right).
> - **Held, as before:** step 8 (the sound questions), Codex's findings 4,
>   6 beyond the export guard and 7, playback on a saturated machine, and
>   the MP3 quality change
>   ([#66](https://github.com/DanielKinsner/yes-master/pull/66), draft,
>   conflicting).

> **2026-12-14 — Follow-ups after the 0.9.5 line: resumed on the owner's
> word of 2026-12-11 ("yes you can restart on it."); `main` at `73a6b73`
> (0.9.5 published) is merged in (`5c1e616`). Steps 1 to 7 are done (6, 7a
> and 7b at option A, as decided), and so are the one fix and two changes
> the owner approved on 2026-12-14 ("Yes, all five"); step 8 is held. On
> `main` since 2026-12-14 (`b8bba6f`, the entry above).** Asked "go with option A on steps 6 and 7,
> and hold the sound questions until Codex's review lands?", the owner
> answered "Yes, go". The work was paused on the evening of 2026-12-08
> (owner: "Let's do your recommendation bro. The follow ups can resume if
> I'm good to go after my office day. It depends on video editing usage.").
> Still left: step 4 (the re-time), step 7, step 8 once a decision is
> relayed, and housekeeping (two unused leftovers the review named,
> `MasteringChain::apply_limiter_drive` and the `.ags-controls` CSS rule,
> are still in; the research tools are not yet behind a cargo feature; the
> one version-aware analysis resolver is not written). Owner: "go with A but lets follow up
> immediately with everything else." The 0.9.5 line is on `main` since
> 2026-12-11 (`37fcbae`, pull request #67, merged after the owner's hand
> test of build `71e4b1f`: "i hand tested it and everything is smooth and
> sounds great"); these sit after it on `claude/loving-raman-8a1bf0`, each
> step as its own commits ([running note](reviews/2026-12-08-followups.md)).
> No step changes the sound. Steps 1 to 5 change no wording; step 6 changes
> wording and, in one unusual case, the numbers Smart Match reports.
>
> - **Step 1, speed part 1 (`perf-1`, `perf-2`): done** (`d3c188c`,
>   `dfca0a8`). With Auto gain staging on, an export takes the gains
>   audition already resolved for the same file version and settings, and
>   the normal renderer: about 4.7 s down to 2.9 s on a 4-minute song, the
>   same as with the switch off. After an edit the same level is no longer
>   measured two or three times (about 1.2 to 1.8 s of whole-song work
>   saved). Same bytes, pinned by new tests; export identity with both
>   features off: 987 fields, 0 differences.
> - **Step 2, speed part 2 (`perf-5`, `perf-3`, `rob-1`): done** (`28b6427`,
>   `2537066` engine; `e7a0456` app). The one "render slot" for heavy
>   background jobs. The Advanced line reads numbers that are already
>   worked out without queueing for the slot (0.8 to 1.3 s behind another
>   job before, 0.00 s now, also just after a song is selected); it no
>   longer sends its own request while the live chain is working on the
>   song; the worker hands the slot back before it reports "finished". No
>   sound or file changes: export identity 987 fields, 0 differences; lanes
>   937 passed each; `npm test` 1282; headless passed. Not timed end to end
>   in the installed app.
> - **The 0.9.5 line's new head `37fcbae` is merged in** (`b69c7df`): a
>   merge, not a rebase, so the pushed follow-up commits and the commit ids
>   their evidence is bound to stay as they are.
> - **Step 3, speed part 3 (`perf-4`): done** (`807e17b`; demo engine
>   rebuilt in `edb3ea5`). The exact search behind ` · refining…`, which an
>   export also runs when nothing is worked out yet, does its set-up on
>   more than one core, and a `Reach target` search keeps the pass it will
>   deliver instead of rendering it twice. About half a second off a
>   4.1-second search on a 4-minute song (the review guessed 1 s); the
>   bright test song on `Reach target` exports in about 9.5 to 10 s, not
>   12.5 s. Bit-identical, pinned by new tests; export identity 987 fields,
>   0 differences; lanes 943 passed each. Timed on a shared, busy PC: the
>   figures are "about", and one case is re-taken in step 4.
> - **Step 5, three small truth fixes: done** (`c601b45`, `a706508`,
>   `eb75e24`). F11: a lossy export's "Reached … LUFS of …" line is decided
>   from the delivered file's loudness, like the "target not reached" note,
>   so the two cannot disagree. F09: the fast estimate no longer depends on
>   the core count; measured before the fix on three real songs at three
>   targets, its drive was identical at every worker budget in eight cases
>   of nine and ranged over 0.23 dB in the ninth, so it could not move by
>   an audible amount; it now cuts a song the same way on every machine and
>   this PC's answer is unchanged. The settle: with `Preview LUFS` on, an
>   exact result nothing has been playing (`Reach target`) arrives together
>   with its own measured level instead of a few seconds before it. No
>   exported file changes: export identity 987 fields, 0 differences; lanes
>   948 passed each.
> - **Step 4, the re-time (`perf-6`): done 2026-12-14** on `ce71a2b`, with
>   one caveat: Premiere was open on the PC, so every figure is "about".
>   Pinned to 4 cores an export takes about 6.5 s where this PC takes 4,
>   the estimate after an edit is heard after 3 to 4 s (here about 1), and
>   the exact numbers settle in 16 to 27 s (here 8 to 15). The bright test
>   song on `Push to target` is the bad case: a 29 s cold export on 4
>   cores. Step 1's reuse holds on every machine (an export after
>   listening costs the same as with the switch off). Tables:
>   `reviews/evidence/2026-12-08-followups/retime-ce71a2b.md`. Step 3's
>   "about 2 seconds" for a `Push to target` export is not settled by this
>   run; worth one more on an idle PC.
> - **Step 6, the six wording items: done** (`7dd6b9e`, `f62de90`,
>   `2a1137b`), at option A on every item of
>   [the decision brief](reviews/2026-12-08-followups-decisions.md). The
>   gain staging tabs have a visible heading and read `Stay clean` and
>   `Push to target`; a search that stops short says so; a `Reach target`
>   export that limited by more than 6 dB carries an advisory note; Smart
>   Match's partial notice is plainer, a withheld boost is marked, Standard
>   says "at half strength"; and the Smart Match numbers are the move the
>   EQ made (they differ from the decided move only with two EQ bands
>   dragged onto each other: Mid at 3 kHz delivers 2.24 dB of a 4.0 dB
>   cut). No audio changes: export identity 987 fields, 0 differences;
>   lanes 952 passed each; both phone bridge lanes pass; `npm test` 1293;
>   headless 100 checks; 17 of 17 fault checks caught.
> - **After the release session's check of `04e6633` (2026-12-14): one
>   fix and two changes, done** (`48e48f5`, `9a9f017`, `7f39aef`). The
>   owner's answer to its five items: "Yes, all five". (1) An export takes
>   audition's gains only when its decoded audio is the audio they were
>   worked out on; a new mix written over the file with its date kept was
>   exported with the old mix's gains (step 1's reuse; never released).
>   (2) The Auto gain staging pop-up shows on hover and keyboard focus
>   only, and (asked again, the owner: "Yes, hide on click"; `e1d81df`) a
>   click puts it away at once, with the pointer still on the switch; it
>   comes back when the pointer or focus leaves and returns. Enter on the
>   switch does the same; Space there stays play/pause. (3) The 6a heading stays
>   as built. (4) The export note uses the tab names. (5) The 7b words stay
>   as written. Export identity 987 values, 0 differences; both fixture
>   lanes 965 passed; both phone bridge lanes pass; `npm test` 1,359;
>   headless 103 checks. Then (`1ed8615`) a headless scenario that throws
>   reports what the page did, after one blank-page failure on the release
>   session's run that the lane could not explain; `npm test` 1,365.
> - **Two owner questions from step 6: answered 2026-12-14** (the heading
>   stays; the note uses the tab names; see the entry above). As written
>   on 2026-12-11:
>   (1) The heading is on its own line above the tabs, not on the tabs'
>   line (it does not fit there), and in the deck's shortest wide windows
>   (1760x820, 1920x820) it gives way to the status line. My
>   recommendation: keep. (2) The approved export note names the tabs by
>   their old names ("Reach target limited… Clean stops at 6 dB") while
>   the tabs now read `Push to target` and `Stay clean`. My
>   recommendation: change the note to the tab names; not done, because
>   that is a sentence the owner has not seen. Options are in the running
>   note, step 6.
> - **Step 7a, the reference's loudness: done** (`ca52e9f`, `03fea42`), at
>   option A, after its short plan
>   ([reference loudness](plans/2026-12-11-reference-loudness-plan.md),
>   which has the table for opening a new project in 0.9.5 and 0.9.4).
>   Picking a reference measures its loudness too; the row reads "Your
>   reference: −8.3 LUFS"; Advanced has "Use reference loudness", Standard
>   marks the nearest Loudness choice; older references offer "Measure
>   again". Nothing sets a target by itself and the chain never reads the
>   number (same samples with and without it, pinned). Engine suite 958
>   passed; `npm test` 1319; headless 100 checks; 19 of 19 fault checks
>   caught.
> - **`main` at 0.9.5 merged in** (`a822c36`, 2026-12-14; a merge, not a
>   rebase). The one conflict in code was the Auto gain staging live line
>   in the app's main hook: defined once, where this branch's step 2 had
>   moved it, with `main`'s condition (the loaded audio must be the
>   current version of the file). `dsp.rs` merged without a conflict as
>   the plain sum of both sides. Captures and demo engine re-made from the
>   merged tree. On the merged tree: export identity 987 fields, 0
>   differences (also against `main`'s own 0.9.5 record); engine suite and
>   both fixture lanes pass; both phone bridge lanes pass; `npm test` and
>   the headless lane pass.
> - **Codex's finding 4** (Smart Match can cut a band it reports as
>   boosted, with two EQ bands dragged almost onto each other): step 6f
>   already reports the delivered move there, pinned by `07d493c`. Whether
>   to refuse or reduce such a move changes the sound and waits with step
>   8.
> - **Step 7b, reuse a reference: done** (`fbe64c2`), at option A, after
>   its short plan
>   ([reuse a reference](plans/2026-12-11-reuse-a-reference-plan.md)).
>   "Choose reference…" and "Change…" open a menu with the last five
>   references picked on this computer and "Use for every song", which
>   asks before replacing a reference another song has. App only; nothing
>   new in a project file. The menu's and the question's working copy
>   ("Choose a file…", "Recent", the question, "Cancel", "Replace") is the
>   owner's to change.
> - **On this branch's list since 2026-12-14, not started:** the rest of
>   Codex's finding 6 (the app does not notice a replacement that keeps
>   its timestamp, so audition can keep the old mix's numbers; the
>   export's part is fixed) and finding 7 (the tone analysis
>   drops the last partial window); playback stutter under full CPU load
>   (audio thread priority); the old audio prepared once more after a
>   found bounce; the INSIGHT badge reading NEW where the hand-test note
>   says REVIEW; the landing page's Album screenshot depends on timing
>   (the published one shows "1 track left to analyze").
> - **Step 8, the sound questions: held,** the A options included, until
>   the owner's decision is relayed. Reason given: a Codex review of the
>   DSP code is under way and "we might have changes".

> **2026-12-14 — YES Master 0.9.5 is published and the site offers it.**
>
> - **The merge.** Pull request #68's checks were all green on `a9c80c5`
>   the evening of 2026-12-11. Nothing wakes the release session when a
>   pull request's checks pass and the app restarted that night, so the
>   merge the owner had approved ("Yes, merge on green"; "meh you can just
>   merge it to main when the build is green.") waited until he asked on
>   2026-12-14. Merged then by fast-forward: `main` was `a9c80c5`.
> - **The owner's word.** Asked "Publish 0.9.5 and update the site as soon
>   as the draft passes my checks?" (the alternative: wait for his
>   listening check of the playback fix), he answered **"Yes, publish it"**.
> - **The release run** (`49342666255`, #13) from `main`. GitHub gave the
>   Mac build no machine twice ("not acquired by Runner", with its own
>   capacity note); the third attempt passed every job, the audit of the
>   complete draft included. 14 files; the 13 listed in `SHA256SUMS.txt`
>   all verified after download.
> - **Installed check, office PC.** The draft's Windows installer
>   (`42fab129…20f1`), silent install over the unsigned test build: the
>   log reads `YES Master 0.9.5 (build a9c80c5 · 2026-12-14 17:48)
>   starting`, then `update check: up to date`; the saved session was
>   untouched. The screen-driven hand test of 2026-12-11 was on the test
>   build `3931e75`; the two display fixes after it (`a2806de`) are covered
>   by tests, not by a screen check of this build.
> - **Published** 2026-12-14T18:34:34Z as `yes-master-v0.9.5-manual-13`
>   (release `482060314`), marked latest. Downloaded again without signing
>   in: `latest.json`, the Windows installer and the Mac disk image match
>   `SHA256SUMS.txt`, and the updater feed
>   (`releases/latest/download/latest.json`) says 0.9.5.
> - **The site** (`0f9fb10`): `RELEASE_TAG` and `RELEASE_METADATA` point at
>   the release (sizes and digests as published). `npm test` 1,288 passed,
>   `npm run verify:headless` passed (landing suite, 100 app checks).
>   Production deployment `dpl_6j8mwHcU5SyA41Re1hgHsaituByk` from that
>   commit; `npm run verify:landing-smoke -- https://www.yesdsp.com`
>   passed, and the live scripts name only the 0.9.5 tag and files.
>   Rollback target: `dpl_2WUpSA1H7BXzEN4FnUe7HB9CbtXA` (the 0.9.4 site).
> - **Not checked:** the playback fix by ear (the owner chose to publish
>   without his listening check; measured only); nobody has opened the Mac
>   build; the in-app update from 0.9.4 to 0.9.5 was not watched (the
>   office PC went from a test build to this one). CI on `main` at
>   `a9c80c5` shows red because GitHub cancelled four Mac jobs for lack of
>   machines while the release run held them; the same commit passed all 11
>   checks on the pull request. CI on `0f9fb10` was running when this was
>   written.
> - **Still open:** the follow-ups on `claude/loving-raman-8a1bf0` (steps 6
>   and 7 approved at option A; step 8 held; its finished steps not yet
>   checked by the release session), Codex's findings 4, 6 and 7, playback
>   on a saturated machine, and the MP3 quality change (pull request #66,
>   draft, conflicting).

> **2026-12-11 — The smart features are on `main`; Codex's DSP review held
> 0.9.5 for four fixes, which are on a branch with version 0.9.5. Not
> merged, no release, no deployment.**
>
> - **The merge.** Pull request #67 (the smart features and their fix set)
>   was merged by fast-forward: `main` is `37fcbae`, the commit all 11
>   checks passed on. The owner that day: "i hand tested it and everything
>   is smooth and sounds great". His word for the merge was the earlier
>   "Yes, merge both". **Correction, found the same afternoon:** the office
>   PC's app log shows the installed fix-set build `71e4b1f` was never
>   started (the app had last run on 2026-12-08 at 10:28, on the earlier
>   test build `926442c`), so that report was not of the fix-set build. The
>   fix set's hand test was run on the next test build instead (below).
> - **Codex's review** ([note, verdicts and the fixes](reviews/2026-12-11-codex-dsp-review.md);
>   its report is kept in `reviews/evidence/2026-12-11-codex-dsp-review/`).
>   Seven findings, each read against the code by the release session: all
>   real. Offered A (fix findings 1, 2, 3 and 5, then ship), B (2, 3 and 5
>   only) or C (ship as is), the owner answered **"Yes, fix all four"**.
> - **Finding 1, playback above full scale when cached gains swap in**
>   (`17acc5c`). A live edit's chain inherits the prior chain's state and
>   applied its gains after the limiter at once, so audio stored at the old
>   level left through the new landing gain. Two stores: the limiter's
>   lookahead (named by the review) and the filter and follower memory
>   ahead of it (found by the test: +15 to +25 dB with the first alone
>   fixed). Now each frame in the lookahead leaves with the gains it entered
>   under, and inherited memory is rescaled on an input gain change. Only a
>   chain that inherited runs either; an offline render never does. Test
>   through the production Mastered route, 48 cases at three rates: peak
>   after an edit at most +0.08 dB over the steady renders (was up to
>   +25 dB). Public 0.9.4 has the same defect on a large input gain step
>   with `Preview LUFS` on.
> - **Findings 2, 3 and 5, a re-bounce found by one check and missed by a
>   caller that was waiting** (`1d920b8`). Play pressed while the
>   window-focus check analysed resumed the old mix; an export or album
>   whose dialog was open reported and planned from the old analysis; a
>   bounce of another length kept the old duration, rate and channels. The
>   checks now keep a version per song outside React state, every load
>   records the version it read, and the check asks the engine for a
>   changed file's length and format. Eight new tests, each failing before.
> - **Listed, not in 0.9.5:** finding 4 (Smart Match's direction can
>   reverse when two EQ bands are dragged almost onto each other; it
>   sharpens V4), finding 6 (a replacement that keeps its timestamp),
>   finding 7 (the tonal analysis drops the last partial window, in every
>   release; changing it moves every analysis, an owner decision).
> - **Version 0.9.5** (`85890b2`, the nine files) and the captures
>   (`a471d5b`: 583 pixels differ in the Standard capture, the other two
>   byte-identical; the Album capture's state depends on timing and one
>   take was discarded). The try-it engine was rebuilt for the `dsp.rs`
>   change (`bed9f77`).
> - **Local checks on `a471d5b`, office PC, Rust 1.100.0.**
>   `npm run verify:landing-assets`: passed. `npm test`: 105 files, 1,287
>   tests. `npm run verify:headless`: passed (landing suite, 100 app
>   checks). `cargo metadata --locked`: exit 0 for the desktop, iPhone and
>   Android lockfiles. `cargo fmt --check` and `cargo clippy --all-targets
>   -- -D warnings`: clean. `cargo test`: 56 programs, 934 passed, 0
>   failed. Bridge suites: Android 26 passed, iPhone 46 passed.
> - **Rendered audio is unchanged.** The export-identity harness on
>   `a471d5b`, same encoder and private fixtures as the recorded runs: 987
>   fields, 0 differences against `main` before the smart features
>   (`export-fe4a076.json`), against the fix set (`export-c64292c.json`)
>   and against the original baseline; the comparator's controls passed.
>   Kept as `reviews/evidence/2026-12-11-release-095/export-a471d5b.json`.
> - **Hand test of the test build `3931e75` (0.9.5, unsigned), by screen
>   control, with the owner at the PC.** The release session drove the
>   on-screen steps of the fix set's and this review's hand test; the
>   owner's part is the listening. A first "It passed" from the owner came
>   in the same minute the app log shows that build's first start, so it
>   was not counted and nothing was merged on it. Seen in the real window,
>   with two real files of different length and rate swapped under one
>   name:
>   - the build line; the first switch-on ("Measuring this song…", then
>     the numbers, once); the compare hint showing and going with
>     `Preview LUFS`;
>   - **the window-focus signal works**: with nothing clicked but the
>     title bar, the header went from 44.1 kHz and 4:04 to 48 kHz and 3:29,
>     the source loudness from -12.3 to -14.6 LUFS, and the waveform
>     redrew, within a second (the app log shows the re-analysis start four
>     seconds after the swap);
>   - **one click on Play in the inactive window right after a swap** (the
>     click that activates the window is the Play) loaded and played the
>     new file from the paused spot (the log shows the new file's decode);
>   - the shorter file stops at its own end and Play starts it again;
>   - an export clicked in the inactive window right after a swap wrote
>     the new mix (4:04, checked in the file).
>
>   **Two display slips found, both fixed in `a2806de`** (audio and files
>   were right in both): the receipt showed the old length (3:29 for the
>   4:04 file), and from a found bounce until the next Play the Auto gain
>   staging line showed the old mix's numbers (+2.2 dB and -6.5 dB where
>   the export said 0.0 and -6.7), because the engine keeps the old audio
>   loaded and its live line won. Checked on `a2806de`: `npm test` (1,288
>   passed; both new cases fail on the code before it), `tsc`, and
>   `npm run verify:headless` (100 app checks). Not looked at on screen:
>   Standard's Smart Match line (leaving Advanced asked to reset the
>   owner's edits).
>   Observed, listed: after a found bounce the engine prepares the old
>   loaded audio once more (2 to 3 s of CPU) before the new file; and the
>   INSIGHT badge read `NEW` where the hand-test note says `REVIEW`.
> - **Playback stutter on a saturated PC (owner, 2026-12-11):** "a ticking
>   every second where the song stutters in advanced mode". At that moment
>   the follow-up session's builds and tests held all 24 logical cores at
>   100% (the app's own whole-file verify took 1,343 ms against 480 ms
>   idle). Nothing in the engine or the Advanced view runs on a one-second
>   cycle. With the heaviest job gone the owner replayed the song: "it was
>   fine". Likely the load, not proven; listed for the follow-ups (playback
>   priority on a busy machine).
> - **Not checked:** the playback fix by ear (the owner listens on the real
>   0.9.5 draft, see Next), a physical output, real songs through finding
>   1's test, the two display fixes in an installed build, anything on a
>   Mac.
> - **The follow-ups restarted the same day**, on the owner's "yes you can
>   restart on it." and, for the decision brief on branch
>   `claude/loving-raman-8a1bf0`, "Yes, go" to option A on steps 6 and 7.
>   Step 8 (the sound questions) is held for this review. Steps 1, 2, 3 and
>   5 on that branch are its session's report and are not yet checked by
>   the release session; none of it is in 0.9.5.
> - **Next:** pull request #68 holds the branch. Asked "Merge on green
>   checks, and do the listen on the real 0.9.5 draft before publishing?",
>   the owner answered **"Yes, merge on green"**. So: green checks on the
>   pull request's head, the merge, the release run from `main`, the
>   owner's listen on the draft build, then his word to publish.

> **2026-12-08 — The 0.9.5 fix set on the smart features is on the branch:
> the re-bounce fix, the first switch-on level step and two copy lines. Not
> merged to `main`.** Owner decisions, both 2026-12-08. Asked "Fix the
> re-bounce level mismatch before 0.9.5 goes public?": **"Yes, fix it
> first"**. On the scope of 0.9.5, after reading the read-only review:
> **"go with A but lets follow up immediately with everything else."**
> Option A is the merge, the re-bounce fix including the Smart Match side,
> the level-jump fix and the two wording lines
> ([fix set note, hand test and the order for the rest](reviews/2026-12-08-smart-features-fix-set.md);
> [re-bounce note](reviews/2026-12-08-rebounce-fix.md)). No version change,
> release or deployment.
>
> - **A mix bounced over the same file** (`440efdb` engine; `b0c19e5`,
>   `987160f`, `bbf2d82` app). An analysis was filed under the song's ID
>   only; nothing recorded which version of the file it had measured. After
>   a bounce over the same name the old mix's loudness, peak and tone profile
>   kept being applied until a manual Re-analyze: Auto gain staging's level
>   in during playback (and "not enough audio" for a song first analysed
>   while silent, the review bot's lead on pull request #67), Smart Match's
>   and Adapt's tone moves in playback **and in the export** (the review's
>   `dsp-1`), and a paused song resumed the old audio. Now each analysis is
>   stamped with the file version it measured; the app asks the engine which
>   songs changed when the window becomes active, before a play and before
>   an export, and analyses those again; and the engine never applies an
>   analysed level, or at export a tone profile, to another version. No
>   saved-project format changed.
> - **The first switch-on of Auto gain staging** (`7d74032`, the review's
>   `dsp-2`). It stepped the level before anything was measured, on every
>   song whose level in is not 0: level in applied at once with no drive,
>   and the audition caches missed for a chain that had not changed, which
>   dropped the preview-level boost that was playing. Measured: +1.23 dB on
>   "Doors Open", −1.27 dB on `funk.wav`, 0.00 on the reference song (whose
>   level in is 0, so its tests could not see it). Now 0.00: while pending
>   the chain keeps the gains it plays, and level in and the drive arrive
>   together with a verified result. **Contract rule 8 is amended** (plan
>   deviation 70).
> - **Two copy lines, approved as worded** (`c64292c`). Standard's Smart
>   Match adds "Matches tone. Loudness stays at your Loudness choice." under
>   the invitation. Advanced's Auto gain staging adds "To compare by ear,
>   turn on Preview LUFS." under the numbers while the switch is on and
>   `Preview LUFS` is off.
> - **Owner choice, open.** The gain staging block has a fixed height. The
>   hint is drawn where a whole line is free (1440×900, 1680×971, 1920×1020
>   and taller) and is in the row's tooltip in shorter windows, which
>   includes a maximised window on a 1080p screen (about 1920×1000). Kept as
>   built unless the owner picks otherwise: (A, recommended) as built; (B)
>   always draw it and let the numbers shorten to one line there; (C) move
>   it beside the `Preview LUFS` checkbox, with its own layout pass.
> - **Proof.** New regressions: seven engine tests on re-bounced files and
>   two on the first switch-on, eleven app tests on the re-bounce and the
>   copy-line tests; each fix removed in turn fails its tests. `cargo fmt`,
>   strict clippy, both fixture lanes (930 passed, 0 failed, in each), `npm
>   test` (1,279), `npm run verify:headless`. Export identity with both
>   features off at `c64292c`: 987 fields, 0 differences against this
>   branch's earlier records and `main`'s.
> - **Branch.** `claude/loving-raman-8a1bf0` also holds the release branch
>   (`435dbaa`, merged in at `c7c3261`; it could not fast-forward, because
>   it also carries the review note `8486e83`). An unsigned Windows
>   installer is built from the branch head for the hand test; the release
>   session installs it.
> - **Open.** The owner's hand test of the three parts (steps in the fix
>   set note). CI has not run on this fix set (no pull request while #67 is
>   in flight). Not watched in the installed window: that the app hears
>   "the window is active again" (Play and Export check for themselves).
>   Listed, not fixed: a bounce of a different length keeps the old length
>   in the list and on the time ruler; on `Reach target` with `Preview
>   LUFS` on the exact result still plays for a few seconds before its own
>   preview level is measured.
> - **Next, not started (owner: "follow up immediately with everything
>   else").** The rest of the review as separate changes after this set, in
>   the order recommended in the fix set note: the bit-identical speed set,
>   its re-timing, three small truth fixes, wording and product items, the
>   two features, the sound questions (evidence first; nothing that changes
>   the sound ships without the owner's decision) and housekeeping.
> - **The release session's check and the installed build (2026-12-08).**
>   Read against the code and re-run on Windows at `71e4b1f`: the six
>   re-bounce tests; 61 engine tests on gain staging, the measurement caches
>   and the analysis store; the first switch-on on `funk.wav` (the old rule
>   stepped -1.27 dB, now 0.00 dB); 318 app tests on the changed screens;
>   `npm run verify:headless` (100 checks); and the comparator on the
>   `c64292c` export record against `main`'s and against the release
>   session's own run on `926442c` (987 fields, 0 differences each; no
>   engine or app source changed after `c64292c`). The installer's SHA-256
>   matched (`4adf5ebb…adb5`). Installed silently at 14:32 local time over
>   the `926442c` test build, app not started; the installed file carries
>   `71e4b1f · 2026-12-08 14:14`; `session.json` was backed up first.
>   Listed, not fixed: in audition the tone profile (Adapt, Smart Match)
>   relies on the app's check alone; the engine's own lock covers the level
>   and the export. A bounce that lands while the window stays active, then
>   a settings edit before any Play, can measure a preview level for the new
>   file with the old tone profile until the next Play.
> - **The Mac lane's first run on the smart features (2026-12-08), and one
>   pull request for the whole 0.9.5 line.** CI had never run on the feature
>   code before pull request #67. Its first Mac run that got a runner failed
>   one test, `reach_target_on_bright_material_has_no_estimate`, and so
>   stopped before the other test programs, the Mac package build and the
>   iPhone lane. The test pins a research-only reading (once-verified) that
>   is never in a release build. That reading checks its stopping pass once
>   against a 0.05 LU tolerance; on Windows the check passes and the reading
>   misses the exact drive by 1.75 dB, on the macOS arm64 runner its drive
>   equalled the exact one, which only happens when the check fails and the
>   reading runs the full qualified search. **Traced the same day
>   (`26a83ef`): it is the core count, not the Apple chip.** With two or
>   three logical cores the estimate runs on one worker and its lowpass
>   search stops at another pass (12.4 dB short on this signal), where the
>   check fails. GitHub's Apple Silicon runners have three cores.
>   `YES_MASTER_LOGICAL_CORES=3` gives the runner's result on the office PC
>   ("Verified -0.000 dB, searched again: true"); 4, 8 and 16 give the
>   Windows one. The whole unit suite passes as a 2-core and as a 3-core
>   machine. This is the known F09 (the fast estimate depends on the thread
>   budget), now with a reproducible case; an earlier guess here, last-digit
>   arithmetic, was wrong.
>   The shipped behaviour the test pins, no fast estimate on `Reach
>   target`, passed on Mac. The test then held the reading to whichever it
>   did: it misses by more than 1.5 dB, or it searched again and follows the
>   exact result within 0.5 dB (replaced the same day by pinned readings,
>   next entry). The fix set and this test change were then
>   added to pull request #67, so one CI run covers the whole 0.9.5 line.
>   The merge to `main` now waits for green checks **and** the owner's hand
>   test of the fix-set build (his "ya merge when green" was given for the
>   smart features alone). Asked the same day whether to merge the smart
>   features and the fix set together once both hold, the owner answered
>   "Yes, merge both".
> - **The Mac lane's first pass, and the same test red on Windows
>   (2026-12-08, run 48178807160 on `f71292e`).** The macOS desktop and
>   iPhone lane passed all 24 steps, the first time any Mac job has run this
>   code to the end (every test program, the Mac package build, the iPhone
>   lane). The Windows lane failed the same test with a third number: the
>   lowpass reading 1.41 dB short at -9 where the test expected more than
>   1.5, and so skipped its two bridge steps. Cause, reproduced on the office
>   PC: the estimate borrows its extra threads from one process-wide budget,
>   GitHub's Windows runner has four cores, so that budget holds one extra
>   thread, and whichever test holds it at that moment decides whether a
>   pass of this test splits in two or not. Run as a four-core machine
>   (`YES_MASTER_LOGICAL_CORES=4`, four test threads) the unpinned readings
>   changed from run to run (five values for the qualified reading at -6 in
>   eight runs), and with a second thread taking the estimate meanwhile, 16
>   lowpass readings at -9 gave -1.754 (8), -12.405 (7) and -1.411 (1): the
>   runner's number. So the unpinned test could pass or fail on the same
>   commit; it was not a Windows or Mac difference.
>   **Fix (test code only):** a test-only pin, `PinnedRangeBudget`, makes
>   `map_ranges_on_budget` split as a machine with a given worker budget
>   does with nothing else borrowing. The test takes every reading at one
>   worker and at two (the most its six-second signal splits into) and holds
>   each to one outcome, no longer "whichever it did". Pinned, the twelve
>   readings were identical over 13 contended runs. In release builds the
>   split is unchanged (its loop moved into a helper; only the estimate
>   calls it, never the export). Checked on the office PC before the push:
>   format, strict clippy on all targets, `cargo test` (56 programs, 931
>   passed), the unit suite as a 2, 3 and 4-core machine (609 passed each,
>   the 4-core one three times with four test threads), and the two bridge
>   suites the Windows lane skipped (26 and 46 passed). Not yet seen: the
>   two-worker readings on the Mac runner, which has only ever run one.
>   F09 itself (the fast estimate depends on the thread budget, and on
>   what else borrows from it) is unchanged and stays on the follow-up list.

> **2026-12-08 — Read-only review of the smart features: speed, DSP math,
> bloat and the feature itself** ([review](reviews/2026-12-08-smart-features-review.md)),
> on `926442c`. Nothing found loses work or makes a wrong master in ordinary
> use. One item is recommended before release: the first switch-on of Auto
> gain staging can step the level until the fast estimate arrives, on every
> song whose level in is not 0, which every test so far (the reference song)
> could not show (`dsp-2`). Not fixed yet. Also new: four bit-identical speed
> fixes for the switch-on paths; the known bounce-over row also reaches the
> export through Smart Match (`dsp-1`); two sound questions for the owner
> (Smart Match and the Style stacking, `product-1`; level in set by the
> single loudest peak, `dsp-3`); and measuring the reference's loudness as
> the most valuable next feature. Nothing was built, run, timed or listened
> to.

> **2026-12-08 — Smart features on today's `main`: checked, installed as a
> test build on the office PC, and the owner's hand test passed. Not merged
> to `main`.** Follows the owner decision in the next entry. The merged
> branch is `claude/loving-raman-8a1bf0`, head `926442c`; its own note is
> `docs/reviews/2026-12-08-smart-features-on-main.md` on that branch.
>
> - **What the release session checked itself (2026-12-08).** The branch
>   contains `main` at `5acd828` and the old stack top `6bdec2f`. After the
>   merge session's proof commit `f27cdd6` only the three landing
>   screenshots and their manifest changed, no engine or app code. The
>   comparator, run on the branch's export record against `main`'s
>   (`evidence/2026-12-08-speed-hunt/export-fe4a076.json`): 987 fields, 0
>   differences, both features off. The installer's SHA-256 matched the
>   reported `175562d4…dfec`, and the built app carries the stamp
>   `926442c · 2026-12-08 10:11` once, with no `+`. A second, independent
>   run of the export harness on `926442c` was started and had not finished
>   when this was written; its result goes in the merge record.
> - **Installed build.** `YES Master_0.9.4_x64-setup.exe` (unsigned, NSIS,
>   per user) installed silently at 10:15 local time. The installed
>   `yes-master.exe` carries the same stamp and differs from the built file
>   in three bytes, the bundle-type marker the installer maker writes. The
>   app was not started by the install. `session.json` was unchanged; a copy
>   is at `%APPDATA%\com.yesmaster.desktop.backups\`. The build calls itself
>   0.9.4, so only the Help build line tells it from the public one.
> - **Correction to the next entry.** The office PC was no longer on public
>   0.9.3: it already held 0.9.4 (app last used 08:37 that morning), so the
>   test build replaced public 0.9.4. How the PC got from 0.9.3 to 0.9.4 is
>   not established, so the in-app update click stays unproven until the
>   owner says he clicked it or it is proven at 0.9.5.
> - **Owner's hand test, 2026-12-08:** "It passed", on the installed build,
>   after the click-by-click steps from the branch's note.
> - **Open items.** The merge session's release-readiness list recommends
>   that nothing blocks by the stop rule; the release session read the list
>   and did not re-test each item. Closest to the line: with auto gain
>   staging on, a mix bounced over the same file while the project is open
>   keeps the old mix's level in playback until the song is re-analysed
>   (the export is right). The owner was asked whether that is his habit
>   and has not answered; it stays on the list until he does.
> - **Not done.** CI has never run on the branch, so the Mac lanes have not
>   compiled the merged engine; a pull request is opened for that. The merge
>   to `main`, 0.9.5 and the website update each still need the owner's
>   word. The MP3 quality-2 change is separate, on draft PR
>   [#66](https://github.com/DanielKinsner/yes-master/pull/66), not merged.
> - **CI on `main` after the speed hunt merge.** The three runs on
>   `f399033`, `8c8945b` and `5acd828` all ended red, none from the merged
>   code. One real failure: `src/lib/verify-fast-script.test.ts` starts
>   Windows PowerShell and its first test took 29 s against a 15 s limit on
>   `f399033`; the same code took 3.3 s on `8c8945b`, where the Windows lane
>   passed with 1,100 of 1,100 frontend tests. Its limit is 60 s since
>   `7beebe8` (assertions unchanged; 3 of 3 pass locally). Everything else
>   was GitHub cancelling Mac jobs it never assigned ("The job was not
>   acquired by Runner of type hosted even after multiple attempts"), with
>   the lanes behind them skipped. Three pushes inside an hour made that
>   worse: each starts a full run with five Mac jobs. The cancelled jobs on
>   `5acd828` were re-run and that re-run was still in progress when this
>   was written. This commit and `7beebe8` were pushed with CI skipped on
>   purpose, to keep the Mac queue free for the pull request's run, which
>   tests the same tree plus the features.

> **2026-12-08 — The smart features and today's `main` are on one branch,
> proven; ready for the owner's hand test.** Branch
> `claude/loving-raman-8a1bf0` (pushed; not merged to `main`; no version
> change, release or deployment). It starts at the feature stack's top
> (`6bdec2f`) and has `main` merged in at `8c8945b` and `5acd828`. The three
> original feature branches are untouched
> ([note](reviews/2026-12-08-smart-features-on-main.md)). This is step (1)
> of the order of work in the entry below.
>
> - **The merge.** 17 files conflicted; both sides survive in each.
>   `engine.rs` keeps the gain staging render, the release line's cancel
>   path and the speed hunt's three-lane export; `dsp.rs` and `analysis.rs`
>   keep the exact shortcuts and the threaded analysis together with Smart
>   Match's stage, gain staging's limiter drive and its level reading.
>   Generated files were rebuilt from the merged source, never hand-merged:
>   the web demo engine, the wire samples and the landing captures.
> - **Closed at the merge** (the 2026-12-01 "to do at the merge"): a Smart
>   Match reference pick now belongs to the project it was started in, so it
>   cannot land in another project that shares the song ID. Four new hook
>   tests; the release line's wait-guard pin now counts 57 waits. Also new:
>   a Cancel test for exports that take the gain staging render.
> - **Proof, both features off.** Export-identity harness at `f27cdd6`: 987
>   fields, 0 differences against `main`'s run (`export-fe4a076.json`) and
>   against the original baseline. The speed hunt's bench, `main` and this
>   branch alternating: four songs analysed in 2.27 s against `main`'s
>   2.32 s; WAV export 4.14 s against 4.29 s ("It's a coat") and 3.45 s
>   against 3.67 s (Doors Open).
> - **Lanes on the merged result.** fmt and strict clippy clean; Rust
>   fixture lane 922 passed, 0 failed (Doors Open, as `main`'s lanes; the
>   reference-song tests pass with "It's a coat"); `npm test` 1,264 passed; `npm run
>   verify:headless` passed (100 app checks); iPhone (46) and Android (26,
>   arm64 check) bridges; web demo engine rebuilt (54 tests).
> - **Open, unchanged by the merge:** the owner's hand tests of Smart Match
>   and auto gain staging, and everything listed in the 2026-11-30 and
>   2026-12-01 entries below (V4, V7's reason sentence, V12, V13, V6's
>   label; F09, F11 and the cancel gap inside the exact pass; the stale
>   analysis of a file bounced in place; F08; F12, F14, F15). The note's
>   release-readiness list says for each what a user would see and gives a
>   recommendation; none is a block by the 2026-12-01 rule. The closest to
>   the line is the file bounced in place (playback and export disagree
>   with the switch on until the song is re-analysed).
> - **Installer.** An unsigned Windows installer is built from the branch
>   head with `npm run build:windows` for the release session to install
>   (step 3 below). This session neither installed nor started it. The
>   owner's hand test is written for the installed app.
> - **Before the merge to `main`:** CI has never run on this branch, so the
>   Mac lanes have not compiled the merged engine.
> - **Not checked:** nothing by ear and nothing clicked in the real window;
>   no Mac build and no installed build; timings and audio callbacks with a
>   feature switched on (the stack's recorded gain staging timings predate
>   `main`'s speed work).
> - **Still the owner's word:** the merge to `main`, 0.9.5 and the website.

> **2026-12-08 — MP3 export encodes at LAME quality 2 (owner's choice;
> branch `claude/mp3-quality-2`, PR [#66](https://github.com/DanielKinsner/yes-master/pull/66); merged into the 0.9.6 branch 2026-12-23).**
> Asked "Which MP3 setting should 0.9.5 use?" with the options in the speed
> hunt review, the owner answered "Quality 2". `mp3.rs` now encodes at LAME
> quality 2 (LAME's `-h`) instead of quality 0; bitrate, constant bitrate,
> the gapless tag and the receipt are unchanged, and only MP3 files change.
> Release builds, office PC, alternating: MP3 320 export of "It's a coat"
> 17.8 -> 11.3 s, Doors Open 15.6 -> 9.8 s (the LAME encode alone 2.5x
> faster). Evidence: a new test reads the setting back from the delivered
> file's LAME tag (failed at quality 0, passes at 2); export-identity harness
> on `c1e10d7`: all 891 non-MP3 fields identical to the baseline, to 0.9.4
> and to the speed-hunt head; the eight MP3 outputs keep their size and
> length, loudness within 0.0005 LU, true peak within 0.062 dB; strict
> clippy; fixture lane with Doors Open 764 passed, 0 failed. Not checked: by
> ear, Mac. See [the evidence](reviews/evidence/2026-12-08-mp3-quality-2/README.md).

> **2026-12-08 — Owner decision: the smart features go in the next
> release.** Smart Match, auto gain staging and the Advanced layout have
> been parked on three stacked branches since the 0.9.2 beta (top:
> `claude/advanced-layout-06d0cc`, `6bdec2f`, untouched since 2026-12-01;
> none of it is on `main` or in 0.9.4). On 2026-12-08 `main` was 111
> commits ahead of that stack and a trial merge conflicted in 17 files. The
> owner started a separate session to merge `main` into a copy of the
> stack and prove it, then said: "i'd like to get the smart features in
> the next release. so after they are vetted to the new main, lets focus
> on getting those out. get the app setup for me as an installed version
> when ready as it works faster than in a tauri dev server."
>
> - **Order of work.** (1) The merge session finishes and reports its
>   commit and proof, including exports with both features off matching
>   `main` exactly. (2) The release session checks that report against the
>   diff. (3) A Windows release build is installed on the office PC for the
>   owner's hand test. (4) On the owner's word the branch merges to `main`,
>   then 0.9.5 is prepared.
> - **Still the owner's word:** the merge to `main`, publishing 0.9.5, and
>   the website update. This entry authorizes none of them.
> - **Installed build on the office PC.** The PC holds public 0.9.3, kept
>   to prove the in-app update to 0.9.4. Installing the test build replaces
>   it, so that proof moves to the 0.9.5 release (install public 0.9.4,
>   then update). The saved `session.json` is backed up before the install.
> - **Not on this branch yet:** the feature code, its plans and its
>   verification notes are on the stack; older entries below that mention
>   "Smart Balance" describe the idea before it was built.

> **2026-12-08 — Speed hunt for 0.9.5: analysis, export, Album and the
> dynamics stage are faster; every sample and number unchanged (merged to
> `main` at `3556843` on the owner's word; branch
> `claude/quizzical-bhaskara-475d02`, PR [#65](https://github.com/DanielKinsner/yes-master/pull/65)).** Owner
> request after trying 0.9.4: make things faster. Measured first: the
> waits, stage by stage, on release builds. Three exact changes: analysis
> runs the whole-song FFT once for both tonal readings (it ran twice) and its
> independent measurements side by side on spare threads; Track and Album
> export render the chain on the three-lane render Preview LUFS already used;
> the dynamics stage skips the per-sample logarithm for a compressor band
> provably below its knee, the per-frame saturation divisor and zero meter
> updates. The web demo was rebuilt with a no-spare-threads stand-in.
> Release builds, office PC, old and new alternating: opening the app (real
> window) with the 8-song session, all analysed 7.47 -> 2.32 s from launch
> (first song ready 1.74 -> 0.70 s); the same analysis on the bench 10.0 ->
> 2.2 s; importing a
> 4-minute song 2.6 -> 0.6 s; WAV export 6.0 -> 4.3 s (Doors Open 5.3 ->
> 3.6 s); MP3 320 export 24.9 -> 22.8 s; a three-song Album 25.5 -> 19.8 s;
> a Preview LUFS edit 4.65 -> 4.36 s. Pinned to 4 logical cores: session
> 7.1 -> 4.0 s, WAV export 7.5 -> 6.8 s, Album 36.7 -> 34.8 s, Preview LUFS
> unchanged within noise (bounded by the true-peak measurement).
> Evidence: new exactness regressions against verbatim copies of the old
> code; fmt and strict clippy; fixture lane with Doors Open (763 passed, 0
> failed); export-identity harness 987 fields, 0 differences against the
> baseline and against 0.9.4, on `299f2bb` and again on the head `fe4a076`
> (run by the release session, `export-fe4a076.json`); landing gains bit-identical on every timed
> edit; iPhone (46) and Android (26, arm64 check) bridges; `npm test` 1,100; demo engine rebuilt (54). Small machines imitated by pinning to 4 and 8
> logical cores. **MP3 speed, decided 2026-12-08:** the owner chose (b)
> quality 2 (LAME quality 0 took 15.3 s of a 4-minute 320 kbps export;
> quality 2 takes 6.7 s; MP3 files only); see the entry above. **Next candidate:** export reuses
> the audition's stored render and measurement (WAV export about 4 s -> 1 s
> after listening). Not checked: first playback and switching in the window,
> by ear, Mac, installed build. See the
> [review](reviews/2026-12-08-speed-hunt.md).
>
> **Merged 2026-12-08.** The owner, asked "Merge the speed hunt into main
> now?", answered "Yes, merge". `main` moved from `4ff5990` to the merge
> commit `3556843` (parents `4ff5990` and `87e4915`). `main` had not moved
> since the branch point, so the merged tree (`39df60b1`) is identical to
> the PR head's tree and to GitHub's test merge, on which all 13 PR checks
> passed. `87e4915` differs from `fe4a076` in docs only, so the
> export-identity run on `fe4a076` covers the merged engine code. No
> version change, tag, release or deployment: the public version stays
> 0.9.4 and the speed-up waits for 0.9.5. The MP3 speed choice above was
> then decided as its own change (entry above).
>
> **Owner decision, 2026-12-08: the Preview LUFS wait stays as it is.**
> Told that about 4 s per edit is close to the floor while the level stays
> exact, and offered (a) leave it, (b) build "measure while rendering"
> (about 1 s off per edit on the office PC, little on 4-core machines, a
> large change) or (c) reopen the provisional-level idea declined on
> 2026-12-07, the owner answered "Leave it". "Measure while rendering" is
> not being built; it stays described in the review as a possible later
> exact win. The exact whole-song measurement (2026-12-07, "i like keeping
> it exact") stands.

> **2026-12-08 — The website offers 0.9.4.** On the owner's word ("Yes,
> update site", 2026-12-07), `RELEASE_TAG` and `RELEASE_METADATA` in
> `src/landing/release-config.ts` now describe the published
> `yes-master-v0.9.4-manual-12` (`8a5cce9`): version, `publishedAt` and
> `verifiedAt` 2026-12-08, and the sizes and SHA-256 digests of the public
> installer and disk image. `betaEndsAt` is unchanged (2027-01-19). The
> README names v0.9.4 as the current release.
>
> - **Checks before the push** (office PC, Node 24): `npm test` 99 files,
>   1,100 tests; `npm run verify:landing-assets` passed (captures unchanged;
>   the release config is not a capture input); `npm run verify:headless`
>   passed (landing suite, 46 app checks).
> - **Deployed** from `main` at `de0f5eb` through the Git link (Vercel
>   `POST /v13/deployments`, target production): deployment
>   `dpl_2WUpSA1H7BXzEN4FnUe7HB9CbtXA`, READY at 02:58 UTC, holding
>   `www.yesdsp.com` and `yesdsp.com`.
> - **Live check.** `npm run verify:landing-smoke -- https://www.yesdsp.com`
>   passed: no failures or page errors; the 0.9.4 `.exe` and `.dmg` links,
>   the install guide and the release page return 200. Read separately from
>   the live scripts: the landing chunk carries the 0.9.4 tag, both 0.9.4
>   file names and both digests, and no 0.9.3 tag.
> - **Rollback target:** `dpl_H6Lwb7xqSkawn59zVuutB2Vs5xBR` (the 0.9.3 site,
>   `57a1382`).
> - **Not checked:** no installer was downloaded through the site's buttons
>   and run. CI on `de0f5eb` had not finished when this was written.

> **2026-12-08 — 0.9.4 is published.** `yes-master-v0.9.4-manual-12`
> (release id `473136582`), built from `main` at `e22a63f`, is GitHub's
> latest release since 2026-12-08T02:49:12Z (the evening of 2026-12-07 at
> the office). Published from the office PC under the tag it was built
> with, not a pre-release; the tag is at `e22a63f`.
>
> - **The owner's words, 2026-12-07.** "if its ready for the live release
>   please do that." Told that the screen hand check could not be run while
>   he was away from the PC, and asked whether to publish once CI was green
>   without it: "Sure. Your recommendation is the way". On the website:
>   "Yes, update site".
> - **CI on `e22a63f`** (run `47960104728`): all 11 jobs passed on the first
>   attempt, "Windows desktop and host bridge lanes" and "macOS desktop and
>   iPhone lanes" included. This is the first run of the macOS desktop lane
>   on the speed-up code.
> - **The draft was unchanged** between the build and publication (14 files,
>   last upload 02:09:55Z).
> - **After publication.** `gh api releases/latest` names this release.
>   Without credentials: `/releases/latest/download/latest.json` is version
>   0.9.4 and byte-identical to the release's own `latest.json`;
>   `latest.json`, `YES.Master_0.9.4_x64-setup.exe`,
>   `YES.Master_0.9.4_universal.dmg`, `YES.Master_0.9.4_x64_en-US.msi` and
>   `YES.Master_universal.app.tar.gz` each returned 200 and match
>   `SHA256SUMS.txt`, which is identical to the draft's list.
> - **The installed 0.9.3 sees the update.** The public 0.9.3 on the office
>   PC, started once: `02:49:41.145` "YES Master 0.9.3 (build 22f6dc0 ·
>   2026-12-02 04:28) starting (windows x86_64)", `02:49:41.480` "update
>   available: 0.9.4"; no warning or error lines. It was closed without
>   installing the update and is still 0.9.3; `session.json` was put back.
> - **Not checked, owed when the owner is at the PC.** The five-step hand
>   check through the screen on the installed 0.9.4, and the in-app update
>   from 0.9.3 (the "Restart to update" click). Both need screen control,
>   whose approval appears only in the Claude app on the PC itself.
> - **Not checked at all.** The Mac build has not been opened by anyone, and
>   0.9.4 changes the window library (`wry`, `tao`). The public 0.9.3 Mac
>   disk image had 5 downloads on 2026-12-07. The installer's own screens.
>   Listening. Machines with fewer than 24 logical cores.
> - **Next.** The website: done, in the block above. A further speed pass
>   for 0.9.5 runs in its own session on branch `speed-hunt`; nothing from
>   it is merged.

> **2026-12-07, night — The 0.9.4 draft is built and verified. Not
> published.** `main` is `e22a63f` ("Merge the Preview LUFS speed-up and
> version 0.9.4 into main"; its tree is identical to the tested branch tip
> `75b0db8`). PR #64 is merged.
>
> - **Release run 12** (`47960168285`, manual, from `e22a63f`): all seven
>   jobs passed, the three encoder qualifications, both builds and "Audit
>   complete draft" included. Draft `yes-master-v0.9.4-manual-12`, release
>   id `473136582`, created 2026-12-08T02:04:19Z, 14 files.
> - **Files.** Downloaded with credentials (a draft is private); all 13
>   listed files match `SHA256SUMS.txt`.
>   `YES.Master_0.9.4_x64-setup.exe`: 14,711,470 bytes, SHA-256
>   `59d58c389b8d9bf8089a3e8bae05b8bc799f4c08c7fffb0086a6596108301b2a`.
>   `YES.Master_0.9.4_universal.dmg`: 34,620,541 bytes, SHA-256
>   `d6a4376c8b5f57c098a54eccda43a3d7171670c5a7670f769faa000a649eb37f`.
>   `YES.Master_0.9.4_x64_en-US.msi`: 17,190,912 bytes, `2970e876…7d34`.
>   `YES.Master_universal.app.tar.gz`: 34,821,350 bytes, `ad5946e4…d4f0`.
> - **Update manifest.** The draft's `latest.json` says 0.9.4, has the same
>   seven platform entries as the public 0.9.3 one, and its links are under
>   the draft's tag.
> - **The updater inside 0.9.3 will accept these files.** The newer signing
>   tool adds `version:0.9.4` to each signature's trusted comment, which
>   0.9.3's signatures did not have. A scratch program that verifies the
>   way `tauri-plugin-updater` 2.10.1 does (`minisign-verify` 0.2.5, legacy
>   allowed, the public key from `tauri.conf.json`) accepted the installer,
>   the `.msi` and the Mac update archive with their `.sig` files, and
>   rejected a copy of the installer with one byte changed. This tests the
>   verifier only, not a download or an install.
> - **Installed check, office PC, without the screen.** `session.json`
>   copied aside first. The draft's installer ran silently (`/S`) over the
>   public 0.9.3, exit code 0; the installed `yes-master.exe` reported
>   version 0.9.4 (`5ccb8297…f7cb`). Started once: "YES Master 0.9.4 (build
>   e22a63f · 2026-12-08 02:01) starting (windows x86_64)", then "update
>   check: up to date" 0.4 s later; the eight restored tracks were analysed
>   in 7.1 s; the window title was "• Untitled — YES Master"; no warning or
>   error lines; the app closed on request. The PC was put back on the
>   public 0.9.3 (installer `02bb4118…e3b6`, installed binary
>   `513c2e74…`), and `session.json` was put back (`4961593f…39c4`).
> - **Private-fixture lane on `75b0db8`.** `AMS_RUN_REAL_FIXTURE=1 cargo
>   test`: 48 test binaries, 755 passed, 0 failed, 42 ignored. In that run
>   the four real-fixture tests printed "Skipping: no real-audio fixture":
>   a worktree has no `private-audio-fixtures/` folder, and the totals look
>   the same either way. Run again with `AMS_REAL_FIXTURE_PATH` set to
>   `private-audio-fixtures\Doors Open.wav` in the main checkout: 4 passed,
>   with "Fixture file: Doors Open.wav" (48 kHz, 209.52 s) in the output.
>   The "755 passed" the speed-up session reported from the same worktree
>   may have had the same four skips; that was not established.
> - **Not checked.**
>   - The five-step hand check through the screen on this build. The
>     screen-control request got no answer (the owner was away from the PC).
>     The same check passed earlier in the day on the dependency-update
>     build, which has the same Tauri 2.12.7.
>   - A real in-app update: it needs a published release.
>   - Anything on a Mac. The installer's own screens. Listening.
> - **CI on `main`** (`47960104728`, on `e22a63f`) was still running when
>   this was written. It is a condition for publication.

> **2026-12-07, evening — 0.9.4 is on `main`: the Preview LUFS speed-up and
> the version bump. Not tagged, not published.** Branch
> `claude/release-0.9.4` (`54a1248`) holds the speed-up branch
> `claude/preview-lufs-speed` at `96c171b` (PR
> [#64](https://github.com/DanielKinsner/yes-master/pull/64)), the bump
> `f2f506a` and the re-taken captures `54a1248`.
>
> - **The owner's words, same day.** On the order: "Yes, release first". On
>   `main` and publication: "if its ready for the live release please do
>   that. im good with it on main. then make sure you kick off the next
>   task". On the website: "Yes, update site".
> - **What "ready" means before publication** (told to the owner before the
>   merge): this export comparison passes; CI is green on the release commit
>   on `main`, the Mac lanes included; the release run and its audit pass;
>   the Windows installer from that run installs on the office PC and passes
>   the hand check. The Mac build will be built and tested by CI and not
>   opened by a person, as for 0.9.2 and 0.9.3; the owner was told this and
>   that he can hold the publication. The public 0.9.3 Mac disk image had 5
>   downloads when this was written.
> - **Merged with the pull request's CI unfinished, on the owner's word.**
>   PR #64's run on `96c171b` (`47954921379`) stood at 8 passed, 0 failed.
>   "Dependency advisories (npm + RustSec)" passed there. GitHub gave the two
>   Mac encoder jobs no machine ("The job was not acquired by Runner of type
>   hosted"), so neither desktop lane had started. **The macOS desktop lane
>   has never run on the speed-up code.** CI on `main` has to be green before
>   anything is published.
> - **Version bump (`f2f506a`):** the nine files the 0.9.3 bump touched.
>   **Captures (`54a1248`):** the bump changes a capture input, so the
>   freshness gate failed until `npm run capture:landing` was run again
>   (office PC, Playwright's pinned Chromium). Old against new, pixel by
>   pixel: 319 pixels differ in the Standard capture and 21 in the Album
>   capture, none visible at 3× in side-by-side crops; the Advanced capture
>   is byte-identical.
> - **Local checks on `54a1248`, office PC, Rust 1.100.0.**
>   `npm run verify:landing-assets`: passed. `npm test`: 99 files, 1,100
>   tests. `npm run verify:headless`: passed (landing suite, 46 app checks).
>   `cargo metadata --locked`: exit 0 for the desktop, iPhone and Android
>   lockfiles. `cargo test --lib`: 537 passed, 0 failed, 24 ignored. Before
>   the bump, on `96c171b` built against Tauri 2.12.7, the five exactness
>   regressions of the speed-up passed.
> - **Rendered audio is unchanged.** The export-identity harness
>   (`src-tauri/tests/export_baseline.rs`) was run on `54a1248` with the
>   encoder the recorded baseline used (`9a473b40…d86f`) and both private
>   fixtures: 987 fields compared, 0 differences, against
>   `docs/reviews/evidence/2026-12-01-beta-fixes/export-baseline.json` and
>   against the dependency update's run `export-116cfa1.json`. The
>   comparator's four controls passed the same hour. This is the first
>   export comparison that includes the speed-up's limiter scan, which
>   export shares. The run is kept as
>   `docs/reviews/evidence/2026-12-07-release-094/export-54a1248.json`.
> - **Not run again on the combined code:** `cargo fmt --check`, strict
>   clippy and the private-fixture `cargo test` lane. They passed on the
>   speed-up before the dependency merge (755 tests) and on the dependency
>   update alone (749 tests); CI runs fmt, clippy and the public lanes.
> - **Not checked:** anything on a Mac, by ear, an installed build, and
>   machines with fewer than 24 logical cores.
> - **Next:** the release run from `main`, CI on `main`, the Windows
>   installed check, publication if all of that is green, then the website.

> **2026-12-07 — Preview LUFS wait after each edit: about 1.7× shorter, results
> bit-identical (branch `claude/preview-lufs-speed`, not merged).** Owner report:
> with Preview LUFS ticked, every adjustment took a long time to reach playback.
> Each cold edit renders and measures the whole song, as an export does. Four
> exact fixes: the limiter's lookahead envelope scan (whose cost grew with the
> square of the sample rate) now tests eight queued frames at once; the
> background render runs EQ, dynamics and limiter on budgeted helper threads; a
> device at the delivery rate shares the delivery's prepared facts instead of
> re-measuring a copy; and the two final verifications overlap (sources within
> 192 MiB). Release builds, office PC, one Intensity edit with fresh caches,
> median of 12: No Ceiling 4.0 → 2.3 s, Doors Open 5.5 → 3.2 s, It's a coat
> (4:05, 44.1 kHz) 6.9 → 4.0 s, a 4:05 96 kHz file 19.1 → 6.8 s. The muted
> native player agrees (edit to emitted output 6.7 → 4.1 s and 19.2 → 6.9 s).
> Every landing gain is bit-identical before and after; live playback is no
> slower. New exactness regressions, strict Clippy, the fixture lane
> (Doors Open: 755 passed, 0 failed), the iPhone (46) and Android (26, arm64
> check) bridge lanes and the rebuilt demo engine's stamp (54) pass.
> **Owner decision, 2026-12-07: (a) keep exact-only** ("i like keeping it
> exact"), after trying build `633bb7f` in the window on the office PC ("its
> definitely faster"; untimed). (b) a provisional level first and (c)
> measuring only after a pause in editing are not being built. The work
> needs no particular machine: it uses the offline budget the released app
> already has (logical cores minus two, at most 16) and falls back to one
> thread; only the 24-core office PC was timed. Not checked: by ear, Mac,
> installed build, smaller machines. A draft pull request carries the
> branch through CI; not merged. See the
> [review](reviews/2026-12-07-preview-lufs-wait.md).

> **2026-12-07, later — The 0.9.4 dependency update is merged into `main`;
> nothing is tagged or released.** Branch `claude/deps-094-rustsec` at
> `74b276d` (PR [#63](https://github.com/DanielKinsner/yes-master/pull/63))
> was merged as `71640a3`. The version is still 0.9.3.
>
> - **The owner's word.** Asked the same day whether to take "PR #63 first,
>   then the speed-up on top of it, both shipping in 0.9.4", the owner
>   answered "ya sure brother. lets keep it rolling."
> - **CI on the merged tip `74b276d`: all 13 checks passed** (run
>   `47884395175`, second attempt), including "Dependency advisories (npm +
>   RustSec)", "Windows desktop and host bridge lanes" and "macOS desktop
>   and iPhone lanes". On the first attempt GitHub gave three Mac jobs no
>   machine; they were queued again and passed.
> - **Next.** The Preview LUFS speed-up (branch `claude/preview-lufs-speed`,
>   draft PR [#64](https://github.com/DanielKinsner/yes-master/pull/64)) is
>   brought up to this `main` and goes through CI again. On its run before
>   this merge every test that ran passed; the one failing check was the
>   advisory gate this update clears. GitHub gave two Mac jobs no machine on
>   that run, so the two desktop lanes did not run.
> - **Still owed for 0.9.4:** the version bump, the release run, a Mac
>   install on the MacBook, the update proof from the public 0.9.3, and the
>   owner's word to publish. The block below records the branch as it stood
>   before the merge.

> **2026-12-07 — The 0.9.4 dependency update is ready on a branch; nothing
> is merged, tagged or released.** Branch `claude/deps-094-rustsec`, draft
> PR [#63](https://github.com/DanielKinsner/yes-master/pull/63), cut from
> `main` at `15f4c4c`. It carries out the owner's 2026-12-02 decision (block
> below): the Tauri and updater update ships in 0.9.4 after an install test.
> The version is still 0.9.3. Merging, the version bump, the release run and
> publication wait for the owner's word.
>
> - **The audit was re-run on `main` first** (cargo-audit 0.22.2, advisory
>   database of 2026-12-07). The recorded counts were out of date: two
>   `serde_json` advisories were published on 2026-12-06. Desktop lockfile:
>   16 advisories (`zip` 6, `rustls` 4, `serde_json` 2, `rustls-webpki`,
>   `webpki-root-certs`, `url`, `cookie`) and 2 denied unsound warnings
>   (`rustix`, `tokio`). iPhone and Android lockfiles: 4 advisories each
>   (`cookie`, `url`, `serde_json` 2) and the same 2 warnings.
> - **What the branch changes (`116cfa1`): lockfiles only.** No manifest,
>   source, workflow or test was edited and the gate in `ci.yml` is
>   unchanged; no `--ignore` was added.
>   - Desktop: `tauri-plugin-updater` 2.10.1 → 2.14.1, the first release on
>     `zip` 9 (`zip` 4.6.1 → 9.9.0). That plugin requires Tauri 2.12, so
>     `tauri` 2.11.1 → 2.12.7, `wry` 0.55.1 → 0.57.4, `tao` 0.35.2 → 0.37.3,
>     `webview2-com` 0.38.2 → 0.39.1 and `minisign-verify` 0.2.5 → 0.3.0
>     move with it. Then the patched releases of `rustls` (0.23.48),
>     `rustls-webpki` (0.103.17), `webpki-root-certs` (1.0.12), `url`
>     (2.5.9), `cookie` (0.18.3), `serde_json` (1.0.157), `tokio` (1.54.1)
>     and `rustix` (1.1.6). In all 76 packages changed, 13 were added and 10
>     removed (draft PR #58 moved about 135). The audio crates are at the
>     same versions as on `main`: `symphonia`, `rubato`, `rustfft`,
>     `realfft`, `ebur128`, `hound`, `rodio`, `cpal`.
>   - iPhone and Android bridges: `cookie`, `url` (with `form_urlencoded`),
>     `serde_json`, `tokio`, `rustix`; 6 packages each. Tauri is not moved in
>     those two lockfiles (they were already on a different patch, 2.11.2).
>   - `package-lock.json`: `@tauri-apps/api` 2.11.0 → 2.12.5 and
>     `@tauri-apps/cli` 2.11.1 → 2.12.6, so the JavaScript side is on the same
>     2.12 line as the crate. 13 entries; `package.json` is unchanged.
> - **After: all three audit commands exit 0** on the office PC with the
>   unchanged gate. What remains is warnings the gate allows: unmaintained
>   crates, and two yanked versions that `main` has too (`async-executor`
>   1.14.0, `pin-project-lite` 0.2.17).
> - **Rendered audio is unchanged.** The export-identity harness
>   (`src-tauri/tests/export_baseline.rs`) was run on `116cfa1` with the same
>   encoder binary the recorded baseline used (`9a473b40…d86f`) and compared
>   with `docs/reviews/evidence/2026-12-01-beta-fixes/export-baseline.json`:
>   987 fields compared, 0 differences. That covers 89 outputs: three
>   synthetic sources and the two private fixtures in nine export formats,
>   and a three-song album; for each, the file checksum, the checksum of the
>   decoded audio and the reported loudness and peak. The comparator's own
>   controls pass (it fails on one changed checksum). The run is kept as
>   `docs/reviews/evidence/2026-12-07-deps-094/export-116cfa1.json`.
> - **Local lanes, office PC, Rust 1.100.0.** `cargo fmt --check` and
>   `cargo clippy --all-targets -- -D warnings`: clean. `cargo test` with
>   `AMS_RUN_REAL_FIXTURE=1`: 749 passed, 0 failed, 40 ignored in 48 test
>   binaries; the four real-fixture tests ran on `Doors Open.wav` (48 kHz,
>   209.52 s; seen with `--nocapture`). Android bridge: 26 passed, and
>   `cargo ndk -t arm64-v8a --platform 29 check` passed. iPhone bridge: 46
>   passed, 1 ignored. `npm test`: 99 files, 1,100 tests. `npm run build`
>   passed. `npm run verify:headless`: passed (landing suite, 46 app checks).
>   The counts equal the last recorded ones. The pinned `1.100.0` toolchain
>   on this PC has no clippy or rustfmt; `stable` is the same compiler
>   (commit `0ef1bc386`) and ran those two.
> - **What the newer updater plugin does differently** (read in its
>   changelog and source, 2.10.1 → 2.14.1; only the launch check below
>   exercised it). It uses the Windows or macOS system proxy by default. A
>   failed install on a Mac no longer deletes the installed app. It reports
>   why the Windows installer failed to start. Its signature library rejects
>   one malformed kind of signature the old one accepted. New rule: if a
>   signature records the version it was made for, that version must equal
>   the one `latest.json` announces. Signatures with no recorded version,
>   such as 0.9.3's, still pass, because `requireSignedVersion` is off by
>   default and is not set here.
> - **The existing key and signature still verify.** A scratch program that
>   calls `minisign-verify` 0.3.0 the way the plugin does accepted the public
>   `YES.Master_0.9.3_x64-setup.exe` with the public key in
>   `tauri.conf.json` and the `windows-x86_64-nsis` signature from the public
>   `latest.json`, and rejected a copy with one byte changed. This tests the
>   verifier only, not a download or an install.
> - **Installer built from `116cfa1`** with `npm run build:windows` (Tauri
>   CLI 2.12.6, which fetched NSIS 3.13 and `nsis_tauri_utils` 0.5.3 for
>   itself). `YES Master_0.9.3_x64-setup.exe`: 14,693,774 bytes, SHA-256
>   `3341226349c425e2e15098c9b1606d4e6543423e6424cad090872fb143896b15`.
>   `YES Master_0.9.3_x64_en-US.msi`: 17,154,048 bytes, SHA-256
>   `13b303dc98ed47fe6f213e07da959ff120d4aaca58b9e8737d9f228df4b672cb`. The
>   app's build stamp is `116cfa1` with no dirty mark. The binary loads
>   three more Windows system libraries than the public 0.9.3 binary
>   (`combase.dll`, `imm32.dll`, `api-ms-win-core-winrt-error-l1-1-0.dll`)
>   and, like it, needs no Visual C++ runtime DLL. These are local test
>   builds with this PC's staged encoder and no updater signature; they are
>   not release candidates. The `.msi` was built and not installed.
> - **Installed check (office PC, Windows 11), without the screen.** The app
>   was closed and `session.json` copied aside first. The branch installer
>   ran silently (`/S`) over the public 0.9.3, exit code 0. The installed
>   `yes-master.exe` differs from the build output in 3 bytes, the marker
>   that records an NSIS install. Started once, the log read "YES Master
>   0.9.3 (build 116cfa1 · 2026-12-07 08:58) starting (windows x86_64)" and,
>   half a second later, "update check: up to date". The window title was
>   "• Untitled — YES Master" (the restored session), its eight tracks were
>   analysed, the run has no error or warning lines, and the app closed on
>   request. So the app starts, restores a session, and its updater fetched
>   and read the public `latest.json` over the new HTTPS packages. Two more
>   starts gave the same lines.
> - **Speed, same PC, back to back** (the PC was about 60% busy with other
>   work): analysing the eight restored tracks took 11.8 s and 13.6 s on the
>   public 0.9.3 and 10.9 s and 10.1 s on the branch build. No slowdown seen.
> - **The PC is back on the public release.** The public
>   `YES.Master_0.9.3_x64-setup.exe` (checked against `SHA256SUMS.txt`,
>   `02bb4118…e3b6`) was installed again; the installed `yes-master.exe` has
>   the same checksum as before the test (`513c2e74…6a9e`) and
>   `session.json` was put back (`bbf6d9b2…2e89`).
> - **CI on `116cfa1`** (run `47872795873`, on the pull request). When this
>   was written: "Dependency advisories (npm + RustSec)" **passed**, for the
>   first time since the gate went red; the Android lane, the headless web
>   lane, the Windows snapshot diagnostics and the Mac encoder signing check
>   also passed. GitHub never gave the Mac snapshot job a machine ("The job
>   was not acquired by Runner of type hosted", with its macOS capacity
>   notice, as on 2026-11-24). The three encoder jobs then passed and the
>   Windows and macOS desktop lanes were running at 17:53 UTC. On the docs
>   commit `55ee71a` (run `47877111385`) the advisory job passed again and
>   the Android lane failed in 14 `UiSemanticsTest` tests because the runner
>   could not download a test library (`MavenArtifactFetcher`, an
>   `IOException` from the network); the same lane had passed on the same
>   code an hour earlier. The final state is on PR #63.
> - **Hand check through the screen, same day, on the owner's "Yes, go"**
>   (the branch build installed again; driven by the agent, not by the
>   owner; `session.json` copied aside and put back). The five-step basics
>   test in the [review note](reviews/2026-12-01-beta-fixes.md):
>   1. Passed. The restored session opened as "• Untitled — YES Master".
>      Ctrl+S asked for a name; after saving `handcheck-deps094.ams.json`
>      the title read "handcheck-deps094 — YES Master" with no dot.
>   2. Passed. Intensity dragged from 50% to 85%: the dot appeared. Ctrl+Z:
>      50% again and the dot went.
>   3. Passed. With a change pending, Ctrl+O showed "Unsaved changes" before
>      any file picker. Cancel changed nothing. Ctrl+O again, Save: the
>      title lost its dot, then the Open picker appeared.
>   4. Passed. With a change pending, Ctrl+N then Don't Save: the app was
>      empty and the title read "YES Master".
>   5. Passed. In Advanced, `0.4` typed into Adapt Strength without Enter,
>      Ctrl+S (the project saved, the value committed), then `5` typed: the
>      box read `0.45` and playback did not start. Space was not pressed.
>
>   Import and export: Import audio with `No Ceiling.wav` (analysed, 2:34,
>   source -14.9 LUFS), then Create Master with the defaults. The app
>   reported "Master created · -14.0 LUFS"; `ffprobe` reads the file as
>   24-bit 44.1 kHz stereo, 154.92 s. **The file is byte-identical to the
>   master the public 0.9.3 made from the same song with the same settings
>   on 2026-12-03** (40,991,900 bytes, SHA-256 `cded18f0…cdedf`). The source
>   file's size and date are unchanged. The run's 21 log lines hold no
>   error or warning. Dialogs, file pickers, the Standard and Advanced
>   layouts and the waveform drew normally in the screenshots. The PC was
>   put back on the public 0.9.3 again afterwards, with the same two
>   checksums as above.
> - **Not checked.**
>   - The Mac build. It cannot be built or installed on this PC; CI builds
>     and tests it, and nobody has installed it.
>   - A real in-app update. It needs a published release. Note which
>     updater does what: the 0.9.3 → 0.9.4 update is performed by the old
>     updater inside 0.9.3; the new one is first used for 0.9.4 → 0.9.5.
>   - The installer's own screens and Windows' unknown-publisher warning
>     (the installs were silent). No listening. The independent-FFmpeg
>     format matrix did not run here (this PC's FFmpeg is older than 9); CI
>     runs it.
> - **Seen and left alone, listed.**
>   - `serde_with` 3.20.0 (desktop and iPhone lockfiles) has a medium
>     Dependabot alert, GHSA-7gcf-g7xr-8hxj, fixed in 3.21.0. It is not in
>     the RustSec database, so the gate does not see it. It is a crash when
>     serialising one specific map shape; here the crate is used only by
>     Tauri's config code. Updating it to the current release (3.25.0)
>     would add twelve more packages, so it was left out of this change.
>   - `glib` 0.18.5 stays (the one ignored advisory; Linux only).
>     `minimatch` has a low, development-only npm advisory; the npm step
>     fails only on high.
>   - `Cargo.toml` says `rust-version = "1.85"`, but the resolved packages
>     now need Rust 1.90 (on `main` they already needed 1.88). Builds use
>     the pinned 1.100.0, so nothing breaks; the line is out of date.
>   - GitHub also lists `cookie`, `glib` and `serde_with` alerts against two
>     archived lockfiles under
>     `docs/reviews/evidence/2026-09-15-claude-audit/`. Nothing builds them.
>   - Draft PR #58 and Dependabot PRs #56, #59, #60 and #61 are covered by
>     this branch. Dependabot #37 (`tokio` 1.53.1) would not clear the
>     `tokio` warning; the fix is in 1.53.3.
> - **For 0.9.4, when the owner gives the word:** bump the version, merge,
>   run the release workflow, install the Mac build on the MacBook, then
>   prove the update from the public 0.9.3 on Windows and on a Mac.

> **2026-12-03 — 0.9.3 is published and the site offers it.** On the owner's 2026-12-01 word
> ("please if you can publish it, do so"), draft
> `yes-master-v0.9.3-manual-11` (release id `465817033`) was published from
> the office PC as GitHub's latest release at 2026-12-03T17:03:31Z, under the
> tag it was built with, not a pre-release. The tag is at `22f6dc0`.
>
> - **Before publishing.** `main` was still `22f6dc0`. The draft held 14
>   files: the 13 that `SHA256SUMS.txt` lists, plus that list (the handoff's
>   "13" counted the listed files). All 14 were uploaded by release run
>   `46804032507` between 04:31 and 04:35 UTC on 2026-12-02 and the draft had
>   not been modified since. Every line of `SHA256SUMS.txt` equals the digest
>   GitHub reports for that file. `latest.json` said `0.9.3` with every URL
>   under the tag.
> - **CI on `22f6dc0`** (run `46794382769`): ten jobs passed. "Dependency
>   advisories" passed its npm step (0 advisories) and failed at RustSec on
>   the desktop lockfile: 14 advisories and 2 denied warnings, the same set
>   0.9.2 shipped with (tracker C2).
> - **Owner decision, 2026-12-02 (advisories).** Release 0.9.3 now on the
>   tested Tauri and updater packages with the RustSec job red, as 0.9.2
>   shipped. The Tauri and updater dependency update moves to the next
>   release, 0.9.4, so it can be install-tested first. **This replaces the
>   2026-11-23 note** that the update would ship "as 0.9.3". The gate itself
>   is unchanged.
> - **What users get, checked without credentials.**
>   `releases/latest/download/latest.json` is version `0.9.3` and its three
>   URLs answer. The `.exe`, `.dmg`, `.msi`, the Mac update archive and
>   `latest.json` were downloaded from the public URLs and match
>   `SHA256SUMS.txt`.
> - **Installed check, Windows office PC.** The public
>   `YES.Master_0.9.3_x64-setup.exe` was installed over the 0.9.2 that was
>   there (silent install, `/S`); the installed app reports 0.9.3. Run in the
>   installed app: the five-step basics hand test (all five passed), import
>   of `No Ceiling.wav`, and Create Master to a WAV (24-bit, 44.1 kHz, 2:34,
>   reported -14.0 LUFS; the file was read back with `ffprobe`). The source
>   file was not changed and the app log has no error or warning lines from
>   the run. Details are in the
>   [review note](reviews/2026-12-01-beta-fixes.md) ("Hand test run on the
>   installed 0.9.3").
> - **Not checked.** Nobody has installed the Mac build (owner: install on
>   the MacBook, import a song, export). The installer's own screens and
>   Windows' unknown-publisher warning were not seen, because the install was
>   silent and started from a command line. The in-app update on a Mac has
>   not been observed. No listening. The private-song Rust lane was not run
>   for this release; no engine source changed since the last run.
> - **The in-app update works on Windows (same day, on the owner's "Yes,
>   test it").** The public 0.9.2 installer was put back on the office PC.
>   On launch it logged "update available: 0.9.3" and showed "Update
>   available — v0.9.3". One click on "Restart to update" and about three
>   seconds later the log read "YES Master 0.9.3 (build 22f6dc0 …)
>   starting", then "update check: up to date"; the installed files report
>   0.9.3 and the session came back. This is the first end-to-end proof of
>   the updater against a public release (tracker C14; go/no-go §3 (ii) is
>   now checked). Not run: the Mac update path, a copy installed from the
>   `.msi`, the failed-install recovery. Seen, not blocking: the relaunched
>   window did not take keyboard focus.
> - **Seen during the hand check; listed, not blocking.** Starting the app
>   while it is already open starts a second copy, and both copies write the
>   same autosaved session (the app has no single-instance guard; not new in
>   0.9.3). Space starts playback while a number box has focus; that is the
>   documented rule (`useTrackMaster.ts`, the Space handler), so step 5 of the
>   hand test holds for typed characters, not for Space.
> - **Website, on the owner's word ("Yes, update the site").** `6cc84cd`
>   points `RELEASE_METADATA` at 0.9.3 with the sizes and digests of the
>   public files; `57a1382` re-takes the three app captures with the pinned
>   browser (Chromium 149.0.7827.55; the ones on `main` came from a cloud
>   container with Chromium 158). On the office PC `npm test` passed (99
>   files, 1,100 tests) and `npm run verify:headless` passed (landing suite,
>   46 app checks). Production is Vercel deployment
>   `dpl_H6Lwb7xqSkawn59zVuutB2Vs5xBR`, built from `57a1382` through the
>   project's Git link; it is READY and holds `www.yesdsp.com` and
>   `yesdsp.com`. `npm run verify:landing-smoke -- https://www.yesdsp.com`
>   passed: the page is in `verified-public`, both download buttons point at
>   the 0.9.3 files, and those two links, the install guide and the release
>   page return 200. The previous deployment,
>   `dpl_EBWnfg17Co3XAwztU79UqMLoBd5W` (`68634a2`), is the rollback target.
>   This deploy also took the website demo fixes live (they had been waiting
>   in `main` for a site deploy). No installer was downloaded through the
>   site's buttons and run.
> - **Beta end date and its test.** The end date stays 2027-01-19 (owner).
>   The contract test used to derive it from `publishedAt` plus 56 days,
>   which would have moved it to 2027-01-28 for a release published on
>   December 3. The launch date now has its own constant, `BETA_LAUNCHED_AT`
>   (`2026-11-24`); the test pins that constant, derives the end date from
>   it, and requires the offered release to be published inside the window.
>   A new release cannot extend the beta. Not reviewed by anyone else yet.
> - **CI on `57a1382`** (run `47163990870`) was still running when this was
>   written; the advisory job is expected red at RustSec as before.

> **2026-12-01 — Beta fixes merged to `main`; released as 0.9.3 on
> 2026-12-03 (block above).** Two independent
> audits the same day found defects in the released 0.9.2. Sixteen fixes and
> eleven repairs were made on `claude/beta-fixes-90f815`, graded by the
> planning session at `de8e325`, hand-tested by the owner on the unsigned
> installer built from that commit, and merged as `6b482fd` on his word
> ([what changed](CHANGELOG.md),
> [review note](reviews/2026-12-01-beta-fixes.md)). At that merge the version
> was still 0.9.2 and nothing was released or deployed.
>
> That day's open items, with their state on 2026-12-03:
>
> - **0.9.3 was authorized, for this release only. Published 2026-12-03
>   (block above).** Before leaving on
>   2026-12-01 the owner said "please if you can publish it, do so" and "Yes,
>   update the site". Order: the project basics and the version bump land in
>   `main` with CI green; the release workflow is started by hand and makes a
>   draft; its files are checked against `SHA256SUMS.txt`; it is published as
>   the latest release under the tag it was built with; `latest.json` and the
>   public downloads are checked; then `RELEASE_METADATA` is updated and the
>   site is deployed and smoke-tested. The beta end date stays 2027-01-19.
>   Nobody will have run the Mac build before it goes out, and the owner was
>   told. If any step fails its check, stop there; do not publish around it.
> - **Ctrl+S is in `main`** (merge `0226706`, owner request 2026-12-01):
>   Ctrl+S saves over the current project file or asks when there is none,
>   Ctrl+Shift+S always asks.
> - **Project basics and version 0.9.3 are in `main` (2026-12-02) and were
>   released on 2026-12-03.** The unsaved-changes prompt, the window title, Ctrl+O, New
>   project (Ctrl+N), the two Ctrl+S follow-ups and the bump to 0.9.3 were
>   finished in a cloud session on `claude/beta-fixes-90f815` and merged.
>   Tests, build, the headless lane and the landing gate passed there
>   ([review note](reviews/2026-12-01-beta-fixes.md), "Project basics and
>   version 0.9.3"). Not graded by the planning session, by the owner's word.
>   The remaining steps (CI, the release workflow, the draft check,
>   publication, the download checks, the site) were done on 2026-12-02 and
>   2026-12-03; see the block above.
> - **What needs the office PC.** The private-song test lane and the Vercel
>   sign-in used for the site deploy live only there. The engine does not
>   change in the basics or the version bump, so the private lane is not
>   needed for them; the site deploy waits for that PC unless another
>   signed-in machine is used.
> - **Website demo fixes** are in `main` and go live with the 0.9.3 site
>   deploy the owner ordered ("Yes, update the site"). One of them renames the `load_error` analytics
>   property from `message` to `reason`.
> - **The feature stack** (`claude/advanced-layout-06d0cc`) does not have these
>   fixes yet. Merging `main` into it conflicts in ten files, a Smart Match
>   reference pick needs the project guard (`captureProject`), and the
>   wait-guard test will flag the stack's new async actions on purpose. Parked
>   until the owner says.
> - **Blocking bar (owner, 2026-12-01).** A finding blocks only if it loses a
>   user's work, produces a wrong master, or is hit in ordinary use. Anything
>   else goes on a list. Listed, not blocking (the fix plan's parking lot):
>   analysis is not refreshed when a file is bounced over in place; Cancel is
>   only checked after the source decode returns; the headless "Album keyboard
>   reorder" check is timing-sensitive on a busy machine.
> - Earlier audit items still waiting on the owner: F12, F14 and F15. F08
>   needs its own evaluation plan.

> **2026-12-01 — Independent audit of `4fef970`; fixes on two tracks.** An
> outside product and engineering audit reported 25 findings (F01 to F25).
> The planning session traced 13 of them in the code and all 13 were real
> (F08 and F09 overstated). Most are also in the released 0.9.2. Only F13,
> F09, F11 and a cancel gap in the gain staging exact pass are defects of
> the new features. The audit file is not in the repo, which is public: it
> stays in the git-ignored `test-output/audit-4fef970-20261201/` on the
> office PC.
>
> The owner approved fixing on two tracks the same day:
>
> - **This stack.** F13 (a song switch through Original carried the
>   previous song's limiter drive into the next song's Mastered playback)
>   is fixed, graded and on this branch from merge `0785ce0`
>   ([record](reviews/2026-11-25-auto-gain-staging-phase-c.md#f13-a-song-switch-through-original-2026-12-01)).
>   Parked until after the owner's listening pass, on the planning
>   session's recommendation: F09, F11 and the cancel gap.
> - **The release line.** Defects that exist in 0.9.2 are being fixed on
>   `claude/beta-fixes-90f815`, cut from `main`. Its plan
>   (`docs/plans/2026-12-01-beta-fixes-execution-plan.md`) and review note
>   are on that branch, not here. Its first tier passed the planning
>   session's grade at `445e880`: an autosave that cannot be reopened is
>   kept, opening a project is one clean step, Standard auditions what it
>   exports, and the receipt describes the rendered file. The other tiers
>   are in progress. That branch merges into this stack after its final
>   grade. Nothing merges to `main` without the owner's word.
>
> Open: everything in the 2026-11-30 entry below still stands. Audit items
> waiting on the owner: F12, F14 and F15. F08 (the tone scan skips a song's
> ending) needs its own evaluation plan, because fixing it shifts the
> measurements Smart Match and Adapt were tuned on.
>
> **A second audit the same day** tested this stack at `11ceeb9` and the
> release line at `b24c7bc` (file in the git-ignored
> `test-output/audit-feature-branches-20261201/` on the office PC). The
> planning session re-ran its reproductions and they held. For this stack:
>
> - **What this branch is.** It has the new features and F13, and none of
>   the release-line fixes. There is no combined build until the merge.
> - **To do at the merge.** A Smart Match reference pick started in one
>   project can land in another project that shares the song ID (two saved
>   copies of one project). The pick checks only a per-song request number
>   and that the ID exists, so it must also check the project identity the
>   release line adds. `engine.rs` conflicts where the gain staging render
>   meets the new cancel path, and both must survive. Ten files conflict in
>   a simulated merge. Afterwards, re-run the Standard audition, export
>   report and cancel tests on the merged result.
> - **Parked, needs its own plan after the merge.** A mix bounced over the
>   same file while its project is open keeps its old analysis, because
>   analysis is stored per song ID with no check that the file changed.
>   Mastered audition then stages gain from the old mix's stored level
>   while export measures the new file, so the two disagree until the song
>   is re-analysed. The stale analysis itself is also in 0.9.2. Traced in
>   code by the planning session; the audit's numbers were not re-run.
> - **On the release line.** The owner approved seven repair slices (R1 to
>   R7) for `claude/beta-fixes-90f815`: a short first section of a chained
>   Ogg is lost, autosave can prune the copy it just kept, a slow Open can
>   replace a newer project, Cancel is lost across modes, the export
>   comparator exits 0 on a difference, and two keyboard cases. Their spec
>   is being added to that branch's plan.
>
> A correction to earlier entries: `ebee875` is `origin/main`, not the
> release tag. The tag `yes-master-v0.9.2-manual-10` is `6b3c7bb`, twelve
> commits earlier, and the engine source differs by five lines (a lint
> cleanup). "Identical to the released engine" in the entries below means
> identical to `ebee875`.

> **2026-11-30 — Everything since the 0.9.2 beta independently verified;
> Checkpoint L-B passed.** Five Opus testers ran Smart Match, auto gain
> staging and the new Advanced layout at `1f55b21`, with a second agent on
> each serious finding
> ([note](reviews/2026-11-30-since-beta-verification.md)). With both
> features off, exports are byte-identical to the released 0.9.2 engine,
> and the default paths held every contract. Four defects were confirmed,
> none on a default path: Reach target delivers its worst pass when the
> peak check stops it (V1); the fast estimate plays 2 to 4 dB quiet for
> about 16 s when `Preview LUFS` or `Volume Match` is on (V2); the export
> receipt card never shows the gain staging line (V3); Smart Match
> overstates its moves when two EQ bands are dragged together (V4). Nine
> smaller defects and twelve notes are in the note.
>
> The owner approved starting the fixes the same day. The interface fixes
> (V3, V5, V8 to V11) and the engine fixes (V1, V2, V6, V7) are done and
> graded by the planning session, and together on this branch from merge
> `a2cad63` (the owner approved that merge; nothing merges to `main`). The
> rulings, results and measured costs are in the note.
>
> Open: the owner's hand test, run from this branch, which needs
> `Preview LUFS` on for a level comparison (the hand test says so); five
> wording decisions left for the owner (V4, V7's reason sentence, V12, V13
> and V6's label, listed in the note); a faster or bright-correct preview
> level, parked with the limiter-versus-final-check item; the callback
> bench and native audio probes, not run for these fixes.

> **2026-11-30 — Advanced layout relocation at Checkpoint L-B.** On branch
> `claude/advanced-layout-06d0cc` (stacked on auto gain staging; not merged,
> nothing pushed by the executor). After the owner's first look, the two
> Beta features left the Advanced rail
> ([plan](plans/2026-11-30-advanced-layout-relocation-execution-plan.md)):
> auto gain staging is in the Loudness Target block, Smart Match is a header
> control in the Equalizer header with a popover and bars on the graph. The rail,
> the workspace scroll and the deck height match main's at 1360×740,
> 1440×900, 1760×1125 and 1760×990 in every state (gates R1 to R3).
> Rulings at Checkpoint L-A: Space stays play/pause (R6 amended to click and
> Enter); `OWNER_DESK` is 1760×1125 because main's own rail scrolls at
> 1760×990; the popover lives in a portal. After the owner's look at the
> live build, the Smart Match header control was restyled as a sibling of the
> gain staging row (a state dot, the same small caps and Beta tag; the dim
> `Match` prefix is gone, `Match` is only the narrow-width label).
>
> Checkpoint L-B passed (see the entry above). Open: the owner's own look
> at his window size.

> **2026-11-27 — Auto gain staging at Checkpoint D: a fast estimate in
> audition for priority Clean.** On branch `claude/auto-gain-staging-bf8b35`
> (not merged; nothing pushed by the executor). On the reference song, a
> close-to-final sound plays about 1.4 s after a change and the exact result
> about 16 s after it; Reach target has no estimate and waits about 7 s.
> Approved on the planning session's recommendation: Clean only (option 1),
> and the 7-minute switch-on's 4.4 s against F2's 4.0 s. F1 passed on
> development and on the holdout (its second use). A fast estimate for Reach
> target and a faster finite-sinc half of the peak meter are parked with the
> limiter-versus-final-check item
> ([Phase C note, Slice 8](reviews/2026-11-25-auto-gain-staging-phase-c.md#slice-8-fast-settling-checkpoint-d)).
>
> Open: the owner's hand test; the Mac build.

> **2026-11-25 — Auto gain staging, Checkpoint C graded: build accepted;
> a listening pack and Slice 8 (fast settling in audition) come before the
> owner's hand test.** Approved on the planning session's recommendation:
> E4's one case (0.09 dB over the amended load condition) is accepted, and
> audition must settle faster before the owner tunes by ear in the app.

> **2026-11-25 — Auto gain staging at Checkpoint C: built end to end, off
> by default; waiting for the owner's hand test.** On branch
> `claude/auto-gain-staging-bf8b35` (not merged; nothing pushed by the
> executor). Engine, export, live audition and the Advanced switch are built
> ([Phase C note](reviews/2026-11-25-auto-gain-staging-phase-c.md)).
>
> - **Checkpoint B's items, approved on the planning session's
>   recommendation:** a faster step for Reach target only (at most 8
>   passes), a stop with its own line when a song's peaks hold it down, and a
>   regression pinning the limiter's level helper.
>   - Reach target now reaches the target in 129 of 136 development and 50
>     of 50 holdout cases; the other 7 are Funkorama, stopped by the peak
>     check.
>   - Under the amended acceptance, 19 of 20 cases pass. One took 0.59 dB
>     more limiting than the 12-pass reference, where 0.5 dB is allowed.
> - **Audition** resolves the gains with the export's own resolution. It
>   takes 8–43 s to settle a new combination of settings, depending on song
>   length (today: 0.9–2.4 s); settings already resolved apply in under
>   0.2 s.
>
> Open:
> - **Owner:** the hand test in the Phase C note. Whether the on version
>   sounds better is the owner's call.
> - **Planning session:** E4's one case over the amended load condition, and
>   whether to speed up audition settling (ideas in `IDEAS_BACKLOG.md`).
> - **Mac:** the Swift receipt model change is uncompiled.

> **2026-11-25 — Auto gain staging at Checkpoint B (graded the same day; see
> above): built into the engine
> and export, off by default; waiting for the planning session's grade.** On
> branch `claude/auto-gain-staging-bf8b35` (not merged; nothing pushed by the
> executor). The interface and live audition (Slices 5–6) are not built
> ([evaluation](reviews/2026-11-25-auto-gain-staging-evaluation.md)).
>
> - **Seven of the eight gates pass,** including the holdout, run once.
>   - Switched off, the app renders exactly as today, and exports are as fast
>     as before.
>   - With the switch on, the frozen rule holds through the real export. G
>     hits the target in 764 of 900 development cases against today's 605.
> - **E4 fails as written in its Reach-target half.** Reach target reached
>   the target in 109 of 136 development cases.
>   - 20 of the misses need 7–10 resolution passes; the frozen limit is 6.
>   - 7 are one song that today's final peak check holds down.
>
> Open:
> - **Planning session:** grade Checkpoint B and decide E4's Reach-target
>   half: more passes, or a bigger step for Reach target only.
> - **Mac:** the Swift receipt model change is uncompiled.

> **2026-11-24 — Auto gain staging, Checkpoint A graded: build G.** As
> written the rule selected S. The planning session overrode it, approved on
> its recommendation: S fails the reference song's tone check and lands on
> target less often than today. G's two R1 misses were a threshold written
> too tightly. R1a (a limiter-load condition) was tried and dropped. R1b and
> R1c are frozen and both hold on the development data. Phase B (Slices 2–4)
> is under way. History in the plan's "Checkpoint A: graded".
>
> **Earlier the same day — Auto gain staging at Checkpoint A: measured
> offline; the rule selects S; waiting for the planning session's grade.** On branch
> `claude/auto-gain-staging-bf8b35`, stacked on Smart Match (not merged, not
> pushed). No product code changed
> ([plan](plans/2026-11-24-auto-gain-staging-execution-plan.md),
> [Phase A note](reviews/2026-11-24-auto-gain-staging-phase-a.md)).
>
> - **Measured:** 61 development songs × the four Standard Styles × −14, −11
>   and −9 LUFS, each rendered three ways: today (T), turn-down first (S) and
>   two gains (G).
> - **G** passes five of the seven conditions. It hits the target in 674 of
>   732 cases against today's 594. It keeps a median 2.6 dB more punch where
>   today turns a song down. It fails R1 on 2 cases (worst −0.21 dB against a
>   −0.1 dB limit) and R4 on 3 cases.
> - **So the rule selects S.** S qualifies on R1, R3 and R7. It fixes only the
>   "flattened, then turned down" case, lands on target 21 times fewer than
>   today, and re-voices the Styles at low targets.
>
> Open:
> - **Planning session:** graded on 2026-11-24 (build G; see above).
> - Only 5 quiet, dynamic development pieces were available; the plan asks
>   for 6 before the holdout.

> **2026-11-24 — Found in today's app: the limiter and the export's final
> true-peak check can disagree by about 2.8 dB.** Not fixed; it needs its own
> investigation.
>
> - **Funkorama** (44.1 kHz), Tape at −9 LUFS: the limiter holds every sample
>   at or below −1.10 dBFS, but the qualified true-peak meter reads
>   +1.80 dBTP. The export turns the master down 2.80 dB and delivers
>   −12.71 LUFS. With Universal it delivers −13.15 LUFS for both −11 and −9.
> - Smaller pull-downs (0.2–1 dB) are common at −9 on dense songs.
> - Detail in `docs/IDEAS_BACKLOG.md` ("Analysis / DSP internals") and the
>   auto gain staging Phase A note, surprise 1.
> - The limiter and the final check stay on that plan's do-not-touch list.

> **2026-11-24 — Smart Match at Checkpoint C: interface built; owner hand test
> and merge/push decision needed (O1).** On branch `claude/smart-balance-2e58b2`
> (not merged; the planning session pushes after its review). Smart Balance
> (automatic tone fixing) was dropped, and **Smart Match** (the user picks a
> reference song) replaces it, approved on the planning session's
> recommendation ([plan](plans/2026-11-24-smart-match-execution-plan.md)).
>
> Slices 7 and 8 are built. Standard has one Smart Match row under Loudness
> (Beta); Advanced adds the six-band strip and the Match amount slider; the
> Track receipt carries the render's Smart Match line. It fits the 1360×740
> minimum window without moving any existing control. With no reference the
> chain stays bit-identical. G6 stays recorded as failed as written, accepted
> with the limitation now stated in `docs/PRODUCT.md` and
> `docs/APP_BEHAVIOR.md` and in a second Advanced caption.
>
> Open:
> - **O1 (owner):** the eight-step hand test in the plan, run with
>   `npm run tauri dev` from the branch; then merge and push.
> - **Mac:** the Swift model change (the optional receipt digest in
>   `NativeMasteringBridge.swift`) has not been compiled; it needs a Mac
>   build.
> - **O2 at release time:** the owner's real-session landing plates predate
>   Smart Match; the Standard plate will not show the row once it ships.

> **2026-11-24 — Smart Match at Checkpoint B: built and measured; graded.**
> The planning session accepted G6, which failed as written, with a documented
> limitation, and the work continues to Slices 7 and 8. On branch
> `claude/smart-balance-2e58b2`. The planning session pushed it as a backup at
> `89d884d` after its review; nothing is merged. Smart Balance (automatic
> tone fixing) was dropped, and **Smart Match** (the user picks a reference
> song) replaces it, approved on the planning session's recommendation
> ([plan](plans/2026-11-24-smart-match-execution-plan.md)).
>
> Slices 3–6 are built: the decision function, the setting and the chain, the
> reference measurement, the readout and receipt, and the evaluation runner.
> With no reference, Smart Match is off and the chain is bit-identical. There
> is no interface yet (Slice 7).
>
> Of the evaluation's gates, 9 of 10 pass. **G6 (gap closed end to end) fails**
> on development and on the holdout. Smart Match's own EQ closes about half
> the gap, as designed. On loud released masters, though, Universal's
> compressor and limiter give back part of any tone change in sub, bass and
> air. Corpus mixes and the owner's song pass almost everywhere.
>
> Rulings from the planning session:
> - G6 is accepted with a documented limitation;
> - mono references are accepted;
> - there are locked lines for a 0% amount and for a track without a
>   six-band profile;
> - a signal-chain readout bug is to be fixed before Slice 7.
>
> Results: `docs/reviews/2026-11-24-smart-match-evaluation.md`.

> **2026-11-24 — Smart Balance at Checkpoint A: provisional range measured;
> owner grade needed (O2).** On branch `claude/smart-balance-2e58b2` (not
> pushed, not merged). Dan changed decision D8: the healthy range is first
> measured from a free, openly licensed library and labelled provisional,
> to be re-measured if he adds his own songs. Slice 2 measured 55 of its 57
> tracks (41 build, 14 held out). The other two duplicate test-corpus pieces,
> so they were kept out. Findings, in
> `docs/reviews/2026-11-24-smart-balance-reference-range.md`:
>
> - The range is wide, about ±5 to ±10 dB per band, and its edges are unstable.
> - "It’s a coat" sits inside in every band, so Smart Balance would leave it
>   alone.
> - Three of four finished corpus mixes would be corrected.
> - An in-sample forecast says gate G3 needs the widest allowed settings and
>   a lower boost cap to pass.
>
> No product behavior changed. Slices 0–1 history, baseline numbers and the
> deviation log are in the plan's "Execution status" section.

> **2026-11-24 — Smart Balance planned; nothing built yet.** Dan asked whether
> the next move is a DAW plugin like LANDR's or a smarter engine. Decision:
> **smarter engine first, plugin later**, because a plugin cannot analyze a
> whole file and so needs a decision engine that works from a short listen.
> "Smarter" means rule-based decisions from measurements, with no trained model
> and no "AI" wording. Phase 1 is **Smart Balance**: an automatic tone
> correction that runs before the Style, plus a readout of what it did. Owner
> decisions, all recorded in the
> [execution plan](plans/2026-11-24-smart-balance-execution-plan.md): it ships
> as a switch that is **off by default** and bit-identical when off; proof is
> measured gates with held-back songs, not a listening sitting; Standard gets a
> switch with one plain line and Advanced gets a tone strip; the healthy range
> is measured from the owner's own folder of 40 or more released songs, with
> only numbers committed; correction is gentle (the share corrected equals
> Adapt Strength, capped at 3 dB cut and 2 dB boost per band); Album stays
> unadapted. Reference matching and smart drive are later phases. The Adaptive
> Compressor, confidence gating and album character stay gated off and are not
> part of this work. **Correction to an earlier same-day note in chat:** the
> September research branch is not missing work; its head `4c139b4e` is in
> `main`. **Owner item open:** put the reference songs in
> `private-audio-fixtures/reference-masters/` on the office PC (the folder
> exists and is git-ignored). **Not done:** no code, no measurement, no public
> claim. Execution is intended for a separate Opus session.

> **2026-11-24 — The Windows CI lane runs its Rust tests again (tracker C17).**
> On the owner's word, the Rust 1.100.0 clippy findings were fixed now rather
> than with 0.9.3. `1573b47` changes three loops in a behavior-preserving way
> (one iterator rewrite; two binomial loops kept in index form under a scoped
> allow). Before/after output of the peak meter and spectrum matches byte for
> byte. In CI run #379, attempt 2, "Windows desktop and host bridge lanes" passed
> clippy, 722 Rust tests and both bridge host tests on 1.100.0. The macOS lane
> is still waiting on GitHub's Apple Silicon capacity. **Owner decision ("Yes,
> pin to 1.100.0"):** the CI, encoder and release workflows now install exactly
> Rust 1.100.0, enforced by a contract test; bumping is a deliberate step
> (`docs/TESTING.md`, Tooling Notes). Details and numbers are in tracker C17.

> **2026-11-24 (UTC) — The owner published 0.9.2 and the site is open.** Dan
> published draft `yes-master-v0.9.2-manual-10` as GitHub's latest release
> (2026-11-24T00:10:34Z; tag at `6b3c7bb`) and instructed: fill in the release
> config, deploy production, confirm the download button on yesdsp.com. Before
> the config changed, both installers were downloaded from the public URLs
> without credentials and matched the release's `SHA256SUMS.txt`, and the
> `/releases/latest` channel served the same `latest.json` (version `0.9.2`).
> `68634a2` fills `RELEASE_METADATA`, removes `noindex`, and teaches the
> headless landing check the open state; 916 frontend tests, typecheck and
> `npm run verify:headless` pass. Production is Vercel deployment
> `dpl_EBWnfg17Co3XAwztU79UqMLoBd5W`, built from that commit through the
> project's Git link; pushes to `main` still do not deploy. On
> `www.yesdsp.com` (where `yesdsp.com` redirects) the page reports
> `verified-public`, both download buttons point at the hashed files, the
> production smoke lane passes with every outbound link at 200, the robots tag
> is gone and so is the stale price line. **Dates:** `publishedAt` is the UTC
> date, `2026-11-24`; the beta therefore ends `2027-01-19` (56 days). On the
> owner's Pacific clock publication was November 23, which would give January
> 18; the later date was used. The landing page does not show the end date,
> though `docs/BETA_TESTING.md` said it was announced there. **Owner decision
> ("Yes, add Jan 19"):** January 19, 2027 stands, and the testing guide now
> states it, pinned to `betaEndsAt` by a contract test. **Not claimed:** no installer was run from
> the site, no in-app update has been observed, and this record holds no
> listening verdict or updater-key backup evidence. Still open: the licence
> wording against the beta terms (tracker C13), now that the download is
> public; email updates are off (C15); the announcement is the owner's.

> **2026-11-23 — Release run passed; draft manual-10 is the launch candidate.**
> On the owner's request the Release workflow was started on `main` at
> `6b3c7bb` (run `45283986699`). All seven jobs passed in about 57 minutes:
> Preflight, the three encoder qualifications, the macOS universal and Windows
> draft builds, and the audit. The derived-readiness audit (`4a4bdac`) ran on
> GitHub for the first time: it fetched the same run's rebuild proofs for all
> three targets with matching digests and passed. Draft
> `yes-master-v0.9.2-manual-10` (release id `456134497`, 14 assets) is
> **unpublished**; `releases/latest` still returns 404. `latest.json` links
> embed the tag name, so the draft has to be published under that exact tag, as
> the latest release and not a pre-release. **Owner decision ("Keep
> manual-10"):** this draft is the one to test and publish; there is no rebuild
> under a `v0.9.2` tag. Five older drafts remain on GitHub (tracker C1).
> Separately, GitHub dropped two Apple Silicon jobs of the CI run
> for the same commit for lack of machines, which skipped the desktop lanes;
> on the owner's word those jobs were re-run after the release run (tracker
> C17). Still open and owner-held: installed and listening checks on these
> bytes, the updater key backup, the licence wording (C13), publication and
> site activation. Nothing is installed, published or deployed.

> **2026-11-23 — Launch-day review; owner chose option A; three fixes.** Dan
> asked for a last engineering and interface look before launching. On
> `f1f89ef` every lane run on the office PC passes: typecheck, 908 frontend
> tests, `cargo fmt`, strict Clippy, 722 Rust tests and `npm run verify:headless`
> (landing plus 40 app checks). The app and landing interfaces were inspected in
> a browser preview at desktop, minimum-window and phone sizes. The review found
> the software ready and the launch steps incomplete; the short list is in the
> [launch tracker](LAUNCH_TRACKER.md) (C11–C16 are new). Dan chose **option A**
> ("go with A"): launch on the tested dependency set and ship the Tauri and
> updater dependency update as 0.9.3. Three fixes follow from that choice:
> the release audit no longer fails by constant and instead requires the
> relinking permission in the archived `LICENSE` plus this run's rebuild proof
> (`4a4bdac`); the public bug form and testing guide warn that a diagnostics
> report contains file paths, and the version hint points at Help (`8227936`);
> the eight development-only npm advisories are cleared with a byte-identical
> production build (`43d09c7`). CI's advisory job still fails at its RustSec
> step by that decision; the gate is unchanged. Open and owner-held: the
> licence wording against the beta terms (C13), the final build and its
> installed checks (C1), the updater key backup, publication and site
> activation. No installed-build evidence, listening verdict, release or
> deployment is claimed. The new audit step has not yet run on GitHub.

> **2026-11-23 — Relinking permission approved; launch tie-up merged.** The
> owner authorized merging `vera/launch-tie-up` (`9945fef..ec8b56f`). `LICENSE`
> now carries the LGPL relinking permission as section 7; the redistribution
> materials and release evidence still have to be regenerated for the changed
> terms. Also merged: draft public-beta terms (`docs/legal/BETA-TERMS.md`, not
> published), the owner's chosen contact address `yes@yesdsp.com` in the legal
> drafts (it does not receive mail yet), and a one-page
> [launch tracker](LAUNCH_TRACKER.md) with today's findings: the draft release
> is 19 commits behind `main`, 21 Dependabot alerts are open (the critical `zip`
> one is addressed by draft PR #58, which also moves Tauri to 2.12.7 and is
> unverified), and the live site shows prices the record calls not approved.
> No listening verdict, installed-build evidence or release authorization is
> claimed. Windows publisher signing is parked by the owner.

> **2026-09-22 — Mac testing resumed and the postponed checks completed.**
> Pulled `aec5f6e`, then exercised the actual installed M4 app, including
> offline playback/project/export, preset changes during preparation, Album
> cancellation/retry and Finder/external playback. Fixed a reproduced startup
> centering race that opened the fitted window partly off-screen (`76122a4`).
> Corrected the callback helper's background rate (`9379feb`); six actual
> 256-frame/96 kHz-load runs have zero deadline misses or device errors.
> Frontend (905 passed, 3 skipped), full Rust/fixture (716 passed), explicit
> encoder matrices, 40 app browser cases, final window regressions and strict
> checks pass. Clean ARM package `9379feb` is installed; two fresh launches and
> offline playback pass. The owner's original session is restored, app closed.
> Code is pushed to `main`; its [CI](https://github.com/DanielKinsner/yes-master/actions/runs/35791097861)
> is running, while both prior main runs are fully green. See the
> [resumed Mac report](reviews/2026-09-22-mac-resumed-verification.md) for hashes,
> evidence boundaries and release gates. Final listening, Focusrite, the audible
> completion hiccup and release authorization remain separate.

> **2026-09-22 — Preview wait: peak measurement now uses multiple cores.**
> Dan chose option (a). Qualified peak passes split independent blocks across a
> bounded worker budget (logical cores minus two, at most 16) and merge in block
> order (`f34b80e7`). On the owner fixture with his saved-style settings (Clarity
> 85%, -11 LUFS, 96 kHz file, 48 kHz device) cold preview preparation fell from
> 30.0/29.6 s to 8.4/8.6 s on the 24-thread office PC, with identical gains,
> loudness, peaks and device PCM. Exports and Album receipts use the same path.
> Exact-equality regressions, the slow fixture lane (721 passed), strict Clippy,
> iPhone/Android bridge lanes and six muted native callback runs (0 deadline
> misses, 0 device errors either way) pass. Open: owner hand check of preset
> switching, an external interface (Focusrite) check, the
> completion-boundary hiccup and the other preview priorities. See the
> [follow-up](reviews/2026-09-22-preset-preview-investigation.md#follow-up-multi-core-peak-measurement-implemented).
> Mac timing and installed interaction are now recorded in the resumed report
> above; they do not replace the owner's by-ear check.

> **2026-09-22 — Whole-project review fixes (owner option A).** A read-only
> review found no launch blocker. Dan approved three interface-only fixes, now
> on `main`: global shortcuts stand down while an aria-modal dialog is open
> (`c3f251de`; Space/A/arrows previously acted behind Help), unchanged playback
> ticks no longer re-render the app (`dcc34025`) and waveform bars build once
> per track (`6798cb0c`). New regressions fail on the previous code. 908 frontend
> tests, typecheck and `npm run verify:headless` (landing plus 40 app checks)
> pass; refreshed landing captures are pixel-identical to their predecessors.
> Browser-preview measurements (development build, Advanced view): main-thread
> work fell from about 620 to 43 ms/s while paused and to 392 ms/s while playing.
> No DSP, preview-preparation, sound or export behavior changed; no native or
> installed-build evidence is claimed. Remaining review items (preview-wait
> parallelism, meter-only rendering, App.css consolidation, landing WebP) stay
> open as owner-prioritized follow-ups.

> **2026-09-22 — Preset preview delay and loudness-control investigation.**
> The owner's supplied Coat source matches the installed Windows session's
> frame counts. Three cold 96 kHz preview preparations total 30.6–32.8 seconds
> across logged stages, explaining most of the reported approximately 40-second
> wait. The [investigation](reviews/2026-09-22-preset-preview-investigation.md)
> identifies duplicate measurement, reuse and gain-handoff optimization candidates,
> confirms shared target state, and explains the hidden live-meter labels.
> The end-of-preparation hiccup remains unproven: existing callback probes cancel
> before this completion boundary. All 63 focused frontend tests pass. This is
> investigation evidence and a concrete next diagnostic, with no app changes,
> new listening verdict, installed fix or performance improvement claimed.

> **2026-09-22 — Real Mac launch verification conducted.** The downloaded
> `e6db1f4` universal candidate installs on the M4 and passes native import,
> audition, WAV/M4A plus Album export, external playback and project/error
> recovery checks. Five complete outputs pass independent checks. The local
> combined branch preserves the earlier Mac fixes and corrects a Mac label
> squeeze; 902 frontend tests, 711 desktop tests, explicit encoder matrices,
> 40 app browser cases and actual device timing/lifecycle checks pass. Corrected
> ARM build `fb89d63` is packaged and installed, with the original session restored.
> The owner explicitly postponed its final native recheck and offline journey
> after the Mac locked, and authorized integrating/pushing the fixes and status
> document to `main` for cross-machine handoff. See [the scoped evidence](reviews/2026-09-22-mac-launch-verification.md).
> Those postponed checks were subsequently completed in the resumed record
> above. Existing release gates remain;
> this authorization does not activate a release or website deployment.
> **Main transfer completed:** `60c526a` is pushed and verified on GitHub. Its
> [exact-main CI](https://github.com/DanielKinsner/yes-master/actions/runs/35744259967)
> was running at that handoff and has since passed all 11 jobs, separate from
> the passing local/candidate evidence.

> **2026-09-22 — Launch candidate prepared; public release remains NO-GO.** Dan requested all
> applicable tests, end-to-end computer use and visual polish. The isolated
> [launch preparation record](reviews/2026-09-21-launch-preparation.md) records
> Advanced layout integration, dependency/CI repairs, current export copy,
> responsive corrections and completed local suites. Frozen candidate `e6db1f46`
> has verified Windows/universal Mac draft assets and an installed Windows M4A
> check; full CI `35700809284` completes successfully. The draft audit retains the
> unresolved recipient-permission/release gate. Research policies remain unadopted. Real Mac,
> final listening, relinking, key recovery and public updater evidence remain
> separate; downloads are not activated by preparation.

> **2026-09-21 — Advanced control alignment corrected after owner review.**
> The original `ab420654` label/value collision also blocked reset clicks.
> The first fix (`68983921`) passed collision checks but the owner rejected
> its uneven wrapping. The revised two-row grid keeps every label/readout on
> one line and puts compact reset icons in a fixed slot beside each slider.
> Auto retains an inactive icon so editing cannot move the controls. Full
> labels, numeric formats and reset-to-Auto semantics are preserved.
> Browser checks now cover minimum header spacing, row/track alignment and
> stable Auto/mixed/edited layouts in Track/Album at 1360, 1440 and 1920 widths.
> These focused checks and 32 affected component/behavior tests pass. Visual
> captures include all three states at each width; evidence is under ignored
> `test-output/text-overlap/` in the installation worktree. The full
> `npm run verify:headless` gate passes (landing and 38 app scenarios).
> Windows packages built at `b7eebf49`; the installed app/encoder were verified
> and the app reopened with a responsive window. The previous autosaved session
> was backed up locally. Enlarged browser captures establish the visual review;
> native window responsiveness does not substitute for native visual inspection.
> Work remains on `codex/fix-advanced-text-overlap`; no DSP change, main merge
> or public push is included.

> **2026-09-21 — Completed research main push authorized.** Dan requested
> committing and pushing the completed checkpoint. The [integration record](reviews/2026-09-21-research-main-integration.md)
> reviews the 16-commit research delta, verification and existing remote CI
> failures. A main-branch Vercel guard preserves the no-deployment boundary.
> Subsequent experiments remain local on a separate research branch; no sonic
> policy, release, private-audio commit or deployment is authorized.

> **2026-09-18 — Broader coverage and Metal follow-up verified.**
> Dan authorized continuing evidence collection. The [completed results](reviews/2026-09-18-universal50-and-metal-results.md)
> add 24 independently verified whole files and reuse eight Funk/Rich outputs,
> completing original-level Universal 50 current/single pairs at -14/-9 across
> all eight development sources. The fixed selector yields four qualified targets,
> five character-qualified shortfalls and seven explicit character fallbacks.
> All eight -9 singles fail a character limit. A separate two-file reproduction
> of the retained Metal +3 dB lead passes every unchanged limit at Universal 50/75
> and -14, preserving more attack than current processing while clearing the
> zero-offset candidate's tone failure. Tone margins are narrow (0.031/0.028 dB).
> This supports a future bounded search in both directions, with processing
> choice separate from delivery gain. It does not rewrite the fixed selector
> or adopt +3 as a shipping constant. Native evaluation costs, whole-file checks,
> source/settings hashes and preflight corrections are recorded. C1's final
> source/preset/control contract, quiet-copy coverage for the corrected policy,
> runtime freeze, C2 holdout and C3 adoption remain open. Main stays `ab420654`;
> normal app behavior, preset intent, gated features and release status are unchanged.

> **2026-09-16 — Broader presets, target reuse and recovery verified.**
> The [new results](reviews/2026-09-16-preset-and-target-reuse-results.md) complete
> sixteen broader preset/target outputs and four prepared-target outputs, all
> independently checked whole files. Only one of eight broader control/single
> pairs meets both the frozen character and target limits; two retain qualified
> character with a shortfall and five remain explicit character fallbacks.
> Dense-preset intent is preserved; no universal shipping constraint is inferred.
> Reusing prepared PCM preserves its character across a target change. Retaining
> the existing prepared peak/loudness facts then cuts paired finalization means
> from 7.636–8.272 s to 0.256–0.319 s with **16 bit-identical complete outputs**.
> Including one-time preparation, two evaluations use 40.0–52.7% less observed work.
> These are offline stage measurements, not an app-wide speedup. Develop processing
> choice separately from delivery gain and retain valid buffer/facts; C1's final
> source/preset contract, C2 and C3 remain open. No new shipping policy is enabled.
> After the power interruption, Realtek opens and fresh muted callback checks
> pass (659 gain / 609 EQ callbacks, zero misses/errors). Earlier endpoint-open
> failures remain preserved with cause unresolved; fixed-256/listening proof is
> not inferred. Local main stays `ab420654`, with experiments on the separate branch.

> **2026-09-16 — Dynamics research checkpoint verified; experimental direction chosen.**
> Dan chose the recommended dynamics-preserving direction for experiments when
> reaching a target would flatten punch/section contrast. He wants a polished
> result without routine explanatory caveats for users. Keep diagnostics in
> research evidence, retain accurate meters/results and deliberate strong-processing
> controls. This does not adopt shipping thresholds, a selector or a UI redesign.
> The [new results](reviews/2026-09-16-single-first-development-results.md) record
> 12 single-first and 10 follow-up rows passing complete independent output checks
> (16 new WAVs, preserved/reused anchors). Funk, Aphelion and Baby satisfy the
> frozen single-candidate character/target limits; Metal and Rich retain tradeoffs.
> Extra search costs 74.707 s of evaluation without a clear replacement for their
> current processing under those limits. Include the corrected control among
> eligible results in the next frozen selector. That [selector](reviews/2026-09-16-control-inclusive-selector-protocol.md)
> is now implemented and verified by 11 regressions plus existing whole-file
> reselection: Rich keeps current processing; Metal remains an explicit character
> fallback; the three qualifying singles remain selected. C1 contract/regression work,
> C2 holdout and C3 adoption remain open. The power-outage recovery verified all
> saved report hashes; no completed audio experiment needs restarting.

> **2026-09-16 — Local fixes merged; separate dynamics research resumed.**
> Local main is `ab420654` after verified selective integration. No push occurred.
> `codex/mastering-dynamics-research` starts at that exact main state; the original
> `codex/mastering-quality` remains at `03df038a`. The next
> [frozen development checkpoint](reviews/2026-09-16-single-first-development-protocol.md)
> measures current processing and the existing single candidate on the remaining
> five development sources, with two retained reproduction anchors. Existing
> character limits remain experimental. Comparison-control cost is counted;
> native response, offline evaluation and independent verification stay separate.

> **2026-09-16 — Selective local integration authorized.** Dan approved preparing
> and testing the fixes, merging the verified selection into local main, then
> resuming dynamic-range/quality research on a separate branch. See the
> [integration record](reviews/2026-09-16-mastering-fixes-integration.md).
> The selected result on `codex/mastering-fixes-integration` is verified for local
> main: 897 frontend tests, 716 desktop tests including four private-fixture
> checks, headless UI, both bridges and Windows packaging pass. Four fresh
> whole-song device outputs match prior WAVs exactly and pass independent checks.
> Native lifecycle and callback checks pass on the working monitor fallback;
> the current default Realtek endpoint refuses stream opening and its cause
> remains unresolved. The original research branch and evidence are preserved.
> Resume experiments on `codex/mastering-dynamics-research` after local integration.
> The review pause below is
> superseded. No push, release, deployment, spending, private-audio commit or
> automatic sonic-policy adoption is authorized by this direction.

> **2026-09-16 — Owner review first; sound experiments paused.**
> Dan wants to review the local correctness, playback, measurement, performance
> and readout changes before any main integration, with possible beta inclusion.
> The [review guide](reviews/2026-09-16-mastering-fixes-review.md) pins the current
> code/research snapshot at `f88f042b` on `codex/mastering-quality`, based on local
> main `7534f612`, and separates app changes from interleaved experiment tooling.
> Pause new sound experiments and DSP variations. After the fixes are approved
> and merged, pursue sound research on a separate branch from verified main.
> The automatic sound-priority choice is deferred; do not ask for it during this
> review. The LANDR comparison motivated investigation, and the owner now separates
> demonstrated defects from broader mastering improvements. It does not establish
> a fundamental architectural failure or the competitor's internal processing.
> Preserve all frozen evidence and private fixtures. B3's remaining validation
> limits and existing release gates remain explicit; unfinished C/E research is
> not a new blanket beta requirement. No merge/push/release/deployment is authorized
> now. The active next step is owner review, superseding the continuation below.

> **2026-09-15 — Mastering-quality implementation active locally.**
> Dan authorized implementation, testing, internal docs and small local commits
> in the existing checkout. `codex/mastering-quality` starts at local `7534f612`;
> no push/main merge/release/deployment/spend or private-audio commit is authorized.
> The [checkpoint ledger](reviews/2026-09-15-mastering-quality-implementation-evidence.md)
> records A1/A2, B1, D1/D2 and C0 complete locally; B2's qualified core is integrated
> with explicit reference/official-sequence limits. Frozen evidence/fixtures remain intact.
>
> **B3 remains in progress.** Track, rendered preview and Album finalizers pass,
> including programme joins and component PCM parity. Production Original/Mastered
> conversion now uses the actual opened device configuration and the encoding's
> pre-encode PCM rate. [Device preparation](reviews/2026-09-15-device-gain-preparation.md)
> fixes the independently confirmed whole-Imaginal device-rate ceiling miss.
> All 32 retained-output core checks and 16 first-placement original-source cases
> pass whole-file independent verification. The first placement at `9ebd2f81`
> subsequently exposed brief 9.37-12 dB transition dips. The corrected placement
> preserves compensated DSP crossfades and verifies actual landed/SRC PCM using
> cached raw facts; all eight equal-output transition cases now match exactly.
> Full desktop/private fixtures (505 library tests), strict Clippy, both bridges
> and 606 loaded native callbacks pass. All **16 corrected whole-source outputs**
> now match their prepared PCM exactly and independently pass peak/LUFS checks.
> A subsequent [combined-gain correction](reviews/2026-09-15-combined-gain-transition.md)
> removes a 1.023 dB bump during inverse device-correction/Volume Match edits.
> Six normal/interrupted cases now stay within 6.472e-7 dB; 507 library tests,
> full private fixtures, 655 rapid-gain and 606 EQ-edit native callbacks pass.
> Broader dynamic boundaries and the final-result UI contract remain open.
>
> Latest actual-device preparation/application is **44.962/45.142 s** initially,
> **2.010/2.244 s** for a new target, and **75/191 ms** for a cached target. Raw DSP
> is reused; actual gain/SRC and whole-file delivery checks still run on new targets.
> Source/file and device caches cap retained PCM at 288/192 MiB. The loaded native
> session observes **48.741 s wall / 47.516 s CPU / 722 MiB peak working set**.
> Preparation, output application, callback responsiveness and session cost remain
> separate; these are not isolated speed comparisons or new listening evidence.
>
> B4 has 316 independent encoded technical checks, exact FLAC/AIFF PCM parity and
> unclipped MP3 receipt readback. Lossy ceiling misses remain explicit/advisory;
> bounded headroom/re-encoding experiments do not justify automatic adoption.
> [C1 development](reviews/2026-09-15-drive-prototype-protocol.md) has 517 original
> coarse/refined deliveries plus 960 quiet-copy renders, complete metrics and
> 243 independently passing quiet-copy selected/control files. The separate filter-precision
> correction reduces tested normalized-copy differences to at most 5.96e-7 with
> unchanged coefficients, at 19-29% extra chain CPU in loaded paired trials.
> Its full validation and preserved old references are recorded in
> [gain-copy diagnosis](reviews/2026-09-15-drive-gain-consistency.md).
> A [normalized-reference selector experiment](reviews/2026-09-15-drive-selector-reference-experiment.md)
> completes all eight sources: preserving candidate/fallback consistency improves
> from 73/96 to 96/96, while original-group fallbacks increase from 18 to 21.
> Character/fallback limits remain open. The [actual-analysis diagnostic](reviews/2026-09-15-source-analysis-gain-results.md)
> completes 48 analyses: normalized-copy coefficients match 48/48, versus 33/48
> with actual-level analysis. Original versus normalized-source coefficients
> match 24/24. No analysis policy, automatic sonic policy, control mapping or
> unseen-holdout result is adopted.
> A [low-drive diagnostic](reviews/2026-09-15-drive-small-signal-results.md)
> retains four exact controls and eight new independently protected outputs.
> Lower drive clears Piano's contrast failure but lands at -18.7 for a -14
> request; Imaginal's attacks recover with a large miss and changed tone.
> All four low-drive pairs fail the frozen numerical convergence limit, so no
> linear reference or revised selection rule is claimed.
> The subsequent [fixed lower-drive grid](reviews/2026-09-15-drive-lower-grid-results.md)
> adds three exact controls and nine freshly independently protected whole files.
> With unchanged character limits, Coat/Piano/Imaginal select -14.000/-14.804/
> -18.142 LUFS for a -14 request. The single rule suffices for Coat; its other
> candidates cost 62.405 s of additional audio evaluation. Target-first retains
> Piano/Imaginal dynamics failures. These are development findings; owner
> direction, broader corrected-chain validation and C2/C3 remain open.
> [Saturation calibration](reviews/2026-09-15-saturation-calibration-results.md)
> retains isolated continuity/antialias comparisons, eight independently verified
> native finite-filter cases and **16 independently passing whole-song outputs**.
> Four current controls are exact and four f64-only controls pass numerical
> isolation. Filters redistribute limiter activity without resolving C1 character
> failures. The serial long-filter chain costs 68-148 s on these songs; table reuse
> is negligible. A separate accumulation trial improves long-filter processing
> 8.12% but regresses the short filter 11.10%.
> A separate AVX experiment subsequently reduces paired short/long processing
> cost 16.61/31.79% on this host, with all eight outputs exact against the prior
> four-accumulator version and independently qualified. Its scalar fallback is
> also exact; the existing whole-song timings remain serial-filter evidence.
> Earlier block-interval exceedances,
> actual-device/selected-C evidence and owner calibration/listening remain open.
> Preset intent and gated constants are unchanged.
> No installed/Mac/release verdict follows from this local implementation.

> **2026-09-15 — Revised mastering plan: useful upfront preparation is an owner priority.**
> Dan accepts longer initial analysis/preparation for demonstrated audio quality,
> fidelity and subsequent interaction benefits. The [revised plan](plans/2026-09-15-mastering-quality-implementation-plan.md)
> makes C0 an early preparation/quality/performance experiment alongside A/B1/D1;
> offline C no longer waits for B2/B3 production integration. It compares a
> single-render source-relative rule, attenuate-only processing and bounded
> search, using checked research references before production adoption. Initial
> wait, prediction-settling time and live audio responsiveness are separate
> measures. Numeric sonic limits/control mapping remain open; the agent owns
> candidate calibration and validation. This request updates the plan, with
> production implementation and existing calibration gates unchanged.

> **2026-09-15 — Mastering implementation planning draft prepared.**
> The [code-grounded plan](plans/2026-09-15-mastering-quality-implementation-plan.md)
> separates SRC correctness, qualified final-output protection, automatic-drive
> prototyping, existing-control accuracy and saturation calibration. Receiving-
> machine restoration verified 3,543 objects / 4,507 paths. A fresh locked Windows
> harness build reproduced On/Off/257-frame WAVs byte for byte after diagnosing
> source line-ending differences in an isolated copy. Current production is
> unchanged. Automatic dynamics limits and control mapping remain proposals;
> planning is not production adoption, new listening approval or release work.

> **2026-09-15 — Final mastering research synthesis; next step is implementation planning.**
> Claude's blind report and unblinded reconciliation are archived with original
> seals, scripts/settings and raw measurements. The [authoritative synthesis](reviews/2026-09-15-mastering-quality-final-synthesis.md)
> resolves disagreements and corrects overclaims/reference-meter errors in both
> investigations. Recommended order: SRC correctness; final-rate peak protection
> independent of LUFS targeting; bounded source/target-aware drive; existing
> Density/readout accuracy; separately calibrated saturation/antialiasing.
> The [fresh-agent prompt](prompts/2026-09-15-mastering-quality-planning-handoff.md)
> and [transfer guide](reviews/2026-09-15-mastering-quality-transfer.md) support
> another machine. Fresh On reproduction and five pruned Claude witnesses match
> their recorded WAV hashes. Preserve defaults, gates and prior listening verdicts.
> This closes the requested research/reconciliation, not production implementation
> or release activation. The independent sibling is a folder without Git; no
> cleanup was performed by the final pass. Earlier entries below are history.

> **2026-09-15 — Independent report received; targeted follow-up prepared.**
> Claude Fable completed its report in the separate review workspace. All 18
> sealed files match their recorded hashes. The report overlaps on excessive
> upstream processing and peak discrepancies, recommends an attenuate-only
> policy, and reports additional no-target/short-input ceiling failures; these
> are its findings, not yet a completed cross-investigation replication.
> [The explicit unblinded follow-up](prompts/2026-09-15-mastering-quality-targeted-replication.md)
> directs matched-condition tests and a separate reconciliation report. A verified
> 74-file text/source checkpoint is retained under ignored `test-output/`; unique
> rendered audio remains in the review workspace. Keep that workspace through
> reconciliation and verified evidence preservation. Nothing was deleted or
> changed in production; the targeted follow-up itself has not been run here.

> **2026-09-15 — Independent review prepared at the owner's request.**
> A separate source/audio workspace and [neutral question-led prompt](prompts/2026-09-15-independent-mastering-audit.md)
> support a fresh Claude Fable assessment without earlier findings or experiment
> tooling. [Coordinator instructions](reviews/2026-09-15-independent-audit-setup.md)
> explain context isolation, sealing results and later reconciliation. The review
> itself has not been launched; no independent verdict or production change is claimed.

> **2026-09-15 UTC / September 14 Pacific — Mastering-quality recommendation completed.**
> [The expanded investigation](reviews/2026-09-15-mastering-quality-recommendation.md)
> retains byte-identical owner exports and adds seven licensed pieces, 192 pilot
> delivery measurements, input-level robustness and 504 native mechanism cases.
> It recommends source/target-aware drive ahead of global density/Adapt retuning;
> exploratory -14 tests meet target and independent ceiling in all 12 tested
> source/level conditions. -9 tradeoffs, input bounds and peak failures remain.
> Separate SRC buffer/short-input defects and native-versus-independent peak
> discrepancies are demonstrated; an isolated SRC correction passes 45 conditions.
> Production adoption and its application/bridge/fixture checks remain separate.
> Defaults, calibration gates and prior listening verdicts are unchanged. No new
> owner questionnaire is needed. [Portable scripts](../scripts/research/mastering-quality-20260915/README.md)
> accompany the recorded evidence; the older audio archive remains intact.

> **2026-09-14 — Density Auto thumb question added to the continuation.**
> The owner asks whether Auto should display the preset's default and how that
> should interact with Adapt strength. [The UI follow-up](prompts/2026-09-14-mastering-quality-continuation.md#additional-owner-question-where-should-density-auto-place-the-thumb)
> recommends a thumb tied to requested density (preset default while Auto), with
> source-adaptive processing shown separately. Adapt must not move the requested
> value. Preserve null Auto state and current sound; wording/implementation remain
> pending. No UI or DSP change was made in this handoff update.

> **2026-09-14 — Owner requests an evidence-led quality recommendation.**
> The owner has limited test music and reports that the five A–E clips are too
> subtle for a useful naked-ear choice. This is not a listening pass, preference
> ranking or proof of equivalence. [The continuation prompt](prompts/2026-09-14-mastering-quality-continuation.md)
> asks the next agent to acquire suitable additional material, run objective
> mechanism/robustness tests, use LANDR as an empirical benchmark, and make a
> reasoned recommendation. Do not stop at “it is subjective” or repeat the same
> listening task as the next gate. Existing defaults and calibration gates remain.

> **2026-09-14 — Research prepared for cross-machine continuation.**
> [The transfer guide](reviews/2026-09-14-research-handoff.md) indexes the retained
> pricing, competitor, control and DSP proposals and versioned measurement CSVs.
> The owner explicitly authorized GitHub transport of the preset audio/evidence.
> A separate research draft holds the verified archive; ordinary Git clones keep
> audio/build outputs ignored. This is evidence transport, not preset approval
> or application release activation. Follow the guide to download and restore.

> **2026-09-14 — Dynamics stages investigated with exact export reproduction.**
> [Native diagnostic research](reviews/2026-09-14-dynamics-stage-investigation.md)
> reproduces both owner On/Off WAVs byte for byte. Eighteen local renders isolate
> compressor/saturation/limiter combinations, density/adaptation settings and
> input trim. Saturation and limiting contribute more to reduced peak contrast
> than the compressor switch on this fixture; Adapt demonstrably eases compressor
> gain reduction. Source/target-aware drive and saturation mapping are the next
> research priorities. Five anonymous equal-volume clips are ready locally.
> No DSP/default/gate/UI changes or listening verdict; no repeat owner export needed.

> **2026-09-14 — Density/adaptation integration proposed.**
> In response to the owner's design question, [the recommendation](reviews/2026-09-14-yes-export-vs-landr.md#proposed-integration-of-density-and-adaptation)
> keeps compression amount in Advanced and presents global “Adapt to track”
> primarily as automatic behavior, with strength in expanded controls. Preserve
> current defaults/saved values, fix the Auto thumb, and show backend-resolved
> effects. This is a proposal, not an adopted redesign or a DSP change.

> **2026-09-14 — Owner Compressor On/Off comparison completed.**
> [Measured pair](reviews/2026-09-14-yes-export-vs-landr.md#completed-owner-comparison-compressor-preset-versus-off)
> holds Universal 75 / Adapt 50% per owner instructions. Both measure -9.0 LUFS;
> Off raises LRA from 3.1 to 3.6 LU and crest from 8.95 to 9.42 dB. On exactly
> matches the earlier YES export. Compressor mode contributes to the density,
> but most source/LANDR peak-contrast difference remains with it Off. Remaining
> stage attribution is unresolved. These files need not be requested again.
> No DSP, preset or gate changes; all source files remain unchanged.

> **2026-09-14 — Density/adaptation controls reviewed after export comparison.**
> [The follow-up](reviews/2026-09-14-yes-export-vs-landr.md#follow-up-preset-density-and-adapt-strength)
> confirms named-preset density defaults to 0.50, while Adapt strength (default
> 50%) reduces eligible preset processing. Intensity is separate. Code review
> found an Auto density thumb parked at zero and an idle “Effective compression”
> summary that omits adaptive trims; these presentation issues remain unmodified.
> 24 existing frontend tests passed. The export does not identify which dynamics
> stage caused its lower peak contrast; no DSP or preset changes were made.

> **2026-09-14 — Actual YES export compared with LANDR references.**
> [Independent measurements](reviews/2026-09-14-yes-export-vs-landr.md) of the
> owner's Universal Intensity 75 file show -9.0 LUFS / 3.1 LU LRA / -2.6 dBTP,
> versus LANDR High at -9.4 to -9.5 LUFS / 3.8 to 3.9 LU / -0.3 dBTP. YES has
> lower peak contrast and more relative side/upper-treble energy on this source.
> Exact build and other export settings remain unspecified; no listening winner
> or general ranking is claimed. DSP and source audio are unchanged.

> **2026-09-14 — LANDR/Waves DSP research and reference measurements refreshed.**
> The owner supplied the existing reference folder and asked whether competitor
> analysis time suggests missing processing. [The assessment](reviews/2026-09-14-landr-waves-dsp-assessment.md)
> remeasures the source plus seven saved masters, checks native source adaptation,
> and separates vendor disclosures from proprietary unknowns. It recommends a
> fair current-engine benchmark, then calibrated per-band dynamics and bounded
> corrective tonal balancing. No fresh YES/Waves render or listening verdict is
> claimed; DSP, preset voicing and calibration gates remain unchanged.

> **2026-09-14 — Desktop-plus-phone bundle proposed in pricing discussion.**
> The owner proposed one desktop and one mobile experience for one purchase price,
> and asked about mechanical competitor audio tests and the perception of $49.
> [The pricing follow-up](reviews/2026-09-14-pricing-assessment.md#follow-up-mechanical-comparison-a-phone-bundle-and-the-meaning-of-49)
> records the existing reference runner, a fair benchmark approach and the bundle's
> value. Final price, purchase/restore terms and availability remain unsettled;
> this discussion does not certify mobile releases or impose a device-count limit.

> **2026-09-14 — Pricing reopened for competitive assessment.** The owner
> explicitly said the former $29 founder / $49 standard figures are not fixed.
> [The product and market assessment](reviews/2026-09-14-pricing-assessment.md)
> recommends testing $49 introductory / $79 standard for a qualified paid 1.0;
> that is agent judgment, not an adopted price. The existing free-beta duration
> is unchanged. Final prices and purchase terms remain open.

> **2026-09-14 (afternoon) — Website try-it rebuilt with the desktop's source analysis.**
> On `vera/web-tryit`: the browser engine now compiles the desktop's `analysis.rs`,
> `guardrails.rs` and `confidence.rs` by path, so the demo adapts each style to the
> whole track exactly as Track Master does (confidence and Adaptive Compressor stay
> off, as on the desktop). Worker pool + render cache + neighbour prefetch make
> style/loudness switches ~30 ms once warm; decode is at the file's own rate; seek
> and keyboard control added; no verdict/warning text anywhere; scratch page and
> duplicate binaries deleted; `npm test` now fails if the checked-in WASM drifts
> from the desktop sources (`npm run build:tryit-wasm` fixes it). Six Tauri
> commands are `cfg`-gated for the wasm target; no desktop behavior changed.
> Volume Match stays in the card, off by default (owner decision, same day).
> [Evidence](reviews/2026-09-14-web-tryit-rebuild.md). Not a deployment.

> **2026-09-14 — Website audition improvements authorized and implemented locally.**
> On `vera/web-tryit`, loading now waits for Play; explicit Original/Mastered,
> retained pause position, app shortcuts, excerpt/seek controls, compact layout
> and worker-based preview updates implement the owner's requested follow-through.
> Desktop DSP simplification stays deferred. The browser preview's source-analysis
> limits are visible. [Changes and verification](reviews/2026-09-14-web-tryit-audition.md)
> include a pre-existing beta-copy test mismatch; this does not activate a release.

> **2026-09-14 — Main integration authorized; local production files excluded.**
> The owner requested all necessary launch changes on main and appropriate ignore
> rules. The local `YES_Master_Video_Packet/` and private signing/recovery material
> are ignored; the packet remains on disk. Resumed installed Windows checks passed
> Standard/Advanced M4A export, Album cancellation/retry with advancing audition,
> and external playback. The historical pause did not recur; its cause remains open.
> [Exact installed evidence](listening/2026-09-14-windows-launch-candidate.md).
> Completed CI at `f5976299` passed all three encoder and archived-source rebuild
> jobs, but failed downstream on the missing independent-decoder environment and
> renamed beta-date row. Both setup issues are corrected. Later `cf1ddc21` also
> exposed an intermittent Intel Mac Album PCM comparison failure; strict equality
> remains and failed synthetic files will now be retained for diagnosis. Overall
> CI/release readiness is not green. This integration does not activate downloads
> or publish a desktop release.

> **2026-09-14 — Launch fixes and replacement Windows review package prepared.**
> Fixed M4A edit-list duration rounding and both Mac encoder configuration
> failures. Both Mac architectures passed encoder/application-format qualification
> in run `34861723641`; the overall CI run remains pending. New source-rebuild
> coverage runs at `f5976299`. The installed Windows candidate remains exact
> `cf3ddcc9`, with verified signatures and local modified-library rebuild proof.
> See [the launch ledger](plans/2026-09-14-launch-readiness.md) and
> [candidate record](listening/2026-09-14-windows-launch-candidate.md).
> User Escape stopped desktop input. Preserve the September 9 baseline PASS;
> the changed installed behavior, Mac hardware, recipient permission, key recovery
> and actual release/updater transaction still need their applicable evidence.

> **2026-09-14 — Beta duration settled.** The owner selected **eight weeks from
> actual launch**. This supersedes the provisional October 31 end date. At the
> verified public release transaction, set the public beta end date to the
> actual publication date plus 56 calendar days; do not start the clock during
> candidate preparation. Engineering/CI follow-through is authorized.

> **2026-09-14 — Launch readiness refreshed; demo removal prepared locally.**
> The owner asked to get YES Master launched without a demo video. Removed the
> inactive hero demo button and unavailable-video note; release metadata remains
> closed. Live GitHub main is `af406855`; its CI run `34402480068` completed
> **failure**, not merely pending: both Mac encoder builds stop at
> `configure_host[@]: unbound variable`, and Windows encoder qualification reports
> an M4A frame count of 88332/88337. Desktop/bridge jobs were skipped by dependency.
> These are observed failures; the Windows decoder/encoder cause is not established.
> GitHub still has only the frozen beta.1 draft. The production site's HTTP entry
> point returns 200, which does not prove release availability or browser behavior.
> See the [current launch assessment](plans/2026-09-14-launch-readiness.md).

> **2026-09-09 — Export formats implemented; Windows candidate installed.**
> [Live implementation evidence](plans/2026-09-09-export-formats-evidence.md)
> records U2–U5 completion, the qualified Windows encoder, 859 frontend and 643
> Rust passes, 38 headless checks and independently verified native Track/Album
> files. [Candidate `7cd36ab6`](listening/2026-09-09-export-candidate.md) has exact
> NSIS/MSI hashes, verified updater signatures and source/relink rebuild proof.
> U1 Mac and U6/U7 release gates remain open, including one unexplained audition
> pause, disconnected/player/listening/accessibility and exact remote CI evidence.
> Owner confirmed Mac verification must wait for a later Mac session. Continue
> Windows and independent release preparation. Existing installed Windows
> `07021f1b` owner PASS remains valid for its named scope. No release activity authorized.

> **2026-09-09 — Export and beta launch implementation plan written.**
> [Export formats and public beta launch plan](plans/2026-09-09-0857-feat-export-formats-beta-launch-plan.md)
> details encoder qualification, all desktop export flows, installed package checks,
> candidate preparation and activation. The proposed launch set adds FLAC, AAC/M4A,
> standalone AAC, Ogg Vorbis and AIFF to WAV/MP3; ALAC/Opus are explicit follow-ups.
> These are planning recommendations, not implemented capabilities or publication approval.

> **2026-09-09 — Installed Windows owner check PASSED, all five checks.**
> Installed and launched 0.9.2 from exact `07021f1b` with a verified clean build
> stamp; existing session preserved. 240 focused tests and 19 checks through the
> real Windows audio output passed, plus independently decoded WAV/MP3 exports.
> [Five simple owner checks and precise evidence limits](listening/2026-09-09-installed-check.md)
> replace a broad repeat questionnaire for this sitting. The owner reported
> "actually ran through all those tests. all 5 passed". The named Windows baseline
> is approved; do not reopen that same questionnaire. Continue with broader
> export support and launch preparation, testing the changed behavior. This
> signoff does not certify a future format expansion or Mac release artifact.

> **2026-09-09 — Owner clarified broader export-format intent.** MP3 was an
> example of the desired range of delivery formats, not the complete request.
> The intended product should export the major audio formats users need,
> covering its supported import formats and additional useful delivery formats.
> Current picker extensions are WAV, MP3, M4A, AAC, FLAC and OGG; implemented
> desktop export choices are WAV and MP3. The September 5 MP3 checkpoint remains
> completed evidence for that increment, not closure of this broader requirement.
> See [the expanded export scope](plans/2026-09-05-export-options.md#broader-export-format-scope--owner-clarification-2026-09-09)
> for the distinction between the owner's requirement and the proposed format set.

> **September 6 end-to-end launch audit:** native Mac import/audition, WAV/MP3,
> Album cancellation/retry/order, project persistence and damaged-input recovery
> were exercised with Computer Use. Export selectors/title branding, Standard
> meter containment, stale Album retry receipts and direct access to Album files
> were corrected. Independent measurements checked five delivered files.
> See the [audit ledger](reviews/2026-09-06-launch-readiness.md) and
> [owner checklist](reviews/2026-09-06-launch-readiness.html). Local checks do not
> clear the replacement-candidate, exact installer/updater, MP3 distribution or
> targeted listening gates. No publication or new owner decision is implied.

> **September 5 follow-through implemented locally (verification continued September 6 UTC).**
> Return to start/Home, pointer/keyboard reorder with insertion and edge scrolling,
> stable Track/Album header/timeline geometry, incremental analysis/profile readiness,
> selected-track automatic Preview LUFS, and WAV/MP3 mastering export are implemented.
> This supersedes the implementation-pending annotations in the historical interview
> entries below. WAV remains default; MP3 defaults to 320 kbps with 256/192/128.
> Track/Standard encoder tests preceded Album batch/continuous implementation and
> tests, as authorized. No settings reset, converter, preset retuning or release.
> See [checkpoint 9](plans/2026-09-05-listening-follow-up.md#checkpoint-9--completed-owner-follow-through)
> for actual evidence and the remaining platform/listening limits.

The single place where **genuinely-open work** and **decisions only the owner can
make** are logged so nothing gets silently dropped. Companion to
**docs/CHANGELOG.md** (shipped history) and **docs/IDEAS_BACKLOG.md** (wishlist).

Generated 2026-06-22 from the docs-hygiene recon. Update this file as threads
close rather than letting them rot in scattered docs.

> **Transport follow-up — accepted interaction contract, now implemented in checkpoint 9.**
> Add Return to start beside Loop under Play/time (center it in Standard, where
> Loop is absent). No end button for symmetry. Jump to 0:00 while preserving
> playing/paused state; a finished track stays paused. Keep Original/Mastered
> and processing settings. Disarm an active loop first, retaining its drawn
> region so it can be re-enabled. Keep Home consistent with the new action.
> Improve row dragging with a discoverable handle, insertion feedback and edge
> scrolling, preserving selection/settings/playback and keyboard reordering;
> implemented scope is Standard, Track and Album. Pointer capture replaces the
> previous Album-only HTML drag path; verification is recorded in checkpoint 9.
>
> **Right-rail overflow and mode-switch Width flash — corrected locally.**
> Reproduced Album's hidden Adapt Strength tooltip expanding a 279px scrollport
> to 388px. Bound the tooltip to the shared control grid without hiding overflow.
> Track/Album sections and Export now align in matching Manual states at
> 1360×740, 1440×900 and 1920×1080, with hover/focus checked. Width retains the
> same track's previous position while a mode change resolves, with pending
> accessibility/hover status; obsolete replies remain rejected. New browser
> coverage measures the rail itself and samples transitions. Native Windows
> Track/Album captures also show matching rails and no horizontal scrollbar.
> Vertical scrolling remains available where controls exceed window height. Ceiling
> shows -1 Auto on Track versus -1 Custom on Album: current captions distinguish
> unset automatic from explicit settings, not just equal displayed numbers;
> read-only session inspection confirmed both null and explicit -1 settings.
> Both modes use the same caption rules; no sound setting is changed to align labels.
> Owner asked why Render audit WAV is needed. It produces a temporary offline
> track WAV using the shared renderer, not an improvement to live preview and
> not an Album-plan proof. **Owner decision:** remove the entire Tools section
> and audit-render action; ordinary Export is sufficient for checking a saved
> file. Internal renderer/verification tools remain. UI removal is implemented
> in checkpoint 7. Checkpoint 8 records the overflow/Width fix and evidence limits.

> **2026-09-05 — MP3 purpose clarified in owner interview.** MP3 is a smaller-file,
> broadly playable choice within the normal mastering export. The owner rejects
> a separate conversion workflow or Original-source export selector. This
> supersedes the earlier interpretation of the listening notes as requiring
> conversion without mastering. Preserve existing DSP/delivery behavior at 0%
> Intensity; do not add bypass or special workaround explanations. Normal meters
> and export claims remain truthful. **Quality choice settled:** 320, 256, 192
> and 128 kbps, with 320 kbps selected by default in the same selector in Standard
> and Advanced. WAV remains the default export format. MP3 is not implemented
> by this decision.
> **Explicit follow-up clarification:** 0% was only a hypothetical workaround,
> not an MP3 default or requirement. MP3 uses the user's chosen preset, Intensity
> and controls just like WAV. Selecting the encoding never resets mastering
> settings or selects 0%.
> **Scope and sequencing settled:** implement Track Master MP3 in Standard and
> Advanced first. The implementing agent tests the encoder, normal mastering
> export and delivered-file contracts, then proceeds to Album batch/continuous
> export once those pass. The owner explicitly authorizes that continuation;
> no additional owner approval or owner testing is required for this dependency.
> Verify Album's own cases as well. This does not authorize publication/release
> or replace any separate listening/signoff requirement for sonic changes.

> **2026-09-05 — Album manifest presentation settled in owner interview.**
> The owner accepted `metadata/manifest.json`, with the concern that users
> should not receive an unexplained file. Keep audio files separate and explain
> the supporting export details in the in-app receipt using plain language:
> these files are not needed to play or share the audio. Update paths, links and
> cleanup together; preserve existing exports. Implemented in local checkpoint 6.
> **Filename choice also settled:** Track uses `Song_mastered.wav`; Album uses
> `01-Song_mastered.wav`, with one underscore. Album numbers follow the final
> left-rail arrangement at export, not worker completion order. Code inspection
> confirms the current rail tracks feed the plan in order and the plan assigns
> one-based positions used by export filenames. Apply the suffix to new default
> names only; preserve existing exports and collision/source protection.

> **2026-09-05 — Loading workflow settled in owner follow-up interview.** Make
> each imported track usable as soon as its analysis/profile is ready, show
> progress for remaining tracks, and prioritize playback over background work.
> The owner accepted this recommendation. Implementation must verify concurrent
> analysis keeps audition responsive and measure first-ready/batch timing;
> this decision is not evidence that the behavior is already implemented.
> Later settings changes can still require Preview LUFS measurement.
>
> **Automatic Preview LUFS also settled in the follow-up interview:** when
> Preview LUFS is already enabled for the selected mode, start measurement as
> soon as the selected track is ready. Show "Measuring," cancel obsolete work
> when switching tracks, and protect playback with bounded background work.
> Other imported tracks wait until selected; do not queue a full-track render
> for every import. Implementation and resource/lifecycle verification remain
> pending; this does not change the feature's enabled state or defaults.

> **2026-09-05 — Listening follow-up implementation underway locally.** Warm VM
> settings edits reproduced a 16.26 dB audio jump. Retaining applied same-source
> attenuation corrects that regression; strict Clippy and the full ordinary Rust
> suite pass. Native transition/stress and remaining fixture evidence are still
> open. See the [checkpoint ledger](plans/2026-09-05-listening-follow-up.md#implementation-evidence).
> Existing unrelated UI/capture work is preserved; no push or release authorized.

> **Local performance checkpoint:** playback PCM sharing eliminates repeated
> whole-source allocations; full-chain DSP still dominates Preview LUFS waits.
> Failure context now persists in diagnostics. Ordinary Rust and four actual
> existing-file contracts passed. See [stage evidence](listening/2026-09-05-follow-up-evidence.md)
> and [concrete unresolved output options](plans/2026-09-05-export-options.md).
> A further local checkpoint bounds preview workers across source/device changes
> and cancels obsolete renders between processing blocks; full fixture and bridge
> checks pass. Callback deadlines, audible dropout and targeted new listening
> remain open.

> **Native/UI follow-through:** Width pending display, inactive Standard region,
> mono Insight and automatically opened Album receipt are committed locally.
> Combined frontend 846 tests and 31 headless checks pass. Five-minute native
> high-rate transport/edit/A-B checks and an actual four-track Album export with
> independent FFmpeg receipt validation are recorded in the checkpoint ledger.
> This adds mechanical evidence, not owner musical signoff or a dropout verdict.

> **Landing design is parked.** Discussion reminders are in
> [LANDING_DESIGN_NOTES.md](LANDING_DESIGN_NOTES.md); they are not a task list.
> The owner is switching focus to software work.

> **2026-09-05 — Agent operating rules revised with owner approval.** Read
> task-relevant documentation, choose implementation details autonomously, and
> explore DSP/performance alternatives within authorized work. Use focused tests
> during iteration and affected integration lanes at coherent checkpoints; make
> coherent commits and preserve concurrent work instead of blindly pulling.
> Continue authorized work after progress reports, and update internal docs for
> decisions already made without another approval request. These rules supersede
> older generic full-reading, every-lane-per-commit, and stop-on-any-DSP rules.
> Product contracts, intentional sonic choices, gated feature decisions, and
> applicable publication/release authorization remain in force. See `AGENTS.md`
> and [the verification scope matrix](TESTING.md#choose-verification-by-scope).

> **2026-09-05 — Owner listening pass CONDUCTED; evidence and follow-up recorded.**
> Daniel listened in the native Windows app via `npm run tauri dev`, with Focusrite
> USB output/studio monitors, and reported build `e600a21` as verified. Read
> [the reconciled answers](listening/2026-09-05-owner-handoff.md) and
> [the follow-up plan](plans/2026-09-05-listening-follow-up.md); unchanged source
> exports and the reusable guide are linked from [the record index](listening/README.md).
> Normal A/B/playhead continuity, normal musical contrast, and the observed Track
> Master export comparison passed. The owner broadly likes the sound and wants
> taste left alone; the overall selection remains “Not ready / stopped here.”
> Remaining work is the recorded VM level jump, high-rate/long-file behavior,
> Width/Loud mechanical checks, loop/UI/export findings, and narrow coverage gaps.
> **Do not treat the listening session as pending owner, repeat the whole guide,
> or request details already supplied in prose.** New fixes need targeted evidence,
> not automatic approval from this earlier build. The required analysis/loading discussion
> and export choices were subsequently settled in the interview recorded above;
> implementation and verification continue under those decisions. This documentation integration does not retune
> presets, implement application fixes, or activate a release.

> **2026-09-05 — Listening-plan additions and performance exploration.** The
> owner supplied the existing load fixtures; [all 15 headers were verified](listening/2026-09-05-performance-fixtures.md).
> Do not regenerate those files. Add 384/705.6/768 kHz lag-without-timeout cases,
> capture the full intermittent switch error to the diagnostic log, and correct
> true-mono Source Insight labeling. The plan explicitly permits investigation
> and experiments with better DSP/measurement implementations for performance,
> with measured results and preserved correctness/sound contracts. Intentional
> sonic tradeoffs remain owner decisions; this is not a preset-retuning request.
> The manifest question offered exactly two options. The subsequent interview
> selected `metadata/` with a plain-language receipt explanation (recorded above). These additions update the plan, not application code.

> **2026-09-05 — Keep the live layout; remove only the Sign-off section.**
> The owner preferred the existing live page over the consolidation experiment.
> PR #31 was closed without merging; `codex/landing-tightening` remains parked.
> The owner then identified the pencil/blank-sheet photograph and its Sign-off
> caption on main for removal. This change removes that section and its unused
> component only. The surrounding export and sound-character sections, other
> studio imagery, native app and release/signup gates retain their live behavior.

> **2026-09-04 — Studio marketing website publication AUTHORIZED.** The
> owner approved the redesigned studio site and explicitly requested subtle
> animation, push/merge to `main`, and publication as the new live website.
> This supersedes the earlier no-deploy instruction for the marketing design.
> The existing `yes-master.vercel.app` domain, noindex, closed installer and
> signup gates remain unchanged. This is not authorization to activate the beta,
> tag/publish installers, spend on release services, retune DSP or enable flags.
> Release gates remain open; the September 5 listening results are recorded above.
> Visual/artwork evidence:
> `docs/landing-mockups/studio-redesign-verification.md`.

> **2026-09-04 — Correctness work authorized; release activity parked.**
> Owner requested implementation of the fresh solo audit findings, with
> regression tests, and deferred listening to **one combined pass toward the
> end**. No release spending, tagging, publication, or deployment is requested.
> Work/evidence ledger: `docs/plans/2026-09-04-audio-correctness.md`, merged
> to `main` for the owner's machine switch. Preset calibration and gated adaptive
> features remain unchanged. The requested combined listening session was
> subsequently conducted September 5; its results and limits are recorded above.
> Existing historical approvals do not approve subsequent fixes automatically.
> Follow-up implementation now includes bounded live metering, faster high-rate
> limiting, background cold Volume Match, worker reuse across A/B switches, and
> per-track Album target/peak receipts. See the same ledger for regression and
> local build evidence; September 5 follow-up findings now replace the missing-pass item.
> Owner tests via `npm run tauri dev` and accepts the current meter presentation.
> Minor follow-ups: explain the 0.2 LU independent LRA difference and include
> the numeric target on Custom export receipts. Neither is a confirmed audio
> defect. Private fixtures/local evidence do not travel with git.

> **2026-09-04 — Display-scaling owner hand-test CLOSED / PASS.** The
> installed Windows build stamped `e5943f4` was checked on the 4K office
> monitor at **250 %** and **300 %** scaling. Standard remained fully visible
> and manipulable without a center scrollbar; Advanced retained its intended
> center/right-rail scrolling; the 300 % result was crisp and complete. An
> accidental 350 % observation is not part of the gate. The follow-up fix
> makes startup zoom use the actual post-maximize webview client area instead
> of the monitor work area, with regression coverage. Remaining owner lane:
> beta.1 disposition + beta.2 tag, candidate install / final by-ear check /
> updater proof, publishing, and the landing activation phrase.

> **2026-09-01 — Friday ship plan executed (S1–S7); hero CTA stays
> copy-first (D10).** The decision-complete plan
> `docs/plans/2026-09-01-friday-ship-execution-plan.md` carries the owner's
> in-session decisions **D1–D11** in its §1 table: no custom domain (public
> URLs use the deployed origin), Dependabot PRs closed not merged, the beta.1
> disposition and beta.2 tag **not yet decided** (D3), window sizing in three
> tiers (D4), the Style/Preset vocabulary rule (D9), and the three taste
> calls (D11). Every executor slice shipped on `main` — `docs/CHANGELOG.md`
> (2026-09-01, ship-review entry) and the go/no-go §9 ledger name the exact
> SHAs and lanes. Still owner lane (plan §5): the beta.1 disposition + beta.2
> tag, install / by-ear check / updater
> proof, publishing, and the trigger phrase that unlocks the landing flip.
> **D10 in one line:** the fixed nav CTA is the all-axis acquisition control
> at every viewport; the hero CTA is gated horizontally only and may sit
> below the fold on short phones by design, because the introductory copy
> comes first. Owner-queue row T-03 is closed; the rule is permanent in
> `docs/TESTING.md` "Landing quality gates". No layout change.

> **2026-08-31 — Adversarial audit: `v0.9.2-beta.1` @ `c750da6` is
> AUDIT-BLOCKED / NO-GO pending owner disposition (not yet rejected).**
> Confirmed release-bound blockers (hostile-import panic, updater notice
> loss/recovery, sticky-TOOLS transparency, receipt accessibility, RustSec
> unsound blind spot). Remediation runs on
> `codex/launch-readiness-remediation` per
> `docs/superpowers/plans/2026-08-31-adversarial-audit-remediation-and-launch-readiness.md`
> (Claude's verified triage sits beside it). Beta.1's tag, draft release
> (379883047), and evidence stay frozen until the owner's Task-12
> disposition; U15–U17 do not run against beta.1.

> **2026-08-19 — The 2026-07-27 candidate (`v0.9.1-beta.1` @ `34f7c88`) is
> SUPERSEDED; the freeze is lifted. Owner decision.** Three weeks of
> feature/design work landed on `main` after the tag (movable EQ bands,
> bipolar knobs, Source Insight, the premium restyle, the four UI polish
> passes, the stuck-analysis fix), so the tagged bytes no longer match what
> will ship. Version is now **0.9.2** (three manifests + preview mock). Next
> candidate: install + the one listening sitting on current `main`, then
> re-run U14's gates and re-tag **`v0.9.2-beta.1`**; the 07-27 draft
> releases (`v0.9.1-beta.1` and the three stray `-manual-*` drafts) are stale
> and should be deleted on GitHub before the new tag. U15–U17 remain
> owner-lane. The freeze rule itself stands: it re-enters force at the next
> tag. Details: `docs/plans/beta-go-no-go.md` §Candidate freeze.

> *(Historical, 2026-07-27 — superseded above.)* **⚠ CANDIDATE FREEZE IN FORCE (U14 closed).** `v0.9.1-beta.1`
> sits at merge commit `34f7c88`; remote CI is green at that tip and the
> tag-triggered Release run `30294627200` produced the complete 9-asset draft
> release (unpublished). **Owner decision, same day:** the first tag run
> exposed three latent Release-workflow bugs (empty-but-set Apple env vars
> breaking ad-hoc codesign and forcing blank notarization; a draft-blind
> audit lookup that had never actually passed); the owner approved merging
> the proven branch fixes and moving the tag rather than deferring to U16.
> **Do not commit to `main` until U17 closes or the candidate is rejected** —
> branch and queue instead. Everything remaining is owner-lane: U15
> installed/listening gates → U16 release/updater transaction → U17 public
> activation. Details: `docs/plans/beta-go-no-go.md` §Candidate freeze and
> the U14 row in `docs/plans/2026-07-24-001-feat-public-beta-quality-plan.md`.

> **2026-08-25 — Owner decisions (in-session, Dan): listening gates approved;
> one final pre-launch check remains; mobile remediation unlocked.**
> 1. **Listening gates collapsed.** The owner has done meaningful listening
>    tests and approves the current sound. The separate owner-gated listening
>    threads — #4 (Manual Listening Gate), #5 (Reference Retune notes),
>    #6 (already-mastered matrix signoff), #7 (85%-lean distinctness confirm)
>    and Part B Q1/Q2 — are **closed as approved**, collapsed into **one final
>    by-ear check immediately before beta activation** (part of the U15
>    sitting). Do not treat them as open gates or re-queue them.
>    **Unchanged:** AC-5, Phase-B confidence, and album character stay gated
>    OFF — those are post-beta *calibration* sittings (D7), not launch gates.
> 2. **Space carve-out approved and shipped** (`167f066`): Space passes
>    through to checkbox/radio inputs (their only keyboard toggle); transport
>    everywhere else. Regression test verified red against the pre-fix handler.
> 3. **Single-key shortcuts (A / L / ?) ship as-is** for beta; a
>    disable/remap preference is post-beta polish.
> 4. **Mobile in-app remediation unlocked: U18 (iPhone) and U19 (Android)**
>    from the quality plan's parked chunk are now agent-lane work. U20
>    (mobile release evidence) stays parked; no distribution or parity claim
>    changes — desktop still ships first.

> **2026-08-20 — Adversarial-review follow-up (agent fixes shipped; owner
> clicks remain).** The confirmed findings from the 2026-08-20 review are
> fixed on `main` (loop-arm guard, npm + Rust advisory bumps in all three
> lockfiles, CI security-audit job, release-workflow hardening, go/no-go +
> README reconciliation — see `docs/CHANGELOG.md` 2026-08-20). **Owner
> actions still open, all free GitHub repo settings + one click each,
> recommended before the public beta:** enable Dependabot security alerts (+
> security updates), secret scanning with push protection, and private
> vulnerability reporting on the public repo (Settings → Code security);
> delete the four stale 07-27 draft releases; and note the hardened
> `release.yml` gets its proving run on the next tag/dispatch. Two feel
> decisions are queued in `docs/OWNER_INPUT_QUEUE.md` (Space-on-checkbox,
> single-key shortcut preference).

> **2026-07-03:** a hardening push is in flight on
> `harden/2026-07-03-hostile-input` — see
> `docs/plans/2026-07-03-hardening-plan.md`. It carries threads 11a, 11b, #13,
> the doc-accuracy checks (Part B 20/21), the preset-fingerprint harness idea
> (pairs thread #5), and RS-09 classification (Part B Q17) as riders, and it
> resolved Part B Q8 and (partially) Q11.

> **2026-07-05:** the owner's first hands-on smoke test (13 findings) was
> independently validated and the objective fixes shipped — see
> `docs/plans/2026-07-05-owner-smoke-fixes.md` for verdicts, refuted
> hypotheses, and the fix ledger. The design decisions it surfaced are Part B
> Q23–Q30 below.

> **2026-07-06:** a lean adversarial audit (July-push commits + audio/DSP hot
> areas + PRODUCT conformance + stabilization-risk; every finding
> skeptic-verified) confirmed 21 findings and the fix batch shipped same-day
> on main: pristine-process gate-default tripwires (a skeptic flipped the
> album-character gate ON and the whole suite stayed green — now impossible),
> one pinned decision point for play start position (F4 floor + loop-wrap
> confinement), cold-thread loop arm buffering, Mastered seek now keeps the
> newest live coefficients and restarts its LUFS meters like Original, album
> renders got the promised 1% progress throttle + per-stage timing line,
> above-stereo sources fold to stereo at decode (the audit's one HIGH:
> the stereo-native chain was mastering only a 5.1 file's front pair), and
> Help/comment copy drift was corrected. **The held items also shipped
> same-day:** the limiter bundle (ISP skip margin 1.2 → 1.26 with a
> coefficient-pinned test, warmup-aware ring indexing, denormal flush on
> envelopes/biquads) landed byte-safe — all 33 test binaries incl. the preset
> byte-identity snapshots and the fixture slow lane passed with NO snapshot
> regen needed — and the device-loss banner now emits on the backend LATCH
> edge, so a skipped stale mark shows no transient banner at all. Nothing
> from the 2026-07-06 audit remains open except Q26, which stays parked
> behind the 7a flip and is now tripwired by
> `src-tauri/tests/owner_gates_default.rs`.

> **2026-07-07 — Beta launch plan grilled & locked (Fable 5 session).** The
> decision-complete execution plan is `docs/plans/2026-07-07-beta-execution-plan.md`
> (strategy source: `docs/plans/2026-06-30-launch-plan.md`). Fifteen owner
> decisions (D1–D15) were locked; the load-bearing ones:
> - **D1** Beta = free public beta, **Mac + Windows together** (not Windows-first).
> - **D2** ~8-week timebox with a concrete flip date on the landing page; beta
>   users keep the $29 founder price.
> - **D3** Owner accounts (Apple Developer, Azure Trusted Signing, email provider,
>   GitHub Actions billing) start at payday (~2026-07-10); all secret-dependent
>   engineering is payday-gated, everything else proceeds now.
> - **D4** Email provider chosen at payday (Buttondown recommended); signup form
>   stays safe-disabled until wired.
> - **D5** Download flow = **ungated download button + optional email signup
>   beside it** — NOT email-gated. This **overrides** the "email-gated" phrasing
>   still in launch-plan §5/§7 (that phrasing is now stale; D5 wins).
> - **D6** Legal drafts are **not a beta gate** (owner researches independently).
> - **D7** One minimal owner listening sitting covers everything beta-blocking;
>   **AC-5, Phase-B gating, and album-character ship gated OFF in beta**, and are
>   calibrated post-beta. Keeps threads **#2, #3, 7a and Part B Q3/Q4/Q6 parked**.
> - **D8** Canon edits **A–G approved** (executed as beta-plan Slice 2) — closes
>   **#8** and Part B **Q7, Q9, Q10, Q11, Q12, Q13** (annotated inline below).
> - **D9** Mobile promise (owner's words): phones go live when the owner judges
>   them ready; they are Standard mode on phones by design and never fully mimic
>   desktop (4 presets, 3 loudness levels, fixed safe export). Closes Q7.
> - **D10** UX fixes **Q24** (per-track view memory), **Q25** (album subfolder),
>   **Q29** (autosave at analysis-complete) are in beta scope (Slices 3/4/5).
> - **D11** Technical calls confirmed: **Q27** export-during-export stays a hard
>   block + tooltip; **Q30** device-loss threshold stays 2 s; **Q16** min-window
>   is documented, not a layout slice; **Q23** width slider keeps the honest-Auto
>   treatment; **Q18** stereo_width stays Wave 10; **Q19** parked stays parked.
> - **D12** macOS ships as a universal binary; Intel-Mac smoke test is
>   non-blocking (the tolerance golden already removed Intel risk).
> - **D13** Beta version number = **0.9.0** (1.0.0 reserved for the paid flip).
> - **D14** Premium-parity UI pass is in beta scope (beta-plan Slice 9).
> - **D15** Owner verification devices: M4 MacBook Pro, current Windows box,
>   iPhone 16. No Android device — **Android stays parked**.
> - **D16 (owner, 2026-07-20)** The public beta must have a **$0 launch path**.
>   Apple Developer notarization and Azure Artifact Signing are post-beta trust
>   upgrades, not beta blockers. The beta may ship macOS ad-hoc / Windows
>   unsigned with clear Gatekeeper/SmartScreen guidance and release checksums.
>   The free Tauri updater signature remains mandatory. The download stays
>   ungated; optional email capture cannot block launch. This supersedes the
>   paid-account/email blocking parts of D3/D4.
>
> Post-beta parking lot (explicitly NOT this plan): paid-flip export gate +
> Lemon Squeezy activation, AC-5 / Phase-B / album-character calibration,
> Tier-1/Tier-2 adaptive follow-ons, mobile revival, Microsoft Store,
> Advanced/Studio tier.

> **2026-07-24 — Public Beta Quality Program opened; canon reconciled (U1).**
> The active forward queue is now
> `docs/plans/2026-07-24-001-feat-public-beta-quality-plan.md` (20 units in five
> sequential chunks, C1–C5, with a chunk status ledger inside the plan). U1
> landed the ground-truth reconciliation:
> - **Document precedence is now stated, not inferred.**
>   `docs/plans/2026-07-07-beta-execution-plan.md` is **executed history** — read
>   it for why D1–D16 were decided, not as an open queue.
>   The 2026-07-24 quality plan is the **active forward queue**.
>   `docs/plans/beta-go-no-go.md` remains the **live release gate**; the quality
>   plan feeds it rather than replacing it. Recorded in AGENTS.md/CLAUDE.md
>   Required Reading.
> - **`docs/OWNER_INPUT_QUEUE.md` created.** Owner-blocked questions accumulate
>   there and are answered in batches; an agent never stalls a chunk and never
>   invents an owner decision. Seeded with five open questions: founder-window
>   dates/terms, newsletter provider + consent/retention/sender, beta end date,
>   public announcement date/publication authorization, and whether
>   `docs/legal/` drafts ship as-is. **When one is answered it moves here** and
>   the queue row is struck through.
> - **`docs/CAPABILITY_EVIDENCE_MATRIX.md` created** — every public landing
>   claim, platform statement, pricing statement, and beta promise bound to a
>   named evidence source (KTD5/R5). The audit found 26 claims: 12 proved, 6 to
>   qualify, 1 to remove as unconditional (the `/releases/latest` download CTA —
>   there is no verified full release behind it today), 4 owner-blocked, 2
>   settled policies with no public surface yet. U5/U6/U7 execute the verdicts;
>   U1 only made the list exist.
> - **Four canon conflicts named and fixed** (documentation reconciliation only,
>   no product decision changed): the landing brief forbade the "coming to your
>   pocket" language the shipped page uses; the brief's Cross-platform pillar
>   claimed mobile in the present tense; AGENTS.md/CLAUDE.md still called
>   landing-page scope an open owner decision while their own Non-Negotiables
>   (and D16) already said it was in scope; and the two beta documents had no
>   stated precedence. The brief now carries an explicit **Mobile status**
>   section permitting exactly one date-free "not currently available" sentence.
> - **An exact-commit evidence ledger** (R17/KTD12) was added to
>   `docs/plans/beta-go-no-go.md` §9 rather than creating a fourth release
>   checklist. It also carries the candidate-freeze declaration; the freeze is
>   **NOT in force** (no candidate tagged).
>
> Nothing in this block changes an owner decision. Where a decision was genuinely
> absent, the conservative default was implemented and the question was queued.

> **State of the project (2026-06-22):** late stabilization. The two big mechanical
> queues (the final repo-wide review A1–E3, and the shippability roadmap S0–S7 +
> AC-1…AC-4) are **fully shipped on main**. What remains is almost entirely
> **owner-gated taste/listening work** plus a handful of explicit decisions. The
> macOS cross-platform golden verification is **resolved** (closed below; the
> 2026-06-23 audit replaced the per-OS exact-byte SHAs with an arch/OS-independent
> tolerance golden, so it can never spuriously fail again). One owner listening
> sitting could close most of the remaining listening gates at once.

---

## Part A — Open threads (loose-ends ledger)

### OPEN — actionable now

_None purely-mechanical — the macOS byte-identity SHA thread (former #1) is
resolved; see "Confirmed SHIPPED" below. Remaining threads are owner-gated._

### OPEN — owner-gated (listening / taste)

> Post-beta calibration only (D7). The formerly-open listening gates (old
> rows 4, 5, 6, 7) were **approved 2026-08-25** and now live under "Closed as
> approved" below — do not treat them as open, and do not retune presets
> without a new listening note.

| # | Thread | Source | Action |
|---|---|---|---|
| 2 | **AC-5 Adaptive Compressor calibration + default-gate flip** | adaptive-compressor-mvp-spec §5; HANDOFF_2026-06-13_AC5_CALIBRATION_PREP | Owner listening session. AC-1…AC-4 shipped; queue private fixtures, run OFF-vs-ON A/B, capture keep/adjust/reject per constant, land a single AC-5 flip commit (lock 9 constants, flip default, regen snapshots, update PRODUCT/APP_BEHAVIOR). Ship gate-OFF until then. |
| 3 | **Phase-B confidence gating** calibration + default flip | RELEASE_STABILIZATION Active Gates; AC-5 prep | Owner-gated; bundle into the AC-5 sitting (same fixtures/ears). Decide whether the default flips ON in a separate commit. No code change before listening notes. |
| 7a | **Album character system listening + flip decision** | 2026-07-03 hardening plan D7 | The album genre-inference system (per-track character labels → loudness pulls + EQ/width/warmth/intensity biases, `album.rs`) was gated OFF by default on 2026-07-03 (owner decision; it had never had a listening gate and silently altered tracks, contradicting the album promise). Owner A/B listening session decides whether it returns as a visible opt-in. Any flip commit removes or demotes the filename-keyword label override. |

### Closed as approved — 2026-08-25 owner listening signoff (history)

The owner listened across sessions and signed off on the current sound; these
four gates are **closed**, collapsed into one final by-ear spot-check on the
installed candidate immediately before beta activation (U15 / go-no-go §5).
Rows preserved for their dated history — they are not open work:

| # | Thread (closed) | Source | What the gate had asked |
|---|---|---|---|
| 4 | **Manual Listening Gate** (normal / already-mastered / long-source sweeps + clean-vs-warning export by ear) | Jump-Fix #1; deferred to Wave 10 | Owner by-ear pass incl. 8 kHz + 11.025 kHz sources; sweep Intensity/EQ/gain/compressor/Preview-LUFS/Volume-Match during playback; export clean + warning case, compare. |
| 5 | **Reference Retune listening notes** (Oomph least-matched) | Jump-Fix #2; deferred to Wave 10 | Re-run the private reference-tuning runner after the 85% lean, capture per-preset notes. The paired preset-fingerprint harness (shipped 2026-07-03) still mechanically gates any FUTURE retune. |
| 6 | **Already-mastered matrix listening signoff** | Jump-Fix #3; deferred to Wave 10 | Owner by-ear signoff against aggregate evidence post-85%-lean. |
| 7 | **"Characterless presets" regression check** | 2026-06-15 stabilization plan | Confirm Universal/Clarity/Tape/Oomph audibly distinct at matched loudness post-85%-lean. |

### OPEN — roadmap / scope (no listening required)

| # | Thread | Source | Action |
|---|---|---|---|
| 8 | **PRODUCT.md / APP_BEHAVIOR.md canon refresh (S5.4)** — Standard-first workflow, Mobile, Album Master, honest Adaptive wording | roadmap S5.4 | **CLOSED 2026-07-07 (beta plan D8)** — canon interrogation locked; PRODUCT.md edits A–G executed in beta-plan Slice 2. (APP_BEHAVIOR.md was not in the A–G edit set; adaptive wording was already reconciled 2026-07-06 `ab707f5` — reopen a doc-accuracy check only if it drifts.) |
| 9 | **Tier-1 adaptive follow-ons** (tilt-vs-reference brightness, density-cap reshape, stereo_width co-trigger, per-axis EQ floors, LRA→Option) | ADAPTIVE_DSP_NEXT_STEPS; roadmap S10.4 | Wave 10 taste work. Tilt-vs-reference is highest-value. Gate every constant change behind a listening note + fingerprint test. |
| 10 | **Tier-2 "smart" milestone** (measured-neutral per-preset, PSR/crest loop, corrective curve, reference matching, resonance/sibilance) | ADAPTIVE_DSP_NEXT_STEPS; roadmap S10.4/5 | Post-v1. B3 loss-budget + PSR transient protection are the most defensible first steps. See IDEAS_BACKLOG. |
| 11 | **Mobile store-readiness** (iPhone PrivacyInfo/real-progress/error-enum; Android signing+keystore; background-audio) | roadmap Wave 8 / S8.x | **Keystore-free batch EXECUTED 2026-07-04** (branch `feat/iphone-store-readiness`): S8.4 Android items verified already shipped (monochrome `ic_launcher.xml:5`, share/play intents `MainActivity.kt:352`, ext check `MasteringViewModel.kt:83`); S8.1 `ITSAppUsesNonExemptEncryption:false` added + required-reason API audit clean (only file-timestamp APIs, covered by the existing C617.1 manifest; no UserDefaults/boot-time/disk-space anywhere); S8.2 closed-as-shipped (indeterminate `ProcessingSpinner` + honest labels, `ContentView.swift:277-297`; no percent staging remains); S8.3a typed FFI error codes replace message sniffing (pinned both sides of the wire; `CommandError::with_context` preserves the class through analyze aggregation); S8.3b closed-as-shipped (`importTrack` bumps `landingGeneration` first, `AuditionController.swift:161-162`, and `refreshLanding` rejects stale generations `:431` — Android-guard equivalent already present); IP-05 leftovers: silent adaptive fallback structurally removed (live attach now fails like render), Documents-folder flags dropped (masters live in App Support; moving them to Documents is an owner product call — restore flags in that commit). **Still owner-gated: S8.5 Android signing (keystore), S8.6 background-audio (decision), S8.1 archive validation + Swift-side test run (Mac lane — CI billing currently blocked).** |
| 11a | **CSS styling-debt batch (audit D7, 10 items)** | 2026-06-23 audit Batch I | **9 of 10 CLOSED** (8 on 2026-07-03, `fdf1940`; `.wf-overview` on 2026-07-04, `119ffea`) — every rec re-derived against current CSS first, then applied and verified live in the browser preview (tokens resolve, served sheet correct, app shell intact; 492 FE tests green). The re-derivation caught both imprecise recs: `.toast` was fixed the corrected way (strip dead positioning, keep live material). **`.wf-overview` CLOSED 2026-07-04** (`119ffea`) — re-derivation showed no parent restructure was needed: the margin half of the paired offset is visually inert (stretch-aligned flex column, definite-width block box), so it was dropped and the width calc kept; visual A/B in the browser preview at the affected breakpoint (1440x900) measured a bounding box identical to the fraction of a pixel, and the base breakpoint untouched. **1 deferred with reason:** `.std-tile` is NO LONGER a verbatim `.tile` copy — it has intentional-looking drift (fluid clamp sizing, ✓ check chip, longer motion curves), so consolidation would regress Standard's visuals (owner-eye decision). |
| ~~11b~~ | ~~Dead-code tail (audit D4 leftovers)~~ | 2026-06-23 audit Batch H | **CLOSED 2026-07-03** — all six executed with test callers retargeted and full lanes (frontend, desktop Rust, iPhone check+tests, Android host+ndk): `profile_store::insert` deleted (tests use `set`); `LandingGainCache::get_or_compute` rewritten to delegate to the real `get`/`insert` (was re-implementing the hash dispatch); `DeepAnalysis.harsh_share`/`sibilant_share` + `harsh_sibilant_from_bands` deleted (per-window `harsh_31`/`sibilant_31` stay — Phase-B confidence consumes those); AdvancedPanel auto-label strings deleted; `shouldForceAdvancedOnStandardEntry` wrapper deleted (invariant tests compose the production pieces); iphone `cdylib` crate-type removed. |

### UNKNOWN — verify before acting

| # | Thread | Action |
|---|---|---|
| 12 | Does the shipped **Standard view** satisfy the original "Simple Mode" ask, or is a further-simplified mode still wanted? | Confirm with owner. Likely already-shipped-in-substance. |
| ~~13~~ | ~~review-2026-05-28 findings 8 & 15~~ | **CLOSED 2026-07-03** (hardening-push recon, read-only code verification): finding 8 is resolved — the session pill has three visually distinct states (`session-status-idle/live/busy` with distinct colors, halos, and animations, App.css + `SessionStatus` in App.tsx); finding 15 is resolved/justified in current `audio.rs`. No follow-up needed. |

### Confirmed SHIPPED (closed — listed so they aren't re-opened)

- **macOS byte-identity / cross-platform goldens (former thread #1).** The per-OS
  exact-byte SHAs (and the `deep_analysis` `[u32;16]` + `analysis` 6-band
  exact-equality goldens) were replaced by an architecture/OS-independent
  tolerance golden in the 2026-06-23 audit (Batch F), so an Intel Mac can no
  longer spuriously fail and no per-OS SHA regen is ever needed again. The
  earlier Apple-Silicon SHA recording (`cc03d56`/`88853dc`) is superseded.
- AdaptiveReadout debug-flag gating (`src/lib/debug-flags.ts`, default OFF).
- 2026-06-16 final repo-wide review queue (A1–E3, slices #1–#20).
- Shippability roadmap mechanical waves S0–S7 + AC-1…AC-4.
- Album channel-count parity (mixed mono/stereo + above-stereo fold-down).
- Realtime sweep confirmation gate (responsive sweep accepted; diagnostic counters removed).

---

## Part B — Owner decisions (flags)

Things the recon could not resolve without you. Grouped; **the preset/listening
cluster can mostly close in one sitting.**

### Presets & listening
1. Is the **85% preset lean** (commit `659bea5`) **final**, or still a candidate pending the macOS regen/listen?
2. Post-85%-lean, are Universal/Clarity/Tape/Oomph **audibly distinct at matched loudness**?
3. **AC-5** session: keep/adjust/reject each of the 9 `TBD-CALIBRATION` constants; flip the default gate ON?
4. In the same sitting, does **Phase-B `CONFIDENCE_GATING`** flip ON (separate commit)?
5. **Mode-pill label**: keep "Preset" or relabel to "Adaptive" in the calibrated UI?
6. **Eight presets vs a curated grouping** (UX-08) — change anything? (Needs a listening note first.)

### Product canon (S5.4 — needs an interrogation)
7. What is the **mobile** product promise (audience, scope, deliberate absences)?
   **CLOSED 2026-07-07 (beta plan D9):** phones go live when the owner judges
   them ready; Standard mode on phones by design, never fully mimicking desktop
   — 4 presets, 3 loudness levels, fixed safe export; no album mastering /
   advanced controls / custom delivery formats on phones. Canon edit C applied.
8. ~~What does **Album Master** promise beyond consistent loudness?~~
   **ANSWERED 2026-07-03:** *"One coherent record — consistent loudness, one
   delivery format, honest per-track receipts, nothing silently altered."*
   Arc = user-chosen expressive bonus. DDP/cue/ISRC/gapless out of v1.
   Override = full sound exemption (own settings + own target, album delivery
   format kept, manifest marks it). See `docs/plans/2026-07-03-hardening-plan.md` D4/D9.
9. How should the **adaptive engine** be described honestly in PRODUCT.md / APP_BEHAVIOR.md?
   **CLOSED 2026-07-07 (beta plan D8):** the Adaptive Mastering section was
   already reconciled to honest shipped wording (2026-07-06, `ab707f5`); the
   beta plan confirms no further rewrite is needed for beta.
10. What is the **marketing landing page's** product role (marketing-only vs download/onboarding), and should PRODUCT.md name it as a public surface?
    **CLOSED 2026-07-07 (beta plan D8, edit D):** the landing page is a supported
    product surface — marketing + ungated download hub + optional email capture
    (later checkout). PRODUCT.md Public Surface updated in beta-plan Slice 2.

### Agent-file scope
11. Is the **landing page / web build in-scope for agent work** (add `verify:landing` + `docs/landing-brief.md` to Required Reading), or hands-off like the Next.js storefront?
    **PARTIALLY ANSWERED 2026-07-03:** in scope for **security & verification**
    purposes (the beta-capture backend gets a security pass — hardening plan D3).
    The general-reading question was later resolved by the task-scoped reading
    policy below.
    **Security pass executed 2026-07-03:** finding — there is **no capture
    backend yet** (`src/landing/signup-config.ts` ships `SIGNUP_ENDPOINT = ""`;
    the form is safe-disabled; MCP-verified no YES Master Supabase project
    exists). Built-bundle grep: no secrets/stale endpoints. The form's safety
    posture is now pinned (`src/landing/BetaSignup.test.tsx`). When you pick a
    mailing provider (Buttondown/MailerLite/Kit per signup-config comments) or
    build a Supabase backend, re-run the hardening plan's Workstream F
    checklist against it before going live.
    **UPDATED 2026-07-20 (D16):** the landing page is in agent scope. The
    ungated GitHub Releases download is wired. Email capture remains optional
    and safe-disabled until a provider is chosen; it cannot block beta launch.
    **UPDATED 2026-09-05:** read landing guidance for relevant landing work;
    there is no blanket requirement to read it for unrelated engine tasks.
12. Broaden the "Local desktop app for Mac and Windows" non-negotiable to acknowledge iPhone + Android (and web)? *(Recommended yes — the CI already runs the mobile lanes.)*
    **CLOSED 2026-07-07 (beta plan D8, edit G):** yes — CLAUDE.md/AGENTS.md first
    non-negotiable broadened to acknowledge the CI-tested iPhone/Android bridges
    + landing page (desktop still ships first). *(Note: this non-negotiable was
    already broadened on 2026-07-06 `ab707f5`; edit G refines it and adds the
    launch-plan docs to Required Reading + confirms landing in agent scope.)*

### Packaging / platform
12a. **Path sandboxing (audit §14).** The desktop path guard intentionally rejects only `..` and ALLOWS absolute paths — required for the native-file-picker model (the user imports/exports arbitrary locations). Base-dir confinement / symlink-target rejection would break that, so it's a product decision: keep the current model, or introduce a sandboxed mode? (The mobile bridges ARE now `..`-guarded — audit §15.) Default: keep current desktop model.
13. Confirm **macOS build/install status** — add a parallel macOS-packaging release criterion to PRODUCT.md?
    **CLOSED 2026-07-07 (beta plan D8, edit F):** yes — PRODUCT.md
    Release-Candidate Meaning gains a macOS packaging criterion parallel to the
    Windows line. D16 later superseded the OS-signing requirement for the $0
    beta: ad-hoc/unsigned is acceptable with install guidance. The real-machine
    macOS confirm on the M4 remains owner lane (D15).
14. **Android signing/bundleRelease** is blocked on you providing a keystore — when?
15. Mobile **background-audio** behavior (UIBackgroundModes / foreground service) — v1 limitation or build it?

### Roadmap owner-decision queue
16. **Min window size** for 1366×768 laptops — document the requirement (cheap default) or schedule a layout slice?
    **CLOSED 2026-07-07 (beta plan D11):** document it, no layout slice —
    beta-plan Slice 6 documents the supported minimum in APP_BEHAVIOR.md and
    reconciles the Tauri min-size (was `minWidth 1440 / minHeight 860`, which
    exceeded a 1366-wide target).
    **RESOLVED 2026-07-08 (Slice 6 — experiment/verify/keep):** min-size lowered
    to **1360×740** and verified at 1366×768 in the browser preview — the desk
    tiles cleanly (sidebar/main/rail, no horizontal scroll) and every Standard
    control (preset tiles, intensity knob, Create Master) stays fully visible;
    only cosmetic bottom padding trims via `overflow: hidden` at the floor, no
    control is clipped. Kept and documented in APP_BEHAVIOR.md — no layout
    rework. (Advanced scrolls vertically on short viewports as it already did
    below ~1230 px.)
17. ~~**RS-09 limiter flush/tail** (~3 ms export-byte change) — defer + document (default), or accept?~~
    **RESOLVED 2026-07-03 — fixed, not deferred.** The 2026-07-03 DSP math
    audit confirmed (with adversarial verification) that every export was
    silently dropping its final ~3 ms (stuck in the limiter lookahead ring)
    and shipping a ~3 ms silent lead-in — an objective bug under the
    two-tier policy, not a preference. `MasteringChain::flush_render_tail`
    now drains the lookahead on both export paths; output keeps source
    length and sample alignment. Spot-listen entry in the hardening plan.
18. **Stereo_width disposition** — wire it as a width co-trigger or delete the inert carried field?
    **CLOSED 2026-07-07 (beta plan D11) — deferred-confirmed:** stays Wave 10;
    leave the carried field as-is for beta.
19. Confirm the **parked items stay parked**: P2 one-pole/soft-knee hoist + P4 tauri-specta (on the do-not-do list) — leave alone?
    **CLOSED 2026-07-07 (beta plan D11):** confirmed parked — P2 + P4 stay on the
    do-not-touch list.
    **UPDATED 2026-09-05:** the authorized performance investigation may reassess
    P2's hoist if profiling supports it and correctness/sound contracts are
    preserved. The historical deferral is not a ban on that investigation.
    This does not activate unrelated P4/tauri-specta or other parked backlog.

### Low-risk doc-accuracy checks (I can do these on request)
20. ~~`IPHONE_APP_OVERVIEW.md` preset vocabulary vs the shipped Standard 8-preset set~~ **CLOSED 2026-07-03 (verified, no drift):** the iPhone app deliberately ships a curated four-preset picker — `ContentView.swift:4-7` maps exactly Universal/Clarity/Tape/Oomph — and the doc describes that accurately. Not a drift from desktop's 8; a deliberate mobile subset.
21. ~~`ENGINE_REFERENCE.md` preset-calibration table predates the 85% lean~~ **CLOSED 2026-07-03 (verified, already fixed):** the table was regenerated from the shipped 85%-lean constants (noted in the doc itself, commit `659bea5`); spot-checked Oomph row (+5.30/−3.0/−2.6/−2.05, width 0.84, target −12.0) against `dsp.rs` `PresetCalibration` — exact match.

### 2026-07-05 owner smoke test (see `docs/plans/2026-07-05-owner-smoke-fixes.md` for full context)
23. **Width/advanced slider re-model (F10).** Your bipolar proposal (center =
    Auto, left = subtract, right = add) is sound but changes the wire meaning
    of `advanced.width` (old files with `0.0` legitimately mean mono) — needs
    an `advanced_schema_version` gate first. **Shipped meanwhile:** honest Auto
    thumb + `Auto · 1.11` readout + visible reset-to-Auto chip.
    *Recommendation: live with the honest slider first; re-model only if it
    still confuses.*
    **CLOSED 2026-07-07 (beta plan D11):** keep the shipped honest-Auto
    treatment; no bipolar re-model for beta.
24. **Per-track view memory (F6).** Spec: `view_by_track_id` in ProjectState;
    force-bounce to Advanced still happens for dirty tracks but stops
    overwriting the remembered view; only explicit choices persist.
    *Recommendation: implement as specced — say the word.*
    **DECIDED 2026-07-07 (beta plan D10) — IN PROGRESS:** implement as specced;
    beta-plan Slice 3.
25. **Album filename scheme (F13).** Title already reaches the backend;
    options: (i) `<Title>-NN-<stem>.wav` prefix, (ii) album-titled subfolder,
    (iii) both; also the continuous file + empty-title fallback.
    *Recommendation: (ii) subfolder.*
    **DECIDED 2026-07-07 (beta plan D10):** option (ii) album-titled subfolder;
    beta-plan Slice 4.
26. **Album-character width bias latent bug.** With the (gated-OFF) character
    system active and Width on Auto, `album_render.rs` reinterprets Auto as
    1.0 before adding the offset — silently discarding the preset baseline.
    *Recommendation: "Auto stays Auto" (skip the offset when width is None) +
    regression test, landed before 7a ever flips.*
27. **Export-during-export UX (F8).** Current hard-block is intentional.
    *Recommendation: keep, add a tooltip; a queue means overlapping ~GB
    render jobs.*
    **CLOSED 2026-07-07 (beta plan D11):** keep the hard block, add a plain
    tooltip; beta-plan Slice 5.
28. **Reorder arrows (F12).** Shipped hidden-until-hover/focus (keyboard
    reorder preserved). *Alternative: remove entirely (loses keyboard path).*
29. **Autosave immediacy (F5 tail).** The 7–10 s you measured is analysis
    latency + a 1.5 s debounce, not a slow save. *Recommendation: fire an
    explicit autosave at analysis-complete; small and harmless.*
    **DECIDED 2026-07-07 (beta plan D10):** fire an explicit autosave at
    analysis-complete; beta-plan Slice 5.
30. **Device-loss threshold.** Shipped at 2 s (40 ticks) because the code
    documents legitimate 1–2 s cold-decode stalls. If you want faster true
    loss detection on the flaky Focusrite, 1.5 s is the defensible floor.
    **CLOSED 2026-07-07 (beta plan D11):** device-loss threshold stays 2 s.

### Branding (parked)
22. **"Y.E.S. Master" / "Your Endgame Sound"** vs the current **"YES Master"** — a brand decision you parked. It cascades across PRODUCT.md, AGENTS.md/CLAUDE.md, README, and the landing copy. Until you call it, docs keep the current "YES Master" naming.

### 2026-09-05 website analytics boundary

- **OWNER DECISION:** Enable Vercel Web Analytics on the production
  `yesdsp.com` marketing site.
- This supersedes the earlier blanket landing-page prohibition on behavioral
  analytics only for aggregate public-site page traffic. The desktop app's
  no-telemetry promise remains unchanged.
- The implementation must fail closed outside `https://yesdsp.com` and
  `https://www.yesdsp.com`: no analytics in Tauri, `/app`, localhost, or Vercel
  preview deployments. Initial scope is page analytics only, with no custom
  product events or audio-derived data.
