//! CivKit C ABI for calculation requests, discovery, and drawing analysis.

use std::ffi::{CStr, CString, c_char};
use std::panic::{UnwindSafe, catch_unwind};
use std::sync::OnceLock;

use civkit_core::Registry;
use civkit_drawing::{AnalysisOptions, Limits, analyze_dxf};

static REGISTRY: OnceLock<Registry> = OnceLock::new();
static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
static DISCLAIMER: OnceLock<CString> = OnceLock::new();

fn registry() -> &'static Registry {
    REGISTRY.get_or_init(Registry::with_builtins)
}

fn response(
    operation: impl FnOnce() -> Result<String, serde_json::Error> + UnwindSafe,
) -> *mut c_char {
    match catch_unwind(|| operation().ok().and_then(|json| CString::new(json).ok())) {
        Ok(Some(json)) => json.into_raw(),
        _ => c"{\"error\":{\"code\":\"INTERNAL\",\"message\":\"CivKit could not produce a response.\"}}"
            .to_owned()
            .into_raw(),
    }
}

fn error(code: &str, message: &str) -> Result<String, serde_json::Error> {
    serde_json::to_string(&serde_json::json!({
        "error": { "code": code, "message": message }
    }))
}

/// Runs a calculation using the core JSON contract.
///
/// # Safety
/// A non-null request must point to a readable NUL-terminated string for the call.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn civkit_call(request_json: *const c_char) -> *mut c_char {
    response(|| {
        // SAFETY: The caller guarantees a valid C string for non-null pointers.
        if !request_json.is_null()
            && let Ok(request) = unsafe { CStr::from_ptr(request_json) }.to_str()
        {
            return Ok(registry().call_json(request));
        }
        error("INVALID_JSON", "Expected a UTF-8 JSON request.")
    })
}

/// Returns the registered calculation descriptors as a JSON array.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn civkit_list() -> *mut c_char {
    response(|| serde_json::to_string(&registry().list()))
}

/// Returns the latest descriptor for a calculation ID.
///
/// # Safety
/// A non-null ID must point to a readable NUL-terminated string for the call.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn civkit_describe(id: *const c_char) -> *mut c_char {
    response(|| {
        // SAFETY: The caller guarantees a valid C string for non-null pointers.
        if id.is_null() {
            return error("INVALID_VALUE", "Expected a UTF-8 calculation ID.");
        }
        let Ok(id) = (unsafe { CStr::from_ptr(id) }).to_str() else {
            return error("INVALID_VALUE", "Expected a UTF-8 calculation ID.");
        };
        match registry().describe(id, None) {
            Some(descriptor) => serde_json::to_string(descriptor),
            None => error("UNKNOWN_CALCULATION", "Unknown calculation ID."),
        }
    })
}

/// Returns the maximum size of a DXF buffer accepted by CivKit, in bytes.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn civkit_dxf_max_input_bytes() -> usize {
    Limits::DEFAULT_MAX_INPUT_BYTES
}

/// Analyses ASCII DXF bytes with the default drawing limits and options.
///
/// Format 0 returns the JSON report. Format 1 returns the CSV schedule. Both
/// formats return a JSON error envelope on failure. Release the result with
/// `civkit_free`.
///
/// # Safety
/// For a non-null buffer with a nonzero length at or below the supported limit,
/// the caller must provide that many initialized bytes from a single allocation.
/// The buffer must remain readable and unmodified throughout the call.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn civkit_analyze_dxf(
    input: *const u8,
    length: usize,
    format: u32,
) -> *mut c_char {
    response(|| {
        if format > 1 {
            return error(
                "INVALID_VALUE",
                "Expected drawing format 0 (JSON) or 1 (CSV).",
            );
        }
        if length > civkit_dxf_max_input_bytes() {
            return error("DRAWING_LIMIT", "The DXF passes the input size limit.");
        }
        if input.is_null() || length == 0 {
            return error("DRAWING_UNREADABLE", "Expected a nonempty DXF buffer.");
        }
        // SAFETY: The caller guarantees a readable buffer of the bounded length checked above.
        let bytes = unsafe { std::slice::from_raw_parts(input, length) };
        let result = analyze_dxf(bytes, &AnalysisOptions::default()).and_then(|analysis| {
            if format == 0 {
                analysis.to_json()
            } else {
                analysis.to_csv()
            }
        });
        match result {
            Ok(output) => Ok(output),
            Err(failure) => error(failure.code(), &failure.to_string()),
        }
    })
}

/// Releases a JSON or CSV response. A null pointer is accepted.
///
/// # Safety
/// A non-null pointer must be an outstanding response from this library, with its bytes unmodified.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn civkit_free(json: *mut c_char) {
    if !json.is_null() {
        // SAFETY: The caller returns the original pointer and transfers ownership back.
        drop(unsafe { CString::from_raw(json) });
    }
}

/// Returns a borrowed, immutable version string valid until the library is unloaded.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn civkit_version() -> *const c_char {
    VERSION.as_ptr().cast()
}

/// Returns a borrowed engineering disclaimer valid until the library unloads.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn civkit_disclaimer() -> *const c_char {
    DISCLAIMER
        .get_or_init(|| CString::new(civkit_core::DISCLAIMER).unwrap_or_default())
        .as_ptr()
}

/// Returns the major version of the C ABI.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn civkit_abi_version() -> u32 {
    1
}

#[cfg(test)]
#[allow(unsafe_code)]
mod tests {
    use super::*;
    use std::ptr;

    fn read_response(response: *mut c_char) -> String {
        assert!(!response.is_null());
        // SAFETY: The pointer is an outstanding response obtained from the tested ABI.
        let text = unsafe { CStr::from_ptr(response) }
            .to_string_lossy()
            .into_owned();
        // SAFETY: The copy above leaves the original bytes unmodified and this releases the pointer once.
        unsafe { civkit_free(response) };
        text
    }

    #[test]
    fn drawing_outputs_match_the_engine_for_each_fixture() {
        let fixtures: [&[u8]; 5] = [
            include_bytes!("../../../tests/fixtures/dxf/f1_site_plan_m.dxf"),
            include_bytes!("../../../tests/fixtures/dxf/f2_site_plan_mm.dxf"),
            include_bytes!("../../../tests/fixtures/dxf/f3_units_mismatch.dxf"),
            include_bytes!("../../../tests/fixtures/dxf/f4_legacy_r12.dxf"),
            include_bytes!("../../../tests/fixtures/dxf/f5_blocks_inserts.dxf"),
        ];
        for bytes in fixtures {
            let analysis =
                analyze_dxf(bytes, &AnalysisOptions::default()).expect("fixture analysis");
            // SAFETY: Each fixture is a readable slice for the duration of the call.
            let json = read_response(unsafe { civkit_analyze_dxf(bytes.as_ptr(), bytes.len(), 0) });
            // SAFETY: The same fixture slice is still live.
            let csv = read_response(unsafe { civkit_analyze_dxf(bytes.as_ptr(), bytes.len(), 1) });
            assert_eq!(json, analysis.to_json().expect("fixture JSON"));
            assert_eq!(csv, analysis.to_csv().expect("fixture CSV"));
        }
    }

    #[test]
    fn drawing_failures_use_a_json_envelope_in_both_formats() {
        let invalid = b"AutoCAD Binary DXF";
        let cases = [
            (ptr::null(), 0, 0, "DRAWING_UNREADABLE"),
            (
                ptr::null(),
                civkit_dxf_max_input_bytes() + 1,
                0,
                "DRAWING_LIMIT",
            ),
            (ptr::null(), 0, 2, "INVALID_VALUE"),
            (invalid.as_ptr(), invalid.len(), 1, "DRAWING_UNREADABLE"),
        ];
        for (input, length, format, code) in cases {
            // SAFETY: Non-null pointers in these cases point to a live byte slice of the given length.
            let output = read_response(unsafe { civkit_analyze_dxf(input, length, format) });
            let json: serde_json::Value = serde_json::from_str(&output).expect("error JSON");
            assert_eq!(json["error"]["code"], code);
        }
    }
}
