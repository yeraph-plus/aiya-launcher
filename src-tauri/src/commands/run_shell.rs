use std::os::windows::process::CommandExt;
use std::path::Path;

#[tauri::command]
pub fn run_shell(startup_dir: String, command_line: String) -> Result<String, String> {
    let startup_dir = startup_dir.trim().to_string();
    let command_line = command_line.trim().to_string();

    if startup_dir.is_empty() {
        return Err("Startup directory is required".to_string());
    }

    if command_line.is_empty() {
        return Err("Command line is required".to_string());
    }

    let dir = Path::new(&startup_dir);
    if !dir.is_dir() {
        return Err(format!("Startup directory does not exist: {}", startup_dir));
    }

    let mut cmd = std::process::Command::new("cmd.exe");
    cmd.current_dir(dir);
    cmd.arg("/K");
    cmd.raw_arg(command_line);

    let child = cmd
        .spawn()
        .map_err(|e| format!("Failed to launch shell in '{}': {}", startup_dir, e))?;
    let pid = child.id();
    Ok(format!("Launched shell with PID: {}", pid))
}
