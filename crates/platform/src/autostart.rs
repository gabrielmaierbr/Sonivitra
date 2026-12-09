//! Abrir junto com o Windows: um valor em `HKCU\...\CurrentVersion\Run`.
//! Só a conta do usuário; nada fica instalado fora da pasta do programa
//! além desse valor, que some quando a opção é desligada.

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RRF_RT_REG_SZ, RegCloseKey, RegDeleteKeyValueW,
    RegGetValueW, RegOpenKeyExW, RegSetValueExW,
};
use windows::core::{HSTRING, PCWSTR};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "Sonivitra";

/// Linha de comando registrada, se a opção estiver ligada.
pub fn command() -> Option<String> {
    let (key, name) = (HSTRING::from(RUN), HSTRING::from(NAME));
    let mut size = 0u32;
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let mut buf = vec![0u16; (size as usize).div_ceil(2)];
        if RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

/// Liga (com a linha de comando dada) ou desliga.
pub fn set(command: Option<&str>) -> windows::core::Result<()> {
    unsafe {
        match command {
            None => {
                let r = RegDeleteKeyValueW(
                    HKEY_CURRENT_USER,
                    &HSTRING::from(RUN),
                    &HSTRING::from(NAME),
                );
                if r != ERROR_SUCCESS && command_missing() {
                    return Ok(());
                }
                r.ok()
            }
            Some(cmd) => {
                let mut key = HKEY::default();
                RegOpenKeyExW(
                    HKEY_CURRENT_USER,
                    &HSTRING::from(RUN),
                    None,
                    KEY_SET_VALUE,
                    &mut key,
                )
                .ok()?;
                let wide: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
                let bytes = std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2);
                let r = RegSetValueExW(
                    key,
                    PCWSTR(HSTRING::from(NAME).as_ptr()),
                    None,
                    REG_SZ,
                    Some(bytes),
                );
                let _ = RegCloseKey(key);
                r.ok()
            }
        }
    }
}

fn command_missing() -> bool {
    command().is_none()
}
