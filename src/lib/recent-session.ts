import type { ProjectState, RecentSessionLoad } from "../bindings";

/// A first run: no autosave on disk yet.
export const NO_RECENT_SESSION: RecentSessionLoad = {
  status: "none",
  state: null,
  kept_as: null,
  autosave_enabled: true,
};

/// The autosave was read and is handed back to restore.
export function restoredSession(state: ProjectState): RecentSessionLoad {
  return { status: "restored", state, kept_as: null, autosave_enabled: true };
}

/// The one-time notice for an autosave that could not be reopened, or null
/// when there is nothing to say. The file itself is never named: the user
/// cannot act on the path, and the copy is kept beside the autosave.
export function recentSessionNotice(load: RecentSessionLoad): string | null {
  if (load.status !== "unreadable" && load.status !== "unsupported_schema") {
    return null;
  }
  return load.kept_as
    ? "Your last session could not be reopened. A copy was kept so it is not lost."
    : "Your last session could not be reopened, and a copy could not be made. Autosave is off until you restart the app, so the file is not overwritten.";
}
