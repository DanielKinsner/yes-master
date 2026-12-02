// Project basics B3 (owner-approved 2026-12-01): the window shows which
// project is open and whether it is saved.
//
//   empty app                    YES Master
//   tracks, no file              • Untitled — YES Master
//   a file, saved                My Song — YES Master
//   a file, unsaved              • My Song — YES Master
//
// (A project with tracks and no file is always unsaved, so "Untitled" always
// carries the dot.) The format is on the owner wording list.

export const APP_TITLE = "YES Master";

/// The project's name: its file's name without `.ams.json` (or `.json`), or
/// "Untitled" when it has no file.
export function projectName(file: string | null): string {
  if (!file) return "Untitled";
  const base = file.split(/[\\/]/).pop() ?? file;
  return base.replace(/\.ams\.json$/i, "").replace(/\.json$/i, "") || base;
}

export function windowTitle({
  file,
  hasTracks,
  unsaved,
}: {
  file: string | null;
  hasTracks: boolean;
  unsaved: boolean;
}): string {
  if (file === null && !hasTracks) return APP_TITLE;
  return `${unsaved ? "• " : ""}${projectName(file)} — ${APP_TITLE}`;
}

/// Puts `title` on the page and, in the desktop app, on the native window
/// (needs the `core:window:allow-set-title` capability). The native call is
/// best-effort: a refusal leaves the page title, and the app works on.
export function applyWindowTitle(title: string): void {
  if (typeof document !== "undefined") document.title = title;
  if (typeof window === "undefined" || !("__TAURI_INTERNALS__" in window)) return;
  void import("@tauri-apps/api/window")
    .then(({ getCurrentWindow }) => getCurrentWindow().setTitle(title))
    .catch(() => {
      /* best-effort: the page title is already set */
    });
}
