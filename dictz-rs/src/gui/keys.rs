//! Shortcut text ↔ egui keys (0.3.6: changeable shortcuts). The text is the
//! Python edition's (Qt's) spelling: `Ctrl+Shift+F`, `Alt+Left`, `Ctrl+=`,
//! `Ctrl+Return`, so both editions read the same `hotkeys.app_shortcuts`.

use eframe::egui::{Key, KeyboardShortcut, Modifiers};

fn key_of(name: &str) -> Option<Key> {
    let k = match name.to_lowercase().as_str() {
        "left" => Key::ArrowLeft,
        "right" => Key::ArrowRight,
        "up" => Key::ArrowUp,
        "down" => Key::ArrowDown,
        "return" | "enter" => Key::Enter,
        "esc" | "escape" => Key::Escape,
        "=" => Key::Equals,
        "-" => Key::Minus,
        "+" => Key::Plus,
        "," => Key::Comma,
        "." => Key::Period,
        ";" => Key::Semicolon,
        "/" => Key::Slash,
        "space" => Key::Space,
        "tab" => Key::Tab,
        "backspace" => Key::Backspace,
        "del" | "delete" => Key::Delete,
        "ins" | "insert" => Key::Insert,
        "home" => Key::Home,
        "end" => Key::End,
        "pgup" | "pageup" => Key::PageUp,
        "pgdown" | "pagedown" => Key::PageDown,
        d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => {
            return Key::from_name(&format!("Num{d}")).or_else(|| Key::from_name(d));
        }
        _ => return Key::from_name(&name.to_uppercase()).or_else(|| Key::from_name(name)),
    };
    Some(k)
}

/// `"Ctrl+Shift+F"` → the egui shortcut (`None` = empty or not understood).
pub fn parse(text: &str) -> Option<KeyboardShortcut> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    // "Ctrl++": the key is "+"
    let (mods_part, key_part) = if let Some(m) = t.strip_suffix("++") {
        (format!("{m}+"), "+".to_string())
    } else if t == "+" {
        (String::new(), "+".to_string())
    } else {
        match t.rsplit_once('+') {
            Some((m, k)) => (format!("{m}+"), k.to_string()),
            None => (String::new(), t.to_string()),
        }
    };
    let mut mods = Modifiers::NONE;
    for m in mods_part.split('+').filter(|m| !m.is_empty()) {
        match m.trim().to_lowercase().as_str() {
            "ctrl" | "control" | "cmd" | "meta" => mods |= Modifiers::COMMAND,
            "alt" | "option" => mods |= Modifiers::ALT,
            "shift" => mods |= Modifiers::SHIFT,
            _ => return None,
        }
    }
    Some(KeyboardShortcut::new(mods, key_of(key_part.trim())?))
}

/// The text of a pressed key with its modifiers (`None` for a lone modifier).
pub fn text_of(mods: Modifiers, key: Key) -> String {
    let name = match key {
        Key::ArrowLeft => "Left".to_string(),
        Key::ArrowRight => "Right".to_string(),
        Key::ArrowUp => "Up".to_string(),
        Key::ArrowDown => "Down".to_string(),
        Key::Enter => "Return".to_string(),
        Key::Escape => "Esc".to_string(),
        Key::Equals => "=".to_string(),
        Key::Minus => "-".to_string(),
        Key::Plus => "+".to_string(),
        Key::Comma => ",".to_string(),
        Key::Period => ".".to_string(),
        Key::Semicolon => ";".to_string(),
        Key::Slash => "/".to_string(),
        Key::PageUp => "PgUp".to_string(),
        Key::PageDown => "PgDown".to_string(),
        Key::Delete => "Del".to_string(),
        Key::Insert => "Ins".to_string(),
        k => {
            let n = k.name();
            n.strip_prefix("Num")
                .filter(|d| d.len() == 1)
                .unwrap_or(n)
                .to_string()
        }
    };
    let mut parts: Vec<&str> = Vec::new();
    if mods.command || mods.ctrl {
        parts.push("Ctrl");
    }
    if mods.alt {
        parts.push("Alt");
    }
    if mods.shift {
        parts.push("Shift");
    }
    let mut s = parts.join("+");
    if !s.is_empty() {
        s.push('+');
    }
    s + &name
}

/// How many modifiers (more first, so Ctrl+Shift+Tab wins over Ctrl+Tab).
pub fn weight(sc: &KeyboardShortcut) -> u8 {
    let m = sc.modifiers;
    (m.command || m.ctrl) as u8 + m.alt as u8 + m.shift as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for t in [
            "Ctrl+Shift+F",
            "Alt+Left",
            "Ctrl+=",
            "Ctrl+-",
            "Ctrl+0",
            "F3",
            "Shift+F3",
            "Ctrl+,",
            "Ctrl+Return",
            "Ctrl+Tab",
            "Alt+S",
        ] {
            let sc = parse(t).unwrap_or_else(|| panic!("{t}"));
            assert_eq!(text_of(sc.modifiers, sc.logical_key), t);
        }
        assert!(parse("").is_none() && parse("Hyper+X").is_none());
        assert_eq!(parse("Ctrl++").unwrap().logical_key, Key::Plus);
    }
}
