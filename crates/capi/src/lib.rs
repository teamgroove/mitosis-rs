//! Stable C ABI over `mitosis-rs-core`.
//!
//! Every entry point catches Rust panics with `catch_unwind`, clears the caller's
//! thread-local error slot at the start of the call (except `mitosis_rs_last_error`
//! and `mitosis_rs_free`), and converts null or invalid UTF-8 inputs into an error
//! value instead of dereferencing them. Compilation output matches the standard
//! CLI's stdout bytes: exactly one trailing newline.

use std::any::Any;
use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;

use mitosis_rs_core::codegen::{self, Options, TARGETS};
use mitosis_rs_core::ir::Component;
use serde_json::Value;

thread_local! {
    static LAST_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
    static PANIC_MESSAGE: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn panic_payload_message(payload: &(dyn Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "unknown panic".to_string()
    }
}

fn install_panic_hook() {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        panic::set_hook(Box::new(|info| {
            let message = panic_payload_message(info.payload());
            PANIC_MESSAGE.with(|slot| {
                if let Ok(mut slot) = slot.try_borrow_mut() {
                    *slot = Some(message);
                }
            });
        }));
    });
}

fn clear_error() {
    LAST_ERROR.with(|slot| {
        if let Ok(mut slot) = slot.try_borrow_mut() {
            *slot = None;
        }
    });
}

fn set_error(message: String) {
    LAST_ERROR.with(|slot| {
        if let Ok(mut slot) = slot.try_borrow_mut() {
            *slot = Some(message);
        }
    });
}

fn clear_panic_message() {
    PANIC_MESSAGE.with(|slot| {
        if let Ok(mut slot) = slot.try_borrow_mut() {
            *slot = None;
        }
    });
}

fn take_panic_message(payload: Box<dyn Any + Send>) -> String {
    let captured = PANIC_MESSAGE.with(|slot| {
        slot.try_borrow_mut()
            .ok()
            .and_then(|mut slot| slot.take())
    });
    match captured {
        Some(message) if !message.is_empty() => message,
        _ => panic_payload_message(payload.as_ref()),
    }
}

/// Runs an entry point inside `catch_unwind`. A panic or `Err` becomes a readable
/// thread-local `last_error` and `None`.
fn run_guarded<T>(f: impl FnOnce() -> Result<T, String>) -> Option<T> {
    run_guarded_inner(true, f)
}

fn run_guarded_preserving_error<T>(f: impl FnOnce() -> Result<T, String>) -> Option<T> {
    run_guarded_inner(false, f)
}

fn run_guarded_inner<T>(clear: bool, f: impl FnOnce() -> Result<T, String>) -> Option<T> {
    install_panic_hook();
    if clear {
        clear_error();
    }
    clear_panic_message();
    match panic::catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(value)) => Some(value),
        Ok(Err(message)) => {
            set_error(message);
            None
        }
        Err(payload) => {
            set_error(format!("panic: {}", take_panic_message(payload)));
            None
        }
    }
}

fn guarded_c_string(f: impl FnOnce() -> Result<String, String>) -> *mut c_char {
    match run_guarded(|| {
        let value = f()?;
        CString::new(value)
            .map(CString::into_raw)
            .map_err(|err| format!("result contains an interior NUL byte: {err}"))
    }) {
        Some(pointer) => pointer,
        None => std::ptr::null_mut(),
    }
}

fn read_cstr<'a>(pointer: *const c_char, name: &str) -> Result<&'a str, String> {
    if pointer.is_null() {
        return Err(format!("{name} pointer is null"));
    }
    // Safety: the C caller owns the pointer and keeps it valid for this call; the
    // returned slice is only used inside the guarded entry point.
    let text = unsafe { CStr::from_ptr(pointer) };
    text.to_str()
        .map_err(|err| format!("{name} is not valid UTF-8: {err}"))
}

fn validate_target(target: &str) -> Result<(), String> {
    if TARGETS.contains(&target) {
        Ok(())
    } else {
        Err(format!(
            "unknown target: {target} (known: {})",
            TARGETS.join(", ")
        ))
    }
}

fn compile_component(component: &Value, target: &str) -> Result<String, String> {
    validate_target(target)?;
    let code = codegen::generate(target, component, "component.lite.tsx", Options::MODERN)?;
    Ok(format!("{}\n", code.trim_end_matches('\n')))
}

fn compile_lite_text(source: &str, target: &str) -> Result<String, String> {
    validate_target(target)?;
    let component = mitosis_rs_core::build(source)?;
    compile_component(&component, target)
}

fn compile_ir_text(ir_json: &str, target: &str) -> Result<String, String> {
    validate_target(target)?;
    let value: Value =
        serde_json::from_str(ir_json).map_err(|err| format!("invalid IR JSON: {err}"))?;
    let _: Component =
        serde_json::from_value(value.clone()).map_err(|err| format!("invalid IR: {err}"))?;
    compile_component(&value, target)
}

/// Compile a Lite (`*.lite.tsx` / `*.lite.jsx`) source string to the given target.
///
/// Returns a newly allocated, NUL-terminated UTF-8 string (standard mode, exactly one
/// trailing newline like the CLI), or NULL on error. Release the result with
/// `mitosis_rs_free`. A NULL or non-UTF-8 `source` or `target` is an error; a Rust
/// panic is caught and reported through `mitosis_rs_last_error`, never unwound.
#[unsafe(no_mangle)]
pub extern "C" fn mitosis_rs_compile_lite(
    source: *const c_char,
    target: *const c_char,
) -> *mut c_char {
    guarded_c_string(|| {
        let source = read_cstr(source, "source")?;
        let target = read_cstr(target, "target")?;
        compile_lite_text(source, target)
    })
}

/// Compile a Mitosis IR JSON string to the given target.
///
/// Accepts the current unversioned IR and future JSON carrying an extra top-level
/// `version` field. Returns a newly allocated NUL-terminated UTF-8 string, or NULL on
/// error; release it with `mitosis_rs_free`. NULL/non-UTF-8 arguments and invalid IR
/// are errors, and panics are caught and reported via `mitosis_rs_last_error`.
#[unsafe(no_mangle)]
pub extern "C" fn mitosis_rs_compile_ir(
    ir_json: *const c_char,
    target: *const c_char,
) -> *mut c_char {
    guarded_c_string(|| {
        let ir_json = read_cstr(ir_json, "ir_json")?;
        let target = read_cstr(target, "target")?;
        compile_ir_text(ir_json, target)
    })
}

/// Return the supported target names as a newly allocated JSON array string.
///
/// Release the result with `mitosis_rs_free`. The list is the core `codegen::TARGETS`
/// constant (21 entries). Returns NULL only if a panic is caught.
#[unsafe(no_mangle)]
pub extern "C" fn mitosis_rs_targets() -> *mut c_char {
    guarded_c_string(|| {
        serde_json::to_string(TARGETS).map_err(|err| format!("cannot serialize targets: {err}"))
    })
}

/// Return a newly allocated copy of the calling thread's last error message.
///
/// Returns NULL when the thread has no error. The message is cleared at the start of
/// the next compile/targets/version call on the same thread. Thread-local storage
/// isolates threads from each other. Free the returned string with `mitosis_rs_free`.
/// The panic path is also guarded so this call never unwinds across the C boundary.
#[unsafe(no_mangle)]
pub extern "C" fn mitosis_rs_last_error() -> *mut c_char {
    let result = run_guarded_preserving_error(|| {
        let message = LAST_ERROR.with(|slot| {
            slot.try_borrow()
                .ok()
                .and_then(|slot| slot.clone())
        });
        match message {
            Some(message) => CString::new(message)
                .map(CString::into_raw)
                .map_err(|err| format!("error message contains an interior NUL byte: {err}")),
            None => Ok(std::ptr::null_mut()),
        }
    });
    result.unwrap_or(std::ptr::null_mut())
}

/// Release a string returned by this library. Passing NULL is safe.
///
/// Do not pass the pointer from `mitosis_rs_version` here: it points to static
/// read-only memory and must never be freed.
///
/// # Safety
///
/// `pointer` must be NULL or a pointer returned by this library that has not already
/// been freed (and must not be the static pointer from `mitosis_rs_version`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mitosis_rs_free(pointer: *mut c_char) {
    if pointer.is_null() {
        return;
    }
    let _ = panic::catch_unwind(AssertUnwindSafe(|| {
        // Safety: the caller upholds the contract documented above.
        drop(unsafe { CString::from_raw(pointer) });
    }));
}

/// Return the crate version as a static NUL-terminated string.
///
/// The returned pointer must NOT be freed and remains valid for the lifetime of the
/// loaded library. Calling this clears the caller thread's previous error.
#[unsafe(no_mangle)]
pub extern "C" fn mitosis_rs_version() -> *const c_char {
    match run_guarded(|| Ok(concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast::<c_char>())) {
        Some(pointer) => pointer,
        None => std::ptr::null(),
    }
}

/// Test-only hook compiled with the `test-hooks` feature and deliberately absent from
/// the public header. It enters the same guard path as the public entry points and
/// panics, proving a panic cannot cross the C ABI or abort the process.
#[cfg(feature = "test-hooks")]
#[unsafe(no_mangle)]
pub extern "C" fn mitosis_rs_test_panic(
    _source: *const c_char,
    _target: *const c_char,
) -> *mut c_char {
    guarded_c_string(|| -> Result<String, String> {
        panic!("intentional test panic inside the C ABI guard");
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_in_guarded_helper_is_caught_and_reported() {
        let result = run_guarded(|| -> Result<String, String> {
            panic!("internal guard test panic");
        });
        assert!(result.is_none());
        let message = LAST_ERROR.with(|slot| slot.borrow().clone());
        let message = message.expect("panic must set last_error");
        assert!(message.contains("internal guard test panic"), "{message}");
        assert!(message.starts_with("panic: "), "{message}");
    }

    #[test]
    fn null_free_is_safe_and_does_not_panic() {
        unsafe {
            mitosis_rs_free(std::ptr::null_mut());
        }
    }
}
