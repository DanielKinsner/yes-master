use crate::types::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::Manager;

const SESSION_FILENAME: &str = "session.json";
const SUPPORTED_SCHEMA_VERSION: u32 = 1;
/// An autosave that cannot be reopened is moved to
/// `session.unreadable-<UTC timestamp>.json` beside it (beta-fix S1).
const UNREADABLE_PREFIX: &str = "session.unreadable-";
const UNREADABLE_SUFFIX: &str = ".json";
const UNREADABLE_STAMP_FORMAT: &str = "%Y%m%dT%H%M%SZ";
const KEEP_UNREADABLE_COPIES: usize = 3;

/// What `load_recent_session` found at startup (beta-fix S1). The session
/// file format is unchanged; this is only the command's answer.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RecentSessionStatus {
    /// No autosave on disk: a first run.
    None,
    /// The autosave was read; it is in `state`.
    Restored,
    /// The autosave could not be read or parsed.
    Unreadable,
    /// The autosave parsed but carries a schema this build cannot open.
    UnsupportedSchema,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecentSessionLoad {
    pub status: RecentSessionStatus,
    /// Set only for `Restored`.
    pub state: Option<ProjectState>,
    /// For `Unreadable` / `UnsupportedSchema`: the file name of the copy the
    /// autosave was moved to, or `None` when no copy could be made.
    pub kept_as: Option<String>,
    /// False only when an unreadable autosave could not be kept aside: then
    /// nothing may write over it for the rest of this run.
    pub autosave_enabled: bool,
}

/// Whether `autosave_session` may write `session.json` this run.
///
/// Closed until the startup load has decided what is on disk, and kept closed
/// for the whole run when an autosave that could not be reopened also could
/// not be moved aside: the app must never write over the only copy. The
/// frontend stops autosaving in that case too; this is the native guard.
#[derive(Debug, Default)]
pub struct AutosaveGate(AtomicBool);

impl AutosaveGate {
    pub fn is_open(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    fn set_open(&self, open: bool) {
        self.0.store(open, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn save_project(path: String, state: ProjectState) -> CommandResult<()> {
    if path.is_empty() {
        return Err(CommandError::InvalidPath("empty path".to_string()));
    }
    let p = Path::new(&path);
    if crate::files::has_parent_dir_component(p) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {path}"
        )));
    }
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| CommandError::Io(e.to_string()))?;
    }
    write_session_atomic(p, &state)
        .inspect_err(|e| crate::diagnostics::error(format!("save_project failed for {path}: {e}")))
}

/// Load a project from an arbitrary `.ams.json` path picked via native
/// file-open dialog. Mirrors `save_project` — same path-traversal guard,
/// same JSON shape (ProjectState).
#[tauri::command]
pub async fn load_project(path: String) -> CommandResult<ProjectState> {
    if path.is_empty() {
        return Err(CommandError::InvalidPath("empty path".to_string()));
    }
    let p = Path::new(&path);
    if crate::files::has_parent_dir_component(p) {
        return Err(CommandError::InvalidPath(format!(
            "path traversal not allowed: {path}"
        )));
    }
    if !p.exists() {
        return Err(CommandError::Io(format!(
            "project file does not exist: {path}"
        )));
    }
    read_session(p)
        .inspect_err(|e| crate::diagnostics::error(format!("load_project failed for {path}: {e}")))
}

#[tauri::command]
pub async fn autosave_session(
    state: ProjectState,
    app: tauri::AppHandle,
    gate: tauri::State<'_, AutosaveGate>,
) -> CommandResult<()> {
    let path = autosave_path(&app)?;
    autosave_session_at(&path, &state, &gate)
}

/// Write the autosave unless the gate is closed (beta-fix S1).
pub fn autosave_session_at(
    path: &Path,
    state: &ProjectState,
    gate: &AutosaveGate,
) -> CommandResult<()> {
    if !gate.is_open() {
        return Err(CommandError::Other(
            "autosave is off for this run: the previous session could not be kept aside".into(),
        ));
    }
    write_session_atomic(path, state)
        .inspect_err(|e| crate::diagnostics::error(format!("autosave failed: {e}")))
}

#[tauri::command]
pub async fn load_recent_session(
    app: tauri::AppHandle,
    gate: tauri::State<'_, AutosaveGate>,
) -> CommandResult<RecentSessionLoad> {
    let path = autosave_path(&app)?;
    Ok(load_recent_session_at(
        &path,
        &gate,
        chrono::Utc::now(),
        move_aside,
    ))
}

/// Read the autosave at `path`. One that cannot be reopened (unreadable, or a
/// schema this build does not support) is moved aside with `keep` before
/// anything can write over it; if that fails, `gate` stays closed so nothing
/// does for the rest of the run.
///
/// Before beta-fix S1 all three outcomes ("no session", "cannot parse",
/// "unsupported schema") came back as "no session", the frontend then marked
/// the session loaded, and the first debounced autosave replaced the only
/// copy with an empty session.
pub fn load_recent_session_at(
    path: &Path,
    gate: &AutosaveGate,
    now: chrono::DateTime<chrono::Utc>,
    keep: impl Fn(&Path, &Path) -> std::io::Result<()>,
) -> RecentSessionLoad {
    // `try_exists`, not `exists`: a file that cannot even be checked is not
    // "no session"; it goes down the unreadable path and is protected.
    if matches!(path.try_exists(), Ok(false)) {
        gate.set_open(true);
        return RecentSessionLoad {
            status: RecentSessionStatus::None,
            state: None,
            kept_as: None,
            autosave_enabled: true,
        };
    }
    let status = match read_session(path) {
        Ok(state) if state.schema_version == SUPPORTED_SCHEMA_VERSION => {
            gate.set_open(true);
            return RecentSessionLoad {
                status: RecentSessionStatus::Restored,
                state: Some(state),
                kept_as: None,
                autosave_enabled: true,
            };
        }
        Ok(state) => {
            crate::diagnostics::warn(format!(
                "autosaved session cannot be opened: unsupported schema_version {} (expected {})",
                state.schema_version, SUPPORTED_SCHEMA_VERSION
            ));
            RecentSessionStatus::UnsupportedSchema
        }
        Err(e) => {
            crate::diagnostics::error(format!("autosaved session unreadable: {e}"));
            RecentSessionStatus::Unreadable
        }
    };
    match keep_unreadable_session(path, now, keep) {
        Ok(name) => {
            crate::diagnostics::warn(format!(
                "autosave that could not be reopened kept as {name}"
            ));
            gate.set_open(true);
            RecentSessionLoad {
                status,
                state: None,
                kept_as: Some(name),
                autosave_enabled: true,
            }
        }
        Err(e) => {
            crate::diagnostics::error(format!(
                "autosave that could not be reopened could not be kept aside; autosave is off for this run: {e}"
            ));
            gate.set_open(false);
            RecentSessionLoad {
                status,
                state: None,
                kept_as: None,
                autosave_enabled: false,
            }
        }
    }
}

/// Move `path` to the first free `session.unreadable-<stamp>[-n].json` beside
/// it, then prune our other copies so three remain in all. Returns the name
/// only once that file is confirmed to exist (repair R2): the copy made here
/// is never pruned, even when older copies carry later stamps (a clock that
/// was ahead), and a copy that is not there is not reported as kept.
fn keep_unreadable_session(
    path: &Path,
    now: chrono::DateTime<chrono::Utc>,
    keep: impl Fn(&Path, &Path) -> std::io::Result<()>,
) -> std::io::Result<String> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let stamp = now.format(UNREADABLE_STAMP_FORMAT).to_string();
    let mut attempt = 0u32;
    let (name, target) = loop {
        let name = if attempt == 0 {
            format!("{UNREADABLE_PREFIX}{stamp}{UNREADABLE_SUFFIX}")
        } else {
            format!("{UNREADABLE_PREFIX}{stamp}-{attempt}{UNREADABLE_SUFFIX}")
        };
        let target = dir.join(&name);
        if !target.try_exists()? {
            break (name, target);
        }
        attempt += 1;
    };
    keep(path, &target)?;
    prune_unreadable_copies(dir, &target);
    if !target.try_exists()? {
        return Err(std::io::Error::other(format!(
            "the kept copy {name} is not there"
        )));
    }
    Ok(name)
}

/// Rename within the folder. If the rename is refused, fall back to a copy
/// that is read back and compared before it counts as kept.
fn move_aside(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to)?;
    if std::fs::read(from)? != std::fs::read(to)? {
        let _ = std::fs::remove_file(to);
        return Err(std::io::Error::other(
            "the copy of the autosave did not match",
        ));
    }
    Ok(())
}

/// The ordering key of one of our copies, or `None` for any other file (which
/// is never touched).
fn unreadable_copy_key(name: &str) -> Option<(String, u32)> {
    let rest = name
        .strip_prefix(UNREADABLE_PREFIX)?
        .strip_suffix(UNREADABLE_SUFFIX)?;
    let (stamp, attempt) = match rest.split_once('-') {
        Some((stamp, n)) => (stamp, n.parse::<u32>().ok().filter(|n| *n > 0)?),
        None => (rest, 0),
    };
    chrono::NaiveDateTime::parse_from_str(stamp, UNREADABLE_STAMP_FORMAT).ok()?;
    Some((stamp.to_string(), attempt))
}

/// Prune our copies other than `just_kept` to the newest
/// `KEEP_UNREADABLE_COPIES - 1`, so `just_kept` is always one of the three.
fn prune_unreadable_copies(dir: &Path, just_kept: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut copies: Vec<((String, u32), PathBuf)> = entries
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter(|entry| entry.file_name() != just_kept.file_name().unwrap_or_default())
        .filter_map(|entry| {
            let key = unreadable_copy_key(entry.file_name().to_str()?)?;
            Some((key, entry.path()))
        })
        .collect();
    copies.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, stale) in copies.into_iter().skip(KEEP_UNREADABLE_COPIES - 1) {
        if let Err(e) = std::fs::remove_file(&stale) {
            crate::diagnostics::warn(format!(
                "could not prune an old unreadable autosave {}: {e}",
                stale.display()
            ));
        }
    }
}

fn autosave_path(app: &tauri::AppHandle) -> CommandResult<PathBuf> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| CommandError::Other(format!("app_data_dir: {e}")))?;
    std::fs::create_dir_all(&app_data).map_err(|e| CommandError::Io(e.to_string()))?;
    Ok(app_data.join(SESSION_FILENAME))
}

pub fn write_session_atomic(path: &Path, state: &ProjectState) -> CommandResult<()> {
    let json = serde_json::to_vec_pretty(state)
        .map_err(|e| CommandError::Other(format!("serialize session: {e}")))?;
    // serde_json writes non-finite floats as `null`, and `null` does not
    // parse back into an `f32` field — so a state carrying NaN/inf would
    // save as a file that can never be reloaded. A refused save is
    // recoverable; a session that silently stops reopening is data loss.
    serde_json::from_slice::<ProjectState>(&json).map_err(|e| {
        CommandError::Other(format!(
            "refusing to save a session that could not be reloaded: {e}"
        ))
    })?;
    let tmp_path = session_tmp_path(path);
    std::fs::write(&tmp_path, &json).map_err(|e| CommandError::Io(e.to_string()))?;
    std::fs::rename(&tmp_path, path).map_err(|e| CommandError::Io(e.to_string()))?;
    Ok(())
}

fn session_tmp_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(SESSION_FILENAME);
    let tmp_name = format!("{name}.{}.tmp", uuid::Uuid::new_v4());
    path.parent()
        .map(|parent| parent.join(&tmp_name))
        .unwrap_or_else(|| PathBuf::from(tmp_name))
}

pub fn read_session(path: &Path) -> CommandResult<ProjectState> {
    let json = std::fs::read(path).map_err(|e| CommandError::Io(e.to_string()))?;
    let mut value: serde_json::Value = serde_json::from_slice(&json)
        .map_err(|e| CommandError::Other(format!("session parse: {e}")))?;
    clamp_floats_to_f32_range(&mut value);
    serde_json::from_value(value).map_err(|e| CommandError::Other(format!("session parse: {e}")))
}

/// A `.ams.json` number like `1e39` is valid JSON (finite as f64) but
/// overflows to `+inf` when serde converts it into an `f32` field — and a
/// non-finite float in `ProjectState` re-serializes as `null`, producing a
/// session file that can never be reloaded (hardening plan D3). Clamping
/// every float in the raw tree into f32-finite range before the typed
/// parse keeps loaded state finite for ALL current and future f32 fields;
/// semantic range clamps stay where they belong (`clamp_finite_or` and
/// friends at chain build). Integers and in-range floats are untouched.
fn clamp_floats_to_f32_range(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Number(n) if n.is_f64() => {
            if let Some(f) = n.as_f64() {
                if f.abs() > f64::from(f32::MAX) {
                    let clamped = f.clamp(-f64::from(f32::MAX), f64::from(f32::MAX));
                    if let Some(num) = serde_json::Number::from_f64(clamped) {
                        *value = serde_json::Value::Number(num);
                    }
                }
            }
        }
        serde_json::Value::Array(items) => {
            items.iter_mut().for_each(clamp_floats_to_f32_range);
        }
        serde_json::Value::Object(map) => {
            map.values_mut().for_each(clamp_floats_to_f32_range);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};

    fn project_state(id: &str) -> ProjectState {
        let track_id = TrackId(id.to_string());
        ProjectState {
            schema_version: SUPPORTED_SCHEMA_VERSION,
            mode: ProjectMode::Track,
            tracks: vec![ImportedTrack {
                id: track_id.clone(),
                path: format!("C:/music/{id}.wav"),
                display_name: id.to_string(),
                source_format: "wav".to_string(),
                duration_seconds: Some(1.0),
                sample_rate: Some(44_100),
                channels: Some(2),
            }],
            track_order: vec![track_id],
            track_settings: std::collections::HashMap::new(),
            album_intent: None,
            album_arc_kind: AlbumArcKind::Cinematic,
            album_intensity: 1.0,
            album_title: String::new(),
            album_sample_rate: None,
            album_bit_depth: None,
            track_override_album: Vec::new(),
            selected_track_id: Some(track_id_of(id)),
            view_by_track_id: std::collections::HashMap::new(),
            last_saved_iso: Some(format!("2026-06-12T12:00:00Z-{id}")),
        }
    }

    fn track_id_of(id: &str) -> TrackId {
        TrackId(id.to_string())
    }

    #[test]
    fn selected_track_id_round_trips_and_defaults_for_older_sessions() {
        // F5 (owner smoke): the saved selection must survive a save/load
        // round trip, and session files written before the field existed
        // must still load (defaulting to None → restore picks track 0).
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("selection.ams.json");
        let state = project_state("selection");
        write_session_atomic(&path, &state).expect("write");
        let loaded = read_session(&path).expect("read");
        assert_eq!(
            loaded.selected_track_id,
            Some(TrackId("selection".to_string()))
        );

        // Strip the field to simulate a pre-F5 session file.
        let raw = std::fs::read_to_string(&path).expect("read raw");
        let mut value: serde_json::Value = serde_json::from_str(&raw).expect("parse");
        value
            .as_object_mut()
            .expect("object")
            .remove("selected_track_id")
            .expect("field present in new saves");
        let legacy_path = tmp.path().join("legacy.ams.json");
        std::fs::write(&legacy_path, value.to_string()).expect("write legacy");
        let legacy = read_session(&legacy_path).expect("legacy session loads");
        assert_eq!(legacy.selected_track_id, None);
    }

    #[test]
    fn view_by_track_id_round_trips_and_defaults_for_older_sessions() {
        // F6 (owner smoke): the per-track remembered view must survive a
        // save/load round trip, and session files written before the field
        // existed must still load (defaulting to an empty map).
        use crate::types::ViewMode;
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("views.ams.json");
        let mut state = project_state("views");
        state
            .view_by_track_id
            .insert("views".to_string(), ViewMode::Advanced);
        write_session_atomic(&path, &state).expect("write");
        let loaded = read_session(&path).expect("read");
        assert_eq!(
            loaded.view_by_track_id.get("views"),
            Some(&ViewMode::Advanced),
            "remembered per-track view must survive save/load",
        );

        // Strip the field to simulate a pre-F6 session file.
        let raw = std::fs::read_to_string(&path).expect("read raw");
        let mut value: serde_json::Value = serde_json::from_str(&raw).expect("parse");
        value
            .as_object_mut()
            .expect("object")
            .remove("view_by_track_id")
            .expect("field present in new saves");
        let legacy_path = tmp.path().join("legacy-views.ams.json");
        std::fs::write(&legacy_path, value.to_string()).expect("write legacy");
        let legacy = read_session(&legacy_path).expect("legacy session loads");
        assert!(
            legacy.view_by_track_id.is_empty(),
            "older sessions without the field default to an empty map",
        );
    }

    #[test]
    fn non_finite_state_is_refused_at_save_instead_of_writing_unloadable_json() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("poisoned.ams.json");
        let mut state = project_state("poisoned");
        state.album_intensity = f32::INFINITY;

        let err = write_session_atomic(&path, &state).expect_err("must refuse");
        assert!(
            format!("{err:?}").contains("could not be reloaded"),
            "refusal should say why: {err:?}",
        );
        assert!(!path.exists(), "no file may be written on refusal");
    }

    #[test]
    fn out_of_f32_range_floats_in_the_file_load_clamped_and_finite() {
        // 1e39 is valid JSON but +inf as f32; the loader must clamp it so
        // the loaded state round-trips through save again.
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("overflow.ams.json");
        let mut state = project_state("overflow");
        state.album_intensity = 1.0;
        write_session_atomic(&path, &state).expect("write seed");
        let raw = std::fs::read_to_string(&path).expect("read seed");
        let poisoned = raw.replace("\"album_intensity\": 1.0", "\"album_intensity\": 1e39");
        assert_ne!(raw, poisoned, "fixture must actually poison the field");
        std::fs::write(&path, poisoned).expect("write poisoned");

        let loaded = read_session(&path).expect("hostile-but-valid JSON loads");
        assert!(
            loaded.album_intensity.is_finite(),
            "overflowing float must be clamped finite, got {}",
            loaded.album_intensity,
        );
        // And the loaded state must save again — the full round trip the
        // old code broke.
        let path2 = tmp.path().join("resaved.ams.json");
        write_session_atomic(&path2, &loaded).expect("resave succeeds");
        read_session(&path2).expect("resaved session reloads");
    }

    #[test]
    fn session_tmp_path_is_unique_and_adjacent_to_target() {
        let dir = PathBuf::from("projects");
        let target = dir.join("session.ams.json");

        let first = session_tmp_path(&target);
        let second = session_tmp_path(&target);

        assert_ne!(first, second);
        assert_eq!(first.parent(), target.parent());
        assert_eq!(second.parent(), target.parent());
        assert!(first
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("session.ams.json.")));
    }

    #[test]
    fn concurrent_distinct_project_saves_do_not_collide_on_tmp_file() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let first_path = tmp.path().join("first.ams.json");
        let second_path = tmp.path().join("second.ams.json");
        let barrier = Arc::new(Barrier::new(2));

        let first_state = project_state("first");
        let second_state = project_state("second");

        let first_barrier = barrier.clone();
        let first = std::thread::spawn(move || {
            first_barrier.wait();
            for _ in 0..25 {
                write_session_atomic(&first_path, &first_state).expect("write first");
            }
            read_session(&first_path).expect("read first")
        });

        let second_barrier = barrier.clone();
        let second = std::thread::spawn(move || {
            second_barrier.wait();
            for _ in 0..25 {
                write_session_atomic(&second_path, &second_state).expect("write second");
            }
            read_session(&second_path).expect("read second")
        });

        let first = first.join().expect("first thread");
        let second = second.join().expect("second thread");

        assert_eq!(first.tracks[0].id, TrackId("first".to_string()));
        assert_eq!(second.tracks[0].id, TrackId("second".to_string()));
    }

    // ---- Beta-fix S1: an autosave that cannot be reopened is kept, not
    // overwritten. ----

    fn fixed_now() -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339("2026-12-01T12:00:00Z")
            .expect("timestamp")
            .with_timezone(&chrono::Utc)
    }

    fn our_copies(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .expect("read dir")
            .flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_owned))
            .filter(|n| unreadable_copy_key(n).is_some())
            .collect();
        names.sort();
        names
    }

    fn empty_state() -> ProjectState {
        let mut state = project_state("fresh");
        state.tracks.clear();
        state.track_order.clear();
        state.selected_track_id = None;
        state
    }

    #[test]
    fn recent_session_reports_none_and_opens_the_gate_when_there_is_no_autosave() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join(SESSION_FILENAME);
        let gate = AutosaveGate::default();
        let load = load_recent_session_at(&path, &gate, fixed_now(), move_aside);
        assert_eq!(load.status, RecentSessionStatus::None);
        assert!(load.state.is_none() && load.kept_as.is_none());
        assert!(load.autosave_enabled && gate.is_open());
        assert!(our_copies(tmp.path()).is_empty());
    }

    #[test]
    fn recent_session_restores_a_supported_autosave_and_leaves_it_in_place() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join(SESSION_FILENAME);
        write_session_atomic(&path, &project_state("restored")).expect("seed");
        let before = std::fs::read(&path).expect("read seed");
        let gate = AutosaveGate::default();
        let load = load_recent_session_at(&path, &gate, fixed_now(), move_aside);
        assert_eq!(load.status, RecentSessionStatus::Restored);
        assert_eq!(
            load.state.expect("state").tracks[0].id,
            TrackId("restored".into())
        );
        assert!(load.autosave_enabled && gate.is_open());
        assert_eq!(std::fs::read(&path).expect("still there"), before);
        assert!(our_copies(tmp.path()).is_empty());
    }

    #[test]
    fn an_unreadable_autosave_is_kept_byte_for_byte_and_survives_the_next_autosave() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join(SESSION_FILENAME);
        let original = b"{ \"schema_version\": 1, \"tracks\": [ truncated".to_vec();
        std::fs::write(&path, &original).expect("seed");
        let gate = AutosaveGate::default();

        let load = load_recent_session_at(&path, &gate, fixed_now(), move_aside);
        assert_eq!(load.status, RecentSessionStatus::Unreadable);
        assert!(load.state.is_none());
        assert_eq!(
            load.kept_as.as_deref(),
            Some("session.unreadable-20261201T120000Z.json")
        );
        assert!(load.autosave_enabled && gate.is_open());
        let copy = tmp.path().join(load.kept_as.unwrap());
        assert_eq!(std::fs::read(&copy).expect("copy"), original);

        // The app then idles and autosaves its (empty) state: that writes
        // session.json, never the copy.
        autosave_session_at(&path, &empty_state(), &gate).expect("autosave");
        assert_eq!(std::fs::read(&copy).expect("copy after"), original);
        assert!(read_session(&path).expect("new autosave").tracks.is_empty());
    }

    #[test]
    fn an_autosave_with_an_unsupported_schema_is_kept_aside_too() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join(SESSION_FILENAME);
        let mut newer = project_state("newer");
        newer.schema_version = SUPPORTED_SCHEMA_VERSION + 1;
        write_session_atomic(&path, &newer).expect("seed");
        let original = std::fs::read(&path).expect("read seed");
        let gate = AutosaveGate::default();

        let load = load_recent_session_at(&path, &gate, fixed_now(), move_aside);
        assert_eq!(load.status, RecentSessionStatus::UnsupportedSchema);
        assert!(load.state.is_none());
        let copy = tmp.path().join(load.kept_as.expect("kept"));
        assert_eq!(std::fs::read(copy).expect("copy"), original);
        assert!(
            !path.exists(),
            "the original moved, nothing left to overwrite"
        );
        assert!(gate.is_open());
    }

    #[test]
    fn only_the_newest_three_copies_are_kept_and_other_files_are_never_touched() {
        let tmp = tempfile::tempdir().expect("tempdir");
        for old in [
            "session.unreadable-20261101T000000Z.json",
            "session.unreadable-20261102T000000Z.json",
            "session.unreadable-20261103T000000Z.json",
            "session.unreadable-20261104T000000Z.json",
            "session.unreadable-20261104T000000Z-1.json",
        ] {
            std::fs::write(tmp.path().join(old), b"old").expect("seed copy");
        }
        let foreign = tmp.path().join("session.unreadable-notes.json");
        std::fs::write(&foreign, b"mine").expect("seed foreign");
        let path = tmp.path().join(SESSION_FILENAME);
        std::fs::write(&path, b"not json").expect("seed");

        let load = load_recent_session_at(&path, &AutosaveGate::default(), fixed_now(), move_aside);
        assert_eq!(
            load.kept_as.as_deref(),
            Some("session.unreadable-20261201T120000Z.json")
        );
        assert_eq!(
            our_copies(tmp.path()),
            vec![
                "session.unreadable-20261104T000000Z-1.json".to_string(),
                "session.unreadable-20261104T000000Z.json".to_string(),
                "session.unreadable-20261201T120000Z.json".to_string(),
            ]
        );
        assert_eq!(std::fs::read(foreign).expect("foreign"), b"mine");
    }

    // Repair R2: the copy this call made is never the one pruned.
    #[test]
    fn the_copy_made_now_survives_pruning_when_older_copies_are_dated_later() {
        let tmp = tempfile::tempdir().expect("tempdir");
        // Copies from a clock that was ahead (or set back since).
        for later in [
            "session.unreadable-20261202T000000Z.json",
            "session.unreadable-20261203T000000Z.json",
            "session.unreadable-20261204T000000Z.json",
        ] {
            std::fs::write(tmp.path().join(later), b"older distinct session").expect("seed");
        }
        let path = tmp.path().join(SESSION_FILENAME);
        let original = b"the only copy of the latest damaged session".to_vec();
        std::fs::write(&path, &original).expect("seed");
        let gate = AutosaveGate::default();

        let load = load_recent_session_at(&path, &gate, fixed_now(), move_aside);
        let kept = load.kept_as.clone().expect("a copy was kept");
        assert_eq!(kept, "session.unreadable-20261201T120000Z.json");
        assert_eq!(
            std::fs::read(tmp.path().join(&kept)).expect("the promised copy exists"),
            original
        );
        assert!(load.autosave_enabled && gate.is_open());
        // Still three in all: this call's copy plus the two newest others.
        assert_eq!(
            our_copies(tmp.path()),
            vec![
                "session.unreadable-20261201T120000Z.json".to_string(),
                "session.unreadable-20261203T000000Z.json".to_string(),
                "session.unreadable-20261204T000000Z.json".to_string(),
            ]
        );
    }

    #[test]
    fn a_copy_that_is_not_there_afterwards_is_not_reported_and_autosave_stays_off() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join(SESSION_FILENAME);
        let original = b"not json".to_vec();
        std::fs::write(&path, &original).expect("seed");
        let gate = AutosaveGate::default();
        // A keep step that reports success but leaves no file behind.
        let vanishing = |_: &Path, _: &Path| Ok(());

        let load = load_recent_session_at(&path, &gate, fixed_now(), vanishing);
        assert!(load.kept_as.is_none());
        assert!(!load.autosave_enabled && !gate.is_open());
        assert!(autosave_session_at(&path, &empty_state(), &gate).is_err());
        assert_eq!(std::fs::read(&path).expect("original"), original);
    }

    #[test]
    fn a_second_copy_in_the_same_second_gets_a_counter_and_keeps_the_first() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let first = tmp.path().join("session.unreadable-20261201T120000Z.json");
        std::fs::write(&first, b"first").expect("seed first");
        let path = tmp.path().join(SESSION_FILENAME);
        std::fs::write(&path, b"second").expect("seed");

        let load = load_recent_session_at(&path, &AutosaveGate::default(), fixed_now(), move_aside);
        assert_eq!(
            load.kept_as.as_deref(),
            Some("session.unreadable-20261201T120000Z-1.json")
        );
        assert_eq!(std::fs::read(first).expect("first"), b"first");
    }

    #[test]
    fn when_no_copy_can_be_made_autosave_stays_off_and_the_original_is_untouched() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join(SESSION_FILENAME);
        let original = b"\x00\x01 not a session".to_vec();
        std::fs::write(&path, &original).expect("seed");
        let gate = AutosaveGate::default();
        let refuse = |_: &Path, _: &Path| Err(std::io::Error::other("disk refused"));

        let load = load_recent_session_at(&path, &gate, fixed_now(), refuse);
        assert_eq!(load.status, RecentSessionStatus::Unreadable);
        assert!(load.kept_as.is_none());
        assert!(!load.autosave_enabled);
        assert!(!gate.is_open());

        let refused = autosave_session_at(&path, &empty_state(), &gate);
        assert!(refused.is_err(), "the native guard must refuse the write");
        assert_eq!(std::fs::read(&path).expect("original"), original);
        assert!(our_copies(tmp.path()).is_empty());
    }

    #[test]
    fn autosave_is_refused_until_the_startup_load_has_decided() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join(SESSION_FILENAME);
        let gate = AutosaveGate::default();
        assert!(autosave_session_at(&path, &empty_state(), &gate).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn copy_names_are_recognised_strictly() {
        assert!(unreadable_copy_key("session.unreadable-20261201T120000Z.json").is_some());
        assert!(unreadable_copy_key("session.unreadable-20261201T120000Z-3.json").is_some());
        for other in [
            "session.json",
            "session.unreadable-notes.json",
            "session.unreadable-20261201T120000Z-0.json",
            "session.unreadable-20261201T120000Z-x.json",
            "session.unreadable-20261301T120000Z.json",
            "session.unreadable-20261201T120000Z.json.tmp",
        ] {
            assert!(unreadable_copy_key(other).is_none(), "{other}");
        }
    }
}
