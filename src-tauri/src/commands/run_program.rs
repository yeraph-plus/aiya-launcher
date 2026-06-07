use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const DETACHED_PROCESS: u32 = 0x00000008;

/// Pure validation for a `Program` launcher item — format / required only.
/// Filesystem existence is NOT checked here so configs referencing paths on
/// removable drives or yet-to-be-installed apps can still be saved; spawn
/// failure surfaces missing files at run time.
pub fn validate_program(path: &str, _args: Option<&str>) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("Program path is required".to_string());
    }
    Ok(())
}

#[tauri::command]
pub fn run_program(
    path: String,
    args: Option<String>,
    elevated: Option<bool>,
) -> Result<String, String> {
    validate_program(&path, args.as_deref())?;

    if elevated.unwrap_or(false) {
        // Run the elevation on a background thread so the launcher window can
        // hide immediately — UAC still prompts the user front-and-center
        // because elevation goes through the OS shell, not our process.
        //
        // We bypass `runas::Command` here and call ShellExecuteExW directly:
        // `runas` joins each `arg()` call with space-quoting per token, which
        // mangles the user's raw `args` string (e.g. `"C:\Program Files\x"
        // --flag` would be shattered into multiple re-quoted tokens). Passing
        // `args` verbatim as `lpParameters` preserves the same raw-command-line
        // semantics as the non-elevated branch's `raw_arg(arg_str)`.
        let arg_str = args.unwrap_or_default();
        let path_owned = path.clone();
        std::thread::spawn(move || {
            let _ = shell_execute_runas(&path_owned, arg_str.trim());
        });
        return Ok(format!("Launched elevated: {}", path));
    }

    let mut cmd = std::process::Command::new(&path);
    cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);

    if let Some(arg_str) = args {
        if !arg_str.trim().is_empty() {
            cmd.raw_arg(arg_str);
        }
    }

    let child = cmd
        .spawn()
        .map_err(|e| format!("Failed to launch '{}': {}", path, e))?;
    let pid = child.id();
    // Child handle is dropped immediately — process is detached from parent lifecycle
    Ok(format!("Launched with PID: {}", pid))
}

/// Launch `file` with the UAC `runas` verb, passing `params` verbatim as the
/// command-line tail. `params` may be empty (no arguments).
///
/// The call blocks the calling thread until the elevated process exits — the
/// caller is responsible for spawning a worker thread if that's undesired.
fn shell_execute_runas(file: &str, params: &str) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::System::Com::{
        CoInitializeEx, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows_sys::Win32::UI::Shell::{
        ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_NORMAL;

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    let verb = to_wide("runas");
    let file_w = to_wide(file);
    let params_w = if params.is_empty() {
        Vec::new()
    } else {
        to_wide(params)
    };

    unsafe {
        // COM init is required by ShellExecuteExW; both `S_OK` and
        // `S_FALSE` (already initialized on this thread) are fine.
        CoInitializeEx(
            ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        );

        let mut sei: SHELLEXECUTEINFOW = std::mem::zeroed();
        sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        sei.fMask = SEE_MASK_NOASYNC | SEE_MASK_NOCLOSEPROCESS;
        sei.lpVerb = verb.as_ptr();
        sei.lpFile = file_w.as_ptr();
        sei.lpParameters = if params_w.is_empty() {
            ptr::null()
        } else {
            params_w.as_ptr()
        };
        sei.nShow = SW_NORMAL;

        if ShellExecuteExW(&mut sei) == 0 {
            return Err(format!(
                "ShellExecuteExW failed (last error: {})",
                std::io::Error::last_os_error()
            ));
        }
    }

    Ok(())
}
