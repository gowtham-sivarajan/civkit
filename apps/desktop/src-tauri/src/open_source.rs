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
    open_with_system(path)
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
fn open_with_system(path: &Path) -> Result<(), String> {
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr};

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
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, flags: u32) -> i32;
        fn CoUninitialize();
    }

    let file: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // Shell handlers can load COM extensions. This runs on a worker thread with a live UTF-16 filename.
    let initialized = unsafe { CoInitializeEx(ptr::null_mut(), 0x2 | 0x4) } >= 0;
    let outcome = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            ptr::null(),
            file.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
        )
    };
    if initialized {
        // Balance this call's successful COM initialization on the same thread.
        unsafe { CoUninitialize() };
    }
    match outcome as usize {
        33.. => Ok(()),
        31 => Err("Windows has no default app for DXF files. Set a CAD app as the default for .dxf files.".to_owned()),
        code => Err(format!("Windows could not open the source DXF (Shell error {code}).")),
    }
}

#[cfg(not(target_os = "windows"))]
fn open_with_system(path: &Path) -> Result<(), String> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let status = std::process::Command::new(program)
        .arg(path)
        .status()
        .map_err(|error| format!("Could not launch the default DXF app: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Could not open the source DXF in the default app.".to_owned())
    }
}
