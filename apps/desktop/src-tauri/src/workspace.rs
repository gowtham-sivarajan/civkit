use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, RwLock, RwLockReadGuard};

use serde::Serialize;
use tauri::{State, Window};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
};

use crate::{drawing::DrawingSession, history::History};

const METADATA_DIR: &str = ".civkit";
const TRUST_WORKSPACE: &str = "Trust workspace";

#[derive(Default)]
pub(crate) struct Workspaces(RwLock<Option<Workspace>>);

pub(crate) struct Workspace {
    root: PathBuf,
}

#[derive(Serialize)]
pub(crate) struct WorkspaceInfo {
    name: String,
    path: String,
}

#[derive(Serialize)]
pub(crate) struct WorkspaceFolder {
    parent: Option<String>,
    entries: Vec<WorkspaceEntry>,
}

#[derive(Serialize)]
struct WorkspaceEntry {
    name: String,
    path: String,
    kind: &'static str,
}

impl Workspaces {
    pub(crate) fn current(&self) -> Result<RwLockReadGuard<'_, Option<Workspace>>, String> {
        self.0
            .read()
            .map_err(|_| "The workspace is unavailable.".into())
    }

    fn set(&self, workspace: Option<Workspace>, drawing: &DrawingSession) -> Result<(), String> {
        let mut active = self
            .0
            .write()
            .map_err(|_| "The workspace is unavailable.")?;
        if let Some(workspace) = &workspace {
            workspace.history()?.list(None, false)?;
        }
        drawing.begin_analysis()?;
        *active = workspace;
        Ok(())
    }
}

impl Workspace {
    fn new(path: &Path) -> Result<Self, String> {
        let root = dunce::canonicalize(path)
            .map_err(|error| format!("Could not open the workspace folder: {error}"))?;
        if !root.is_dir() {
            return Err("Select a workspace folder.".into());
        }
        Ok(Self { root })
    }

    fn info(&self) -> WorkspaceInfo {
        WorkspaceInfo {
            name: self
                .root
                .file_name()
                .unwrap_or(self.root.as_os_str())
                .to_string_lossy()
                .into_owned(),
            path: self.root.to_string_lossy().into_owned(),
        }
    }

    fn relative<'a>(&self, path: &'a Path) -> Result<&'a Path, String> {
        let outside = || "Choose a file or folder inside the workspace.".to_owned();
        let relative = if path.is_absolute() {
            path.strip_prefix(&self.root).map_err(|_| outside())?
        } else {
            path
        };
        if relative.components().any(|part| {
            !matches!(part, Component::Normal(name) if !name.eq_ignore_ascii_case(METADATA_DIR) && !name.to_string_lossy().contains(':'))
        }) {
            return Err(outside());
        }
        Ok(relative)
    }

    pub(crate) fn source_path(&self, relative: &Path) -> Result<PathBuf, String> {
        Ok(self.root.join(self.relative(relative)?))
    }

    fn existing(&self, path: &Path) -> Result<PathBuf, String> {
        // Canonicalize before comparing so junctions and symlinks cannot lead outside.
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.source_path(path)?
        };
        let resolved = dunce::canonicalize(path)
            .map_err(|error| format!("Could not access the workspace path: {error}"))?;
        self.relative(&resolved)?;
        Ok(resolved)
    }

    pub(crate) fn file(&self, path: &Path, extension: &str) -> Result<PathBuf, String> {
        let resolved = self.existing(path)?;
        if !resolved.is_file()
            || !resolved
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
        {
            return Err(format!("Choose a workspace .{extension} file."));
        }
        Ok(resolved)
    }

    pub(crate) fn stored_path(&self, path: &Path) -> Result<String, String> {
        self.relative(path)?
            .to_str()
            .map(str::to_owned)
            .ok_or_else(|| "The workspace path cannot be saved as text.".into())
    }

    fn directory(&self, name: &str) -> Result<PathBuf, String> {
        if dunce::canonicalize(&self.root).ok().as_ref() != Some(&self.root) {
            return Err("The workspace folder changed. Exit and reopen it to continue.".into());
        }
        let directory = self.root.join(name);
        match fs::create_dir(&directory) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(format!("Could not create workspace folder {name}: {error}")),
        }
        if !directory.is_dir() || dunce::canonicalize(&directory).ok().as_ref() != Some(&directory)
        {
            return Err(format!(
                "Workspace folder {name} must be a local directory inside the workspace."
            ));
        }
        Ok(directory)
    }

    pub(crate) fn history(&self) -> Result<History, String> {
        let folder = self.directory(METADATA_DIR)?;
        for name in [
            "history.sqlite3",
            "history.sqlite3-journal",
            "history.sqlite3-wal",
            "history.sqlite3-shm",
        ] {
            let file = folder.join(name);
            match fs::symlink_metadata(&file) {
                Ok(metadata)
                    if metadata.is_file()
                        && dunce::canonicalize(&file).ok().as_ref() == Some(&file) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                _ => return Err(format!("Workspace history cannot use {name}.")),
            }
        }
        Ok(History::new(folder.join("history.sqlite3")))
    }

    pub(crate) fn exports(&self) -> Result<PathBuf, String> {
        self.directory("exports")
    }

    fn contents(&self, path: &Path, drawings_only: bool) -> Result<WorkspaceFolder, String> {
        let folder = self.existing(path)?;
        let relative = self.relative(&folder)?;
        let parent = relative
            .parent()
            .map(|path| self.stored_path(path))
            .transpose()?;
        let mut entries = Vec::new();
        let children = fs::read_dir(folder)
            .map_err(|error| format!("Could not read the workspace folder: {error}"))?;
        for child in children {
            let child =
                child.map_err(|error| format!("Could not read a workspace item: {error}"))?;
            let Ok(name) = child.file_name().into_string() else {
                continue;
            };
            let Ok(path) = self.existing(&child.path()) else {
                continue;
            };
            // Skip links, including directory aliases that could create cycles when browsing.
            if path != child.path() {
                continue;
            }
            let kind = if path.is_dir() {
                "folder"
            } else if path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("dxf"))
            {
                "drawing"
            } else if !drawings_only
                && path.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
            {
                "csv"
            } else {
                continue;
            };
            entries.push(WorkspaceEntry {
                name,
                path: self.stored_path(&path)?,
                kind,
            });
        }
        entries.sort_by_cached_key(|entry| (entry.kind != "folder", entry.name.to_lowercase()));
        Ok(WorkspaceFolder { parent, entries })
    }
}

fn main_window(window: &Window) -> Result<(), String> {
    if window.label() != "main" {
        return Err("Manage workspaces from the CivKit window.".into());
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn choose_workspace(
    window: Window,
    workspaces: State<'_, Arc<Workspaces>>,
    drawing: State<'_, Arc<DrawingSession>>,
) -> Result<Option<WorkspaceInfo>, String> {
    main_window(&window)?;
    let workspaces = Arc::clone(workspaces.inner());
    let drawing = Arc::clone(drawing.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let Some(selection) = window.dialog().file().set_parent(&window)
            .set_title("Create or select a CivKit workspace").blocking_pick_folder() else {
                return Ok(None);
            };
        let path = selection.into_path().map_err(|error| error.to_string())?;
        let workspace = Workspace::new(&path)?;
        let info = workspace.info();
        let decision = window.dialog().message(format!(
            "Trust this workspace?\n\n{}\n\nCivKit can save calculation history, drawing reports, and exports in this folder while it is open.",
            info.path,
        ))
        .title(TRUST_WORKSPACE)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(TRUST_WORKSPACE.into(), "Cancel".into()))
        .parent(&window)
        .blocking_show_with_result();
        if decision != MessageDialogResult::Custom(TRUST_WORKSPACE.into()) {
            return Ok(None);
        }
        // Check that the folder did not change while the trust prompt was open.
        if Workspace::new(&path)?.root != workspace.root {
            return Err("The selected folder changed. Select the workspace again.".into());
        }
        workspaces.set(Some(workspace), &drawing)?;
        Ok(Some(info))
    }).await.map_err(|error| format!("Could not open the workspace: {error}"))?
}

#[tauri::command]
pub(crate) async fn exit_workspace(
    window: Window,
    workspaces: State<'_, Arc<Workspaces>>,
    drawing: State<'_, Arc<DrawingSession>>,
) -> Result<(), String> {
    main_window(&window)?;
    let workspaces = Arc::clone(workspaces.inner());
    let drawing = Arc::clone(drawing.inner());
    tauri::async_runtime::spawn_blocking(move || workspaces.set(None, &drawing))
        .await
        .map_err(|error| format!("Could not exit the workspace: {error}"))?
}

#[tauri::command]
pub(crate) async fn workspace_status(
    window: Window,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<Option<WorkspaceInfo>, String> {
    main_window(&window)?;
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        Ok(workspaces.current()?.as_ref().map(Workspace::info))
    })
    .await
    .map_err(|error| format!("Could not check the workspace: {error}"))?
}

#[tauri::command]
pub(crate) async fn list_workspace_files(
    window: Window,
    path: String,
    drawings_only: bool,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<WorkspaceFolder, String> {
    main_window(&window)?;
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        active
            .as_ref()
            .ok_or("Open a workspace first.")?
            .contents(Path::new(&path), drawings_only)
    })
    .await
    .map_err(|error| format!("Could not list workspace files: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{history::SavedWork, with_history};
    use serde_json::json;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("current time")
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "civkit-workspace-{}-{timestamp}",
                std::process::id()
            ));
            fs::create_dir(&path).expect("create test folder");
            Self(path)
        }

        fn folder(&self, name: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::create_dir(&path).expect("create project folder");
            path
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn workspace_history_is_isolated_and_survives_exit() -> Result<(), String> {
        let directory = TestDirectory::new();
        let first = directory.folder("first");
        let second = directory.folder("second");
        let history = History::new(directory.0.join("local.sqlite3"));
        let workspaces = Workspaces::default();
        let drawing = DrawingSession::default();
        let record = |title| {
            let active = workspaces.current()?;
            with_history(active.as_ref(), &history, |storage| {
                storage.record(
                    title,
                    "test",
                    SavedWork::Calculation {
                        request: json!({"title": title}),
                        response: json!({}),
                    },
                )
            })
        };
        let saved_title = || {
            let active = workspaces.current()?;
            match with_history(active.as_ref(), &history, |storage| storage.get("1"))? {
                SavedWork::Calculation { request, .. } => Ok(request["title"].clone()),
                SavedWork::Drawing { .. } => Err("Expected a calculation".to_owned()),
            }
        };
        record("local calculation")?;
        let original = drawing.analyze_sample(drawing.begin_analysis()?, true)?;
        workspaces.set(Some(Workspace::new(&first)?), &drawing)?;
        assert!(drawing.schedule_csv(&original.id).is_err());
        assert!(saved_title().is_err());
        record("workspace calculation")?;
        workspaces.set(None, &drawing)?;
        assert_eq!(saved_title()?, "local calculation");
        workspaces.set(Some(Workspace::new(&second)?), &drawing)?;
        assert!(saved_title().is_err());
        workspaces.set(Some(Workspace::new(&first)?), &drawing)?;
        assert_eq!(saved_title()?, "workspace calculation");
        assert!(first.join(".civkit/history.sqlite3").is_file());
        Ok(())
    }

    #[test]
    fn workspace_files_and_exports_stay_in_the_selected_folder() -> Result<(), String> {
        let directory = TestDirectory::new();
        let root = directory.folder("project");
        let drawings = root.join("plans");
        fs::create_dir(&drawings).expect("create plans folder");
        let local = drawings.join("site.DXF");
        let external = directory.0.join("other.dxf");
        let fixture = include_bytes!("../../../../tests/fixtures/dxf/f1_site_plan_m.dxf");
        fs::write(&local, fixture).expect("write local DXF");
        fs::write(&external, fixture).expect("write external DXF");
        let workspace = Workspace::new(&root)?;
        assert!(workspace.file(&external, "dxf").is_err());
        assert!(workspace.file(Path::new("../other.dxf"), "dxf").is_err());
        let file = workspace.file(Path::new("plans/site.DXF"), "dxf")?;
        let stored = workspace.stored_path(&file)?;
        assert_eq!(workspace.source_path(Path::new(&stored))?, file);
        let drawing = DrawingSession::default();
        let report = drawing.analyze_file(
            drawing.begin_analysis()?,
            file.to_string_lossy().into_owned(),
        )?;
        let csv = drawing.export_to_folder(&workspace.exports()?, "site.csv", &report.id)?;
        assert_eq!(csv, workspace.file(Path::new("exports/site.csv"), "csv")?);
        workspace.history()?.list(None, false)?;
        let contents = workspace.contents(Path::new(""), false)?;
        assert!(contents.parent.is_none());
        assert_eq!(
            contents
                .entries
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>(),
            ["exports", "plans"]
        );
        let exports = workspace.contents(Path::new("exports"), false)?;
        assert_eq!(exports.parent.as_deref(), Some(""));
        assert_eq!(exports.entries[0].kind, "csv");
        assert!(
            workspace
                .contents(Path::new("exports"), true)?
                .entries
                .is_empty()
        );
        Ok(())
    }
}
