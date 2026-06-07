use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const DETACHED_PROCESS: u32 = 0x00000008;

/// Keys for system apps the launcher knows how to spawn. Kept in sync with
/// the `SYSTEM_APPS` list in `src/views/settings/modals/ItemEditDialog.svelte`
/// and the `match` arms in `run_system_app` below.
pub const SYSTEM_APP_KEYS: &[&str] = &[
    "calculator",
    "notepad",
    "screenshot",
    "cmd",
    "explorer",
    "taskmgr",
    "powershell",
    "control_panel",
    "paint",
];

/// Pure validation for a `SystemApp` launcher item — enforces the allowlist.
pub fn validate_system_app(app_key: &str) -> Result<(), String> {
    if SYSTEM_APP_KEYS.contains(&app_key) {
        Ok(())
    } else {
        Err(format!("Unknown system app: {}", app_key))
    }
}

#[tauri::command]
pub fn run_system_app(app_key: String) -> Result<String, String> {
    validate_system_app(&app_key)?;

    let (command, use_gui_detach_flags) = match app_key.as_str() {
        "calculator" => ("calc.exe", true),
        "notepad" => ("notepad.exe", true),
        "screenshot" => ("snippingtool.exe", true),
        "cmd" => ("cmd.exe", false),
        "explorer" => ("explorer.exe", true),
        "taskmgr" => ("taskmgr.exe", true),
        "powershell" => ("powershell.exe", false),
        "control_panel" => ("control.exe", true),
        "paint" => ("mspaint.exe", true),
        // Unreachable in practice — validate_system_app would have rejected
        // the key above — but kept as defense in depth.
        _ => return Err(format!("Unknown system app: {}", app_key)),
    };

    let mut cmd = std::process::Command::new(command);
    if use_gui_detach_flags {
        cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
    }

    let child = cmd
        .spawn()
        .map_err(|e| format!("Failed to launch {}: {}", app_key, e))?;
    let pid = child.id();
    // Child handle is dropped immediately — process is detached from parent lifecycle
    Ok(format!("Launched {} with PID: {}", app_key, pid))
}
