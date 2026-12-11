//! Teclas de atalho globais.
//!
//! Registradas com `RegisterHotKey` na thread principal, sem janela: o
//! Windows manda `WM_HOTKEY` para a fila da thread e o laço principal lê.
//! Funcionam com qualquer janela em primeiro plano, sem tirar o foco dela.
//! Se outro programa já usa a combinação, o Windows recusa: a ação fica na
//! lista [`Registry::failed`] para a central avisar.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, RegisterHotKey,
    UnregisterHotKey,
};

/// Modificadores na ordem em que aparecem no texto.
const MODS: [(u32, &str); 4] = [
    (MOD_CONTROL.0, "Ctrl"),
    (MOD_ALT.0, "Alt"),
    (MOD_SHIFT.0, "Shift"),
    (MOD_WIN.0, "Win"),
];

/// Teclas com nome próprio (as letras e os números usam o próprio caractere).
const NAMES: [(u16, &str); 30] = [
    (0x20, "Space"),
    (0x0D, "Enter"),
    (0x09, "Tab"),
    (0x1B, "Esc"),
    (0x08, "Backspace"),
    (0x2E, "Delete"),
    (0x2D, "Insert"),
    (0x24, "Home"),
    (0x23, "End"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (0x25, "Left"),
    (0x26, "Up"),
    (0x27, "Right"),
    (0x28, "Down"),
    (0x13, "Pause"),
    (0x91, "ScrollLock"),
    (0x2C, "PrintScreen"),
    (0x6A, "Num*"),
    (0x6B, "Num+"),
    (0x6D, "Num-"),
    (0x6E, "Num."),
    (0x6F, "Num/"),
    (0xB0, "MediaNext"),
    (0xB1, "MediaPrevious"),
    (0xB2, "MediaStop"),
    (0xB3, "MediaPlayPause"),
    (0xAD, "VolumeMute"),
    (0xAE, "VolumeDown"),
    (0xAF, "VolumeUp"),
];

/// Tecla de modificador (sozinha não forma um atalho).
pub fn is_modifier(vk: u16) -> bool {
    matches!(vk, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5)
}

/// Teclas que valem sozinhas, sem modificador: F1–F24, as de mídia, Pause,
/// Scroll Lock, Insert e as do teclado numérico (letras, números e o resto
/// pediriam um modificador, senão deixariam de funcionar em todo lugar).
pub fn works_alone(vk: u16) -> bool {
    matches!(
        vk,
        0x70..=0x87 | 0xAD..=0xB3 | 0x13 | 0x91 | 0x2D | 0x60..=0x6B | 0x6D..=0x6F
    )
}

/// Modificadores seguros agora, como começo do texto ("Ctrl+Alt+").
pub fn mods_text(mods: u32) -> String {
    MODS.iter()
        .filter(|(m, _)| mods & m != 0)
        .map(|(_, n)| format!("{n}+"))
        .collect()
}

fn key_name(vk: u16) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from(vk as u8).to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        _ => NAMES
            .iter()
            .find(|(v, _)| *v == vk)
            .map(|(_, n)| n.to_string())
            .unwrap_or_else(|| format!("Key{vk:02X}")),
    }
}

fn key_code(name: &str) -> Option<u16> {
    let upper = name.to_ascii_uppercase();
    if upper.len() == 1 {
        let c = upper.as_bytes()[0];
        if c.is_ascii_alphanumeric() {
            return Some(c as u16);
        }
    }
    if let Some(n) = upper.strip_prefix('F').and_then(|n| n.parse::<u16>().ok())
        && (1..=24).contains(&n)
    {
        return Some(0x6F + n);
    }
    if let Some(n) = upper
        .strip_prefix("NUM")
        .and_then(|n| n.parse::<u16>().ok())
        && n <= 9
    {
        return Some(0x60 + n);
    }
    if let Some(hex) = upper.strip_prefix("KEY") {
        return u16::from_str_radix(hex, 16)
            .ok()
            .filter(|&v| v > 0 && v < 0xFF);
    }
    NAMES
        .iter()
        .find(|(_, n)| n.eq_ignore_ascii_case(name))
        .map(|(v, _)| *v)
}

/// Texto do atalho (`Ctrl+Alt+P`), com os modificadores em ordem fixa.
pub fn format(mods: u32, vk: u16) -> String {
    let mut parts: Vec<String> = MODS
        .iter()
        .filter(|(m, _)| mods & m != 0)
        .map(|(_, n)| n.to_string())
        .collect();
    parts.push(key_name(vk));
    parts.join("+")
}

/// Lê o texto de um atalho: modificadores e uma tecla.
pub fn parse(text: &str) -> Option<(u32, u16)> {
    let mut mods = 0;
    let mut key = None;
    for part in text.split('+').map(str::trim) {
        match MODS.iter().find(|(_, n)| n.eq_ignore_ascii_case(part)) {
            Some((m, _)) => mods |= m,
            None if key.is_none() => key = Some(key_code(part)?),
            None => return None,
        }
    }
    let vk = key?;
    (mods != 0 || works_alone(vk)).then_some((mods, vk))
}

/// Atalhos registrados agora.
#[derive(Default)]
pub struct Registry {
    /// Identificador do Windows → ação.
    active: Vec<(i32, &'static str)>,
    /// Ações cuja combinação o Windows recusou (outro programa usa).
    pub failed: Vec<&'static str>,
    /// O que está registrado: a configuração e se estava suspenso.
    current: Option<(sonivitra_storage::Hotkeys, bool)>,
}

impl Registry {
    /// Deixa os registros iguais à configuração. `suspended`: a central está
    /// gravando uma combinação, e as teclas precisam chegar até ela.
    pub fn sync(&mut self, config: &sonivitra_storage::Hotkeys, suspended: bool) {
        if self
            .current
            .as_ref()
            .is_some_and(|(c, s)| c == config && *s == suspended)
        {
            return;
        }
        self.clear();
        self.current = Some((config.clone(), suspended));
        if suspended {
            return;
        }
        for (i, action) in sonivitra_storage::Hotkeys::ACTIONS.iter().enumerate() {
            let Some((mods, vk)) = parse(config.get(action)) else {
                continue;
            };
            let id = i as i32 + 1;
            let ok = unsafe {
                RegisterHotKey(
                    None,
                    id,
                    HOT_KEY_MODIFIERS(mods | MOD_NOREPEAT.0),
                    vk as u32,
                )
            }
            .is_ok();
            if ok {
                self.active.push((id, action));
            } else {
                eprintln!("atalho {} recusado (em uso?)", config.get(action));
                self.failed.push(action);
            }
        }
    }

    /// Ação de um `WM_HOTKEY`.
    pub fn action(&self, id: i32) -> Option<&'static str> {
        self.active.iter().find(|(i, _)| *i == id).map(|(_, a)| *a)
    }

    fn clear(&mut self) {
        for (id, _) in self.active.drain(..) {
            unsafe {
                let _ = UnregisterHotKey(None, id);
            }
        }
        self.failed.clear();
    }
}

impl Drop for Registry {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_e_volta() {
        let (m, k) = parse("ctrl + alt + p").unwrap();
        assert_eq!(format(m, k), "Ctrl+Alt+P");
        assert_eq!(
            parse("Shift+F5").map(|(m, k)| format(m, k)).unwrap(),
            "Shift+F5"
        );
        assert_eq!(
            parse("Win+Num3").map(|(m, k)| format(m, k)).unwrap(),
            "Win+Num3"
        );
        assert_eq!(
            parse("Alt+KeyBA").map(|(m, k)| format(m, k)).unwrap(),
            "Alt+KeyBA"
        );
    }

    #[test]
    fn tecla_sozinha_so_as_especiais() {
        assert!(parse("P").is_none());
        assert!(parse("F9").is_some());
        assert!(parse("MediaPlayPause").is_some());
        assert!(parse("Ctrl+").is_none());
        assert!(parse("").is_none());
        assert!(parse("Ctrl+P+Q").is_none());
    }
}
