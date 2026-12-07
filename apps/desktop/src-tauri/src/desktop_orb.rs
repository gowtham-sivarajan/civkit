// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 17:55 IST.
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{
    Emitter, Manager, PhysicalPosition, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

pub(crate) const ORB_WINDOW: &str = "civkit-orb";

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum OrbPhase {
    Idle,
    Waiting,
    Working,
    Error,
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct OrbStatus {
    phase: OrbPhase,
    message: String,
    motion: bool,
    workspace_active: bool,
    value: Option<CalculationValue>,
}

#[derive(Clone, Deserialize, Serialize)]
struct CalculationValue {
    title: String,
    outputs: Vec<CalculationOutput>,
}

#[derive(Clone, Deserialize, Serialize)]
struct CalculationOutput {
    label: String,
    value: String,
    unit: String,
    list: bool,
}

pub(crate) struct DesktopOrb(Mutex<OrbStatus>);

impl Default for DesktopOrb {
    fn default() -> Self {
        Self(Mutex::new(OrbStatus {
            phase: OrbPhase::Idle,
            message: "Ready offline".into(),
            motion: false,
            workspace_active: false,
            value: None,
        }))
    }
}

#[tauri::command]
pub(crate) fn orb_status(
    window: WebviewWindow,
    orb: State<'_, DesktopOrb>,
) -> Result<OrbStatus, String> {
    if window.label() != ORB_WINDOW {
        return Err("Only the desktop orb can read its status.".into());
    }
    orb.0
        .lock()
        .map(|status| status.clone())
        .map_err(|_| "Could not read the desktop orb status.".into())
}

#[tauri::command]
pub(crate) fn update_orb_status(
    window: WebviewWindow,
    orb: State<'_, DesktopOrb>,
    status: OrbStatus,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("Only the CivKit workspace can update the desktop orb.".into());
    }
    *orb.0
        .lock()
        .map_err(|_| "Could not update the desktop orb status.")? = status.clone();
    window
        .app_handle()
        .emit_to(ORB_WINDOW, "civkit-orb-status", status)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub(crate) async fn set_desktop_orb(window: WebviewWindow, enabled: bool) -> Result<bool, String> {
    if window.label() != "main" {
        return Err("Manage the desktop orb from the CivKit workspace.".into());
    }
    let app = window.app_handle();
    if let Some(orb) = app.get_webview_window(ORB_WINDOW) {
        if enabled {
            orb.show().map_err(|error| error.to_string())?;
        } else {
            orb.destroy().map_err(|error| error.to_string())?;
        }
        return Ok(enabled);
    }
    if enabled {
        let orb = WebviewWindowBuilder::new(app, ORB_WINDOW, WebviewUrl::App("widget.html".into()))
            .title("CivKit Desktop Orb")
            .inner_size(254.0, 215.0)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(false)
            .visible(false)
            .build()
            .map_err(|error| format!("Could not open the desktop orb: {error}"))?;
        if let (Ok(Some(monitor)), Ok(size)) = (window.current_monitor(), orb.outer_size()) {
            let area = monitor.work_area();
            let margin = (18.0 * monitor.scale_factor()).round() as i32;
            let x = (area.size.width as i32 - size.width as i32 - margin).max(0);
            let y = (area.size.height as i32 - size.height as i32 - margin).max(0);
            // Some compositors choose the placement themselves.
            let _ = orb.set_position(PhysicalPosition::new(
                area.position.x + x,
                area.position.y + y,
            ));
        }
        let app = app.clone();
        orb.on_window_event(move |event| {
            if matches!(event, tauri::WindowEvent::Destroyed) {
                let _ = app.emit_to("main", "civkit-orb-closed", ());
            }
        });
        if let Err(error) = orb.show() {
            let _ = orb.destroy();
            return Err(format!("Could not show the desktop orb: {error}"));
        }
    }
    Ok(enabled)
}

#[tauri::command]
pub(crate) fn show_civkit(window: WebviewWindow, open_mcp: bool) -> Result<(), String> {
    if window.label() != ORB_WINDOW {
        return Err("Open CivKit from the desktop orb.".into());
    }
    let app = window.app_handle();
    let main = app
        .get_webview_window("main")
        .ok_or("The CivKit window is unavailable.")?;
    main.show()
        .and_then(|_| main.unminimize())
        .and_then(|_| main.set_focus())
        .map_err(|error| error.to_string())?;
    if open_mcp {
        app.emit_to("main", "civkit-orb-open-mcp", ())
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}
