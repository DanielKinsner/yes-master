import { useState, type ReactNode } from "react";
import type { SmartMatchReference } from "../bindings";
import type { SmartMatchView } from "../lib/smart-match";
import {
  SMART_MATCH_BAND_LABELS,
  SMART_MATCH_COPY,
  displayReferenceName,
  referenceLoudnessLine,
  signedDb,
} from "../lib/smart-match";
import { NumberField } from "./fields";
import {
  ReferenceMenuButton,
  ReplaceReferencesDialog,
  type ReferenceMenuGroup,
} from "./ReferenceMenu";

// Smart Match (plan Slice 7). One row: the label, the Beta tag, the controls
// and the result line from the locked copy table. Standard shows the row;
// Advanced adds the six-band strip and the Match amount slider, inside the
// Equalizer pill's popover (advanced layout plan L9, `SmartMatchPill`).

export interface SmartMatchActions {
  onChoose: () => void;
  onToggle: () => void;
  onRemove: () => void;
  /// "Use reference loudness" (Advanced): set the song's loudness target to
  /// the reference's loudness. Standard leaves it out; there the nearest
  /// Loudness choice is marked instead.
  onUseReferenceLoudness?: () => void;
  /// "Measure again": pick the file of a reference that has no loudness once
  /// more. Without it a reference with no loudness shows no loudness line.
  onMeasureAgain?: () => void;
  /// The last references picked on this computer, newest first, without the
  /// song's own. Offered under the button; using one needs no file.
  recent?: {
    references: readonly SmartMatchReference[];
    onUse: (reference: SmartMatchReference) => void;
  };
  /// "Use for every song": copy this song's reference to the project's
  /// other songs. `others` is how many other songs there are, and
  /// `withReference` how many of them already have a reference (the row
  /// asks before replacing those).
  everySong?: { others: number; withReference: number; onApply: () => void };
}

export function SmartMatchRow({
  view,
  onChoose,
  onToggle,
  onRemove,
  onUseReferenceLoudness,
  onMeasureAgain,
  recent,
  everySong,
  className = "",
  live = true,
  note,
}: SmartMatchActions & {
  view: SmartMatchView;
  className?: string;
  /// A second sentence under the invitation, while no reference is chosen
  /// (Standard: what the match does and does not touch).
  note?: string;
  /// False when another element already carries the line as the live status
  /// (the Advanced pill), so a change is announced once.
  live?: boolean;
}) {
  const album = view.state === "album_disabled";
  const hasReference = view.name !== null && !album;
  const busy = view.measuring;
  // Only beside the invitation: a refusal shares the state but not the line.
  const shownNote = note && view.line === SMART_MATCH_COPY.noReference ? note : null;
  // The reference's own loudness (2026-12-11). A reference from an earlier
  // build has none: the line then shows a dash and offers "Measure again".
  const loudness = hasReference ? view.referenceLoudness : null;
  // Reusing a reference (2026-12-11): what the button offers besides the
  // file dialog. With nothing to offer it opens the dialog directly.
  const [asking, setAsking] = useState(false);
  const canUseForEverySong = hasReference && !!everySong && everySong.others > 0;
  const menu: ReferenceMenuGroup[] = album
    ? []
    : [
        {
          label: SMART_MATCH_COPY.recent,
          items: (recent?.references ?? []).map((reference, index) => ({
            key: `recent-${index}`,
            label: displayReferenceName(reference.name),
            title: reference.name,
            onSelect: () => recent?.onUse(reference),
          })),
        },
        {
          items: canUseForEverySong
            ? [
                {
                  key: "every-song",
                  label: SMART_MATCH_COPY.useForEverySong,
                  onSelect: () =>
                    everySong.withReference > 0 ? setAsking(true) : everySong.onApply(),
                },
              ]
            : [],
        },
      ];
  const loudnessShown = typeof loudness === "number" || (loudness === "unmeasured" && !!onMeasureAgain);
  return (
    <div
      className={`smart-match-row ${className}`.trim()}
      aria-busy={busy || undefined}
      data-state={view.state}
    >
      <div className="smart-match-head">
        <span className="smart-match-label">
          {SMART_MATCH_COPY.label}
          <span className="smart-match-beta">{SMART_MATCH_COPY.tag}</span>
        </span>
        <div className="smart-match-controls">
          {!hasReference ? (
            <ReferenceMenuButton
              className="smart-match-choose"
              disabled={album || busy}
              onChooseFile={onChoose}
              groups={menu}
            >
              {SMART_MATCH_COPY.choose}
            </ReferenceMenuButton>
          ) : (
            <>
              <span
                className="smart-match-name"
                // The full name on hover and on keyboard focus.
                title={view.name ?? undefined}
                tabIndex={0}
                aria-label={`Reference: ${view.name}`}
              >
                {displayReferenceName(view.name ?? "")}
              </span>
              <button
                type="button"
                role="switch"
                className="smart-match-switch"
                aria-checked={view.enabled}
                aria-label={SMART_MATCH_COPY.label}
                disabled={busy}
                onClick={onToggle}
              >
                <span className="smart-match-switch-knob" aria-hidden="true" />
              </button>
              <ReferenceMenuButton
                className="smart-match-change"
                disabled={busy}
                onChooseFile={onChoose}
                groups={menu}
              >
                {SMART_MATCH_COPY.change}
              </ReferenceMenuButton>
              <button
                type="button"
                className="smart-match-remove"
                aria-label={SMART_MATCH_COPY.remove}
                title={SMART_MATCH_COPY.remove}
                disabled={busy}
                onClick={onRemove}
              >
                <span aria-hidden="true">×</span>
              </button>
            </>
          )}
        </div>
      </div>
      <p
        className={
          "smart-match-line" +
          (view.partial ? " is-partial" : "") +
          (view.pending ? " is-pending" : "")
        }
        role={live ? "status" : undefined}
        aria-live={live ? "polite" : undefined}
        title={shownNote ? `${view.line} ${shownNote}` : view.line}
      >
        {view.line}
        {shownNote && (
          <>
            <br />
            <span className="smart-match-note">{shownNote}</span>
          </>
        )}
      </p>
      {asking && canUseForEverySong && (
        <ReplaceReferencesDialog
          name={view.name ?? ""}
          count={everySong.withReference}
          onCancel={() => setAsking(false)}
          onReplace={() => {
            setAsking(false);
            everySong.onApply();
          }}
        />
      )}
      {loudnessShown && loudness !== null && (
        <p className="smart-match-reference-loudness">
          <span className="smart-match-reference-loudness-value">{referenceLoudnessLine(loudness)}</span>
          {typeof loudness === "number" && onUseReferenceLoudness && (
            <button
              type="button"
              className="smart-match-use-loudness"
              disabled={busy || view.atReferenceLoudness}
              onClick={onUseReferenceLoudness}
            >
              {SMART_MATCH_COPY.useReferenceLoudness}
            </button>
          )}
          {loudness === "unmeasured" && onMeasureAgain && (
            <button
              type="button"
              className="smart-match-measure-again"
              disabled={busy}
              onClick={onMeasureAgain}
            >
              {SMART_MATCH_COPY.measureAgain}
            </button>
          )}
        </p>
      )}
    </div>
  );
}

// The strip and the Equalizer bars print band values the same way.
const signed = signedDb;

/// Advanced: the row, the six-band strip (per band: the gap to the reference
/// and how much of it the match closes), the Match amount slider and the
/// strip captions. Shown in the Equalizer pill's popover; `children` go
/// after the captions (the popover's graph caption, plan L11).
export function SmartMatchCard({
  view,
  onChoose,
  onToggle,
  onRemove,
  onUseReferenceLoudness,
  onMeasureAgain,
  recent,
  everySong,
  onAmount,
  live = true,
  children,
}: SmartMatchActions & {
  view: SmartMatchView;
  onAmount: (amount: number) => void;
  live?: boolean;
  children?: ReactNode;
}) {
  const album = view.state === "album_disabled";
  const bands = view.bands;
  return (
    <div className="smart-match-card">
      <div className="smart-match-card-body">
        <SmartMatchRow
          view={view}
          onChoose={onChoose}
          onToggle={onToggle}
          onRemove={onRemove}
          onUseReferenceLoudness={onUseReferenceLoudness}
          onMeasureAgain={onMeasureAgain}
          recent={recent}
          everySong={everySong}
          className="is-advanced"
          live={live}
        />
        {!album && (
          <>
            <table className="smart-match-strip" aria-label="Smart Match bands">
              <thead>
                <tr>
                  <th scope="col">
                    <span className="sr-only">Band</span>
                  </th>
                  {SMART_MATCH_BAND_LABELS.map((label) => (
                    <th key={label} scope="col">
                      {label}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                <tr>
                  <th scope="row">Gap</th>
                  {SMART_MATCH_BAND_LABELS.map((label, b) => {
                    const gap = bands?.[b]?.gap_db;
                    return (
                      <td key={label} aria-label={gap == null ? `${label} gap unknown` : `${label} gap ${signed(gap)} dB`}>
                        {gap == null ? "—" : signed(gap)}
                      </td>
                    );
                  })}
                </tr>
                <tr>
                  <th scope="row">Closed</th>
                  {SMART_MATCH_BAND_LABELS.map((label, b) => {
                    const band = bands?.[b];
                    const correction = band?.correction_db;
                    const withheld = band?.withheld === true;
                    return (
                      <td
                        key={label}
                        className={
                          [band?.capped ? "is-capped" : "", withheld ? "is-withheld" : ""]
                            .filter(Boolean)
                            .join(" ") || undefined
                        }
                        aria-label={
                          correction == null
                            ? `${label} correction unknown`
                            : `${label} correction ${signed(correction)} dB${band?.capped ? ", limited by a cap" : ""}${withheld ? `. ${SMART_MATCH_COPY.withheld}` : ""}`
                        }
                      >
                        {correction == null ? "—" : signed(correction)}
                        {withheld && <span aria-hidden="true">{SMART_MATCH_COPY.withheldMark}</span>}
                      </td>
                    );
                  })}
                </tr>
              </tbody>
            </table>
            <NumberField
              label={SMART_MATCH_COPY.amountLabel}
              value={view.amount}
              min={0}
              max={1}
              step={0.05}
              format={(v) => `${Math.round(v * 100)}%`}
              disabled={view.name === null || view.measuring}
              onChange={(v) => onAmount(v ?? 0.5)}
            />
            {bands?.some((band) => band.withheld) && (
              <p className="smart-match-caption smart-match-withheld">
                <span aria-hidden="true">{SMART_MATCH_COPY.withheldMark} </span>
                {SMART_MATCH_COPY.withheld}
              </p>
            )}
            <p className="smart-match-caption">{SMART_MATCH_COPY.stripCaption}</p>
            <p className="smart-match-caption">{SMART_MATCH_COPY.stripCaptionDynamics}</p>
            {children}
          </>
        )}
      </div>
    </div>
  );
}
