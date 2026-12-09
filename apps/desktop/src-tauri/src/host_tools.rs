// Provenance: OpenAI Codex (GPT-6.2 Sol, gpt-6.2-sol), last edited 2026-12-08 IST.
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

const TOOLBOX: &str = "CivKit.mltbx";
const OFFLINE_BUNDLE: &str = if cfg!(windows) {
    "CivKit-MATLAB-Windows-x64-offline.zip"
} else {
    "CivKit-MATLAB-offline.zip"
};
const AUTO_CAD: &str = "civkit-0.2.0-autocad-windows-x64-unverified.zip";
const CIVIL_3D: &str = "civkit-0.2.0-civil3d-windows-x64-unverified.zip";

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum IntegrationPackage {
    AutoCad,
    Civil3d,
    JupyterNotebooks,
    MatlabSource,
    PythonWheel,
}

#[derive(Default)]
pub(crate) struct JupyterProcess(Mutex<Option<Child>>);

fn checkout() -> Option<PathBuf> {
    [env::current_exe().ok(), env::current_dir().ok()]
        .into_iter()
        .flatten()
        .find_map(|path| {
            path.ancestors()
                .find(|dir| {
                    dir.join("integrations/jupyter").is_dir() && dir.join("Cargo.toml").is_file()
                })
                .map(Path::to_path_buf)
        })
}

fn on_path(name: &str) -> impl Iterator<Item = PathBuf> {
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path)
        .map(|dir| dir.join(name))
        .filter(|path| path.is_absolute() && path.is_file())
        .collect::<Vec<_>>()
        .into_iter()
}

fn executable(name: &str) -> String {
    format!("{name}{}", env::consts::EXE_SUFFIX)
}

#[derive(Serialize)]
pub(crate) struct HostPaths {
    mcp: Option<PathBuf>,
    matlab: Option<PathBuf>,
    toolbox: Option<PathBuf>,
    bundle: Option<PathBuf>,
}

fn matlab_artifact(app: &AppHandle, name: &str) -> Option<PathBuf> {
    package_folders(app, "matlab")
        .chain(checkout().map(|dir| dir.join("dist/matlab")))
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}

fn package_folders(app: &AppHandle, folder: &str) -> impl Iterator<Item = PathBuf> {
    [
        app.path().resource_dir().ok().map(|dir| dir.join(folder)),
        checkout().map(|dir| dir.join("dist/desktop-integrations").join(folder)),
    ]
    .into_iter()
    .flatten()
}

#[tauri::command]
pub(crate) fn integration_package(app: AppHandle, package: IntegrationPackage) -> Option<PathBuf> {
    let (folder, name) = match package {
        IntegrationPackage::AutoCad if cfg!(windows) => ("cad", AUTO_CAD),
        IntegrationPackage::Civil3d if cfg!(windows) => ("cad", CIVIL_3D),
        IntegrationPackage::AutoCad | IntegrationPackage::Civil3d => return None,
        IntegrationPackage::JupyterNotebooks => ("jupyter", "CivKit-Jupyter-notebooks.zip"),
        IntegrationPackage::MatlabSource => ("matlab", "CivKit-MATLAB-source.zip"),
        IntegrationPackage::PythonWheel => {
            return package_folders(&app, "python").find_map(|folder| {
                let manifest = fs::read_to_string(folder.join("wheel-name.txt")).ok()?;
                let name = manifest.trim();
                let file = Path::new(name);
                if file.file_name() != Some(file.as_os_str())
                    || !name.starts_with("civkit-")
                    || !name.ends_with(".whl")
                    || name.contains(['/', '\\', ':'])
                {
                    return None;
                }
                let path = folder.join(file);
                path.is_file().then_some(path)
            });
        }
    };
    package_folders(&app, folder)
        .chain(
            checkout()
                .filter(|_| folder == "cad")
                .map(|dir| dir.join("release-candidates/v0.2.0-unverified")),
        )
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}

#[tauri::command]
pub(crate) async fn save_integration_package(
    app: AppHandle,
    package: IntegrationPackage,
) -> Result<PathBuf, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = integration_package(app.clone(), package)
            .ok_or("The integration package is unavailable in this build.")?;
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("Invalid package filename.")?;
        save_package(&app, &path, name)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) fn host_paths(app: AppHandle) -> HostPaths {
    let mcp_name = executable("civkit-mcp");
    let mut candidates = package_folders(&app, "mcp")
        .map(|dir| dir.join(&mcp_name))
        .collect::<Vec<_>>();
    if let Some(dir) = env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
    {
        candidates.push(dir.join(&mcp_name));
    }
    if let Some(dir) = checkout() {
        candidates.extend([
            dir.join("target/release").join(&mcp_name),
            dir.join("target/debug").join(&mcp_name),
        ]);
    }
    HostPaths {
        mcp: candidates
            .into_iter()
            .filter(|path| path.is_file())
            .chain(on_path(&mcp_name))
            .next(),
        matlab: on_path(&executable("matlab")).next(),
        toolbox: matlab_artifact(&app, TOOLBOX),
        bundle: matlab_artifact(&app, OFFLINE_BUNDLE),
    }
}

#[tauri::command]
pub(crate) async fn save_matlab_package(app: AppHandle, offline: bool) -> Result<PathBuf, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let name = if offline { OFFLINE_BUNDLE } else { TOOLBOX };
        let source = matlab_artifact(&app, name).ok_or("The MATLAB package could not be found.")?;
        save_package(&app, &source, name)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn save_package(app: &AppHandle, source: &Path, name: &str) -> Result<PathBuf, String> {
    let folder = app
        .path()
        .app_local_data_dir()
        .map_err(|error| error.to_string())?
        .join("downloads");
    let package = fs::read(source).map_err(|error| format!("Could not read {name}: {error}"))?;
    fs::create_dir_all(&folder)
        .map_err(|error| format!("Could not create the CivKit downloads folder: {error}"))?;
    let (stem, extension) = name.rsplit_once('.').ok_or("Invalid package name.")?;
    for index in 0..1000 {
        let destination = if index == 0 {
            folder.join(name)
        } else if extension == "whl" {
            // pip requires the wheel's original filename, even when saving another copy.
            let copy_folder = folder.join(format!("CivKit Python wheel ({index})"));
            fs::create_dir_all(&copy_folder)
                .map_err(|error| format!("Could not save {name}: {error}"))?;
            copy_folder.join(name)
        } else {
            folder.join(format!("{stem} ({index}).{extension}"))
        };
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destination)
        {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("Could not save {name}: {error}")),
        };
        if let Err(error) = file.write_all(&package).and_then(|()| file.sync_all()) {
            drop(file);
            let _ = fs::remove_file(&destination);
            return Err(format!("Could not save {name}: {error}"));
        }
        return Ok(destination);
    }
    Err(format!("CivKit could not find a free filename for {name}."))
}

const EDITOR_PACKAGE: &str = if cfg!(target_os = "macos") {
    "CivKit-Xcode-source.zip"
} else {
    "CivKit-VSCode.vsix"
};

#[tauri::command]
pub(crate) fn python_editor_package(app: AppHandle) -> Option<PathBuf> {
    [
        app.path()
            .resource_dir()
            .ok()
            .map(|path| path.join("python-editors")),
        checkout().map(|path| path.join("dist/python-editors")),
    ]
    .into_iter()
    .flatten()
    .map(|path| path.join(EDITOR_PACKAGE))
    .find(|path| path.is_file())
}

#[tauri::command]
pub(crate) async fn save_python_editor_package(app: AppHandle) -> Result<PathBuf, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let source =
            python_editor_package(app.clone()).ok_or("The editor package is unavailable.")?;
        save_package(&app, &source, EDITOR_PACKAGE)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[derive(Deserialize, Serialize)]
pub(crate) struct PythonCheck {
    python: PathBuf,
    frontend: Option<String>,
    civkit_version: Option<String>,
    idle_available: bool,
    idle_extension: bool,
}

fn python_command(python: &Path) -> Command {
    let mut command = Command::new(python);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.stdin(Stdio::null()).env("PYTHONUTF8", "1");
    command
}

fn check_python(python: &Path) -> Result<PythonCheck, String> {
    let mut child = python_command(python)
        .args(["-I", "-c", r#"
import importlib.util
import json
import sys
frontend = next((name for name in ("jupyterlab", "notebook") if importlib.util.find_spec(name)), None)
try:
    import tkinter
    import idlelib
    idle = True
except ImportError:
    idle = False
try:
    import civkit
    version = civkit.version()
except Exception:
    version = None
print(json.dumps({
    "python": sys.executable, "frontend": frontend, "civkit_version": version,
    "idle_available": idle, "idle_extension": importlib.util.find_spec("civkit_idle") is not None,
}))
"#])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("Could not start Python: {error}"))?;
    let deadline = Instant::now() + Duration::from_secs(5);
    while child
        .try_wait()
        .map_err(|error| error.to_string())?
        .is_none()
    {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(
                "Python did not respond. Choose a working Python executable and retry.".into(),
            );
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let output = child
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(
            "Python could not check the environment. Try running that interpreter in a terminal."
                .into(),
        );
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("Python returned an unreadable environment check: {error}"))
}

fn inspect_python(
    python: Option<String>,
    preferred: fn(&PythonCheck) -> bool,
) -> Result<PythonCheck, String> {
    if let Some(python) = python {
        let path = PathBuf::from(python);
        let is_python = path
            .file_stem()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                name.to_ascii_lowercase()
                    .strip_prefix("python")
                    .is_some_and(|suffix| {
                        suffix
                            .bytes()
                            .all(|byte| byte.is_ascii_digit() || byte == b'.')
                    })
            });
        if !path.is_absolute() || !path.is_file() || !is_python {
            return Err("Choose an existing Python executable.".into());
        }
        return check_python(&path);
    }
    let name = executable("python");
    let local = checkout().map(|dir| {
        dir.join(if cfg!(windows) {
            ".venv/Scripts"
        } else {
            ".venv/bin"
        })
        .join(&name)
    });
    let mut first = None;
    for python in local
        .into_iter()
        .filter(|path| path.is_file())
        .chain(on_path(&name))
        .chain(on_path(&executable("python3")))
    {
        if let Ok(check) = check_python(&python) {
            if preferred(&check) {
                return Ok(check);
            }
            first.get_or_insert(check);
        }
    }
    first.ok_or_else(|| {
        "Python was not found. Choose the executable from your Python environment.".into()
    })
}

#[tauri::command]
pub(crate) async fn check_jupyter(python: Option<String>) -> Result<PythonCheck, String> {
    tauri::async_runtime::spawn_blocking(move || {
        inspect_python(python, |check| check.frontend.is_some())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn check_idle(python: Option<String>) -> Result<PythonCheck, String> {
    tauri::async_runtime::spawn_blocking(move || {
        inspect_python(python, |check| {
            check.idle_available && check.idle_extension && check.civkit_version.is_some()
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub(crate) async fn launch_idle(python: Option<String>) -> Result<(), String> {
    let check = check_idle(python).await?;
    if !check.idle_available {
        return Err("IDLE and Tk are unavailable in this Python environment.".into());
    }
    if !check.idle_extension || check.civkit_version.is_none() {
        return Err(
            "Install the CivKit wheel that includes the IDLE extension in this environment.".into(),
        );
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut child = python_command(&check.python)
            .args(["-I", "-m", "civkit_idle"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("Could not launch IDLE: {error}"))?;
        std::thread::sleep(Duration::from_millis(700));
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            return Err(format!("IDLE exited during startup ({status}). Check that IDLE opens from that Python environment."));
        }
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[derive(Serialize)]
pub(crate) struct JupyterLaunch {
    frontend: String,
    already_running: bool,
}

#[tauri::command]
pub(crate) async fn launch_jupyter(
    app: AppHandle,
    python: Option<String>,
    process: State<'_, JupyterProcess>,
) -> Result<JupyterLaunch, String> {
    let check = check_jupyter(python).await?;
    let frontend = check.frontend.ok_or("JupyterLab and Notebook are missing from this Python environment. Open Jupyter settings for setup details.")?;
    let notebook_dir = checkout()
        .map(|path| path.join("integrations/jupyter"))
        .or_else(|| app.path().document_dir().ok().filter(|path| path.is_dir()))
        .ok_or("Could not find a folder for your notebooks.")?;
    {
        let mut running = process
            .0
            .lock()
            .map_err(|_| "Could not check the Jupyter process.")?;
        if let Some(child) = running.as_mut()
            && child
                .try_wait()
                .map_err(|error| error.to_string())?
                .is_none()
        {
            return Ok(JupyterLaunch {
                frontend,
                already_running: true,
            });
        }
        let child = python_command(&check.python)
            .args([
                "-m",
                &frontend,
                "--ServerApp.ip=127.0.0.1",
                "--ServerApp.allow_remote_access=False",
                "--ServerApp.open_browser=True",
            ])
            .current_dir(&notebook_dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("Could not launch Jupyter: {error}"))?;
        *running = Some(child);
    }
    tauri::async_runtime::spawn_blocking(|| std::thread::sleep(Duration::from_millis(900)))
        .await
        .map_err(|error| error.to_string())?;
    let mut running = process
        .0
        .lock()
        .map_err(|_| "Could not check the Jupyter process.")?;
    if let Some(child) = running.as_mut()
        && let Some(status) = child.try_wait().map_err(|error| error.to_string())?
    {
        *running = None;
        return Err(format!(
            "Jupyter exited during startup ({status}). Open Jupyter settings for troubleshooting."
        ));
    }
    Ok(JupyterLaunch {
        frontend,
        already_running: false,
    })
}
