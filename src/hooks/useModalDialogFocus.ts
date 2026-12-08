import { useCallback, useEffect, useRef, type RefObject } from "react";

/// Focus behaviour shared by the app's modal dialogs (ChromeDialog and the
/// Back to Standard confirmation; beta-fix S6):
///
/// - on open, remember the control that had focus and move focus into the
///   dialog (the dialog element itself, which carries tabIndex={-1});
/// - Tab and Shift+Tab cycle through the dialog's visible, enabled controls
///   and never leave it;
/// - Escape calls `onEscape` (each dialog decides what the safe choice is);
/// - `restoreFocus()` hands focus back to that opener after the dialog has
///   actually closed, and only if the opener is still in the document (a
///   close that changed the view may have removed it).
export function useModalDialogFocus(
  dialogRef: RefObject<HTMLElement | null>,
  onEscape: () => void,
): () => void {
  const openerRef = useRef<HTMLElement | null>(null);
  const onEscapeRef = useRef(onEscape);
  useEffect(() => {
    onEscapeRef.current = onEscape;
  });

  // Restore only after an actual close, never during StrictMode cleanup or a
  // parent rerender: the dialog must be gone and the opener still present.
  const restoreFocus = useCallback(() => {
    window.setTimeout(() => {
      if (!dialogRef.current?.isConnected && openerRef.current?.isConnected) {
        openerRef.current.focus();
      }
    }, 0);
  }, [dialogRef]);

  useEffect(() => {
    const active = document.activeElement;
    if (active instanceof HTMLElement && !dialogRef.current?.contains(active)) {
      openerRef.current = active;
    }
    dialogRef.current?.focus();
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        onEscapeRef.current();
        return;
      }
      if (e.key !== "Tab" || !dialogRef.current) return;
      const dialog = dialogRef.current;
      const controls = Array.from(dialog.querySelectorAll<HTMLElement>(
        'button, a[href], input, select, textarea, summary, [tabindex]',
      )).filter((element) => element.tabIndex >= 0
        && !element.matches(":disabled")
        && !element.closest('[hidden], [inert], [aria-hidden="true"]')
        && getComputedStyle(element).display !== "none"
        && getComputedStyle(element).visibility !== "hidden");
      e.preventDefault();
      const index = controls.indexOf(document.activeElement as HTMLElement);
      const next = e.shiftKey
        ? index <= 0 ? controls.length - 1 : index - 1
        : index < 0 || index === controls.length - 1 ? 0 : index + 1;
      (controls[next] ?? dialog).focus();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [dialogRef]);

  return restoreFocus;
}
