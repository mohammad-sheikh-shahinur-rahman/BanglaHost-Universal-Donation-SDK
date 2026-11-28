//! Safe external browser launcher using Windows `ShellExecuteW` without invoking `cmd.exe`.

use crate::models::SdkError;

/// Abstraction over external browser launching so tests can verify URL validation and
/// launch failure handling without spawning an actual browser window.
pub trait CheckoutLauncher: Send + Sync {
    fn open_https_url(&self, validated_url: &str) -> Result<(), SdkError>;
}

/// Production Windows browser launcher using `ShellExecuteW(..., "open", url, ...)`.
#[derive(Debug, Default)]
pub struct WindowsBrowserLauncher;

impl CheckoutLauncher for WindowsBrowserLauncher {
    fn open_https_url(&self, validated_url: &str) -> Result<(), SdkError> {
        // Defense in depth: verify scheme again right before Win32 call.
        if !validated_url.to_ascii_lowercase().starts_with("https://")
            || validated_url.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(SdkError::Security(
                "Refusing to launch non-HTTPS or malformed URL.".to_string(),
            ));
        }
        launch_via_shell_execute(validated_url)
    }
}

#[cfg(windows)]
fn launch_via_shell_execute(url: &str) -> Result<(), SdkError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    let verb = to_wide("open");
    let target = to_wide(url);
    const SW_SHOWNORMAL: i32 = 1;

    // SAFETY: `verb` and `target` are null-terminated UTF-16 strings alive for the duration of the call.
    let result = unsafe {
        ShellExecuteW(
            0,
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };

    // Per Win32 docs, ShellExecuteW returns > 32 on success.
    if result <= 32 {
        return Err(SdkError::LaunchFailed(format!(
            "Default browser could not be opened (Win32 ShellExecuteW code {result})."
        )));
    }
    Ok(())
}

#[cfg(not(windows))]
fn launch_via_shell_execute(_url: &str) -> Result<(), SdkError> {
    Err(SdkError::LaunchFailed(
        "BanglaHost Universal Donation SDK browser launcher targets Windows desktop only."
            .to_string(),
    ))
}
