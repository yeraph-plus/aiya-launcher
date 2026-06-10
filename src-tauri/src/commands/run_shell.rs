use std::os::windows::process::CommandExt;
use std::path::Path;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const DETACHED_PROCESS: u32 = 0x00000008;

/// Pure validation for a `Shell` launcher item — format / required only.
/// Filesystem existence (whether `startup_dir` actually points at a
/// directory) is checked separately in `run_shell` so save-time validation
/// doesn't reject configs whose target directory isn't currently mounted.
pub fn validate_shell(startup_dir: &str, command_line: &str) -> Result<(), String> {
    if startup_dir.trim().is_empty() {
        return Err("Startup directory is required".to_string());
    }
    if command_line.trim().is_empty() {
        return Err("Command line is required".to_string());
    }
    Ok(())
}

#[tauri::command]
pub fn run_shell(
    startup_dir: String,
    command_line: String,
    elevated: Option<bool>,
) -> Result<String, String> {
    validate_shell(&startup_dir, &command_line)?;

    let startup_dir = startup_dir.trim().to_string();
    let command_line = command_line.trim().to_string();

    let dir = Path::new(&startup_dir);
    if !dir.is_dir() {
        return Err(format!("Startup directory does not exist: {}", startup_dir));
    }

    if elevated.unwrap_or(false) {
        // Elevated cmd.exe is launched via ShellExecuteExW (verb=runas), which
        // ignores the parent process's current_dir — the verb handler decides
        // working directory itself. Inject `cd /d <dir> &&` so the user's
        // command still runs in the configured startup directory.
        let combined = format!("/K cd /d \"{}\" && {}", startup_dir, command_line);
        std::thread::spawn(move || {
            let mut cmd = runas::Command::new("cmd.exe");
            cmd.arg(&combined);
            cmd.gui(true).show(true);
            // status() blocks until the elevated cmd.exe exits (user closes
            // the window). Running it on a background thread keeps the Tauri
            // command non-blocking — see run_program.rs for the rationale.
            let _ = cmd.status();
        });
        return Ok("Launched elevated shell".to_string());
    }

    let mut cmd = std::process::Command::new("cmd.exe");
    cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
    cmd.current_dir(dir);
    cmd.arg("/K");
    cmd.raw_arg(command_line);

    let child = cmd
        .spawn()
        .map_err(|e| format!("Failed to launch shell in '{}': {}", startup_dir, e))?;
    let pid = child.id();
    Ok(format!("Launched shell with PID: {}", pid))
}