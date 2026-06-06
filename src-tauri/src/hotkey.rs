use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

pub fn register_hotkey(app: &AppHandle, hotkey_str: &str) -> Result<(), String> {
    let gs = app.global_shortcut();
    // Unregister all existing shortcuts before registering the new one
    gs.unregister_all().map_err(|e| e.to_string())?;

    let shortcut = parse_hotkey(hotkey_str)?;
    gs.register(shortcut).map_err(|e| e.to_string())?;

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
