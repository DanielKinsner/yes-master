import { readFileSync } from "node:fs";

import { describe, expect, it } from "vitest";

import {
  BETA_LAUNCHED_AT,
  RELEASE_METADATA,
  RELEASES_INDEX_URL,
  REPO_URL,
  detectPlatform,
  resolveRelease,
  type ReleaseMetadata,
} from "../landing/release-config";
import { DURING_BETA, validRelease } from "../landing/release-fixture";
import { RELEASES_INDEX_URL as DESKTOP_RELEASES_INDEX_URL } from "./release-links";

function readText(path: string): string {
  return readFileSync(new URL(path, import.meta.url), "utf8").replace(
    /\r\n/g,
    "\n",
  );
}

function readMaybe(path: string): string | null {
  try {
    return readText(path);
  } catch {
    return null;
  }
}

const workflow = readText("../../.github/workflows/release.yml");
const preflightJobHeader = workflow
  .split("\n  preflight:\n")[1]
  .split("\n    steps:\n")[0];
const releaseJobHeader = workflow
  .split("\n  release:\n")[1]
  .split("\n    steps:\n")[0];
const windowsSigning = readText("../../src-tauri/tauri.windows-signing.conf.json");
const updaterOverlay = JSON.parse(
  readText("../../src-tauri/tauri.updater.conf.json"),
) as Record<string, unknown>;
const tauriConfig = JSON.parse(
  readText("../../src-tauri/tauri.conf.json"),
) as { plugins?: { updater?: { pubkey?: unknown } } };

const DISCARDED_BOOTSTRAP_PUBKEY =
  "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEM5OEJBMEIzQzYyRURDRUUKUldUdTNDN0dzNkNMeVR5VVhUeXJERVVST05nZG5XSXFzK3RDZTBjZFgray81WXpxc2d5eDR3eGEK";

describe("launch truth stays mechanically sticky (audit D-01)", () => {
  // Only the few truths whose drift would cause UNSAFE ACTION are pinned —
  // acting on "listening still pending" could retune approved sound; a
  // resurrected idea-backlog entry could rebuild a shipped system.
  it("owner listening is recorded as approved, not pending", () => {
    const product = readText("../../docs/PRODUCT.md");
    expect(product).not.toMatch(/owner listening remains pending/i);
    expect(product).toContain("approved 2026-08-25");
  });

  it("the adaptive compressor stays described as built but gated off", () => {
    const product = readText("../../docs/PRODUCT.md");
    expect(product).toMatch(/gated off/i);
  });

  it("shipped updater and navigation-machine entries are gone from the idea backlog", () => {
    const backlog = readText("../../docs/IDEAS_BACKLOG.md");
    expect(backlog).not.toContain("**Auto-updater**");
    expect(backlog).not.toContain("navigation state machine");
  });

  it("capability rows C-05, C-07, C-25, and C-26 are Applied", () => {
    const matrix = readText("../../docs/CAPABILITY_EVIDENCE_MATRIX.md");
    for (const row of ["C-05", "C-07", "C-25", "C-26"]) {
      const line = matrix
        .split("\n")
        .find((candidate) => candidate.includes(`| ${row} |`));
      expect(line, `row ${row} missing from the capability matrix`).toBeDefined();
      expect(line, `row ${row} must be Applied`).toContain("Applied");
    }
  });

  it("presets are approved: further retuning requires a new listening note", () => {
    const betaGuide = readText("../../docs/BETA_TESTING.md");
    expect(betaGuide).not.toContain("still being tuned by ear");
  });
});

describe("launch records name exact commits, not branches (review #5/#6)", () => {
  // The owner's Task-12 disposition acts on records — if they point at a
  // branch name or a superseded candidate, the wrong bytes get promoted.
  //
  // Review finding #5, second pass: a bare hash LIST is not a map, and a
  // redirect to another record is not self-containment. The owner must be
  // able to answer "which commit fixed Task N" from whichever of the three
  // records is open in front of them — Tasks 5 and 8 are multi-commit, so
  // order alone cannot reconstruct the association. Each record must carry
  // every Phase A hash AND its task binding, in either the label-first form
  // ("Task 5 `6986032` … `9f60023`") or the label-after form
  // ("`6986032`+`9f60023` (T5 …)"), with no foreign hash or task marker
  // spliced between a task and its commits — so a wrong pairing (a hash
  // sitting under another task's label) fails, not just a missing one.
  const PHASE_A_TASK_COMMITS: ReadonlyArray<[task: number, hashes: string[]]> =
    [
      [1, ["b81d820"]],
      [2, ["d874d90"]],
      [3, ["5fe2a90"]],
      [4, ["e1f0b36"]],
      [5, ["6986032", "9f60023"]],
      [6, ["a20ab26"]],
      [7, ["a15284a"]],
      [8, ["9a4bf1f", "63657cc", "acab580"]],
      [9, ["1c9b35a"]],
      [10, ["80e2898"]],
      [11, ["691392d"]],
    ];

  // Prose allowed between a label and its hashes, but nothing that could
  // rebind the association: no other task marker, no other 7-hex hash.
  const FILLER = String.raw`(?:(?!Task \d|\(T\d|\b[0-9a-f]{7}\b)[\s\S])*?`;

  it("all three launch records carry the complete Task 1–11 → commit map", () => {
    for (const path of [
      "../../docs/CHANGELOG.md",
      "../../docs/plans/beta-go-no-go.md",
      "../../docs/plans/2026-08-31-owner-launch-checklist.md",
    ]) {
      const record = readText(path);
      for (const [task, hashes] of PHASE_A_TASK_COMMITS) {
        for (const hash of hashes) {
          expect(record, `${path} must name commit ${hash}`).toContain(hash);
        }
        const chain = hashes.join(FILLER);
        const labelFirst = new RegExp(`Task ${task}\\b${FILLER}${chain}`);
        const labelAfter = new RegExp(`${chain}${FILLER}\\(T${task}\\b`);
        expect(
          labelFirst.test(record) || labelAfter.test(record),
          `${path} must associate Task ${task} with ${hashes.join(
            ", ",
          )} — a bare hash list or a redirect to another record is not a map`,
        ).toBe(true);
      }
      // The independent review and its fix commits are part of the reviewed
      // tip's provenance; every record must name them too.
      for (const hash of ["6ed3b53", "016b29f", "333c6dc", "0cf48ce"]) {
        expect(record, `${path} must name review commit ${hash}`).toContain(
          hash,
        );
      }
    }
  });

  it("the quality plan's 2026-07-27 block is historical, not resume authority", () => {
    const plan = readText(
      "../../docs/plans/2026-07-24-001-feat-public-beta-quality-plan.md",
    );
    expect(plan).toContain(
      "2026-07-27 (HISTORICAL — superseded as resume authority)",
    );
    expect(plan).not.toContain("read this first when resuming");
    // The obsolete U15 install direction (v0.9.1-beta.1 draft bytes) must
    // stay explicitly disclaimed wherever the old prose survives as history.
    expect(plan).toContain("install from the `v0.9.1-beta.1` draft is obsolete");
  });
});

describe("RustSec gate fails closed on unsound advisories (audit S-02)", () => {
  it("all three CI cargo-audit commands deny unsound with only the exact Linux GTK3 exception", () => {
    // Plain `cargo audit` treats unsoundness advisories as warnings — CI
    // stayed green while RUSTSEC-2026-0190 (anyhow) sat in all three locks.
    // The gate must deny unsound, with exactly one narrow, removable
    // exception: the Linux-only GTK3 path (RUSTSEC-2024-0429), because Linux
    // is deferred for this beta.
    const ci = readText("../../.github/workflows/ci.yml");
    const auditCommands = ci
      .split("\n")
      .filter(
        (line) =>
          line.includes("cargo audit") && !line.trim().startsWith("#"),
      );
    expect(auditCommands).toHaveLength(3);
    for (const command of auditCommands) {
      expect(command).toContain("--deny unsound");
      expect(command).toContain("--ignore RUSTSEC-2024-0429");
      expect(command).toContain("--file");
    }
  });
});

describe("Rust toolchain pin (tracker C17)", () => {
  it("every workflow installs the same exact Rust version, never a floating channel", () => {
    // A floating `stable` let a new Rust release fail CI's clippy step and
    // silently skip the Windows Rust tests behind it (C17). The tests must
    // also run on the compiler that builds the installers, so the CI,
    // encoder and release workflows all name one exact version.
    const pins = new Set<string>();
    for (const name of ["ci.yml", "audio-encoders.yml", "release.yml"]) {
      const text = readText(`../../.github/workflows/${name}`);
      const setups = text
        .split("\n")
        .filter((line) => line.includes("dtolnay/rust-toolchain@"));
      const toolchains = [...text.matchAll(/^\s+toolchain:\s*"?([^"\s#]+)"?/gm)].map(
        (match) => match[1],
      );
      expect(setups.length, name).toBeGreaterThan(0);
      expect(toolchains, `${name}: one toolchain per setup step`).toHaveLength(setups.length);
      for (const toolchain of toolchains) {
        expect(toolchain, name).toMatch(/^\d+\.\d+\.\d+$/);
        pins.add(toolchain);
      }
      expect(text, name).not.toMatch(/rustup (default|update|toolchain install)/);
    }
    expect([...pins], "all workflows agree on one Rust version").toHaveLength(1);
  });
});

describe("updater manual-recovery origin (audit L-03)", () => {
  it("pins the fixed Releases URL identically in frontend, Rust, and landing sources", () => {
    // The desktop open_release_page command must only ever open this URL.
    // Three sources carry it: the frontend copy constant, the private Rust
    // constant, and the landing page's derived releases-index. If any of
    // them drifts, manual recovery could point somewhere else.
    expect(DESKTOP_RELEASES_INDEX_URL).toBe(
      "https://github.com/DanielKinsner/yes-master/releases",
    );
    expect(DESKTOP_RELEASES_INDEX_URL).toBe(RELEASES_INDEX_URL);

    const rustLib = readText("../../src-tauri/src/lib.rs");
    expect(rustLib).toContain(
      `RELEASES_INDEX_URL: &str = "${DESKTOP_RELEASES_INDEX_URL}"`,
    );
  });
});

describe("zero-cost beta release contract", () => {
  it("builds one universal macOS artifact instead of separate architecture releases", () => {
    expect(workflow.match(/platform: macos-latest/g)).toHaveLength(1);
    expect(workflow).toContain('label: macOS (Universal)');
    expect(workflow).toContain('args: "--target universal-apple-darwin"');
    expect(workflow).not.toContain('args: "--target aarch64-apple-darwin"');
    expect(workflow).not.toContain('args: "--target x86_64-apple-darwin"');
  });

  it("requires free updater signing while leaving paid OS signing optional", () => {
    expect(workflow).toContain("name: Require updater signing secrets");
    expect(workflow).toContain("TAURI_SIGNING_PRIVATE_KEY");
    expect(workflow).toContain("TAURI_SIGNING_PRIVATE_KEY_PASSWORD");
    expect(workflow).toContain("--config src-tauri/tauri.updater.conf.json");

    expect(workflow).toContain("env.APPLE_SIGNING_ENABLED == 'true'");
    expect(workflow).toContain("env.AZURE_SIGNING_ENABLED == 'true'");
    expect(updaterOverlay).not.toHaveProperty("//");
  });

  it("exposes signing secrets only to steps that need them", () => {
    expect(preflightJobHeader).not.toContain(
      "TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}",
    );
    expect(releaseJobHeader).not.toContain(
      "TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}",
    );
    expect(releaseJobHeader).not.toContain(
      "AZURE_CLIENT_SECRET: ${{ secrets.AZURE_CLIENT_SECRET }}",
    );
    expect(releaseJobHeader).toContain("APPLE_SIGNING_ENABLED");
    expect(releaseJobHeader).toContain("AZURE_SIGNING_ENABLED");
  });

  it("keeps the GitHub latest channel discoverable by the updater", () => {
    expect(workflow).toContain("prerelease: false");
    expect(workflow).not.toContain("github.event.inputs.prerelease");
  });

  it("uses the current Azure Artifact Signing CLI when paid signing is added later", () => {
    expect(workflow).toContain("cargo install artifact-signing-cli");
    expect(workflow).not.toContain("cargo install trusted-signing-cli");
    expect(windowsSigning).toContain("artifact-signing-cli");
    expect(windowsSigning).not.toContain("trusted-signing-cli");
  });

  it("audits the draft before the owner can publish an incomplete release", () => {
    expect(workflow).toContain("name: Audit draft release assets");
    expect(workflow).toContain("latest.json");
    expect(workflow).toContain(".dmg");
    expect(workflow).toContain(".msi");
    expect(workflow).toContain(".sig");
    expect(workflow).toContain("macOS updater signature (.app.tar.gz.sig)");
    expect(workflow).toContain("Windows MSI updater signature (.msi.sig)");
    expect(workflow).toContain("Windows NSIS updater signature (setup.exe.sig)");
    expect(workflow).toContain("Updater manifest is missing macOS");
    expect(workflow).toContain("Updater manifest is missing Windows");
    expect(workflow).toContain('Where-Object Name -ne "SHA256SUMS.txt"');
  });

  it("bakes in the permanent updater public key instead of the discarded bootstrap", () => {
    const pubkey = tauriConfig.plugins?.updater?.pubkey;
    expect(typeof pubkey).toBe("string");
    expect(pubkey).not.toBe(DISCARDED_BOOTSTRAP_PUBKEY);

    const decoded = Buffer.from(pubkey as string, "base64").toString("utf8");
    expect(decoded).toContain("minisign public key");
    expect(decoded).toContain("RW");
  });
});

// ---------------------------------------------------------------------------
// Corresponding-source readiness (2026-11-23).
//
// `releaseReady` used to be the literal `false` in prepare-redistribution.mjs,
// a deliberate catch that made the release audit fail until the owner approved
// the LGPL relinking permission. The permission is now LICENSE section 7, so
// the catch became a permanent red audit. The fix is NOT to write `true`: the
// flag is derived from the two things it always stood for — the permission in
// the archived LICENSE and a passing rebuild with a modified library — and the
// audit reads that rebuild proof from the same workflow run. These pin both
// halves so neither a constant nor a missing proof can make a draft "ready".
// ---------------------------------------------------------------------------

interface RedistributionReadiness {
  hasRelinkPermission: (licenseText?: unknown) => boolean;
  sourceReadiness: (input?: {
    relinkPermission?: unknown;
    rebuildVerified?: unknown;
  }) => { releaseReady: boolean; pending: string[] };
  PENDING_PERMISSION: string;
  PENDING_REBUILD: string;
  OWNER_GATES: string[];
}

async function loadRedistributionReadiness(): Promise<RedistributionReadiness> {
  // Plain .mjs outside `src`, so it is imported by file URL (untyped) and given
  // its shape here instead of widening tsconfig for one helper. The path is a
  // variable on purpose: Vite rewrites a literal `new URL(…, import.meta.url)`
  // into a dev-server asset URL, which Node cannot import.
  const helperPath = "../../scripts/lib/redistribution-readiness.mjs";
  const url = new URL(helperPath, import.meta.url).href;
  return (await import(/* @vite-ignore */ url)) as RedistributionReadiness;
}

describe("corresponding-source readiness is derived from evidence", () => {
  const license = readText("../../LICENSE");
  const prepareScript = readText("../../scripts/prepare-redistribution.mjs");
  const relinkScript = readText("../../scripts/verify-redistribution-relink.mjs");
  const encoderWorkflow = readText("../../.github/workflows/audio-encoders.yml");
  const auditJob = workflow.split("\n  release-audit:\n")[1];

  it("finds the relinking permission in the shipped LICENSE, however it is wrapped", async () => {
    const { hasRelinkPermission } = await loadRedistributionReadiness();
    expect(hasRelinkPermission(license)).toBe(true);
    // Re-wrapping must not hide the grant.
    expect(hasRelinkPermission(license.replace(/\n\s*/g, "\n      "))).toBe(true);
    // Removing section 7 must be noticed.
    const withoutSection7 = license.split("7. LGPL-COVERED LIBRARY COMPONENTS")[0];
    expect(withoutSection7.length).toBeLessThan(license.length);
    expect(hasRelinkPermission(withoutSection7)).toBe(false);
    // The heading alone, without the operative grant, is not the permission.
    expect(hasRelinkPermission("7. LGPL-COVERED LIBRARY COMPONENTS.")).toBe(false);
    expect(hasRelinkPermission("")).toBe(false);
    expect(hasRelinkPermission(undefined)).toBe(false);
  });

  it("is ready only with BOTH the permission and a verified rebuild", async () => {
    const { sourceReadiness, PENDING_PERMISSION, PENDING_REBUILD } =
      await loadRedistributionReadiness();
    expect(
      sourceReadiness({ relinkPermission: true, rebuildVerified: true }),
    ).toEqual({ releaseReady: true, pending: [] });
    expect(
      sourceReadiness({ relinkPermission: true, rebuildVerified: false }),
    ).toEqual({ releaseReady: false, pending: [PENDING_REBUILD] });
    expect(
      sourceReadiness({ relinkPermission: false, rebuildVerified: true }),
    ).toEqual({ releaseReady: false, pending: [PENDING_PERMISSION] });
    // Fails closed: absent or merely truthy evidence is not evidence.
    expect(sourceReadiness().releaseReady).toBe(false);
    expect(sourceReadiness({}).pending).toEqual([
      PENDING_PERMISSION,
      PENDING_REBUILD,
    ]);
    expect(
      sourceReadiness({ relinkPermission: "yes", rebuildVerified: 1 })
        .releaseReady,
    ).toBe(false);
  });

  it("never lets readiness stand in for the owner's publication gates", async () => {
    const { OWNER_GATES } = await loadRedistributionReadiness();
    expect(OWNER_GATES.join(" ")).toContain("docs/plans/beta-go-no-go.md");
    expect(prepareScript).toContain("ownerGates: OWNER_GATES");
    expect(relinkScript).toContain("manifest.ownerGates = OWNER_GATES");
    expect(auditJob).toContain("installed/publication gates still apply");
  });

  it("has no hard-coded readiness in either script", () => {
    for (const script of [prepareScript, relinkScript]) {
      expect(script).not.toMatch(/releaseReady\s*[:=]\s*(true|false)\b/);
      expect(script).toContain("sourceReadiness(");
    }
    // The permission is read from the archived revision, not the working tree.
    expect(prepareScript).toContain("`${commit}:LICENSE`");
    expect(relinkScript).toContain("join(source, 'LICENSE')");
    // Preparing materials proves no rebuild; only the relink runner may, and
    // only after its last rebuild assertion.
    expect(prepareScript).toContain("rebuildVerified: false");
    expect(prepareScript).not.toContain("rebuildVerified: true");
    expect(relinkScript.indexOf("rebuildVerified: true")).toBeGreaterThan(
      relinkScript.indexOf("Full application lacks the modified library marker"),
    );
  });

  it("makes the release audit read this run's rebuild proof for every shipped target", () => {
    // The proofs come from the audio-encoders job, which the build must wait for.
    expect(releaseJobHeader).toContain("needs: [preflight, audio-encoders]");
    expect(encoderWorkflow).toContain("scripts/verify-redistribution-relink.mjs");
    expect(encoderWorkflow).toContain("name: source-relink-${{ matrix.target }}");

    expect(auditJob).toContain("pattern: source-relink-*");
    expect(auditJob).toContain("path: relink-proof");
    for (const target of [
      "x86_64-pc-windows-msvc",
      "aarch64-apple-darwin",
      "x86_64-apple-darwin",
    ]) {
      expect(auditJob).toContain(`'${target}'`);
      expect(encoderWorkflow).toContain(`target: ${target}`);
    }
    expect(auditJob).toContain(
      '"relink-proof/source-relink-$target/manifest.json"',
    );
    expect(auditJob).toContain("$proof.commit -ne '${{ github.sha }}'");
    expect(auditJob).toContain(
      "$proof.relinkProof.fullApplicationRebuild -ne 'pass'",
    );
    // Type-checked on purpose: PowerShell coerces the string "true" to ready.
    expect(auditJob).toContain(
      "$ready = $proof.releaseReady -is [bool] -and $proof.releaseReady",
    );
    expect(auditJob).toContain("-or -not $ready)");
    // The published archives are held to the same revision and permission.
    expect(auditJob).toContain("$source.commit -ne '${{ github.sha }}'");
    expect(auditJob).toContain(
      "$source.relinkPermission -isnot [bool] -or -not $source.relinkPermission",
    );
  });
});

// ---------------------------------------------------------------------------
// U1 — product canon and evidence contract (2026-07-24 quality program).
//
// These are STATIC INVARIANTS, not behavior tests. They exist because the canon
// reconciliation U1 performed is the kind of thing that rots silently: someone
// re-adds a present-tense mobile claim to the landing brief, or the two agent
// instruction files drift, and nothing fails until a visitor reads an untrue
// sentence on a public page. Each assertion below pins one reconciliation.
// ---------------------------------------------------------------------------

const agentsMd = readText("../../AGENTS.md");
const claudeMd = readText("../../CLAUDE.md");
const landingBrief = readText("../../docs/landing-brief.md");
const productDoc = readText("../../docs/PRODUCT.md");
const goNoGo = readText("../../docs/plans/beta-go-no-go.md");
const ownerQueue = readText("../../docs/OWNER_INPUT_QUEUE.md");
const claimMatrix = readText("../../docs/CAPABILITY_EVIDENCE_MATRIX.md");

describe("product canon and evidence contract (U1)", () => {
  it("keeps the two agent instruction files byte-identical", () => {
    // AGENTS.md is what Codex reads and CLAUDE.md is what Claude reads. Drift
    // between them means two agents working the same repo from different rules.
    expect(claudeMd).toBe(agentsMd);
  });

  it("names exactly one authoritative source for each beta question", () => {
    // Three beta documents exist. Before U1 nothing said how they rank, so a
    // session could resume from executed history and redo shipped work.
    expect(agentsMd).toContain("Which beta document is authoritative");
    expect(agentsMd).toMatch(
      /2026-07-07-beta-execution-plan\.md` is \*\*executed history/,
    );
    expect(agentsMd).toMatch(
      /2026-07-24-001-feat-public-beta-quality-plan\.md` is the \*\*active\s*\n?\s*forward queue/,
    );
    expect(agentsMd).toMatch(
      /beta-go-no-go\.md` is the \*\*live release gate/,
    );

    // Platform status -> PRODUCT.md. Release state + owner gates -> go/no-go.
    // Undecided questions (incl. the beta end date) -> the owner input queue.
    expect(agentsMd).toContain("docs/OWNER_INPUT_QUEUE.md");
    expect(agentsMd).toContain("docs/CAPABILITY_EVIDENCE_MATRIX.md");
    expect(ownerQueue).toContain("Beta end date");
  });

  it("does not leave landing-page scope described as an open owner decision", () => {
    // Stale parenthetical: the Non-Negotiables, PRODUCT.md "Public Surface",
    // and D16 all already put the landing page in scope.
    expect(agentsMd).not.toContain(
      "whether the landing page is in agent scope is an open",
    );
    expect(agentsMd).toContain("The landing page **is** in agent scope");
  });

  it("keeps the landing brief free of present-tense mobile availability claims", () => {
    expect(landingBrief).toContain("## Mobile status");
    expect(landingBrief).toContain("**iPhone and Android are parked.**");

    // The scan covers the brief's CLAIM-BEARING sections only. Three parts of
    // this document state rules rather than making claims — the header
    // blockquote, "Mobile status", and "Hard rules for generation" — and all
    // three necessarily QUOTE banned phrasing in order to prohibit it. Scanning
    // them would fail on the prohibition itself. They are pinned separately
    // below, so deleting a prohibition to dodge the scan does not work either.
    const ruleStatingSections = ["Mobile status", "Hard rules for generation"];
    const copySource = landingBrief
      .split(/^## /m)
      .slice(1) // drop the title + header blockquote (rule text)
      .filter(
        (section) =>
          !ruleStatingSections.some((name) => section.startsWith(name)),
      )
      .join("\n");
    expect(copySource).toContain("Feature pillars");
    expect(copySource).toContain("What's on screen");

    const bannedInCopySource = [
      /companions on the same engine/i,
      /coming soon/i,
      /\bcoming (?:after|to)\b/i,
      /download (?:for |on )?(?:iphone|android|ios)/i,
      /available on (?:the )?app store/i,
      /google play/i,
    ];
    for (const pattern of bannedInCopySource) {
      expect(
        pattern.test(copySource),
        `landing brief copy source reintroduced a mobile availability claim matching ${pattern}`,
      ).toBe(false);
    }

    // The prohibition list itself must survive. If someone deletes it, the
    // scoped scan above would stop protecting anything.
    const mobileStatus = landingBrief.slice(
      landingBrief.indexOf("## Mobile status"),
    );
    expect(mobileStatus).toContain("It may not:");
    expect(mobileStatus).toMatch(/give a date, a season, a release order/);
    expect(landingBrief).toContain(
      "**No roadmap, no \"coming soon,\" no version numbers, no build/dev detail.**",
    );
  });

  it("binds every public claim to the evidence matrix", () => {
    expect(landingBrief).toContain("docs/CAPABILITY_EVIDENCE_MATRIX.md");

    // The matrix must still cover the three claim classes U1 audited. If a
    // section is deleted wholesale the matrix stops being truth control.
    expect(claimMatrix).toContain("## A — Product capability claims");
    expect(claimMatrix).toContain("## B — Platform and availability claims");
    expect(claimMatrix).toContain("## C — Pricing and beta-promise claims");

    // The dead-CTA row is the single most load-bearing entry: it is the claim
    // that would send a visitor to a release that does not exist. U1 opened it
    // as "Remove (as unconditional)"; U5 removed it, so the assertion now pins
    // the *resolution* instead of the pending status. The row itself must
    // survive — deleting it would erase the record that the page ever shipped
    // a dead CTA, and the resolver below is what keeps it removed.
    expect(claimMatrix).toContain("releases/latest");
    expect(claimMatrix).toMatch(/C-10[\s\S]{0,900}Removed \(U5/);
  });

  it("keeps product policy desktop-first with mobile parked", () => {
    expect(productDoc).toContain("The v1 public push is desktop-first");
    expect(productDoc).toMatch(
      /phones go live when the owner\s*\n?\s*judges them ready/,
    );
  });

  it("retains the required release metadata in the go/no-go gate", () => {
    // Losing any of these turns a checkbox back into an unevidenced claim.
    expect(goNoGo).toContain("Update path proven end-to-end, once.");
    // 2026-08-25 owner decision: the standing listening gates are approved;
    // the go/no-go keeps ONE final by-ear spot-check on the installed
    // candidate. This pin moved with the decision — it still guards against
    // the listening line disappearing entirely.
    expect(goNoGo).toContain(
      "One final by-ear check on the installed candidate",
    );
    expect(goNoGo).toContain("Exact-commit evidence ledger");

    for (const column of [
      "Commit SHA",
      "Platform / toolchain",
      "Artifact / version",
      "Command or procedure",
      "Evidence layer",
      "Evidence location",
    ]) {
      expect(goNoGo, `evidence ledger lost the "${column}" column`).toContain(
        column,
      );
    }

    // Evidence layers are not interchangeable; the ledger must keep saying so.
    for (const layer of [
      "browser-headless",
      "native-synthetic",
      "installed-machine",
      "owner-listening",
      "production-smoke",
    ]) {
      expect(goNoGo).toContain(layer);
    }

    // The candidate freeze has to declare its own state or a parallel agent
    // session cannot tell whether `main` is frozen.
    expect(goNoGo).toMatch(/\*\*Freeze status: (NOT IN FORCE|IN FORCE)/);
  });

  it("keeps owner-blocked questions in the queue instead of guessed in docs", () => {
    expect(ownerQueue).toContain("Never block on an owner decision");
    expect(ownerQueue).toContain("Conservative default in place");

    // Each seeded question must still carry a conservative default. A row that
    // loses its default is a row that will get guessed.
    for (const question of [
      "Founder-window dates",
      "Newsletter provider",
      "Beta end date",
      "Public beta announcement date",
    ]) {
      const row = ownerQueue
        .split("\n")
        .find((line) => line.includes(question) && line.startsWith("|"));
      expect(row, `owner queue lost the "${question}" row`).toBeDefined();
      expect(
        (row as string).split("|").length,
        `"${question}" row is missing columns`,
      ).toBeGreaterThanOrEqual(6);
    }
  });

  it("has not created a fourth competing release checklist", () => {
    // R17 says the evidence ledger lives in the existing go/no-go artifact.
    expect(readMaybe("../../docs/RELEASE_CHECKLIST.md")).toBeNull();
    expect(readMaybe("../../docs/plans/release-evidence-ledger.md")).toBeNull();
  });
});

// ---------------------------------------------------------------------------
// U5 — release state model.
//
// These are behaviour tests over the resolver, not static invariants. The one
// thing they all defend: the download activates for exactly one input — a
// fully verified, published, in-window release with both platform artifacts —
// and every deviation from that closes it. Absent, malformed, stale, and
// incomplete are not distinct outcomes for a visitor; they are all "nothing to
// download", and treating them differently is how a dead CTA ships.
// ---------------------------------------------------------------------------

describe("release state model (U5)", () => {
  // Negative control. Every rejection test below removes one field from this
  // fixture, so if the fixture itself did not resolve to available, all of them
  // would pass while proving nothing.
  it("activates for a complete, verified, in-window release", () => {
    const resolved = resolveRelease(validRelease(), DURING_BETA);
    expect(resolved.state).toBe("verified-public");
    expect(resolved.available).toBe(true);
    expect(resolved.downloads.map((d) => d.id)).toEqual(["windows", "mac"]);
    expect(resolved.diagnostics).toEqual([]);
  });

  it("stays closed when no release metadata exists", () => {
    // `null` is how the download is closed again (withdrawal, or the next
    // preparation cycle), so the closed path keeps its own pin.
    const resolved = resolveRelease(null);
    expect(resolved.available).toBe(false);
    expect(resolved.reasonCode).toBe("no-release");
    expect(resolved.secondary.url).toBe(RELEASES_INDEX_URL);
    expect(resolved.secondary.url).not.toContain("/releases/latest");
  });

  it("the committed release is one coherent, time-boxed public release", () => {
    // Until 2026-11-24 this pinned `RELEASE_METADATA` to `null`. The owner then
    // published the release and ordered the site opened. Activation is still an
    // owner action; what is pinned now is the shape of what was activated, so a
    // later edit cannot quietly repoint one button, stretch the beta window, or
    // mix two releases.
    expect(RELEASE_METADATA).not.toBeNull();
    const metadata = RELEASE_METADATA!;
    expect(metadata.publication).toBe("published");
    expect(metadata.updaterChannel).toBe("latest");

    // One tag for the release page and both installers.
    const tag = metadata.releaseUrl.split("/releases/tag/")[1];
    expect(tag).toMatch(/^[0-9A-Za-z._-]+$/);
    const base = `${REPO_URL}/releases/download/${tag}/`;
    const windows = metadata.artifacts.windowsExe!;
    const mac = metadata.artifacts.macUniversalDmg!;
    expect(windows.url.startsWith(base)).toBe(true);
    expect(mac.url.startsWith(base)).toBe(true);
    expect(windows.url).toContain(`_${metadata.version}_`);
    expect(mac.url).toContain(`_${metadata.version}_`);
    expect(windows.sha256).not.toBe(mac.sha256);

    // Eight weeks from launch, owner decision of September 14: the day the
    // beta opened plus 56 days. Until 0.9.3 this was derived from
    // `publishedAt`, which was the same day. 0.9.3 was published inside the
    // running beta (2026-12-03) and the owner kept the end date, so the window
    // is pinned to the launch date itself: publishing a newer release must not
    // extend the beta, and neither may an edit to the launch constant.
    const day = 24 * 60 * 60 * 1000;
    expect(BETA_LAUNCHED_AT).toBe("2026-11-24");
    const launched = Date.parse(`${BETA_LAUNCHED_AT}T00:00:00Z`);
    expect(metadata.betaEndsAt).toBe(
      new Date(launched + 56 * day).toISOString().slice(0, 10),
    );
    // The offered release was published inside that window.
    expect(metadata.publishedAt >= BETA_LAUNCHED_AT).toBe(true);
    expect(metadata.publishedAt <= metadata.betaEndsAt!).toBe(true);

    // Open from publication day through the last day, closed the day after.
    const onPublication = resolveRelease(
      metadata,
      new Date(`${metadata.publishedAt}T12:00:00Z`),
    );
    expect(onPublication.state).toBe("verified-public");
    expect(onPublication.diagnostics).toEqual([]);
    expect(
      resolveRelease(metadata, new Date(`${metadata.betaEndsAt}T23:59:59Z`))
        .available,
    ).toBe(true);
    const dayAfter = new Date(
      Date.parse(`${metadata.betaEndsAt}T00:00:00Z`) + day,
    );
    expect(resolveRelease(metadata, dayAfter).reasonCode).toBe("beta-ended");
  });

  it("rejects an active state without the beta end date", () => {
    // Owner-blocked in docs/OWNER_INPUT_QUEUE.md. A time-boxed beta with no
    // stated end is a promise that cannot be kept, so it stays closed.
    const resolved = resolveRelease(
      validRelease({ betaEndsAt: null }),
      DURING_BETA,
    );
    expect(resolved.available).toBe(false);
    expect(resolved.state).toBe("candidate-published");
    expect(resolved.diagnostics.join(" ")).toContain("betaEndsAt is unset");
  });

  it("rejects an active state without the expected platform artifacts", () => {
    const cases: Array<[string, ReleaseMetadata, RegExp]> = [
      [
        "no Windows installer",
        validRelease({
          artifacts: {
            windowsExe: null,
            macUniversalDmg: validRelease().artifacts.macUniversalDmg,
          },
        }),
        /windowsExe: missing/,
      ],
      [
        "no Mac disk image",
        validRelease({
          artifacts: {
            windowsExe: validRelease().artifacts.windowsExe,
            macUniversalDmg: null,
          },
        }),
        /macUniversalDmg: missing/,
      ],
      [
        "an artifact hosted outside this repository",
        validRelease({
          artifacts: {
            ...validRelease().artifacts,
            windowsExe: {
              url: "https://cdn.example.com/YES-Master-setup.exe",
              sizeBytes: 1024,
              sha256: "c".repeat(64),
            },
          },
        }),
        /windowsExe: url is not a/,
      ],
      [
        "a missing checksum",
        validRelease({
          artifacts: {
            ...validRelease().artifacts,
            macUniversalDmg: {
              url: `${validRelease().artifacts.macUniversalDmg!.url}`,
              sizeBytes: 1024,
              sha256: "not-a-digest",
            },
          },
        }),
        /macUniversalDmg: sha256/,
      ],
    ];

    for (const [name, metadata, expected] of cases) {
      const resolved = resolveRelease(metadata, DURING_BETA);
      expect(resolved.available, `${name} should not activate`).toBe(false);
      expect(resolved.downloads).toEqual([]);
      expect(resolved.diagnostics.join(" ")).toMatch(expected);
    }
  });

  it("rejects an active state without a coherent updater channel", () => {
    // The shipped app reads GitHub's /releases/latest. A prerelease is invisible
    // to that channel, so publishing one would give downloaders an app that can
    // never update itself.
    const prerelease = resolveRelease(
      validRelease({ publication: "prerelease" }),
      DURING_BETA,
    );
    expect(prerelease.available).toBe(false);
    expect(prerelease.diagnostics.join(" ")).toContain("prerelease");

    const wrongChannel = resolveRelease(
      validRelease({ updaterChannel: "nightly" }),
      DURING_BETA,
    );
    expect(wrongChannel.available).toBe(false);
    expect(wrongChannel.diagnostics.join(" ")).toContain("incoherent");
  });

  it("rejects verification that predates the build it claims to cover", () => {
    const resolved = resolveRelease(
      validRelease({ publishedAt: "2026-08-01", verifiedAt: "2026-07-30" }),
      DURING_BETA,
    );
    expect(resolved.available).toBe(false);
    expect(resolved.diagnostics.join(" ")).toContain("predates");
  });

  it("keeps drafts closed and never leaks that a draft exists", () => {
    // GitHub's /latest channel cannot see drafts (KTD3). S-B1: creating a draft
    // must not open the landing page.
    const resolved = resolveRelease(
      validRelease({ publication: "draft" }),
      DURING_BETA,
    );
    expect(resolved.state).toBe("draft-proof");
    expect(resolved.available).toBe(false);
    expect(resolved.downloads).toEqual([]);
    expect(resolved.reason.toLowerCase()).not.toContain("draft");
    expect(resolved.diagnostics.join(" ")).toContain("draft");
  });

  it("closes the download once the beta window has passed", () => {
    const resolved = resolveRelease(
      validRelease(),
      new Date("2027-01-01T00:00:00Z"),
    );
    expect(resolved.available).toBe(false);
    expect(resolved.reasonCode).toBe("beta-ended");
    expect(resolved.state).toBe("unavailable");
  });

  it("treats malformed metadata exactly like absent metadata", () => {
    // Absence is `null`. `undefined` is not in this list because it selects the
    // function's default argument, the committed release, which is no longer
    // absent.
    const malformed = [
      null,
      "0.9.1" as unknown as ReleaseMetadata,
      { version: "0.9.1" } as unknown as ReleaseMetadata,
      validRelease({ publication: "shipped" as never }),
      validRelease({ publishedAt: "2026-02-31" }),
      validRelease({ releaseUrl: "https://example.com/downloads" }),
    ];
    for (const metadata of malformed) {
      const resolved = resolveRelease(metadata as never, DURING_BETA);
      expect(resolved.available).toBe(false);
      expect(resolved.downloads).toEqual([]);
      expect(resolved.diagnostics.length).toBeGreaterThan(0);
    }
  });

  it("never renders internal state as visitor-facing copy", () => {
    const states: Array<ReleaseMetadata | null> = [
      null,
      validRelease({ publication: "draft" }),
      validRelease({ publication: "prerelease" }),
      validRelease({ verifiedAt: null }),
      validRelease({ publication: "withdrawn" }),
    ];
    for (const metadata of states) {
      const { reason } = resolveRelease(metadata, DURING_BETA);
      expect(reason.length).toBeGreaterThan(0);
      // Present tense, no roadmap, no build detail — docs/landing-brief.md.
      for (const banned of [
        /draft/i,
        /prerelease/i,
        /unverified/i,
        /candidate/i,
        /coming soon/i,
        /\bwill be\b/i,
        /\d+\.\d+\.\d+/,
      ]) {
        expect(reason, `reason leaked ${banned}`).not.toMatch(banned);
      }
    }
  });

  it("guesses the platform without ever excluding the other one", () => {
    expect(detectPlatform({ platform: "Win32" })).toBe("windows");
    expect(detectPlatform({ userAgentData: { platform: "Windows" } })).toBe(
      "windows",
    );
    expect(detectPlatform({ platform: "MacIntel" })).toBe("mac");
    expect(detectPlatform({ userAgent: "Mozilla/5.0 (Macintosh; ...)" })).toBe(
      "mac",
    );
    expect(detectPlatform({ platform: "Linux x86_64" })).toBe("other");
    // A navigator with no usable signal must resolve to "other". Passing
    // `undefined` here would NOT test that: an explicit `undefined` argument
    // triggers the default parameter, which falls back to the REAL jsdom
    // navigator — whose user agent embeds the host OS, so the assertion
    // passed on Linux and inverted on Windows (found by U14's first
    // real-Windows frontend run, 2026-07-27).
    expect(detectPlatform({})).toBe("other");
    expect(detectPlatform({ platform: "", userAgent: "" })).toBe("other");

    // iPads report a Mac-shaped platform string. Handing a tablet visitor the
    // desktop .dmg as "your" download would be a lie in the honest direction's
    // opposite.
    expect(detectPlatform({ platform: "iPad", userAgent: "Macintosh" })).toBe(
      "other",
    );
    expect(
      detectPlatform({ userAgent: "Mozilla/5.0 (Linux; Android 14)" }),
    ).toBe("other");

    // Detection can only ever be a hint: the resolver hands over both
    // downloads regardless of what it returns.
    const resolved = resolveRelease(validRelease(), DURING_BETA);
    expect(resolved.downloads).toHaveLength(2);
  });
});
