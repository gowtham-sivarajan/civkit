use std::path::Path;

pub(crate) fn open_dxf(path: &Path) -> Result<(), String> {
    let resolved = path
        .canonicalize()
        .map_err(|error| format!("The source DXF is unavailable: {error}"))?;
    if !resolved.is_file()
        || !resolved
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("dxf"))
    {
        return Err("The source no longer points to a DXF file.".to_owned());
    }
    platform::open(path, "DXF file")
}

pub(crate) fn open_csv(path: &Path, reveal: bool) -> Result<(), String> {
    let resolved = path
        .canonicalize()
        .map_err(|error| format!("The saved CSV is unavailable: {error}"))?;
    if !resolved.is_file()
        || !resolved
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
    {
        return Err("The export no longer points to a CSV file.".to_owned());
    }
    if reveal {
        platform::reveal(path)
    } else {
        platform::open(path, "CSV file")
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod platform {
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::Path, ptr};

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            verb: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> *mut c_void;

        fn SHParseDisplayName(
            name: *const u16,
            bind_context: *mut c_void,
            item: *mut *mut c_void,
            attributes_in: u32,
            attributes_out: *mut u32,
        ) -> i32;

        fn SHOpenFolderAndSelectItems(
            item: *const c_void,
            count: u32,
            children: *const *const c_void,
            flags: u32,
        ) -> i32;
    }

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, flags: u32) -> i32;
        fn CoUninitialize();
        fn CoTaskMemFree(memory: *mut c_void);
    }

    fn wide_path(path: &Path) -> Vec<u16> {
        path.as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn with_shell_com<T>(action: impl FnOnce() -> T) -> T {
        // Shell handlers can load COM extensions on the calling worker thread.
        let initialized = unsafe { CoInitializeEx(ptr::null_mut(), 0x2 | 0x4) } >= 0;
        let outcome = action();
        if initialized {
            unsafe { CoUninitialize() };
        }
        outcome
    }

    pub(super) fn open(path: &Path, kind: &str) -> Result<(), String> {
        let file = wide_path(path);
        let outcome = with_shell_com(|| unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                ptr::null(),
                file.as_ptr(),
                ptr::null(),
                ptr::null(),
                1,
            )
        });
        match outcome as usize {
            33.. => Ok(()),
            5 => Err(format!("Windows denied the request to open the {kind}.")),
            31 => Err(format!("Windows has no default app for this {kind}.")),
            code => Err(format!(
                "Windows could not open the {kind} (Shell error {code})."
            )),
        }
    }

    pub(super) fn reveal(path: &Path) -> Result<(), String> {
        match select_in_explorer(path) {
            Ok(()) => Ok(()),
            Err(selection_error) => {
                let folder = path.parent().ok_or(selection_error)?;
                open(folder, "export folder")
                    .map_err(|error| format!("{error} Export folder: {}", folder.display()))
            }
        }
    }

    fn select_in_explorer(path: &Path) -> Result<(), String> {
        let file = wide_path(path);
        with_shell_com(|| {
            let mut item = ptr::null_mut();
            // Parse one absolute filesystem item. With count zero, Explorer selects
            // that item in its parent folder.
            let parsed = unsafe {
                SHParseDisplayName(
                    file.as_ptr(),
                    ptr::null_mut(),
                    &mut item,
                    0,
                    ptr::null_mut(),
                )
            };
            let result = if parsed >= 0 && !item.is_null() {
                unsafe { SHOpenFolderAndSelectItems(item, 0, ptr::null(), 0) }
            } else {
                if !item.is_null() {
                    unsafe { CoTaskMemFree(item) };
                }
                return Err(format!(
                    "Windows could not find the CSV in File Explorer ({parsed:#x})."
                ));
            };
            unsafe { CoTaskMemFree(item) };
            if result >= 0 {
                Ok(())
            } else {
                Err(format!(
                    "Windows could not show the CSV in File Explorer ({result:#x})."
                ))
            }
        })
    }
}

#[cfg(not(windows))]
mod platform {
    use std::{path::Path, process::Command};

    pub(super) fn open(path: &Path, kind: &str) -> Result<(), String> {
        let program = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        launch(Command::new(program).arg(path), &format!("open the {kind}"))
    }

    pub(super) fn reveal(path: &Path) -> Result<(), String> {
        if cfg!(target_os = "macos") {
            launch(
                Command::new("open").arg("-R").arg(path),
                "show the CSV in Finder",
            )
        } else {
            let parent = path
                .parent()
                .ok_or_else(|| "The export folder is unavailable.".to_owned())?;
            open(parent, "export folder")
        }
    }

    fn launch(command: &mut Command, action: &str) -> Result<(), String> {
        let status = command
            .status()
            .map_err(|error| format!("Could not {action}: {error}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("Could not {action}."))
        }
    }
}
