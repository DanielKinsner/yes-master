import { useRef } from "react";
import { useModalDialogFocus } from "../hooks/useModalDialogFocus";

/// Project basics B2 (owner-approved 2026-12-01): asked before Open Project or
/// New project replaces a project with unsaved changes (Undo cannot bring a
/// replaced project back). Save runs the Ctrl+S save and the replacement goes
/// ahead only if it succeeds; Don't Save goes ahead; Cancel, Escape and the
/// backdrop do nothing. Focus behaves as in the app's other dialogs
/// (useModalDialogFocus): in on open, Tab contained, back to the opener.
/// The wording is on the owner wording list.
export function UnsavedChangesDialog({
  projectName,
  action,
  saving,
  onSave,
  onDontSave,
  onCancel,
}: {
  projectName: string;
  action: "open" | "new";
  saving: boolean;
  onSave: () => Promise<void>;
  onDontSave: () => void;
  onCancel: () => void;
}) {
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const savingRef = useRef(saving);
  savingRef.current = saving;
  const restoreFocus = useModalDialogFocus(dialogRef, () => {
    if (!savingRef.current) cancel();
  });
  const cancel = () => {
    onCancel();
    restoreFocus();
  };
  const dontSave = () => {
    onDontSave();
    restoreFocus();
  };
  // The prompt stays (showing "Saving…") until the save settles; the parent
  // then closes it, and focus goes back to the opener.
  const save = async () => {
    await onSave();
    restoreFocus();
  };
  const next = action === "open" ? "open another project" : "start a new project";
  return (
    <div
      ref={dialogRef}
      tabIndex={-1}
      className="modal-scrim"
      role="dialog"
      aria-modal="true"
      aria-label="Unsaved changes"
      onClick={(e) => {
        if (e.target === e.currentTarget && !saving) cancel();
      }}
    >
      <div className="modal-card">
        <h2 className="modal-title">Unsaved changes</h2>
        <p className="modal-body">
          {`"${projectName}" has unsaved changes. Save them before you ${next}? If you don't, they will be lost.`}
        </p>
        <div className="modal-actions">
          <button type="button" className="ghost-btn" disabled={saving} onClick={cancel}>
            Cancel
          </button>
          <button type="button" className="danger-btn" disabled={saving} onClick={dontSave}>
            Don't Save
          </button>
          <button type="button" className="primary" disabled={saving} onClick={() => void save()}>
            {saving ? "Saving…" : "Save"}
          </button>
        </div>
      </div>
    </div>
  );
}
