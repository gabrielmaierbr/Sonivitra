//! Notificações do Windows com imagem.
//!
//! Um programa sem instalador precisa de um nome registrado para notificar:
//! uma chave em `HKCU\Software\Classes\AppUserModelId`, criada por
//! [`register`] e apagada por [`unregister`].

use std::path::Path;

use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RegDeleteTreeW, RegSetKeyValueW,
};
use windows::core::HSTRING;

const APP_ID: &str = "Sonivitra.Widgets";
const KEY: &str = r"Software\Classes\AppUserModelId\Sonivitra.Widgets";

/// Registra o nome e o ícone mostrados nas notificações.
pub fn register(name: &str, icon: &Path) -> windows::core::Result<()> {
    let icon = std::path::absolute(icon).unwrap_or_else(|_| icon.to_path_buf());
    for (value, text) in [
        ("DisplayName", name.to_string()),
        ("IconUri", icon.display().to_string()),
    ] {
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(KEY),
                &HSTRING::from(value),
                REG_SZ.0,
                Some(wide.as_ptr().cast()),
                (wide.len() * 2) as u32,
            )
            .ok()?;
        }
    }
    Ok(())
}

/// Apaga o registro (não existir não é erro).
pub fn unregister() {
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(KEY));
    }
}

/// Mostra uma notificação com `image` embaixo do texto. Uma nova com o
/// mesmo `tag` toma o lugar da anterior na central do Windows.
pub fn show(title: &str, text: &str, image: &Path, tag: &str) -> windows::core::Result<()> {
    let image = std::path::absolute(image).unwrap_or_else(|_| image.to_path_buf());
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(toast_xml(title, text, &file_uri(&image))))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    toast.SetTag(&HSTRING::from(tag))?;
    toast.SetGroup(&HSTRING::from(tag))?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))?.Show(&toast)
}

fn toast_xml(title: &str, text: &str, image: &str) -> String {
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text>\
         <image src=\"{}\"/></binding></visual></toast>",
        escape(title),
        escape(text),
        escape(image)
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// `file:///C:/...`, com o que não é letra, número ou separador em `%XX`.
fn file_uri(path: &Path) -> String {
    let mut uri = String::from("file:///");
    for b in path.display().to_string().replace('\\', "/").bytes() {
        if b.is_ascii_alphanumeric() || b"/:-_.~".contains(&b) {
            uri.push(b as char);
        } else {
            uri.push_str(&format!("%{b:02X}"));
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_e_caminho_seguros() {
        assert_eq!(
            file_uri(Path::new(r"C:\Minha pasta\água #1.png")),
            "file:///C:/Minha%20pasta/%C3%A1gua%20%231.png"
        );
        let xml = toast_xml("Água & \"sal\"", "<b>", "file:///C:/a.png");
        assert!(xml.contains("Água &amp; &quot;sal&quot;") && xml.contains("&lt;b&gt;"));
    }
}
