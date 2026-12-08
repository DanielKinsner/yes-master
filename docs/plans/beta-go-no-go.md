# YES Master — Beta Go / No-Go Checklist

> **2026-09-22 — Resumed M4 checks complete; release remains NO-GO.**
> [Current Mac evidence](../reviews/2026-09-22-mac-resumed-verification.md)
> closes the postponed installed UI and offline journeys after pulling newer
> main. A native startup centering defect is fixed; the clean `9379feb` ARM
> package passes fresh launches and offline playback. Complete exports are
> independently checked, and 256-frame real-device audio probes pass under
> verified 96 kHz preparation load. Fixes are pushed to main; new-code CI is
> running, separate from the two prior fully green main runs. Final candidate
> listening, relink permission, updater-key recovery and authorized public
> updater/publication remain gates. This checkpoint activates no release.

> **2026-09-22 — Installed M4 evidence added; release remains NO-GO.** The exact
> downloaded `e6db1f4` universal DMG passes actual installation, import, playback,
> WAV/M4A export, Album cancellation/retry, project restoration and external
> Mac playback. Signed encoder identity and independent outputs are verified.
> [Mac evidence](../reviews/2026-09-22-mac-launch-verification.md) distinguishes
> this candidate from the corrected local ARM `fb89d63` package. The owner
> postponed its final UI/offline rechecks after the Mac locked and authorized
> pushing the fixes/report to `main`; interactive offline proof is not claimed. Final
> listening, recipient permission, key recovery and public updater/publication
> remain separate, and a changed final release artifact requires its own evidence.

> **2026-09-22 — Launch candidate prepared; still NO-GO.** The owner requested readiness
> for September 22. See the [current execution record](../reviews/2026-09-21-launch-preparation.md)
> for repaired CI causes, passing local suites and current native/browser scope.
> Preserve the prior Windows listening approval. Candidate `e6db1f46` now has
> verified 14-asset Windows/universal Mac draft packaging and an installed Windows
> M4A export pass. Full CI `35700809284` passes; the Release audit remains blocked by
> recipient permission/final release evidence. Mac real-machine, final listening,
> key recovery and the public updater/release transaction remain
> distinct. Pricing was reopened September 14: old $29/$49 figures below are
> historical, not approved purchase terms. Beta duration is 56 days from actual
> publication. The frozen beta.1 draft is not the prepared launch candidate.

> **2026-09-14 main integration checkpoint — NO-GO for release.** The owner
> authorized main integration and repository hygiene. All three encoder and
> source-relink jobs passed at `f5976299`; downstream decoder-environment and
> beta-date doc-contract failures are corrected for the next run. Intel Mac
> strict Album PCM equality failed intermittently at `cf1ddc21`; no tolerance
> was relaxed and diagnosis remains open. The resumed installed Windows pass
> completed Track/Album M4A and live cancellation/retry plus external playback.
> Full keyboard/screen-reader, offline, by-ear, Mac installed and final release
> evidence remain open. See the [launch ledger](2026-09-14-launch-readiness.md).

> **2026-09-14 follow-through — still NO-GO.** The demo link and encoder defects
> are repaired on the launch branch. Windows candidate `cf3ddcc9` is built,
> installed and signed, with exact-source modified-library rebuild proof.
> Both Mac encoder qualification jobs passed in run `34861723641`; Windows,
> downstream CI and the newer cross-platform source-rebuild run remain pending.
> [Candidate identity and remaining checks](../listening/2026-09-14-windows-launch-candidate.md).
> The beta duration is settled: actual publication date plus 56 calendar days.
> Desktop input stopped after the owner's physical Escape; installed interaction
> and accessibility checks remain open. No release or deployment was activated.

> **2026-09-14 live refresh — NO-GO.** Exact-main CI at `af406855` completed
> failure in both Mac encoder builds and Windows encoder qualification; desktop
> integration jobs were skipped. GitHub still lists only the blocked beta.1 draft.
> The owner requested launch preparation without a demo. See the
> [current findings and launch sequence](2026-09-14-launch-readiness.md).

> **2026-09-09 — Windows export candidate prepared; release remains NO-GO.**
> [Implementation evidence](2026-09-09-export-formats-evidence.md) records the
> new Windows source-built encoder and completed desktop implementation.
> [Installed candidate `7cd36ab6`](../listening/2026-09-09-export-candidate.md)
> has native Track/Album output proof, exact installer hashes, updater-signature
> verification and a modified-LAME source rebuild. The earlier beta.1 identity
> below remains historical; it is not the current local implementation candidate.
> Mac execution/installed checks are pending the owner's later Mac session.
> Remaining Windows audition/offline/player/listening/accessibility evidence,
> exact remote CI, relink permission and key recovery still prevent readiness.
> [Concrete release checkpoint](2026-09-09-export-release-checkpoint.md): no
> public transaction is authorized by this work.

> **2026-09-09 — Installed Windows baseline owner PASS.** The owner completed
> all five targeted checks on installed 0.9.2 / `07021f1b` and reported all passed.
> This covers the listed A/B, Volume Match settings edits, transport, heavier
> import/playback and saved-file/Album checks. [Exact artifact and evidence](../listening/2026-09-09-installed-check.md).
> The September 5 "Not ready / stopped here" verdict remains historical and
> must not override this later pass. Broader export formats, Mac candidate
> validation, distribution requirements and updater/publication gates remain
> separate; a future launch artifact needs checks appropriate to its changes.

> **September 6 Mac audit evidence:** a local Apple Silicon app and DMG build
> succeeded with MP3, strict ad hoc signature verification passed, and actual
> Track/Album MP3 exports passed independent delivered-file checks. See the
> [audit ledger](../reviews/2026-09-06-launch-readiness.md). This narrows the
> earlier Mac-build unknown; it is not universal-Mac, exact-download installer,
> Windows updater or distribution-materials proof. All candidate-specific
> historical evidence below remains historical. Release stays NO-GO.

> **MP3 release integration (September 5 follow-through):** desktop MP3 is locally
> implemented and verified on Windows; no installer/release has been activated.
> Before distributing a candidate containing it, verify the Mac build and the
> exact installer, include the pinned LGPL license notices, and supply the
> required source/relinking materials for the statically linked dependencies.
> Track this with [third-party notices](../../THIRD_PARTY_NOTICES.md) and checkpoint 9.
> Prior packaged-artifact results do not prove this newly added native dependency.

> The single gate list to clear before the free public beta goes live. Every
> item is **blocking** unless marked *advisory*. Check a box only when its
> **evidence** exists — not when it "should be fine." When every blocking box is
> checked, fill in the decision block at the bottom.
>
> **Announcing the beta is an OWNER action.** The agent never publishes a
> non-draft release, enables the live signup form, or posts an announcement
> (see the plan's stop-and-ask triggers). This doc gets you to the point where
> the owner can flip the switch — it does not flip it.

> **2026-09-05 update:** the owner conducted the combined native Windows listening
> pass on owner-verified `e600a21`. Read [the reconciled results](../listening/2026-09-05-owner-handoff.md)
> and [the follow-up plan](2026-09-05-listening-follow-up.md). Normal A/B, normal
> musical contrast, and the observed Track Master export comparison passed;
> findings and narrow coverage gaps remain. **Do not call the owner session
> missing or restart the questionnaire.** The overall result remains “Not ready /
> stopped here”; this dev session is not installed-candidate or release approval.
> September 4 mechanical evidence remains in
> `docs/plans/2026-09-04-audio-correctness.md`. Release work is parked.

Legend — **Lane:** `agent` (mechanical code/release work) · `owner` (only the
owner can do it, e.g. by ear, on real hardware, or by publishing). Paid signing
is post-beta advisory under D16.

> **⚠ 2026-08-31 (adversarial audit): `v0.9.2-beta.1` is AUDIT-BLOCKED /
> NO-GO pending owner disposition.** Confirmed launch blockers live in
> release-bound code (hostile-import panic L-01, updater notice loss/recovery
> L-02/L-03, sticky-TOOLS transparency U-01, receipt accessibility A-01/A-03/
> U-02, RustSec gate S-01/S-02) — see
> `docs/superpowers/plans/2026-08-31-adversarial-audit-remediation-and-launch-readiness.md`.
> Beta.1 is **not yet rejected**: its tag, draft, and every evidence row below
> stay frozen as beta.1 evidence pending the owner's Task-12 disposition. If
> rejected, a replacement `v0.9.2-beta.2` is built from the remediation branch
> and this gate re-runs; beta.1 evidence is then marked superseded, never
> rewritten as beta.2 proof.
>
> **Exact remediation commits (Phase A, Tasks 1–11 + review fixes) on
> `codex/launch-readiness-remediation`:** `b81d820` (T1 import panic
> shield), `d874d90` (T2 updater latch), `5fe2a90` (T3 install recovery),
> `e1f0b36` (T4 TOOLS opacity), `6986032`+`9f60023` (T5 contrast + axe
> gate), `a20ab26` (T6 focus trap), `a15284a` (T7 receipt shell),
> `9a4bf1f`/`63657cc`/`acab580` (T8 evidence honesty), `1c9b35a` (T9 vite
> config), `80e2898` (T10 RustSec), `691392d` (T11 docs), `69c789f`
> (capture refresh); independent Codex review `6ed3b53` and its fixes
> `016b29f`/`333c6dc`/`0cf48ce` + the launch-records commit. A future
> beta.2 is built from the reviewed tip of this branch, and its evidence
> rows cite that exact commit — never a branch name alone.
>
> **Current candidate: 0.9.2 — TAGGED `v0.9.2-beta.1` @ `c750da6`
> (2026-08-31).** The `v0.9.1-beta.1` candidate was superseded by the owner on
> 2026-08-19 (see the ledger row and "Candidate freeze" below). Any box below
> whose evidence names 0.9.1, a 07-27 run, or the `34f7c88` tag is
> **historical** — it proved the superseded candidate, not this one.
> Candidate-specific boxes re-check only against evidence produced at the
> `v0.9.2-beta.1` tag. Feature/mechanism boxes (things that live in the repo
> and are covered by tests on every push) remain checked.

---

## 1. Engineering readiness (agent lane — shipped)

- [x] **Beta version 0.9.2** across the three desktop manifests (0.9.1 was
      superseded 2026-08-19; 0.9.0 remains only the updater seed U16 proves the
      update path from); Windows publisher = "Daniel Kinsner". *Evidence:* Slice
      1 for the original mechanism; the 2026-08-19 bump commit + the standing
      `version-coherence` tests. *(Historical: U14 commit `2955a8a` did the
      0.9.0→0.9.1 bump.)*
- [x] **Product canon reflects the beta model** (free public beta → paid 1.0,
      Distribution & Business Model, mobile/landing scope). *Evidence:* Slice 2;
      `docs/PRODUCT.md`.
- [x] **Beta-scope UX fixes** land and are tested: per-track view memory,
      album `<AlbumTitle>/` subfolder, autosave-at-analysis-complete,
      export-in-progress tooltip, 1360×740 min-window. *Evidence:* Slices 3–6;
      frontend + Rust lanes green.
- [x] **Auto-updater integrated** (background check + toast + one-click install,
      silent offline). *Evidence:* Slices 7 / 7b; `tauri.conf.json`
      `plugins.updater`; `src/App.tsx` updater toast; frontend + Rust lanes.
- [x] **Premium-parity UI pass** applied (floating surfaces on the shared
      elevation scale). *Evidence:* Slice 9; the before/after A/B set.
- [x] **The latest completed full CI run is green at the 0.9.2 candidate tip**
      (Windows, macOS, Android lanes + DSP snapshots + the 2026-08-20
      security-audit job). *Evidence:* CI run `32873776284` at `c750da6` —
      the commit the `v0.9.2-beta.1` tag sits on — completed 2026-08-25, all
      **seven** jobs green (macOS desktop+iPhone, Android host JVM, Web E2E
      headless, npm+RustSec advisories, Windows desktop+bridge, snapshot
      diagnostics ×2), watched to completion and re-verified by job-level API
      readback on 2026-08-31. *(Historical: run `30284245225` at `5c008f6`,
      2026-07-27, all six jobs green for the superseded 0.9.1 candidate.)*
      *Advisory reminder:* do not merge red — and **watch the run finish**;
      the 07-27 red streak survived because nobody did.
- [x] **Owner-gate tripwires green** — AC-5, Phase-B, and album-character stay
      OFF for beta (D7). *Evidence:* `src-tauri/tests/owner_gates_default.rs`.

## 2. $0 release pipeline (agent + owner lanes)

- [x] **`release.yml` implements the $0 lane:** one universal macOS build,
      Windows MSI/NSIS, mandatory updater signatures, SHA-256 checksums, a
      draft release, and a final asset audit. Partial Apple/Azure secret groups
      fail closed; absent paid groups do not block the beta. *Agent; D16.*
      **Note (2026-08-20):** the workflow was hardened (least-privilege token,
      SHA-pinned actions, scoped Azure secrets, pinned signing CLI) after its
      last green run — the next draft run doubles as the proving run for that
      change.
- [x] **A draft `v0.9.2-beta.1` workflow run is green** and contains `.dmg`,
      `.app.tar.gz`, `.msi`, `setup.exe`, all three updater `.sig` files,
      `latest.json`, and `SHA256SUMS.txt` — 9 assets, verified by the
      workflow's own audit job. *Evidence:* tag-triggered Release run
      `33409477883` at `c750da6`, 2026-08-31, all four jobs green (Preflight,
      macOS Universal, Windows, Audit complete draft) — also the proving run
      for the 2026-08-20 workflow hardening. Draft release `379883047` holds
      exactly the 9 named assets, confirmed by releases-API readback. See the
      2026-08-31 ledger rows. *(Historical: the superseded `v0.9.1-beta.1`
      draft went green in Release run `30294627200` at the moved tag
      `34f7c88`, 2026-07-27, after the owner-approved workflow fixes — see
      ledger.)*
- [x] **Draft artifacts are downloadable and their checksums match.** *Evidence:*
      2026-08-31, on the Windows install machine — `SHA256SUMS.txt`, the
      `.msi`, `setup.exe`, and the universal `.dmg` were downloaded fresh from
      the draft via the assets API and re-hashed locally with `sha256sum`; all
      three installers MATCH the workflow's ledger. See the 2026-08-31
      download-and-compare ledger row. (The audit job had already verified all
      9 assets from its own download.)
- [ ] *Advisory / post-beta:* Apple Developer notarization and Azure Artifact
      Signing are configured when funding permits. They reduce OS-warning
      friction but do not block the $0 beta.

## 3. Updater gates (added 2026-07-08 — both blocking)

- [x] **(i) Permanent updater key configured before the first release.** The
      public key is committed, both GitHub signing secrets exist, and a local
      Windows updater-enabled build emitted signed artifacts. The encrypted
      private key remains outside git. *Evidence: 2026-07-20 release lane.*
- [x] **(ii) Update path proven end-to-end, once.** Install a 0.9.0 build,
      then owner-publish a full **0.9.2** release quietly before the public
      announcement. GitHub's `/latest` channel cannot see drafts. Confirm on a
      real machine that the app shows the update toast → "Restart to update"
      downloads, installs, and relaunches into 0.9.2. The 0.9.2 files become
      publicly accessible at this step even though they are not announced.
      *Owner authorization required; M4 and/or Windows box.*
      *Evidence: 2026-12-03 ledger row "Updater proof (Windows)". It was
      proven one release later than written here: the public 0.9.2 updated
      itself to the public 0.9.3 on the Windows office PC. The Mac update
      path has not been run.*

## 4. Real-machine confirmation (owner lane)

- [x] **macOS build installs and runs on the M4** (closes the RC criterion in
      `docs/PRODUCT.md`). Owner-authorized Computer Use, September 22: downloaded
      universal `e6db1f4` and final locally packaged ARM `9379feb` installed and
      exercised on the actual M4. [Current evidence](../reviews/2026-09-22-mac-resumed-verification.md).
      This is scoped installation/runtime proof; a changed final release
      artifact still needs its own applicable check, and listening remains below.
- [ ] **Windows installer runs on the current box** (note SmartScreen behaviour
      until reputation accrues — expected, per `docs/RELEASE_SIGNING_SETUP.md`).
      *Owner.*
- [ ] **Real-time feels snappy on both machines** (the headline promise).
      *Owner.*
- [ ] *Advisory:* friend-run Intel-Mac smoke test (install / import / master /
      export). Non-blocking (D12 — the tolerance golden removed Intel risk).

## 5. Listening gate (owner lane)

> **2026-09-05 (owner):** a native Windows listening pass was conducted and its
> [actual answers are recorded](../listening/2026-09-05-owner-handoff.md). Preserve
> the successful checks; follow up on the level jump, high-rate/long-file issues,
> other recorded findings, and the specific Width/VM-off/Album coverage limits.
> Subsequent sound-affecting corrections need targeted regression/listening
> evidence. This is not another request for the full original listening pass.
> The installed-candidate spot-check below remains a separate release step.

> **2026-08-25 (owner):** the standing listening gates are **approved** — the
> owner has done meaningful listening tests across sessions and signed off
> (`docs/OPEN_THREADS_AND_DECISIONS.md`, 2026-08-25 block). What remains
> below is one final by-ear confirmation on the installed candidate build —
> a spot-check, not the full multi-gate sweep the runbook was written for.

- [ ] **One final by-ear check on the installed candidate** immediately before
      activation: does the installed build still sound right (a normal track +
      an already-mastered track, Original/Mastered A/B, one export listened
      to). *Owner. The 2026-07-08 runbook remains available as a script if
      wanted, but full execution is no longer required.* Any blocker it
      surfaces is itself blocking; any DSP/preset change it implies is
      owner-gated.

## 6. Landing page & optional signup

- [x] **Download button wired** to GitHub Releases (ungated, D5/D16), with
      Windows + universal Mac expectations and OS-warning disclosure.
- [ ] **Beta copy live:** the beta model, a **concrete flip date**, and the $29
      founder-price promise (D2). *Flip-date / pricing copy that deviates from D2
      is a stop-and-ask, not an agent call.*
- [ ] *Advisory:* **signup capture verified end-to-end** against the chosen provider (D4),
      after re-running the hardening plan's Workstream F checklist (pinned by
      `src/landing/BetaSignup.test.tsx`). The form stays safe-disabled until
      this passes. The ungated download remains live without signup.
      *`npm run verify:landing` green.*

## 7. Legal (owner lane — D6, not a hard gate)

- [ ] **EULA / privacy / refund drafts bundled as-is** from `docs/legal/`.
      Legal is explicitly **not a beta gate** (D6) — owner researches
      independently; a lawyer pass is a paid-flip item at most. Listed here only
      so the drafts ship with the beta rather than being forgotten.

## 8. Go-to-market & announce (owner lane)

- [ ] **Owner GTM checklist** (KVR / BPB / micro-creators, 2–3 weeks of genuine
      participation first) — see `docs/plans/2026-06-30-launch-plan.md` §5.
      Owner lane; not an engineering gate.
- [ ] **Announce the beta.** OWNER ACTION ONLY. The agent never publishes a
      non-draft release or posts the announcement.

---

## 9. Exact-commit evidence ledger (added 2026-07-24 — U1 / R17 / KTD12)

> **A checked box above is a claim. This table is the evidence behind it.**
>
> Every release-candidate proof item records **commit SHA, platform,
> artifact/version, the command or procedure run, the result, and where the
> evidence lives.** A green result from another checkout, a rebuilt artifact, or
> an earlier SHA **is not release evidence** (KTD12). Release evidence is
> invalidated by a new release commit unless the ledger names the check as
> demonstrably commit-independent *and says why*.

**Evidence layer** must be one of these, and they are **not interchangeable**:

| Layer | Proves | Does not prove |
|---|---|---|
| `browser-headless` | Responsive layout, deterministic UI journeys, keyboard semantics, link/asset behavior, preview-state handling | Native dialogs, real audio device behavior, signing, updater install, listening quality |
| `frontend-unit` | State rules, copy invariants, accessible names/states, deterministic rendering | Cross-page integration or installed behavior |
| `native-synthetic` | Engine/import/render/export/project contracts with generated audio | Installed shell integration, real device output, subjective sound |
| `private-fixture` | Behavior on representative real program material without committing audio | Owner preference or public licensing |
| `installed-machine` | Installer, OS dialogs, file flows, updater, app shell, artifact identity | Subjective audio quality by itself |
| `owner-listening` | Character, safety, transition perception, real-world confidence | Broad mechanical regression coverage |
| `production-smoke` | Deployed landing, public links, current release artifacts, public metadata | Future availability or offline installed behavior |

### Ledger

| Date | Unit | Commit SHA | Platform / toolchain | Artifact / version | Command or procedure | Evidence layer | Result | Evidence location |
|---|---|---|---|---|---|---|---|---|
| 2026-09-05 | Audio-correctness owner listening follow-up / U15 evidence | `e600a21` (owner reported verified; dev working-tree identity not independently captured) | Windows / Focusrite USB / studio monitors | Native development app; no installer artifact attested | `npm run tauri dev`; normal and stress A/B/VM, dynamics/transitions/Width, high-rate/long files, saved-file comparison, Album export observations | owner-listening | **SESSION CONDUCTED; findings recorded.** Normal A/B, normal musical contrast, and the observed Track Master export comparison passed. VM level jumps, high-rate/long-file lag/dropouts, other observations and narrow coverage gaps need follow-up. Overall “Not ready / stopped here”; no blanket release signoff. Do not restart the questionnaire or request details already supplied in prose. | [Reconciled handoff](../listening/2026-09-05-owner-handoff.md), [original exports/provenance](../listening/README.md), [follow-up plan](2026-09-05-listening-follow-up.md) |
| 2026-07-24 | U1 | `6b5db20` | Windows 11 / Node 24 | source `0.9.0` | `npm test` | frontend-unit | PASS — 62 files, 564 tests. 8 new canon invariants; byte-identity and mobile-claim gates each verified to FAIL on a forced regression before acceptance. | `src/lib/release-readiness.test.ts` |
| 2026-07-24 | U2 | `fd25574` | Windows 11 / Node 24 | `package-lock.json` | `npm audit` | frontend-unit | PASS — **0 vulnerabilities**. Cleared `brace-expansion` GHSA-3jxr-9vmj-r5cp and `postcss` GHSA-r28c-9q8g-f849, both dev/build-path only, both by in-range transitive patch bump. Runtime dependency surface unchanged. | commit diff (`package-lock.json`, 3 entries) |
| 2026-07-24 | U2 | `fd25574` | Windows 11 / Node 24 | `dist/` | `npm run build` | frontend-unit | PASS — every emitted asset content-hash **identical** to the pre-update build, so the postcss bump provably changed nothing in the Vite/Tailwind output. | build output |
| 2026-07-24 | U2 | `fd25574` | Windows 11 / Node 24 | `package-lock.json` | `npm ci` then `npm install` | frontend-unit | PASS — fresh install reproduces the lock byte-identically and the follow-up install is idempotent. | — |
| 2026-07-24 | U3 | `39132a7` | Windows 11 / Playwright bundled Chromium **149.0.7827.55** | `dist/` from source `0.9.0` | `npm run verify:headless` (cold: no `dist/`, no server) | **browser-headless** | PASS — landing suite (12 viewports, 8 anchor checks) + 18 `/app` scenario-viewport checks across 11 named scenarios. Zero console errors/warnings. **Synthetic: proves no native dialog, audio, signing, updater, or listening behavior.** | `test-output/headless/<ts>/` |
| 2026-07-24 | U3 | `39132a7` | Windows 11 / Chrome channel 150.0.7871.186 **vs** bundled Chromium 149.0.7827.55 | same `dist/` | landing suite run under both runtimes | browser-headless | PASS — **identical**: 0 failures each, 12 viewports each, 8 anchor checks each, 0 per-viewport metric mismatches. This is the evidence behind the bundled-Chromium decision. | `test-output/parity-chrome/`, `test-output/parity-chromium/` |
| 2026-07-24 | U3 | `39132a7` | Windows 11 | — | `--force-fail`; then `PLAYWRIGHT_BROWSERS_PATH` pointed at an empty dir; then node-PID diff around both runs | browser-headless | PASS (negative controls) — forced assertion exits **1** naming scenario/route/viewport/screenshot; a missing browser exits **1** rather than skipping; node PID set is **identical** before and after on both the pass and fail paths, with no listener left on the port. | run logs |
| 2026-07-24 | U12 | `42b23cc` | Windows 11 / rustc stable | source `0.9.0` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | native-synthetic | PASS — fmt and clippy clean; 417 lib tests + all integration binaries, 0 failures. **Preset byte-identity snapshots pass unchanged** — the mechanical proof that no DSP value moved. | `src-tauri/` |
| 2026-07-24 | U12 | `42b23cc` | Windows 11 / rustc stable | — | `cargo test --test evidence_runner_paths` | native-synthetic | PASS — 7 tests, **5 of them red before the fix**. The documented `--output ../test-output/...` invocation was rejected outright before this; renders could be written inside the private source dir. | `src-tauri/tests/evidence_runner_paths.rs` |
| 2026-07-24 | U12 | `42b23cc` | Windows 11 / rustc stable | — | iPhone bridge `cargo check --all-targets` + `cargo test`; Android bridge `cargo test` | native-synthetic | PASS — iPhone 46 tests, Android 26 host tests. Run because U12 touches the shared crate. | `apps/*/rust/` |
| 2026-07-25 | U10 | `e4b5117` | WSL2 Ubuntu / Node 24 | source `0.9.0` | `npm test` | frontend-unit | PASS — 66 files, 617 tests, 3 skipped. Includes 6 new one-owner-per-warning tests (**each verified RED against pre-fix source**), 11 named scenario cases (S-D1/S-F1/S-F3), 3 new receipt-action tests, 1 export failure→retry test. | `src/App.warning-ownership.test.tsx`, `src/App.scenarios.test.tsx` |
| 2026-07-25 | U10 | `e4b5117` | WSL2 Ubuntu / Playwright bundled Chromium **149.0.7827.55** | `dist/` from source `0.9.0` | `npm run verify:headless` | **browser-headless** | PASS — **19** scenario/viewport checks (was 18; +`S-E1-rapid-ab`). Zero console errors/warnings. `scenarioCoverage`: S-D1 ×2, S-E1 ×1, S-F1 ×5, S-F2 ×9, S-F3 ×2. **Synthetic: proves no native dialog, audio, signing, updater, or listening behavior.** | `test-output/headless/2026-07-25T18-37-28-416Z/` |
| 2026-07-25 | U10 | `e4b5117` | WSL2 Ubuntu / Chromium 149 | same `dist/` | reachability (`mustReach`) at 1360×740 and 1440×900 | browser-headless | PASS — 24 target checks over 10 scenario/viewport pairs; every one found, with a real layout box, inside the viewport, and topmost at its own centre. Per-target geometry recorded (album-12 @1360×740: Delivery Format 182px tall at top=278; Export Album 40px at top=350). **Negative controls:** an injected `::after{inset:0}` cover ⇒ 12 named failures; a non-matching selector ⇒ 10 "not found" failures. | `summary.json` → `scenarios[].reachability` |
| 2026-07-25 | U10 | `e4b5117` | WSL2 Ubuntu / Chromium 149 | same `dist/` | S-E1 rapid A/B — 6 alternating switches, Volume Match toggled mid-run | browser-headless | PASS — playhead **0.15 → 1.356 monotonic** across all six switches (no rewind), `aria-pressed="true"` on the requested side every time (no stalled direction), no stale "still preparing" error after. **Closing owner remains U15** — this cannot judge how the switch sounds. | `summary.json` → `scenarios[].driverPayload` |
| 2026-07-25 | U10 | `e4b5117` | Windows 11 / rustc 1.95.0, run against this WSL checkout | source `0.9.0` | `cargo test --lib` | native-synthetic | PASS — 418 passed, 0 failed, 2 ignored. **All 9 preset byte-identity snapshots pass unchanged** (`universal`, `clarity`, `warmth`, `punch`, `oomph`, `tape`, `spatial`, `loud`, `custom`) — the mechanical proof that a chunk of UI work moved no sound. | `src-tauri/` |
| 2026-07-25 | U10 | `e4b5117` | Windows 11 / rustc 1.95.0 | — | `cargo test --lib export_name_suggestion` | native-synthetic | PASS — S-F3's native half: first free of `name.wav` / `name-2.wav` / `-3`, extension preserved, extensionless names suffixed rather than clobbered. | `src-tauri/src/exports.rs` |
| 2026-07-25 | U11 | `1d5ffaf` | WSL2 Ubuntu / Node 24 | source `0.9.0` | `npm test`, `npm run build` | frontend-unit | PASS — 67 files, 626 tests, 3 skipped; build clean. 9 new delight-constraint tests. **Three guards verified by injection:** deleting a reduced-motion opt-out, adding `height` to a keyframe, and removing the verdict re-key each turn their test red. | `src/App.delight.test.tsx` |
| 2026-07-25 | U11 | `1d5ffaf` | WSL2 Ubuntu / Playwright bundled Chromium 149.0.7827.55 | `dist/` from source `0.9.0` | `npm run verify:headless` | **browser-headless** | PASS — **24** scenario/viewport checks (19 + 5 reduced-motion). Reduced-motion passes run the SAME assertions with `reducedMotion: "reduce"`, so a state that only reads correctly with motion enabled fails. Motion-end and reduced-motion screenshots both written. | `test-output/headless/2026-07-25T18-49-10-282Z/` |
| 2026-07-25 | U11 | `1d5ffaf` | Windows 11 / rustc 1.95.0, run against this WSL checkout | source `0.9.0` | `cargo test --lib` | native-synthetic | PASS — 418 passed, 0 failed, 2 ignored. **All 9 preset byte-identity snapshots pass unchanged** — re-checked after U11 because the rule is to check it every time, not only when the change looks DSP-adjacent. | `src-tauri/` |

| 2026-07-25 | U11 | `e2440b1` | WSL2 Ubuntu / Chromium 149 | `dist/` from source `0.9.0` | **visual pass** — read the 1360×740 and 1440×900 screenshots by eye, then re-render after fixing | browser-headless | **2 DEFECTS FOUND AND FIXED** (`0c69f67`), both invisible to every automated assertion on that viewport: the workspace title clamp was gated behind `min-height: 820px` so it was OFF at the supported 740px-tall minimum (long filename wrapped to 8 lines, pushing transport/waveform off-screen); and the sticky export mask was transparent where the TOOLS row sits, so Delivery Format scrolled through it. Re-render confirms both clean. 2 regression tests; `npm test` 628 passed. | `test-output/headless/2026-07-25T19-20-23-046Z/` |

| 2026-07-25 | U4 | `85d35f6` | WSL2 Ubuntu / Node 22, **vitest 4.1.9** | source `0.9.0` | `npm test`, `npm run build`, `npm run verify:headless` | frontend-unit + browser-headless | PASS — 68 files, 651 tests, 3 skipped; build clean; headless 24/24. 23 new tests parse both issue forms as **real YAML**. Negative-controlled: demoting the privacy block, dropping a required flag, and adding Linux to the OS list each turn a test red. | `src/lib/beta-feedback-contract.test.ts` |
| 2026-07-25 | U4 | `85d35f6` | WSL2 Ubuntu / Node 22 | `package-lock.json`, `dist/` | `npm audit`; build-output comparison with and without the new devDependency | frontend-unit | PASS — `yaml` 2.9.0 added as a **dev**Dependency (zero own dependencies). `npm audit` reports **0 vulnerabilities**; runtime dependency surface untouched; `dist/assets` **identical** with and without it, proven by building both ways rather than assumed from "it's dev-only". | commit diff |

> **⚠ Toolchain correction (2026-07-25).** The `npm ci` run during the check
> above replaced a stale installed **vitest 2.1.9** with the **4.1.9** that
> `package.json` and the lockfile have both specified throughout. Every green
> frontend run recorded earlier in this session executed on 2.1.9. The suite
> passes on 4.1.9 (68 files / 651 tests) and the headless lane is green, so
> nothing was concealed — but rows dated before this one were produced on a
> runner that did not match the lockfile, and that is the kind of thing this
> ledger exists to say out loud.

| 2026-07-25 | U5 | `a8f79de` | WSL2 Ubuntu / Node 22, vitest 4.1.9 | source `0.9.0` | `npm test`, `npm run build` | frontend-unit | PASS — 68 files, 680 tests, 3 skipped; build clean. **29 new tests**: 19 rendering (`BetaDownload.test.tsx`) + 10 state-model (`release-readiness.test.ts`). Both drive the real resolver rather than hand-built objects, so tests and resolver cannot drift apart while both stay green. | `src/landing/BetaDownload.test.tsx`, `src/lib/release-readiness.test.ts` |
| 2026-07-25 | U5 | `a8f79de` | WSL2 Ubuntu / Playwright bundled Chromium 149.0.7827.55 | `dist/` from source `0.9.0` | `npm run verify:headless` | **browser-headless** | PASS — landing suite (12 viewports) now also asserts, on the **real built page**, that no anchor targets `/releases/latest`, that a closed release state renders zero download actions plus one inactive action, and that its reason is *visibly painted* and `aria-describedby`-associated. App suite 24/24 unchanged. **This lane observes S-A1 and S-I1 only** — recorded in `summary.json.scenarioCoverage`, because S-A2 needs a verified release and S-B1 a real draft. | `test-output/headless/2026-07-25T20-19-10-910Z/` |
| 2026-07-25 | U5 | `a8f79de` | WSL2 Ubuntu / Node 22 + Chromium 149 | — | **negative controls** (3) | frontend-unit + browser-headless | PASS — (1) disabling the beta-end-date gate turns `rejects an active state without the beta end date` **red**; (2) re-adding a `/releases/latest` anchor turns **7** rendering tests red **and** fails the landing lane at **all 12 viewports** naming the href; (3) the state-model suite opens with a control proving the valid fixture **does** activate — without it every rejection test would pass vacuously. | run logs |
| 2026-07-25 | U5 | `a8f79de` | WSL2 Ubuntu | `dist/` | bundle inspection | frontend-unit | PASS — the test fixture (`release-fixture.ts`) is **absent from `dist/`**, and the only remaining `/releases/latest` occurrences in the bundle are two internal diagnostic strings, never an `href`. Checked by grepping the emitted JS rather than assuming tree-shaking. | `dist/assets/LandingPage-*.js` |
| 2026-07-25 | U6 | `b674c76` | WSL2 Ubuntu / Node 22, vitest 4.1.9 | source `0.9.0` | `npm test`, `npm run build` | frontend-unit | PASS — 69 files, 697 tests, 3 skipped; build clean. 17 new copy invariants rendered via `renderToStaticMarkup`, so every claim asserted is content a visitor receives with **no JavaScript and no animation** — the "essential content understandable when animations do not run" half of S-A1/S-A2/S-I1. | `src/landing/LandingCopy.test.tsx` |
| 2026-07-25 | U6 | `b674c76` | WSL2 Ubuntu / Node 22 | — | **negative controls** (4) | frontend-unit | PASS — restoring "coming after launch", moving `CrossPlatform` back to second, restoring "beta testers keep $29 forever", and restoring "true-peak safe, every time" turn **6** tests red between them, including the positional hierarchy and audience-order assertions. | run logs |
| 2026-07-25 | U6 | `b674c76` | WSL2 Ubuntu / Playwright bundled Chromium 149.0.7827.55 | `dist/` from source `0.9.0` | `npm run verify:headless` | **browser-headless** | PASS — landing suite green at all 12 viewports against the rebuilt page (9 required sections, `requiresNavAnchor` added so `#mobile` can exist without a nav slot); app suite 24/24 unchanged. | `test-output/headless/2026-07-25T20-36-42-426Z/` |
| 2026-07-25 | U6 | `590298d` | WSL2 Ubuntu / Chromium 149 | `dist/` | **visual pass** — read the rebuilt sections at 1440×900 and 390×844 by eye | browser-headless | **3 DEFECTS FOUND AND FIXED**, none of which any assertion caught: the newsletter button read "Email updates opening **soon**" (banned roadmap word, promising a schedule for a feature with no provider selected); it kept the full CTA gradient while disabled, directly beneath a correctly-inert download button; and its success state promised to "save your founder price" — the owner-blocked C-22 entitlement — **pinned by a passing test**. ⚠ **Evidence correction:** the first capture passed `newPage({ viewportSize })`, which Playwright ignores, so both the "desktop" and "phone" runs were 1280×720 — a phone layout I had not actually seen. Re-captured at a verified 390×844 before accepting. | scratchpad captures |
| 2026-07-25 | U7 | `5877c54` | WSL2 Ubuntu / Node 22, vitest 4.1.9 | source `0.9.0` | `npm test`, `npm run verify:landing-assets` | frontend-unit | PASS — 70 files, 704 tests, 3 skipped. The asset gate is offline and browserless: it compares committed bytes to a committed manifest. 3 captures bound to capture-input digest `abd3daa1bd74…`. | `src/assets/landing/manifest.json`, `src/lib/landing-assets.test.ts` |
| 2026-07-25 | U7 | `5877c54` | WSL2 Ubuntu / Playwright bundled Chromium 149.0.7827.55 | `dist/` from source `0.9.0` | `npm run capture:landing` | **browser-headless** | PASS — Standard, Advanced and Album-4 captured at 1440×1000 from a production build, each settled on the **playhead** (`[role="slider"][aria-valuenow]`, ~6s) rather than the "READY" text, so no capture shows an empty waveform. **Synthetic: proves layout only — nothing about installation, real audio, or how anything sounds.** | `src/assets/landing/*.png` |
| 2026-07-25 | U7 | `5877c54` | WSL2 Ubuntu | `src/assets/landing/` | eager-imagery budget | frontend-unit | PASS — **330 KB of 1465 KB**, down from **2530 KB**. Captures lazy with intrinsic sizes; icons 400px→168px (264 KB→41 KB); hero 1382 KB→286 KB plus a 102 KB 1280w variant. Budget was **genuinely violated before this unit** (2530 KB) and the gate reported it rather than being tuned to pass. | verify output |
| 2026-07-25 | U7 | `5877c54` | WSL2 Ubuntu | — | **negative controls** (4) | frontend-unit | PASS — (1) appending to `src/App.css` ⇒ FAIL naming the digest change; (2) one byte appended to a capture ⇒ FAIL naming hash and size; (3) **an unrelated `docs/TESTING.md` edit ⇒ still PASSES**, which is the acceptance criterion that stops the gate becoming noise; (4) budget lowered to 200 KB ⇒ FAIL naming the exact overage. | run logs |
| 2026-07-25 | U8 | `d024bcb` | WSL2 Ubuntu / Playwright bundled Chromium 149.0.7827.55, axe-core 4.12.1 | `dist/` from source `0.9.0` | `npm run verify:headless` | **browser-headless** | PASS — **13 viewports** (320×568 added for S-A3). axe-core at 1440×900 and 390×844: **28 passes, 0 violations, 0 serious/critical**. Keyboard: first Tab stop is the skip link, visible with a focus indicator, CTA reachable. **200% zoom: 0 horizontal overflow** (1440/1440), CTA on screen. Reduced-motion pass carries every load-bearing sentence. **Synthetic: axe is static analysis and proves nothing a screen reader would tell you.** | `test-output/headless/2026-07-25T21-20-09-092Z/landing/summary.json` |
| 2026-07-25 | U8 | `d024bcb` | WSL2 Ubuntu / Node 22, vitest 4.1.9 | source `0.9.0` | `npm test` | frontend-unit | PASS — 71 files, 709 tests, 3 skipped. 5 browserless head-metadata tests, including indexability tied to release state so it fails in **both** directions. | `src/landing/LandingMeta.test.ts` |
| 2026-07-25 | U8 | `d024bcb` | WSL2 Ubuntu / Chromium 149 | `dist/` | **negative controls** (3) | browser-headless | PASS — removing an image `alt` ⇒ axe **critical** `image-alt` at both scanned widths; removing the `noindex` meta ⇒ FAIL naming the unavailable release state; removing the skip link ⇒ FAIL at every viewport. | run logs |

> **Scope note on the 2026-07-25 rows above.** The U10/U11 lanes were run on the
> tree at `1d5ffaf`; `docs(beta): C2 complete` is documentation only and touches
> no source, test, or script. The visual-pass row and its fixes are at
> `0c69f67`/`e2440b1`, after it. Stated rather than left to inference, per this
> ledger's own rule that a green result from a different tree is not evidence.

| 2026-07-27 | U14 | `b00c4c8` | Windows 11 / Node 24.15.0, vitest 4.1.9, fresh `npm ci` | source `0.9.1` | `npm test`; `npm audit` | frontend-unit | PASS — **72 files, 712 tests, 0 failed**; audit **0 vulnerabilities**. **First real-Windows run of the frontend suite in this program, and it found a defect the WSL2/macOS runs could not:** `detectPlatform(undefined)` triggered the default parameter and fell back to the real jsdom navigator, whose UA embeds the host OS — the assertion passed on Linux and inverted on Windows. Fixed (`7b8fc84`) to assert the intended contract (`{}` → `other`) host-independently. | `src/lib/release-readiness.test.ts` |
| 2026-07-27 | U14 | `b00c4c8` | Windows 11 / rustc 1.95.0, native NTFS checkout | source `0.9.1` | `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test --lib`; full `cargo test` **with `AMS_RUN_REAL_FIXTURE=1`** | native-synthetic **+ private-fixture** | PASS — fmt and clippy clean; lib 418 passed / 2 ignored; full integration **36 binaries, 588 passed, 0 failed, 7 ignored** (all `#[ignore]`-marked long-runners). **Zero "Skipping real-fixture" lines** — the slow lane genuinely ran against `private-audio-fixtures/` on this machine. All 9 preset byte-identity snapshots pass unchanged — no sound moved. fmt/clippy/lib ran at `f4fd637`; the `f4fd637..b00c4c8` diff is `.mjs` scripts and PNGs only (no Rust input), the full suite ran at `b00c4c8`. | `src-tauri/`, run log |
| 2026-07-27 | U14 | `b00c4c8` | Windows 11 / rustc 1.95.0 | new `tests/track_master_e2e.rs` | `cargo test --test track_master_e2e` | native-synthetic | PASS — the U14 synthetic-WAV flow: import probe → analysis (live progress) → waveform peaks → render → re-analysis of the rendered file → receipt + advisory checks from `RenderedMeasurements` → **collision-safe second export** (`__1` divert, first render byte-identical after) → project save → **reload** (settings/selection/view survive; reloaded path re-analyzes to the same LUFS), plus a mono variant. **Negative-controlled:** expecting `__2` instead of `__1` turns the flow test red. Receipt LUFS agrees with an independent measurement of the written file within 0.5 LU. | `src-tauri/tests/track_master_e2e.rs` |
| 2026-07-27 | U14 | `b00c4c8` | Windows 11 / rustc 1.95.0; cargo-ndk 4.1.2, NDK r27.2, `--platform 29` | bridge crates | iPhone: `cargo check --all-targets` + `cargo test`; Android: `cargo test` + `cargo ndk -t arm64-v8a --platform 29 check` | native-synthetic | PASS — iPhone check clean, **46 passed / 1 ignored**; Android **26 passed**, arm64 NDK check clean. Run because U14's version bump touches the shared crate's `Cargo.toml`/locks. | `apps/iphone-native/rust/`, `apps/android-native/rust/` |
| 2026-07-27 | U14 | `b00c4c8` | Windows 11 / Playwright bundled Chromium (lockfile-pinned) | `dist/` from source `0.9.1` | `npm run verify:headless` | browser-headless | PASS — landing suite (13 viewports, axe, keyboard, zoom, reduced-motion) + **24 `/app` scenario/viewport checks**. `scenarioCoverage` names S-D1, S-E1, S-F1, S-F2, S-F3 instances. Also run cold at session start against `fcf89a8` (U8 re-verification per the resume protocol) — green both times. | `test-output/headless/2026-07-27T15-44-52-678Z/` |
| 2026-07-27 | U14 | `b00c4c8` | Windows 11 / Node 24 | `src/assets/landing/` | `npm run capture:landing`; `npm run verify:landing-assets` | browser-headless + frontend-unit | PASS — the version bump changed `preview-mock.ts` (a listed capture input) and **the U7 gate correctly failed the old captures**; three fresh 1440×1000 captures bound to digest `77e28589b93a…`, eager imagery unchanged at 330 KB, 7/7 asset tests green. Provenance note: the manifest's `sourceCommit` string reads `f4fd637` because the capture ran from a dirty tree before `b00c4c8` existed; freshness is decided by the content digest, which matches the committed inputs. **Windows tooling defects fixed first (`f315105`):** `URL#pathname` mangled a checkout path containing a space into `C:\C:\…%20…`; bare `npm`/`npx` spawns ENOENT on Windows; `process.kill(-pid)` silently orphaned the preview server; `vite preview` bound `::1` while the probe polled `127.0.0.1`. Every prior run of this tooling was WSL2/macOS, which is why all four survived U7. | `src/assets/landing/manifest.json` |
| 2026-07-27 | U14 | ~~`b00c4c8`~~ | Windows 11 / rustc 1.95.0 release profile | superseded draft installers | `npm run build:windows` | installed-machine (artifact identity only) | **SUPERSEDED by the `4e9fb3f` build below** — these bytes predate the `lexically_normalize` fix. Recorded so the checksum change is explainable: msi `b9a737…`, nsis-setup `553989…`. | — |
| 2026-07-27 | U14 | `bd5a794` (run `30282437161`) | GitHub Actions | — | first watched remote CI run at a `main` tip | — | **FAILED — and the failure was the most valuable result of the day.** (1) macOS desktop lane: `fixture_matrix_rejects_traversal_past_the_filesystem_root` got "Read-only file system" instead of a traversal rejection — a real product bug in `lexically_normalize` (excess `..` cancelled in PAIRS at the root, so an even excess escaped detection; the tempdir test's verdict depended on directory depth parity). **`gh run list` shows every main-tip run since U12 red** — prior sessions pushed docs and never watched a run finish. (2) Windows lane frontend step: `release-readiness.test.ts` pins the freeze-status wording and rejected the close-out's "DECLARED" phrasing — proving the "docs-only commits are commit-independent" claim in the previous rows wrong for any doc a test reads. Both fixed in `48ed322`/`4e9fb3f`. | GitHub Actions run 30282437161 |
| 2026-07-27 | U14 | `4e9fb3f` | Windows 11 / rustc 1.95.0 | source `0.9.1` | `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; full `cargo test` with `AMS_RUN_REAL_FIXTURE=1`; `npm test`; both bridge lanes | native-synthetic + private-fixture + frontend-unit | PASS — fmt/clippy clean; **36 binaries, 590 passed, 0 failed** (588 + 2 new parity regression tests), **0 fixture skips**; frontend 72 files / 712 tests; iPhone 46, Android 26 + arm64 NDK check. The parity fix's even-excess test was **verified RED against the reverted code in place** before acceptance. One transient LNK1104 (linker could not reopen a test exe — stale file lock) disappeared on rerun with no code change; recorded as environment, not product. | run logs |
| 2026-07-27 | U14 | `4e9fb3f` | Windows 11 / rustc 1.95.0 release profile | **`YES Master_0.9.1_x64_en-US.msi`** (9,957,376 bytes) · **`YES Master_0.9.1_x64-setup.exe`** (7,918,389 bytes) | `npm run build:windows` (runs `tsc -b` + `vite build` via `beforeBuildCommand`, then `tauri build --bundles msi,nsis`) | installed-machine (artifact identity only) | PASS — built from the remediated tree. SHA-256: msi `0ee6d1d2b2b96f4ec5a84a7b97945806f8aab6f9061cb33ecbfcdc2d2b75082b`, nsis-setup `7b443c5750773a874bf6a5c5f6df6e6ea690ec1e7045eff020a1fa3c4483cfa1`. **Draft artifacts, unsigned, NOT published** — updater signatures and publication are U16's transaction. These are the bytes U15 installs. | `src-tauri/target/release/bundle/` (local only, not committed) |
| 2026-07-27 | U14 | `5c008f6` (run `30284245225`) | GitHub Actions | — | remote CI (snapshot-diagnostics ×2, web-e2e, windows, macos, android) | — | **PASS — all six jobs green.** First green main-tip run since U12. The macOS lane runs the traversal test that was red for three days; the Windows lane runs the freeze-wording pin. The candidate tag lands on the docs commit that records this row; that diff is docs-only and its own CI run is watched to completion as well. | GitHub Actions run 30284245225 |
| 2026-07-27 | U14→U16 | `9317a00` tag run `30287485586`; proving runs `30289561235`, `30291637405`, `30292750295` | GitHub Actions | Release workflow | first tag-triggered Release run + three branch-dispatch proving runs | — | **The first tag run FAILED its macOS draft build and exposed three latent Release-workflow bugs, each fixed and proven on a branch (main frozen):** (1) empty-but-set `APPLE_SIGNING_IDENTITY` overrode the ad-hoc `"-"` config → `codesign -s ""` "no identity found"; (2) empty-but-set `APPLE_ID`/`APPLE_PASSWORD`/`APPLE_TEAM_ID` forced notarization with blanks → "Team ID must be at least 3 characters"; (3) the audit resolved the draft via `releases/tags/<tag>`, which cannot see drafts → the audit step had **never actually passed on any run**. Proving run 3 (`30292750295`) green end-to-end including the complete-draft audit. Owner approved merging the fixes and moving the tag same day. | GitHub Actions; branch history in merge `34f7c88` |
| 2026-07-27 | U14/U16 | `34f7c88` (merge; tag `v0.9.1-beta.1` moved here) | GitHub Actions | draft release `v0.9.1-beta.1`, 9 assets | CI run `30294617651`; Release run `30294627200` (tag-triggered) | installed-machine (artifact identity) | **PASS — both.** CI green at the merge tip (workflow-file-only diff from `5c008f6`+docs, so every prior lane result stands). The tag-triggered Release run went green through the audit: draft `v0.9.1-beta.1` holds `YES.Master_0.9.1_universal.dmg`, `YES.Master_universal.app.tar.gz(+.sig)`, `YES.Master_0.9.1_x64_en-US.msi(+.sig)`, `YES.Master_0.9.1_x64-setup.exe(+.sig)`, `latest.json` (both platforms), `SHA256SUMS.txt`. **Draft, unpublished — publishing is the owner's click in U16/U17.** These workflow artifacts supersede the local `4e9fb3f` installers as the U15 install source, since they are the promotable bytes. | GitHub draft release `v0.9.1-beta.1` |

| 2026-08-19 | U14 (re-opened) | `main` @ HEAD (0.9.2) | — | — | — | — | **Candidate `v0.9.1-beta.1` SUPERSEDED (owner).** ~70 commits landed after the tag; version bumped to 0.9.2 in three manifests + preview mock + lockfile. No new tag yet: U14's gates must be re-run on the new tip (local lanes were green at each landing commit today: npm 786/786, cargo 36/36 binaries, iPhone + Android bridges, headless 24 checks, landing asset gate). Stale 07-27 drafts to be deleted on GitHub. | this ledger |
| 2026-08-31 | U14 (re-run) | `c750da6` | Windows 11 / Node 24, vitest 4.1.9 | source `0.9.2` | `npm test` | frontend-unit | PASS — **81 files, 788 tests, 0 failed.** Run on the exact commit that received the `v0.9.2-beta.1` tag, immediately before tagging. | run log (this session) |
| 2026-08-31 | U14 (re-run) | `c750da6` | Windows 11 / rustc stable | source `0.9.2` | full `cargo test --target-dir target\codex-rc` **with `AMS_RUN_REAL_FIXTURE=1`** | native-synthetic + private-fixture | PASS — all test binaries green, **0 failures**, only `#[ignore]`-marked long-runners skipped; **zero "Skipping real-fixture" lines** — the slow lane genuinely ran against `private-audio-fixtures/` on this machine. Preset byte-identity snapshots covered by the same suite. | run log (this session) |
| 2026-08-31 | U14 (re-run) | `c750da6` | GitHub Actions | — | CI run `32873776284` (job-level readback via API) | — | PASS — all **seven** jobs green at the candidate commit: macOS desktop+iPhone, Android host JVM, Web E2E headless Chromium, npm+RustSec advisories, Windows desktop+bridge, snapshot diagnostics (macos, windows). This is the latest completed CI run at the tip. | GitHub Actions run 32873776284 |
| 2026-08-31 | U14 close | `c750da6` | GitHub | tag `v0.9.2-beta.1` | `git tag v0.9.2-beta.1 c750da6 && git push origin v0.9.2-beta.1`; DELETE on the four stale draft releases (IDs 360595663, 360624379, 360618088, 360611557 — all HTTP 204; releases list confirmed empty after) | — | **Candidate tagged; freeze IN FORCE.** Owner approved tag + draft-cleanup in-session (2026-08-31). Tag-triggered Release run `33409477883` started — its result gets its own row below; it is also the proving run for the 2026-08-20 workflow hardening. | GitHub tag `v0.9.2-beta.1`; releases API readback |
| 2026-08-31 | U16 (draft) | `c750da6` | GitHub Actions | draft release `379883047` (`v0.9.2-beta.1`), 9 assets | tag-triggered Release run `33409477883`, watched to completion (~28 min); job-level readback | installed-machine (artifact identity) | **PASS — all four jobs green** (Preflight, Build draft macOS Universal, Build draft Windows, Audit complete draft). First green run of the 2026-08-20-hardened workflow, so the hardening's proving run is closed. Draft holds `YES.Master_0.9.2_universal.dmg`, `YES.Master_universal.app.tar.gz(+.sig)`, `YES.Master_0.9.2_x64_en-US.msi(+.sig)`, `YES.Master_0.9.2_x64-setup.exe(+.sig)`, `latest.json`, `SHA256SUMS.txt`. **Draft, unpublished — publishing is the owner's click in U16/U17.** | GitHub Actions run 33409477883; draft release 379883047 |
| 2026-08-31 | U16 (checksums) | `c750da6` | Windows 11 (the install machine) | draft assets: msi `a5e0266d…`, setup.exe `0f6b62f0…`, dmg `61956c13…` | independent download of `SHA256SUMS.txt` + both Windows installers + the dmg via the assets API, then local `sha256sum` compare against the ledger | installed-machine (artifact identity) | **PASS — all three installers MATCH** the workflow-written ledger, byte-for-byte by digest. Files staged for the owner's U15 install at `Downloads/yes-master-0.9.2-beta/`, alongside the locally-built signed `0.9.0` seed MSI for the §3(ii) updater proof. | `Downloads/yes-master-0.9.2-beta/` (local only, not committed) |

| 2026-09-01 | U15-class hands-on QA (Mac) | `3d9ba6c` | macOS 26.5 Apple Silicon (M-series), locally built packaged `.app` | prospective main build `v0.9.2-beta.1-30-g3d9ba6c` | full hands-on packaged-app pass: every Standard/Advanced control family, album flows, project save/reload, mid-render cancellation, hostile/edge inputs (unicode, empty, malformed, silent, hot, 8 kHz–96 kHz), export integrity via independent SHA-256 | installed-machine | **FAIL — launch blocker found.** Changing only Track Master bit depth or sample rate flipped the delivery profile to Custom *without* capturing the effective profile values first, so a hidden analysis offset became the active loudness target: Streaming −14.0 LUFS → **0.3 LUFS** after selecting 32-bit float (reproduced separately with 96 kHz); a silent stress fixture showed **56.0 LUFS**. A format-only choice silently changed mastering loudness. The defect also exists in the tagged `c750da6` bytes, so the beta.1 draft installers carry it. Everything else in the pass was green (export SHAs stable, VM off = byte-identical, cancellation left no partial output). | machine-local `test-output/mac-e2e-3d9ba6c/` (REPORT.md, screenshots, exports; not committed) |
| 2026-09-01 | remediation | `1400373` | — | `src/hooks/useTrackMaster.ts`, `src/lib/settings-transitions.ts` | fix + regression tests | frontend-unit | **FIXED.** `setDeliveryBitDepth`/`setDeliverySampleRate` now route through new `applyDeliveryBitDepthSelection`/`applyDeliverySampleRateSelection`, which run the existing Custom-capture rule (`applyDeliveryProfileSelection(prev, "custom")` — pins effective loudness, ceiling, bit depth, sample rate) before writing the format field. Two regression tests pin the exact repro: a named profile with stale hidden offsets keeps its effective −14.0 LUFS / −1.0 dBTP across a bit-depth-only and a sample-rate-only edit. Reviewed 2026-09-01: the only other direct `delivery_profile: "custom"` write (`standard-export.ts`) explicitly pins all four shadowed fields, and album format choices use the separate album-level mechanism — no remaining bypass. | `src/lib/settings-transitions.test.ts` |
| 2026-09-01 | U14 (re-verification) | `9225da6` (tip: format fix + mobile parity `c40f3a4` + Android bridge packaging `ea1e22b` + browserslist patch `5edddc8`) | macOS 26.5 Apple Silicon / Node 22.23.2, rustup stable cargo | source `0.9.2` | `npm ci` + `npm test` + `npm run build`; `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; full `cargo test` **with `AMS_RUN_REAL_FIXTURE=1`**; iPhone bridge `cargo check --all-targets` + `cargo test`; **`xcodebuild test` (iPhone 17 Pro simulator)**; `npm run verify:headless` + `verify:landing-assets` | frontend-unit + native-synthetic + private-fixture + browser-headless | PASS — frontend **831 passed / 3 skipped** (includes the two new format-preservation regression tests); production build clean; fmt/clippy clean; Rust **596 passed / 0 failed, zero fixture skips**, all preset byte-identity snapshots green; iPhone Rust bridge 46 passed / 1 ignored; **iOS simulator XCTests 59 passed / 0 failed — first recorded run of the Swift suite in this ledger (no CI lane compiles Swift), covering the new analysis-presentation hold**; headless landing + `/app` suites green, landing-assets gate green. | run logs (this session) |
| 2026-09-01 | U14 (re-verification) | `9225da6` | GitHub Actions | — | CI run `33539039556` (job-level readback via API) | — | PASS — all **seven** jobs green at the tip: macOS desktop+iPhone, Windows desktop+bridge, Android host JVM, Web E2E headless Chromium, npm+RustSec advisories, snapshot diagnostics (macos, windows). | GitHub Actions run 33539039556 |
| 2026-09-01 | Ship plan S1–S7 (`docs/plans/2026-09-01-friday-ship-execution-plan.md`) | `7d16b06` (final code tip; the S7 records commit on top changes docs only) | Windows 11 office PC / Node + rustup stable | source `0.9.2` | `npm test` + `npm run build` | frontend-unit | PASS — **82 files, 844 tests** (13 new across the run: same-origin head test, five receipt-divert cases, two error mappings, the short-name drift guard, import-label and Settings pins); production build clean; landing-assets gate green after four recaptures of the deterministic set (owner plates untouched). | run logs (this session) |
| 2026-09-01 | Ship plan S3 + S6.5 (D4 window sizing) | `7d16b06` | Windows 11 office PC / rustup stable cargo, `--target-dir target\codex-rc` | source `0.9.2` | `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test` (default fixture mode) | native-synthetic | PASS — fmt/clippy clean; **611 passed / 0 failed / 7 ignored** across lib + integration suites, including the ten new `window_fit_tests` (maximize decision + native zoom-to-fit); preset byte-identity snapshots green; no DSP file touched. | run logs (this session) |
| 2026-09-01 | Ship plan S2 + S6 (landing head, console surfaces) | `7d16b06` | Windows 11 office PC / Playwright bundled Chromium 149.0.7827.55 | `dist/` from source `0.9.2` | `npm run verify:headless` (cold build + own preview server) | browser-headless | PASS — landing suite green (head URLs from the deployed origin; nav-CTA both-axes and hero-CTA horizontal gates) + **31 `/app` scenario/viewport checks**. Synthetic: proves no native dialog, audio, signing, updater, or listening behavior. | `test-output/headless/2026-09-01T23-45-50-332Z/` (machine-local) |
| 2026-09-01 | Ship plan S3 + S6.5 (packaging) | `7d16b06` | Windows 11 office PC / Tauri CLI 2.11.1, WiX + NSIS | `YES Master_0.9.2_x64_en-US.msi`, `YES Master_0.9.2_x64-setup.exe` | `npm run build:windows` | native-synthetic (dev packaging) | PASS — both bundles produced from the tip with the window-sizing code compiled in. **Not release evidence:** release bytes come only from the tag-triggered Release run (U14/U16). | `src-tauri/target/release/bundle/` (machine-local) |
| 2026-09-01 | Ship plan S7 (Checkpoint 3) | `59d2a0b` | GitHub Actions | — | CI run `33572999889` (job-level readback via `gh run view`) | — | PASS — all **seven** jobs green at the tip: macOS desktop+iPhone, Windows desktop+bridge, Android host JVM, Web E2E headless Chromium, npm+RustSec advisories, snapshot diagnostics (macos, windows). Checkpoint 2 at `0f67d87` was run `33568823137`, also 7/7. The plan's execution record (§11 of the plan) carries the deviation log. | GitHub Actions run 33572999889 |
| 2026-09-04 | D4 startup-fit correction | `e5943f4` | Windows 11 office PC / Node + rustup stable | source `0.9.2` | `npm test`; `npm run build`; `cargo fmt --check`; `cargo clippy --target-dir target\\codex-rc --all-targets -- -D warnings`; `cargo test --lib --target-dir target\\codex-rc`; `cargo test --target-dir target\\codex-rc`; `npm run verify:headless` | frontend-unit + native-synthetic + browser-headless | PASS — frontend **82 files / 844 tests**; production build clean; fmt/clippy clean; Rust full suite green including the client-area regression; landing suite + **31 `/app` scenario/viewport checks** green. Startup zoom now prefers the actual post-maximize webview client area and falls back to monitor work area only when unavailable. | `test-output/headless/2026-09-04T16-44-31-686Z/` (machine-local) |
| 2026-09-04 | D4 display-scaling owner hand-test | `e5943f4` | Windows 11 / 3840×2160 office monitor / installed YES Master 0.9.2 | `YES Master_0.9.2_x64-setup.exe` (SHA-256 `F1FDCA65E69FD8A8651C498D0B7A09F73151222014119EDCEE8FCB2F6EEF51A0`) | launch and inspect Standard + Advanced at 250 % and 300 % Windows display scale | installed-machine | **PASS — owner accepted the result.** At 250 %, Standard is fully visible and Advanced has its intended center/right-rail scrolling. At 300 %, Standard remains fully visible/manipulable after the client-area fit correction; Advanced content remains accessible; rendering is crisp. The accidental 350 % observation is excluded. This closes the Friday-plan scaling hand-test, not the beta.2 candidate install/listening/updater gate. | installed ProductVersion `0.9.2`, commit stamp `e5943f4`; machine-local installer |
| 2026-11-23 | Launch candidate (draft) | `6b3c7bb` | GitHub Actions | draft release `456134497` (`yes-master-v0.9.2-manual-10`), 14 assets: `YES.Master_0.9.2_universal.dmg` (SHA-256 `00a8d47e33e4689e9dd20c02ec6ed3fca6317d9f94ed299d96ea99e611b1a469`), `YES.Master_0.9.2_x64-setup.exe` (`f251f88612e640ab303131de815aeb71635fc1756b09acf7ca89cd3c3b50bb4a`), `YES.Master_0.9.2_x64_en-US.msi` (`472746d2839689d6c13f9b83773d038b7d4f61f70ae2aaec47d6e361b72699a4`), `YES.Master_universal.app.tar.gz` (`d1928a011ae2b21f3bc9a0ed605b1b05a7ff3f618d05105e58750e054d074acc`), three `.sig`, `latest.json`, `SHA256SUMS.txt`, `yes-master-source-macOS.tar.gz`, `yes-master-source-Windows.tar.gz`, three `audio-encoder-*.tar.gz` | manually dispatched Release run `45283986699` on `main`, started on the owner's request and watched to completion (~57 min); job and step readback via `gh api`; audit job log read; `latest.json` and `SHA256SUMS.txt` read from the draft | GitHub Actions (artifact identity only) | **PASS — all seven jobs green** (Preflight, three encoder qualifications, Build draft macOS Universal, Build draft Windows, Audit complete draft). First execution on GitHub of the derived-readiness audit (`4a4bdac`): "Download same-run rebuild proofs" fetched `source-relink-*` for `x86_64-pc-windows-msvc`, `aarch64-apple-darwin` and `x86_64-apple-darwin` with matching digests, and the audit printed "Draft assets pass the mechanical audit; installed/publication gates still apply". `latest.json` is version `0.9.2` and every platform URL points at tag `yes-master-v0.9.2-manual-10`. **Draft, unpublished.** The hashes are copied from the draft's `SHA256SUMS.txt`; no asset was downloaded and re-hashed. Not installed, not listened to. | [run 45283986699](https://github.com/DanielKinsner/yes-master/actions/runs/45283986699); `docs/LAUNCH_TRACKER.md` C1, C11 |
| 2026-11-24 | Public release + site activation (owner-ordered) | release `6b3c7bb`; site `68634a2` | GitHub Releases (anonymous `curl`); Windows 11 office PC / Node 24, Playwright Chromium; Vercel | published release `456134497` (`yes-master-v0.9.2-manual-10`): `YES.Master_0.9.2_x64-setup.exe` 14,562,600 bytes SHA-256 `f251f88612e640ab303131de815aeb71635fc1756b09acf7ca89cd3c3b50bb4a`; `YES.Master_0.9.2_universal.dmg` 34,121,201 bytes SHA-256 `00a8d47e33e4689e9dd20c02ec6ed3fca6317d9f94ed299d96ea99e611b1a469`. Production deployment `dpl_EBWnfg17Co3XAwztU79UqMLoBd5W` | `gh api releases/latest`; anonymous download of both installers, `SHA256SUMS.txt` and `latest.json`, then `sha256sum -c`; `cmp` of the `/releases/latest/download/latest.json` bytes against the release asset; `npm test`; `npm run verify:headless`; Vercel `POST /v13/deployments` with `gitSource` `main`@`68634a2`, target production; `npm run verify:landing-smoke -- https://www.yesdsp.com`; live page read in a browser | artifact identity + frontend-unit + browser-headless + production smoke | **PASS.** The release is published, not a draft or pre-release, and is GitHub's latest; the tag is at `6b3c7bb`. Both public installers match the published checksums. 916 frontend tests pass; headless landing and 40 app checks pass with the page in `verified-public`. The deployment reached READY and holds `www.yesdsp.com` and `yesdsp.com`. Smoke: no failures; both download links, the install guide and the release page return 200. **Not covered:** no installer was run from these downloads, no in-app update was observed, no listening. Publication and the instruction to open the site were the owner's. | `docs/LAUNCH_TRACKER.md` (item 5, C3, C14, C16); `test-output/landing-responsive/2026-11-24T00-28-50-281Z` (local, untracked) |
| 2026-12-02 | 0.9.3 candidate (draft) | `22f6dc0` | GitHub Actions | draft release `465817033` (`yes-master-v0.9.3-manual-11`), 14 assets: `YES.Master_0.9.3_universal.dmg` (SHA-256 `f786ddf685495bfaced21a32dd2157cfa3bd7d128fd4151c36d1155de3144bb2`), `YES.Master_0.9.3_x64-setup.exe` (`02bb41186f3e53aa98e6f62add37e0951a82f62b4acb55cf75b9deae0661e3b6`), `YES.Master_0.9.3_x64_en-US.msi` (`b6f55ae842a1a9a4e2361193f9742e9e9d10738341f9823c49728436f1fe3b80`), `YES.Master_universal.app.tar.gz` (`a2e0a404da53d6dba1ddc8d86169722a2d01c329be3eeff139bd7252659ced32`), three `.sig`, `latest.json`, `SHA256SUMS.txt`, `yes-master-source-macOS.tar.gz`, `yes-master-source-Windows.tar.gz`, three `audio-encoder-*.tar.gz` | CI run `46794382769` and manually dispatched Release run `46804032507` on `main`, both started by a cloud session; job and step results read back with `gh` from the office PC on 2026-12-03; the failed advisory step's log read; each line of the draft's `SHA256SUMS.txt` compared with the digest GitHub reports for that asset; asset upload times and uploader read from the release API | GitHub Actions (artifact identity only) | **PASS, with one job red by owner decision.** Release run: all seven jobs green (Preflight, three encoder qualifications, Build draft macOS Universal, Build draft Windows, Audit complete draft). CI: ten jobs green; "Dependency advisories" passes its npm step (0) and fails at RustSec on the desktop lockfile (14 advisories, 2 denied warnings), the set 0.9.2 shipped with. **Owner decision 2026-12-02:** release on the tested Tauri and updater packages with that job red; the dependency update moves to 0.9.4 to be install-tested first (replaces the 2026-11-23 "as 0.9.3"). All 14 assets were uploaded by the run between 04:31 and 04:35 UTC and the draft was not modified afterwards; all 13 checksum lines equal GitHub's digests; `latest.json` is version `0.9.3` and every platform URL points at the tag. The cloud session reported downloading the 13 listed files and matching them; that download was not repeated before publication. **Draft, unpublished at this row.** | [CI run 46794382769](https://github.com/DanielKinsner/yes-master/actions/runs/46794382769); [Release run 46804032507](https://github.com/DanielKinsner/yes-master/actions/runs/46804032507); `docs/LAUNCH_TRACKER.md` C2 |
| 2026-12-03 | 0.9.3 public release + installed Windows check (owner-ordered) | `22f6dc0` | GitHub Releases (anonymous `curl`); Windows 11 office PC (3840×2160), installed app | published release `465817033` (`yes-master-v0.9.3-manual-11`): `YES.Master_0.9.3_x64-setup.exe` 14,573,444 bytes SHA-256 `02bb41186f3e53aa98e6f62add37e0951a82f62b4acb55cf75b9deae0661e3b6`; `YES.Master_0.9.3_universal.dmg` 34,263,584 bytes SHA-256 `f786ddf685495bfaced21a32dd2157cfa3bd7d128fd4151c36d1155de3144bb2`; `YES.Master_0.9.3_x64_en-US.msi` 16,998,400 bytes; `YES.Master_universal.app.tar.gz` 34,443,690 bytes | `PATCH releases/465817033` (`draft=false`, `prerelease=false`, `make_latest=true`; tag untouched); `gh api releases/latest`; `git ls-remote --tags`; anonymous download of `latest.json` through `/releases/latest/download/`, then of `SHA256SUMS.txt`, both installers, the `.msi` and the Mac update archive, each hashed and compared with its exact line; silent install (`/S`) of the downloaded `setup.exe` over the local 0.9.2; in the installed app: the five-step basics hand test from the review note, import of `No Ceiling.wav`, Create Master to WAV; `ffprobe` of the export | artifact identity + installed-machine | **PASS.** Published 2026-12-03T17:03:31Z, not a draft or pre-release, GitHub's latest; the tag is at `22f6dc0`. `/releases/latest/download/latest.json` is version `0.9.3` and byte-identical to the release asset; its three URLs return 200. All five downloaded files match `SHA256SUMS.txt`. The installed `yes-master.exe` and the uninstall entry report 0.9.3. All five hand-test steps passed. The export is 24-bit 44.1 kHz stereo, 154.92 s, reported -14.0 LUFS; the source file is unchanged; the app log has no error or warning lines from the run. **Not covered:** the Mac build was not installed by anyone; the installer's screens and Windows' unknown-publisher warning were not seen (silent install from a command line); the in-app update from 0.9.2 was not observed; no listening; the private-fixture Rust lane was not run for this release (no engine source changed). Seen and listed, not blocking: a second launch starts a second copy that shares the autosaved session. | `docs/reviews/2026-12-01-beta-fixes.md` ("Hand test run on the installed 0.9.3"); `docs/OPEN_THREADS_AND_DECISIONS.md` (2026-12-03) |
| 2026-12-03 | 0.9.3 site update (owner-ordered) | site `57a1382` (config `6cc84cd`); release `22f6dc0` | Windows 11 office PC / Node 24, Playwright bundled Chromium 149.0.7827.55; Vercel | `RELEASE_METADATA` for `yes-master-v0.9.3-manual-11`: `setup.exe` 14,573,444 bytes, `.dmg` 34,263,584 bytes, digests as in the row above; production deployment `dpl_H6Lwb7xqSkawn59zVuutB2Vs5xBR` | `npm ci`; `npm test`; `npm run capture:landing`; `npm run verify:landing-assets`; `npm run verify:headless`; Vercel `POST /v13/deployments` with `gitSource` `main`@`57a1382`, target production; deployment state polled to READY; `npm run verify:landing-smoke -- https://www.yesdsp.com`; the smoke run's summary and its 1440×900 screenshot read | frontend-unit + browser-headless + production-smoke | **PASS.** 99 test files, 1,100 tests. Headless: landing suite and 46 app scenario/viewport checks. The three app captures were re-taken with the pinned browser and the assets gate passes. The deployment is READY and holds `www.yesdsp.com` and `yesdsp.com`. Smoke: no failures, no console or page errors; the page is in `verified-public`; both download links (0.9.3 `.exe` and `.dmg`), the install guide and the release page return 200. The contract test for the beta window now pins `BETA_LAUNCHED_AT` (`2026-11-24`) and derives `betaEndsAt` (`2027-01-19`) from it instead of from `publishedAt`; the end date did not move. Rollback target: `dpl_EBWnfg17Co3XAwztU79UqMLoBd5W` (`68634a2`). **Not covered:** no installer was downloaded through the site's buttons and run; CI run `47163990870` on `57a1382` had not finished when this row was written. | `docs/OPEN_THREADS_AND_DECISIONS.md` (2026-12-03); `test-output/landing-responsive/2026-12-03T17-35-31-346Z` and `test-output/headless/2026-12-03T17-29-16-542Z` (local, untracked) |
| 2026-12-03 | Updater proof (Windows), on the owner's go-ahead ("Yes, test it") | from `6b3c7bb` (0.9.2) to `22f6dc0` (0.9.3) | Windows 11 office PC, per-user NSIS install | public `YES.Master_0.9.2_x64-setup.exe` (14,562,600 bytes, SHA-256 `f251f88612e640ab303131de815aeb71635fc1756b09acf7ca89cd3c3b50bb4a`), then the public 0.9.3 through the app's own updater (`latest.json`, `windows-x86_64-nsis`) | anonymous download of the 0.9.2 installer and its `SHA256SUMS.txt`, hash compared; silent install (`/S`) over the 0.9.3 that was there; installed version read (0.9.2); app opened once; update notice read on screen; "Restart to update" clicked; screenshots 3 s and 28 s later; installed version, uninstall entry and the app log read afterwards | installed-machine | **PASS.** Log, UTC: `17:40:13.096` "YES Master 0.9.2 (build 6b3c7bb · 2026-11-23 23:45) starting"; `17:40:13.501` "update available: 0.9.3"; the notice read "Update available — v0.9.3" with "Restart to update"; `17:40:27.889` "installing update 0.9.3" (the click); `17:40:30.750` "YES Master 0.9.3 (build 22f6dc0 · 2026-12-02 04:28) starting"; `17:40:30.867` "update check: up to date". About three seconds from click to the new version running. The relaunched app restored the session (8 tracks) and showed no update notice; `yes-master.exe` and the uninstall entry report 0.9.3. No elevation or warning prompt was on screen in either screenshot. **Not covered:** the Mac update path (`.app.tar.gz`); a copy installed from the `.msi`; the failed-install recovery path; the rule that the button is disabled during an export. Seen, not blocking: the relaunched window did not take keyboard focus. The saved session on the PC was copied aside and put back. | the app log on the office PC (`%APPDATA%\com.yesmaster.desktop\logs\yes-master.log`, local, untracked); `docs/LAUNCH_TRACKER.md` C14 |
| 2026-12-08 | 0.9.4 candidate (draft), public release and Windows checks (owner-ordered) | `e22a63f` | GitHub Actions; GitHub Releases (anonymous `curl`); Windows 11 office PC, installed app, no screen control | release `473136582` (`yes-master-v0.9.4-manual-12`), 14 assets: `YES.Master_0.9.4_x64-setup.exe` 14,711,470 bytes SHA-256 `59d58c389b8d9bf8089a3e8bae05b8bc799f4c08c7fffb0086a6596108301b2a`; `YES.Master_0.9.4_universal.dmg` 34,620,541 bytes SHA-256 `d6a4376c8b5f57c098a54eccda43a3d7171670c5a7670f769faa000a649eb37f`; `YES.Master_0.9.4_x64_en-US.msi` 17,190,912 bytes; `YES.Master_universal.app.tar.gz` 34,821,350 bytes | manual Release run `47960168285` (run 12) from `main`; CI run `47960104728` on the same commit; download of the draft with credentials and `sha256sum -c`; a scratch verifier built on `minisign-verify` 0.2.5, used the way `tauri-plugin-updater` 2.10.1 uses it, on the installer, the `.msi` and the Mac update archive, plus a one-byte-changed control; silent install (`/S`) of the draft's `setup.exe` over the public 0.9.3, one start, log read, close, public 0.9.3 installed again; `PATCH releases/473136582` (`draft=false`, `prerelease=false`, `make_latest=true`; tag untouched); `gh api releases/latest`; anonymous download of `latest.json` through `/releases/latest/download/`, then of `SHA256SUMS.txt`, both installers, the `.msi` and the Mac update archive, each hashed against its line; the installed public 0.9.3 started once and its log read | artifact identity + installed-machine (log only) | **PASS.** Release run: all seven jobs passed. CI: 11 of 11 jobs passed on the first attempt. All 13 listed draft files matched. The old verifier accepted all three update files and rejected the changed copy. Installed 0.9.4: "YES Master 0.9.4 (build e22a63f · 2026-12-08 02:01) starting", "update check: up to date", eight restored tracks analysed in 7.1 s, no warning or error lines. Published 2026-12-08T02:49:12Z, not a draft or pre-release, GitHub's latest; the tag is at `e22a63f`. `/releases/latest/download/latest.json` is version `0.9.4` and byte-identical to the release asset. All five public files match `SHA256SUMS.txt`. The installed 0.9.3 logged "update available: 0.9.4". **Not covered:** the Mac build was not opened by anyone; the five-step hand test through the screen and the in-app update's install click were not run (screen control can be allowed only at the PC, and the owner was away; he chose to publish); the installer's screens and Windows' unknown-publisher warning; no listening. | `docs/OPEN_THREADS_AND_DECISIONS.md` (2026-12-07 evening and night, 2026-12-08); `docs/reviews/evidence/2026-12-07-release-094/` |
| 2026-12-08 | 0.9.4 site update (owner-ordered) | site `de0f5eb` (config `8a5cce9`); release `e22a63f` | Windows 11 office PC / Node 24, Playwright bundled Chromium 149.0.7827.55; Vercel | `RELEASE_METADATA` for `yes-master-v0.9.4-manual-12`: `setup.exe` 14,711,470 bytes, `.dmg` 34,620,541 bytes, digests as in the row above; production deployment `dpl_2WUpSA1H7BXzEN4FnUe7HB9CbtXA` | `npm test`; `npm run verify:landing-assets`; `npm run verify:headless`; Vercel `POST /v13/deployments` with `gitSource` `main`@`de0f5eb`, target production; deployment state polled to READY; `npm run verify:landing-smoke -- https://www.yesdsp.com`; the smoke run's summary and its 1440×900 screenshot read; the live script chunks fetched and searched for the release tag, file names and digests | frontend-unit + browser-headless + production-smoke | **PASS.** 99 test files, 1,100 tests. Headless: landing suite and 46 app scenario/viewport checks. The assets gate passes with the captures taken for the 0.9.4 bump. The deployment is READY and holds `www.yesdsp.com` and `yesdsp.com`. Smoke: no failures, no page errors; both download links (0.9.4 `.exe` and `.dmg`), the install guide and the release page return 200. The live landing chunk carries the 0.9.4 tag, both file names and both digests and no 0.9.3 tag. `betaEndsAt` did not move. Rollback target: `dpl_H6Lwb7xqSkawn59zVuutB2Vs5xBR` (`57a1382`). **Not covered:** no installer was downloaded through the site's buttons and run; CI on `de0f5eb` had not finished when this row was written. | `docs/OPEN_THREADS_AND_DECISIONS.md` (2026-12-08); `test-output/landing-responsive/2026-12-08T02-58-53-719Z` and `test-output/headless/2026-12-08T02-51-24-144Z` (local, untracked) |

### Candidate freeze

U14 ends by tagging the release candidate at the exact commit whose evidence
this ledger records. **From that tag until U17 closes or the candidate is
rejected, `main` is frozen** — no commits land on `main`. Work discovered during
U15–U17 goes to `docs/OWNER_INPUT_QUEUE.md` and, if code is needed, onto a
branch that cannot feed the candidate. The freeze is a plan rule, not a
branch-protection change, so **the U14 ledger entry must announce it** or a
parallel agent session will not see it.

*2026-09-01 update:* `main` has moved past the tag with owner-directed
remediation and mobile-parity work (through `9225da6`), and the 2026-09-01
Mac QA pass confirmed a second launch blocker **in the tagged `c750da6`
bytes themselves** (format-only edits corrupting the loudness target — see
the 2026-09-01 ledger rows). The beta.1 tag, draft (id 379883047), and
evidence remain frozen and untouched pending the owner's Task-12
disposition; the recommended disposition is reject beta.1 and tag
`v0.9.2-beta.2` at the exact reviewed `main` tip.

**Freeze status: IN FORCE (tag `v0.9.2-beta.1` @ `c750da6`, 2026-08-31).**
The gates were re-run on the new tip (see the 2026-08-31 ledger rows), the
candidate was re-tagged with owner approval given in-session, and the four
stale 07-27 drafts (`v0.9.1-beta.1`, `yes-master-v0.9.1-manual-2/3/4`) were
deleted from GitHub the same day. From this tag until U17 closes or the
candidate is rejected, no commits land on `main` except owner-queue/ledger
docs updates and owner-approved merges.

*Historical (2026-08-19):* the 2026-07-27 candidate `v0.9.1-beta.1` @
`34f7c88` was declared superseded by the owner: `main` moved ~70 commits past
the tag (feature + design work through 2026-08-19), so the tagged bytes no
longer represented the beta. Version bumped to **0.9.2** and U14 re-entered
per the rule below.

*Historical (2026-07-27):* Candidate tag `v0.9.1-beta.1` sat at merge commit
`34f7c88` (moved there with owner approval after the release-workflow fixes —
see the U14→U16 ledger rows). Remote CI was green at that tip (run
`30294617651`) and the tag-triggered Release run `30294627200` produced the
complete 9-asset draft. The freeze rule: **no commits land on `main` between
a candidate tag and U17 closing**, with two exceptions: owner-queue/ledger
docs updates, and owner-approved merges. Work discovered during U15–U17 goes
to `docs/OWNER_INPUT_QUEUE.md` and, if code is needed, onto a branch that
cannot feed the candidate. The freeze is a plan rule, not a branch-protection
change.

---

## Decision

Fill in when the blocking boxes above are checked.

- Date / decider: __________________________
- Build (version + commit + release tag): __________________________
- Blocking items still open: __________________________
- Updater gates (§3) both cleared? YES / NO
- Listening note signed off (§5)? YES / NO
- **DECISION:** GO (owner announces) / NO-GO (blockers above)
