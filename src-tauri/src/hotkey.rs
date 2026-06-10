use std::sync::Mutex;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

/// Tracks the shortcut we currently have registered with the plugin.
///
/// We never call `unregister_all()` — only one hotkey is ever in flight in
/// this app, and a global wipe would clobber any shortcut another plugin or
/// future feature happens to register. Knowing the exact previous `Shortcut`
/// lets us unregister it surgically (and only AFTER the new one registers
/// successfully, so a parse-or-OS-conflict failure leaves the old one
/// working instead of dropping the user into "no hotkey").
static CURRENT_HOTKEY: Mutex<Option<Shortcut>> = Mutex::new(None);

pub fn register_hotkey(app: &AppHandle, hotkey_str: &str) -> Result<(), String> {
    // Treat an empty string as "nothing to register" — the explicit disable
    // path goes through `unregister_hotkey` instead. Without this guard,
    // `parse_hotkey("")` would return `"Unknown key: "` and we'd still try
    // to swap shortcuts below.
    if hotkey_str.trim().is_empty() {
        return Ok(());
    }

    let new_shortcut = parse_hotkey(hotkey_str)?;
    let gs = app.global_shortcut();

    // Fast path: caller asked for the shortcut that's already live. Skip the
    // register/unregister churn (which on some Windows builds briefly leaves
    // a window where the hotkey isn't bound).
    {
        let current = CURRENT_HOTKEY
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if current.as_ref() == Some(&new_shortcut) {
            return Ok(());
        }
    }

    // Try the NEW shortcut first. If it fails (bad combo, conflict with
    // another app, etc.) we propagate the error WITHOUT having touched the
    // currently-registered one — the user keeps their working hotkey.
    gs.register(new_shortcut).map_err(|e| e.to_string())?;

    // New one is live — drop the old one (if any) and commit the swap.
    let mut current = CURRENT_HOTKEY
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    if let Some(prev) = current.take() {
        // Best-effort: if unregistering the previous shortcut fails we still
        // keep the new one as the source of truth. Worst case the OS holds a
        // stale binding until the plugin tears down at exit.
        let _ = gs.unregister(prev);
    }
    *current = Some(new_shortcut);

    Ok(())
}

pub fn unregister_hotkey(app: &AppHandle) -> Result<(), String> {
    let mut current = CURRENT_HOTKEY
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    if let Some(prev) = current.take() {
        app.global_shortcut()
            .unregister(prev)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn is_hotkey_occupied(app: &AppHandle, hotkey_str: &str) -> Result<bool, String> {
    let gs = app.global_shortcut();
    let shortcut = parse_hotkey(hotkey_str)?;

    // The plugin only tracks shortcuts registered by this app. If this is our
    // current shortcut, it should not be reported as occupied to the settings UI.
    if gs.is_registered(shortcut) {
        return Ok(false);
    }

    match gs.register(shortcut) {
        Ok(()) => {
            let _ = gs.unregister(shortcut);
            Ok(false)
        }
        Err(_) => Ok(true),
    }
}

pub fn parse_hotkey(s: &str) -> Result<Shortcut, String> {
    let parts: Vec<&str> = s.split('+').map(|p| p.trim()).collect();

    if parts.is_empty() {
        return Err("Empty hotkey string".to_string());
    }

    let mut modifiers = Modifiers::empty();
    let mut key_code: Option<Code> = None;

    for part in &parts {
        match *part {
            "Alt" => modifiers |= Modifiers::ALT,
            "Control" | "Ctrl" => modifiers |= Modifiers::CONTROL,
            "Shift" => modifiers |= Modifiers::SHIFT,
            "Super" | "Win" | "Meta" => modifiers |= Modifiers::SUPER,
            // Function keys
            "F1" => key_code = Some(Code::F1),
            "F2" => key_code = Some(Code::F2),
            "F3" => key_code = Some(Code::F3),
            "F4" => key_code = Some(Code::F4),
            "F5" => key_code = Some(Code::F5),
            "F6" => key_code = Some(Code::F6),
            "F7" => key_code = Some(Code::F7),
            "F8" => key_code = Some(Code::F8),
            "F9" => key_code = Some(Code::F9),
            "F10" => key_code = Some(Code::F10),
            "F11" => key_code = Some(Code::F11),
            "F12" => key_code = Some(Code::F12),
            // Special keys
            "Space" => key_code = Some(Code::Space),
            "Escape" | "Esc" => key_code = Some(Code::Escape),
            "Enter" | "Return" => key_code = Some(Code::Enter),
            "Tab" => key_code = Some(Code::Tab),
            "Backspace" => key_code = Some(Code::Backspace),
            "Delete" => key_code = Some(Code::Delete),
            "Insert" => key_code = Some(Code::Insert),
            "Home" => key_code = Some(Code::Home),
            "End" => key_code = Some(Code::End),
            "PageUp" => key_code = Some(Code::PageUp),
            "PageDown" => key_code = Some(Code::PageDown),
            "ArrowUp" | "Up" => key_code = Some(Code::ArrowUp),
            "ArrowDown" | "Down" => key_code = Some(Code::ArrowDown),
            "ArrowLeft" | "Left" => key_code = Some(Code::ArrowLeft),
            "ArrowRight" | "Right" => key_code = Some(Code::ArrowRight),
            // Single letters
            other if other.len() == 1 => {
                let ch = other.chars().next().unwrap();
                if ch.is_ascii_alphabetic() {
                    let code = match ch.to_ascii_uppercase() {
                        'A' => Code::KeyA,
                        'B' => Code::KeyB,
                        'C' => Code::KeyC,
                        'D' => Code::KeyD,
                        'E' => Code::KeyE,
                        'F' => Code::KeyF,
                        'G' => Code::KeyG,
                        'H' => Code::KeyH,
                        'I' => Code::KeyI,
                        'J' => Code::KeyJ,
                        'K' => Code::KeyK,
                        'L' => Code::KeyL,
                        'M' => Code::KeyM,
                        'N' => Code::KeyN,
                        'O' => Code::KeyO,
                        'P' => Code::KeyP,
                        'Q' => Code::KeyQ,
                        'R' => Code::KeyR,
                        'S' => Code::KeyS,
                        'T' => Code::KeyT,
                        'U' => Code::KeyU,
                        'V' => Code::KeyV,
                        'W' => Code::KeyW,
                        'X' => Code::KeyX,
                        'Y' => Code::KeyY,
                        'Z' => Code::KeyZ,
                        _ => return Err(format!("Unknown letter key: {}", other)),
                    };
                    key_code = Some(code);
                } else if ch.is_ascii_digit() {
                    let digit_code = match ch {
                        '0' => Code::Digit0,
                        '1' => Code::Digit1,
                        '2' => Code::Digit2,
                        '3' => Code::Digit3,
                        '4' => Code::Digit4,
                        '5' => Code::Digit5,
                        '6' => Code::Digit6,
                        '7' => Code::Digit7,
                        '8' => Code::Digit8,
                        '9' => Code::Digit9,
                        _ => unreachable!(),
                    };
                    key_code = Some(digit_code);
                } else {
                    return Err(format!("Unknown key: {}", other));
                }
            }
            _ => return Err(format!("Unknown key: {}", part)),
        }
    }

    let code = key_code.ok_or_else(|| "No key specified in hotkey".to_string())?;

    if modifiers.is_empty() {
        return Err(
            "Hotkey must include at least one modifier (Alt, Ctrl, Shift, Super)".to_string(),
        );
    }

    Ok(Shortcut::new(Some(modifiers), code))
}
