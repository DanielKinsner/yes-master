// Shared field primitives for the right-rail cards. Extracted from App.tsx
// (consolidated backlog B4.2); used by AdvancedPanel.tsx and the Standard
// EQUALIZER block in App.tsx.
import { useEffect, useRef, useState } from "react";

/**
 * U10 — the reason an action is unavailable, as text rather than a tooltip.
 *
 * Every primary action already computed an accurate explanation for why it was
 * disabled, and then put it in `title` — hover-only, so keyboard and
 * screen-reader users met a dead control with no stated reason. This renders
 * the same string into the accessibility tree; pair it with
 * `aria-describedby={id}` on the control.
 *
 * Renders nothing when there is no reason, so an enabled control adds no noise.
 */
export function DisabledReason({
  id,
  reason,
}: {
  id: string;
  reason?: string;
}) {
  if (!reason) return null;
  return (
    <span id={id} className="sr-only">
      {reason}
    </span>
  );
}

export function PanelResetButton({
  label,
  onClick,
  disabled = false,
}: {
  label: string;
  onClick: () => void;
  disabled?: boolean;
}) {
  return (
    <button
      type="button"
      className="panel-reset-button"
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={(e) => {
        e.preventDefault();
        e.stopPropagation();
        if (disabled) return;
        onClick();
      }}
    >
      ↺
    </button>
  );
}

export function NumberField({
  label,
  value,
  min,
  max,
  step,
  format,
  autoLabel = "Auto",
  autoReadout,
  autoUpdating = false,
  sliderAutoValue,
  showAutoReset = false,
  disabled = false,
  sliderTooltip,
  onChange,
}: {
  label: string;
  value: number | null;
  min: number;
  max: number;
  step: number;
  format: (v: number) => string;
  autoLabel?: string;
  autoReadout?: string;
  autoUpdating?: boolean;
  // F10 (owner smoke): where the slider THUMB parks while value is null.
  // Without it the thumb sat at `min` on Auto — for Width that rendered as
  // "current width is 0", so dragging to 0.05 looked like a tiny increase
  // when it actually replaced the preset's ~1.11 baseline with near-mono.
  // Pass the backend-resolved effective auto value (preset baseline after
  // the adaptive guard) so the thumb tells the truth.
  sliderAutoValue?: number;
  // F10: opt-in visible "↺ AUTO" chip while a value is engaged — the
  // double-click-to-Auto gesture is invisible to first-time users, which is
  // why "sliding back to 0" felt like the only way back (it isn't Auto).
  showAutoReset?: boolean;
  disabled?: boolean;
  sliderTooltip?: string;
  onChange: (v: number | null) => void;
}) {
  const effective = value ?? sliderAutoValue ?? min;
  const tooltipId = sliderTooltip
    ? `${label.toLowerCase().replace(/[^a-z0-9]+/g, "-")}-slider-tooltip`
    : undefined;
  // Same draft-while-editing pattern as Slider so the user can type "1." or
  // "-" mid-value without the parent re-formatting on every keystroke.
  const [draft, setDraft] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  useEffect(() => {
    if (
      draft !== null &&
      inputRef.current &&
      document.activeElement !== inputRef.current
    ) {
      setDraft(null);
    }
  }, [value, draft]);
  const commitDraft = (raw: string) => {
    // Repair R6: a cleared field means Auto, but only once the edit is
    // committed; until then the empty draft is local, so Escape can still
    // restore the value from before the edit.
    if (raw.trim() === "") {
      if (value !== null) onChange(null);
      setDraft(null);
      return;
    }
    const parsed = parseFloat(raw);
    if (!Number.isFinite(parsed)) {
      setDraft(null);
      return;
    }
    const clamped = Math.max(min, Math.min(max, parsed));
    if (clamped !== value) onChange(clamped);
    setDraft(null);
  };
  // Beta-fix S5: `blur()` fires the blur handler synchronously, while the
  // input still shows the typed text (the cleared draft only renders after).
  // So Escape used to commit what it meant to discard, and Enter committed
  // twice. A key that has already settled the edit marks the blur it causes
  // as handled. Tab and a pointer blur are not keyed here and commit once.
  const blurSettledByKey = useRef(false);
  const settleByKey = (input: HTMLInputElement, commit: boolean) => {
    if (commit) commitDraft(input.value);
    else setDraft(null);
    blurSettledByKey.current = true;
    try {
      input.blur();
    } finally {
      blurSettledByKey.current = false;
    }
  };
  return (
    <div
      className={
        "adv-field " +
        (value === null ? "is-auto " : "") +
        (disabled ? "is-disabled" : "")
      }
    >
      <span className="adv-label">
        <span className="adv-label-text">{label}</span>
        {value === null && (
          <span className="adv-auto-pill">{autoLabel.toUpperCase()}</span>
        )}
        {showAutoReset && (
          <button
            type="button"
            className="adv-auto-reset"
            title={`Reset to ${autoLabel}`}
            aria-label={`Reset ${label} to ${autoLabel}`}
            disabled={disabled || value === null}
            onClick={() => onChange(null)}
          >
            <span aria-hidden="true">↺</span>
            <span className="adv-auto-reset-text"> {autoLabel.toUpperCase()}</span>
          </button>
        )}
      </span>
      <div className="adv-control">
        <span
          className={sliderTooltip ? "adv-slider-tooltip-anchor" : "adv-slider-plain"}
          tabIndex={sliderTooltip && disabled ? 0 : undefined}
          aria-describedby={sliderTooltip && disabled ? tooltipId : undefined}
        >
          <input
            type="range"
            min={min}
            max={max}
            step={step}
            value={effective}
            disabled={disabled}
            // Always live: dragging an Auto slider engages it at the dragged
            // value instead of staying greyed out. Double-click reverts to Auto.
            onChange={(e) => onChange(parseFloat(e.target.value))}
            onDoubleClick={() => onChange(null)}
            aria-label={label}
            aria-describedby={tooltipId}
            title={
              sliderTooltip
                ? undefined
                : value === null
                  ? `Drag to engage. Double-click to leave it on ${autoLabel}.`
                  : `Drag or type a value. Double-click slider to reset to ${autoLabel}.`
            }
          />
          {sliderTooltip && (
            <span id={tooltipId} role="tooltip" className="adv-field-tooltip">
              {sliderTooltip}
            </span>
          )}
        </span>
        <span
          className="adv-value"
          aria-busy={value === null && autoUpdating || undefined}
          title={
            value === null && autoReadout
              ? `${autoLabel}: ${autoReadout}${autoUpdating ? " (updating)" : ""}`
              : undefined
          }
        >
          {value === null ? (
            <>
              {autoLabel}
              {autoReadout && (
                <span className="adv-auto-readout"> · {autoReadout}</span>
              )}
              {autoUpdating && <span className="sr-only"> (updating)</span>}
            </>
          ) : (
            format(value)
          )}
        </span>
        <input
          ref={inputRef}
          type="number"
          className="adv-number"
          min={min}
          max={max}
          step={step}
          disabled={disabled}
          value={draft !== null ? draft : value ?? ""}
          aria-label={`${label} value`}
          placeholder={autoLabel.toLowerCase()}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={(e) => {
            if (!blurSettledByKey.current) commitDraft(e.target.value);
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              settleByKey(e.currentTarget, true);
            } else if (e.key === "Escape") {
              settleByKey(e.currentTarget, false);
            }
          }}
          title={
            value === null
              ? `Type a number to engage, or leave blank for ${autoLabel}.`
              : `Type a value or clear to reset to ${autoLabel}.`
          }
        />
      </div>
    </div>
  );
}

export function SelectField({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: number | null;
  options: { value: number | null; label: string }[];
  onChange: (v: number | null) => void;
}) {
  return (
    <div className="adv-field">
      <span className="adv-label">{label}</span>
      <select
        className="adv-select"
        aria-label={label}
        value={value === null ? "" : String(value)}
        onChange={(e) => {
          const v = e.target.value;
          onChange(v === "" ? null : Number(v));
        }}
      >
        {options.map((o) => (
          <option key={o.label} value={o.value === null ? "" : String(o.value)}>
            {o.label}
          </option>
        ))}
      </select>
    </div>
  );
}
