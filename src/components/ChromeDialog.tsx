import { useEffect, useRef, type ReactNode } from "react";
import { useModalDialogFocus } from "../hooks/useModalDialogFocus";

export function ChromeDialog({
  title,
  eyebrow,
  onClose,
  children,
}: {
  title: string;
  eyebrow: string;
  onClose: () => void;
  children: ReactNode;
}) {
  const titleId = `chrome-dialog-${title.toLowerCase()}`;
  const dialogRef = useRef<HTMLElement | null>(null);
  const onCloseRef = useRef(onClose);
  useEffect(() => {
    onCloseRef.current = onClose;
  });
  // Focus in, Tab trap, Escape and opener restore are shared with the Back to
  // Standard confirmation (useModalDialogFocus, beta-fix S6).
  const restoreFocus = useModalDialogFocus(dialogRef, () => closeAndRestore());
  // All three close routes (Escape, ×, backdrop) close and then restore.
  const closeAndRestore = () => {
    onCloseRef.current();
    restoreFocus();
  };

  return (
    <div
      className="chrome-dialog-backdrop"
      role="presentation"
      onClick={closeAndRestore}
    >
      <section
        ref={dialogRef}
        tabIndex={-1}
        className="chrome-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        onClick={(e) => e.stopPropagation()}
      >
        <header className="chrome-dialog-head">
          <div>
            <div className="chrome-dialog-eyebrow">{eyebrow}</div>
            <h2 id={titleId}>{title}</h2>
          </div>
          <button
            type="button"
            className="icon-tile"
            onClick={closeAndRestore}
            aria-label={`Close ${title}`}
            title={`Close ${title}`}
          >
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="round" strokeLinejoin="round">
              <path d="M18 6 6 18" />
              <path d="m6 6 12 12" />
            </svg>
          </button>
        </header>
        {children}
      </section>
    </div>
  );
}
