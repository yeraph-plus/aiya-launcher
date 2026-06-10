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
        // We pass the raw args string as a single `.arg()` to `runas::Command`
        // — the argument-mangling documented for this crate only happens when
        // splitting across multiple `.arg()` calls.  A single combined argument
        // is passed through verbatim, matching the non-elevated branch's
        // `raw_arg(arg_str)` semantics.
        let arg_str = args.unwrap_or_default();
        let path_owned = path.clone();
        let handle = std::thread::Builder::new()
            .name("elevated-program".into())
            .spawn(move || {
                let mut cmd = runas::Command::new(&path_owned);
                if !arg_str.trim().is_empty() {
                    cmd.arg(arg_str.trim());
                }
                cmd.gui(true);
                // status() blocks until the elevated process exits.  Running it
                // on a background thread keeps the Tauri command non-blocking.
                if let Err(e) = cmd.status() {
                    eprintln!("elevated program '{}' failed: {}", path_owned, e);
                }
            });
        if let Err(e) = handle {
            return Err(format!("Failed to spawn elevation thread: {}", e));
        }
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
