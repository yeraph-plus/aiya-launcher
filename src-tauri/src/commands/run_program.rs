use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const DETACHED_PROCESS: u32 = 0x00000008;

#[tauri::command]
pub fn run_program(path: String, args: Option<String>) -> Result<String, String> {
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
