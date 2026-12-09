// Provenance: OpenAI Codex (GPT-6.2 Sol, gpt-6.2-sol), last edited 2026-12-08 IST.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod desktop_orb;
mod drawing;
mod history;
mod host_tools;
mod open_source;
mod plan;
mod sqlite;
mod workspace;

use std::path::Path;
use std::sync::Arc;

use civkit_core::{Descriptor, Registry};
use drawing::{DrawingReport, DrawingSession};
use history::{History, HistoryPage, SavedWork};
use serde::Serialize;
use serde_json::Value;
use tauri::{Emitter, Manager, State, Window};
use tauri_plugin_dialog::DialogExt;
use workspace::{Workspace, Workspaces};

fn with_history<T>(
    workspace: Option<&Workspace>,
    local_history: &History,
    action: impl FnOnce(&History) -> Result<T, String>,
) -> Result<T, String> {
    match workspace {
        Some(workspace) => action(&workspace.history()?),
        None => action(local_history),
    }
}

#[derive(Serialize)]
struct CalculationRun {
    response: String,
    history_warning: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum OpenHistory {
    Calculation { request: Value, response: Value },
    Drawing { report: DrawingReport },
}

#[tauri::command]
fn calculations(registry: State<'_, Arc<Registry>>) -> Vec<Descriptor> {
    registry.list().into_iter().cloned().collect()
}

#[tauri::command]
async fn calculate(
    request: String,
    save_to_history: Option<bool>,
    registry: State<'_, Arc<Registry>>,
    history: State<'_, Arc<History>>,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<CalculationRun, String> {
    let registry = Arc::clone(registry.inner());
    let history = Arc::clone(history.inner());
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        let response = registry.call_json(&request);
        let history_warning = if save_to_history.unwrap_or(false) {
            with_history(active.as_ref(), &history, |history| {
                record_calculation(history, &registry, &request, &response)
            })
            .err()
        } else {
            None
        };
        Ok(CalculationRun {
            response,
            history_warning,
        })
    })
    .await
    .map_err(|error| format!("The calculation task failed: {error}"))?
}

fn record_calculation(
    history: &History,
    registry: &Registry,
    request: &str,
    response: &str,
) -> Result<(), String> {
    let response: Value = serde_json::from_str(response).map_err(|error| error.to_string())?;
    if response.get("outputs").is_none() {
        return Ok(());
    }
    let request: Value = serde_json::from_str(request).map_err(|error| error.to_string())?;
    let id = request["id"]
        .as_str()
        .ok_or("The result has no calculation ID.")?
        .to_owned();
    let version = response["version"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok());
    let title = registry
        .describe(&id, version)
        .map_or(id.as_str(), |descriptor| descriptor.title.as_str());
    history.record(title, &id, SavedWork::Calculation { request, response })
}

#[tauri::command]
async fn analyze_sample(
    site_plan: Option<bool>,
    state: State<'_, Arc<DrawingSession>>,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<DrawingReport, String> {
    let session = Arc::clone(state.inner());
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        if active.is_some() {
            return Err("Choose a drawing inside the workspace.".into());
        }
        let revision = session.begin_analysis()?;
        session.analyze_sample(revision, site_plan.unwrap_or(false))
    })
    .await
    .map_err(|error| format!("The drawing analysis task failed: {error}"))?
}

#[tauri::command]
async fn analyze_dxf(
    path: String,
    state: State<'_, Arc<DrawingSession>>,
    history: State<'_, Arc<History>>,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<DrawingReport, String> {
    let session = Arc::clone(state.inner());
    let history = Arc::clone(history.inner());
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        let path = match active.as_ref() {
            Some(workspace) => workspace
                .file(Path::new(&path), "dxf")?
                .into_os_string()
                .into_string()
                .map_err(|_| "This drawing path cannot be read as text.")?,
            None => path,
        };
        let revision = session.begin_analysis()?;
        let mut report = session.analyze_file(revision, path)?;
        report.history_warning = session
            .schedule_csv(&report.id)
            .and_then(|csv| {
                let mut saved = report.clone();
                if let Some(workspace) = active.as_ref() {
                    saved.source_path = workspace.stored_path(Path::new(&saved.source_path))?;
                }
                with_history(active.as_ref(), &history, |history| {
                    let detail = saved.source_path.clone();
                    history.record(
                        &report.source_name,
                        &detail,
                        SavedWork::Drawing { report: saved, csv },
                    )
                })
            })
            .err();
        Ok(report)
    })
    .await
    .map_err(|error| format!("The drawing analysis task failed: {error}"))?
}

#[tauri::command]
async fn list_history(
    before: Option<String>,
    drawings_only: Option<bool>,
    history: State<'_, Arc<History>>,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<HistoryPage, String> {
    let history = Arc::clone(history.inner());
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        with_history(active.as_ref(), &history, |history| {
            history.list(before.as_deref(), drawings_only.unwrap_or(false))
        })
    })
    .await
    .map_err(|error| format!("Could not list recent work: {error}"))?
}

#[tauri::command]
async fn open_history(
    entry_id: String,
    history: State<'_, Arc<History>>,
    drawing: State<'_, Arc<DrawingSession>>,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<OpenHistory, String> {
    let history = Arc::clone(history.inner());
    let drawing = Arc::clone(drawing.inner());
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        match with_history(active.as_ref(), &history, |history| history.get(&entry_id))? {
            SavedWork::Calculation { request, response } => {
                Ok(OpenHistory::Calculation { request, response })
            }
            SavedWork::Drawing { mut report, csv } => {
                if let Some(workspace) = active.as_ref() {
                    report.source_path = workspace
                        .source_path(Path::new(&report.source_path))?
                        .into_os_string()
                        .into_string()
                        .map_err(|_| "This drawing path cannot be read as text.")?;
                }
                Ok(OpenHistory::Drawing {
                    report: drawing.restore(report, csv)?,
                })
            }
        }
    })
    .await
    .map_err(|error| format!("Could not reopen saved work: {error}"))?
}

#[tauri::command]
async fn open_drawing_source(
    report_id: String,
    state: State<'_, Arc<DrawingSession>>,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<(), String> {
    let session = Arc::clone(state.inner());
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        let path = session.source_path(&report_id)?;
        let path = match active.as_ref() {
            Some(workspace) => workspace.file(&path, "dxf")?,
            None => path,
        };
        open_source::open_dxf(&path)
    })
    .await
    .map_err(|error| format!("Could not open the source DXF: {error}"))?
}

#[tauri::command]
async fn open_exported_csv(
    report_id: String,
    reveal: bool,
    state: State<'_, Arc<DrawingSession>>,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<(), String> {
    let session = Arc::clone(state.inner());
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        let path = session.last_export(&report_id)?;
        let path = match active.as_ref() {
            Some(workspace) => workspace.file(&path, "csv")?,
            None => path,
        };
        open_source::open_csv(&path, reveal)
    })
    .await
    .map_err(|error| format!("Could not open the CSV export: {error}"))?
}

#[tauri::command]
async fn open_csv_file(path: String, workspaces: State<'_, Arc<Workspaces>>) -> Result<(), String> {
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        let path = match active.as_ref() {
            Some(workspace) => workspace.file(Path::new(&path), "csv")?,
            None => Path::new(&path).to_path_buf(),
        };
        open_source::open_csv(&path, false)
    })
    .await
    .map_err(|error| format!("Could not open the CSV file: {error}"))?
}

// Tauri injects the Window and two State handles alongside the frontend arguments.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn export_csv(
    window: Window,
    report_id: String,
    suggested_name: String,
    choose_location: bool,
    destination: Option<String>,
    progress_id: Option<String>,
    state: State<'_, Arc<DrawingSession>>,
    workspaces: State<'_, Arc<Workspaces>>,
) -> Result<Option<String>, String> {
    let session = Arc::clone(state.inner());
    let workspaces = Arc::clone(workspaces.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let active = workspaces.current()?;
        if let Some(workspace) = active.as_ref() {
            if destination.is_some() || choose_location {
                return Err("Save the CSV in the workspace exports folder.".into());
            }
            let path =
                session.export_to_folder(&workspace.exports()?, &suggested_name, &report_id)?;
            session.remember_export(&report_id, &path)?;
            return Ok(Some(path.to_string_lossy().into_owned()));
        }
        if let Some(destination) = destination {
            let path = std::path::Path::new(&destination);
            session.export_at_path(path, &report_id)?;
            session.remember_export(&report_id, path)?;
            return Ok(Some(destination));
        }
        if !choose_location {
            let folder = window
                .path()
                .app_local_data_dir()
                .map_err(|error| format!("Could not locate the CivKit exports folder: {error}"))?
                .join("exports");
            let path = session.export_to_folder(&folder, &suggested_name, &report_id)?;
            session.remember_export(&report_id, &path)?;
            return Ok(Some(path.to_string_lossy().into_owned()));
        }
        let dialog = window
            .dialog()
            .file()
            .set_parent(&window)
            .set_title("Export CSV schedule")
            .set_file_name(suggested_name)
            .add_filter("CSV schedule", &["csv"]);
        #[cfg(windows)]
        let dialog = {
            // Windows can restore an unavailable Shell location when no directory is supplied.
            let source_dir = session.source_path(&report_id).ok().and_then(|path| {
                path.parent()
                    .filter(|parent| parent.is_dir())
                    .map(std::path::Path::to_path_buf)
            });
            match source_dir.or_else(|| std::env::current_dir().ok()) {
                Some(directory) => dialog.set_directory(directory),
                None => dialog,
            }
        };
        let Some(destination) = dialog.blocking_save_file() else {
            return Ok(None);
        };
        let path = destination
            .into_path()
            .map_err(|error| format!("Could not use the selected destination: {error}"))?;
        if let Some(progress_id) = progress_id {
            let _ = window.emit_to(
                window.label(),
                "civkit-csv-destination-selected",
                progress_id,
            );
        }
        session.export_csv(&path, &report_id)?;
        session.remember_export(&report_id, &path)?;
        Ok(Some(path.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|error| format!("The CSV export task failed: {error}"))?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let path = app.path().app_local_data_dir()?.join("history.sqlite3");
            app.manage(Arc::new(History::new(path)));
            Ok(())
        })
        .manage(Arc::new(Registry::with_builtins()))
        .manage(Arc::new(DrawingSession::default()))
        .manage(Arc::new(Workspaces::default()))
        .manage(desktop_orb::DesktopOrb::default())
        .manage(host_tools::JupyterProcess::default())
        .on_window_event(|window, event| {
            if window.label() == "main"
                && matches!(event, tauri::WindowEvent::Destroyed)
                && let Some(orb) = window
                    .app_handle()
                    .get_webview_window(desktop_orb::ORB_WINDOW)
            {
                let _ = orb.destroy();
            }
        })
        .invoke_handler(tauri::generate_handler![
            analyze_sample,
            analyze_dxf,
            export_csv,
            open_exported_csv,
            open_csv_file,
            calculations,
            calculate,
            list_history,
            open_history,
            open_drawing_source,
            workspace::choose_workspace,
            workspace::exit_workspace,
            workspace::workspace_status,
            workspace::list_workspace_files,
            host_tools::host_paths,
            host_tools::integration_package,
            host_tools::save_integration_package,
            host_tools::check_jupyter,
            host_tools::launch_jupyter,
            host_tools::check_idle,
            host_tools::launch_idle,
            host_tools::python_editor_package,
            host_tools::save_python_editor_package,
            host_tools::save_matlab_package,
            desktop_orb::set_desktop_orb,
            desktop_orb::orb_status,
            desktop_orb::update_orb_status,
            desktop_orb::show_civkit
        ])
        .run(tauri::generate_context!())
        .expect("CivKit failed to start");
}
